//! Bounded durable queue, single process. Only the owner token digest is stored.
use crate::{
    model::*,
    optimize::{Report, compute},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use std::{
    collections::HashMap,
    sync::{Arc, Condvar, Mutex, MutexGuard},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;
type Db<T> = rusqlite::Result<T>;
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}
#[derive(Debug)]
pub enum Error {
    Full,
    Busy,
    Missing,
    Storage,
}
impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        eprintln!("queue storage: {e}");
        Error::Storage
    }
}
pub type Q<T> = Result<T, Error>;
#[derive(Serialize, Clone)]
pub struct Job {
    pub id: String,
    pub created: i64,
    pub phase: String,
    pub progress: u8,
    pub ahead: usize,
    pub eta_ms: u64,
    pub finish_ms: u64,
    pub profile: Input,
}
#[derive(Serialize)]
pub struct Snapshot {
    pub jobs: Vec<Job>,
    pub waiting: usize,
    pub running: usize,
    pub workers: usize,
    pub capacity: usize,
    pub estimates: [u64; 2],
    pub starts_in_ms: u64,
    pub measured: usize,
}
pub struct Queue {
    lock: Mutex<Connection>,
    wake: Condvar,
    pub capacity: usize,
    pub workers: usize,
}
fn clean(c: &Connection) -> Db<()> {
    c.execute(
        "DELETE FROM jobs WHERE finished IS NOT NULL AND finished<?",
        [now() - 86400000],
    )?;
    c.execute("DELETE FROM jobs WHERE rowid IN (SELECT rowid FROM jobs WHERE finished IS NOT NULL ORDER BY finished DESC LIMIT -1 OFFSET 2000)",[])?;
    Ok(())
}
impl Queue {
    pub fn new(path: &str, capacity: usize, workers: usize) -> Db<Arc<Self>> {
        let c = Connection::open(path)?;
        c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA busy_timeout=3000; PRAGMA max_page_count=65536;
 CREATE TABLE IF NOT EXISTS jobs(id TEXT PRIMARY KEY,owner TEXT NOT NULL,net TEXT NOT NULL,profile TEXT NOT NULL,deep INTEGER NOT NULL,created INTEGER NOT NULL,phase TEXT NOT NULL,started INTEGER,finished INTEGER,progress INTEGER DEFAULT 0,report TEXT,version TEXT NOT NULL);
 CREATE INDEX IF NOT EXISTS live ON jobs(phase,created);
 CREATE INDEX IF NOT EXISTS owned ON jobs(owner,created);
 CREATE INDEX IF NOT EXISTS expiry ON jobs(finished);
 UPDATE jobs SET phase='queued',started=NULL,progress=0 WHERE phase='running';")?;
        c.execute("UPDATE jobs SET phase='expired',finished=?,report=NULL WHERE version!=? AND phase!='expired'",params![now(),VERSION])?;
        clean(&c)?;
        Ok(Arc::new(Self {
            lock: Mutex::new(c),
            wake: Condvar::new(),
            workers,
            capacity,
        }))
    }
    fn conn(&self) -> MutexGuard<'_, Connection> {
        self.lock.lock().unwrap_or_else(|p| p.into_inner())
    }
    pub fn start(self: &Arc<Self>) {
        for i in 0..self.workers {
            let q = self.clone();
            thread::Builder::new()
                .name(format!("solver-{i}"))
                .spawn(move || {
                    loop {
                        if let Err(e) = q.work_one() {
                            eprintln!("worker: {e}");
                            thread::sleep(Duration::from_secs(1))
                        }
                    }
                })
                .unwrap();
        }
    }
    pub fn enqueue(&self, owner: &str, net: &str, o: &Input) -> Q<String> {
        let c = self.conn();
        let input = serde_json::to_string(o).unwrap();
        if let Some(id) = c
            .query_row(
                "SELECT id FROM jobs WHERE owner=? AND profile=? AND phase IN ('queued','running')",
                params![owner, input],
                |r| r.get(0),
            )
            .optional()?
        {
            return Ok(id);
        }
        let (n,u,ip):(usize,usize,usize)=c.query_row("SELECT count(*),count(*) FILTER (WHERE owner=?),count(*) FILTER (WHERE net=?) FROM jobs WHERE phase IN ('queued','running')",params![owner,net],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
        if n >= self.capacity {
            return Err(Error::Full);
        }
        if u >= 2 || ip >= 5 {
            return Err(Error::Busy);
        }
        let id = Uuid::new_v4().to_string();
        c.execute("INSERT INTO jobs(id,owner,net,profile,deep,created,phase,version) VALUES(?,?,?,?,?,?,'queued',?)",params![id,owner,net,input,o.precision,now(),VERSION])?;
        drop(c);
        self.wake.notify_one();
        Ok(id)
    }
    fn claim(c: &Connection) -> Db<Option<(String, String)>> {
        c.query_row("UPDATE jobs SET phase='running',started=?,progress=1 WHERE rowid=(SELECT rowid FROM jobs WHERE phase='queued' ORDER BY rowid LIMIT 1) RETURNING id,profile",[now()],|r|Ok((r.get(0)?,r.get(1)?))).optional()
    }
    fn work_one(&self) -> Db<()> {
        let (id, s) = {
            let c = self.conn();
            match Self::claim(&c)? {
                Some(pair) => pair,
                None => {
                    let (conn, status) = self
                        .wake
                        .wait_timeout(c, Duration::from_secs(60))
                        .unwrap_or_else(|p| p.into_inner());
                    if status.timed_out() {
                        clean(&conn)?
                    }
                    return Ok(());
                }
            }
        };
        let start = Instant::now();
        let mut phase = 0;
        let mut last = start;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let input = serde_json::from_str(&s).ok()?;
            let data = compute(input, |p| {
                if start.elapsed() > Duration::from_secs(30) {
                    return false;
                }
                if phase == p && last.elapsed() < Duration::from_millis(100) {
                    return true;
                }
                phase = p;
                last = Instant::now();
                self.conn()
                    .execute(
                        "UPDATE jobs SET progress=? WHERE id=? AND phase='running'",
                        params![p, id],
                    )
                    .ok()
                    == Some(1)
            })
            .ok()?;
            serde_json::to_string(&data).ok()
        }))
        .ok()
        .flatten();
        let phase = if result.is_some() { "done" } else { "failed" };
        let c = self.conn();
        c.execute("UPDATE jobs SET phase=?,finished=?,progress=100,report=? WHERE id=? AND phase='running'",params![phase,now(),result,id])?;
        clean(&c)?;
        Ok(())
    }
    pub fn cancel(&self, owner: &str, id: &str) -> Q<()> {
        let c = self.conn();
        if c.execute("UPDATE jobs SET phase='cancelled',finished=? WHERE id=? AND owner=? AND phase IN ('queued','running')",params![now(),id,owner])?==0{return Err(Error::Missing)}
        Ok(())
    }
    pub fn report(&self, owner: &str, id: &str) -> Q<Report> {
        let text: String = self
            .conn()
            .query_row(
                "SELECT report FROM jobs WHERE id=? AND owner=? AND phase='done' AND finished>=?",
                params![id, owner, now() - 86400000],
                |r| r.get(0),
            )
            .optional()?
            .ok_or(Error::Missing)?;
        serde_json::from_str(&text).map_err(|_| Error::Storage)
    }
    pub fn snapshot(&self, owner: &str) -> Q<Snapshot> {
        let c = self.conn();
        let stamp = now();
        let mut means = [650, 1800];
        let mut measured = 0;
        for (k, ms) in means.iter_mut().enumerate() {
            let mut st=c.prepare("SELECT finished-started FROM jobs WHERE phase='done' AND deep=? ORDER BY finished DESC LIMIT 48")?;
            let mut samples: Vec<u64> =
                st.query_map([k as i32], |r| r.get(0))?.collect::<Db<_>>()?;
            if !samples.is_empty() {
                samples.sort_unstable();
                measured += samples.len();
                *ms = samples[(samples.len() - 1) * 3 / 4].clamp(20, 30000)
            }
        }
        let mut slots = vec![0u64; self.workers];
        let mut waiting = 0;
        let mut running = 0;
        let mut positions = HashMap::new();
        let mut active=c.prepare("SELECT id,deep,started,progress FROM jobs WHERE phase IN ('running','queued') ORDER BY started IS NULL,rowid")?;
        let mut rows = active.query([])?;
        while let Some(r) = rows.next()? {
            let id: String = r.get(0)?;
            let deep: bool = r.get(1)?;
            let started: Option<i64> = r.get(2)?;
            let progress: u64 = r.get(3)?;
            let cost = means[deep as usize];
            let slot = slots.iter_mut().min().unwrap();
            if let Some(at) = started {
                let elapsed = (stamp - at).max(0) as u64;
                let left = cost
                    .saturating_sub(elapsed)
                    .max(cost * (100 - progress) / 200)
                    .max(50);
                *slot += left;
                positions.insert(id, (0, 0, left));
                running += 1
            } else {
                positions.insert(id, (waiting, *slot, *slot + cost));
                waiting += 1;
                *slot += cost
            }
        }
        let mut st=c.prepare("SELECT id,created,phase,progress,profile FROM jobs WHERE owner=? AND (finished IS NULL OR finished>=?) ORDER BY finished IS NULL DESC,rowid DESC LIMIT 25")?;
        let jobs = st
            .query_map(params![owner, stamp - 86400000], |r| {
                let id: String = r.get(0)?;
                let (ahead, eta_ms, finish_ms) = positions.get(&id).copied().unwrap_or_default();
                let s: String = r.get(4)?;
                let profile =
                    serde_json::from_str(&s).map_err(|_| rusqlite::Error::InvalidQuery)?;
                Ok(Job {
                    id,
                    created: r.get(1)?,
                    phase: r.get(2)?,
                    progress: r.get(3)?,
                    ahead,
                    eta_ms,
                    finish_ms,
                    profile,
                })
            })?
            .collect::<Db<_>>()?;
        Ok(Snapshot {
            jobs,
            waiting,
            running,
            workers: self.workers,
            capacity: self.capacity,
            estimates: means,
            starts_in_ms: *slots.iter().min().unwrap(),
            measured,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_fifo() {
        let q = Queue::new(":memory:", 3, 1).unwrap();
        let a = Input::default();
        let b = Input {
            precision: true,
            ..a.clone()
        };
        let first = q.enqueue("a", "one", &a).unwrap();
        assert_eq!(q.enqueue("a", "one", &a).unwrap(), first);
        q.enqueue("a", "one", &b).unwrap();
        assert!(matches!(
            q.enqueue(
                "a",
                "one",
                &Input {
                    ap: 2400,
                    ..a.clone()
                }
            ),
            Err(Error::Busy)
        ));
        q.enqueue("b", "two", &a).unwrap();
        assert!(matches!(q.enqueue("c", "three", &a), Err(Error::Full)));
        let s = q.snapshot("b").unwrap();
        assert_eq!(s.jobs.len(), 1);
        assert_eq!(s.jobs[0].ahead, 2);
        assert_eq!(s.jobs[0].eta_ms, s.estimates.iter().sum::<u64>());
        assert!(q.cancel("b", &first).is_err());
        q.work_one().unwrap();
        assert!(q.report("a", &first).is_ok());
        assert!(q.report("b", &first).is_err());
        let second = q.snapshot("a").unwrap().jobs[0].id.clone();
        q.cancel("a", &second).unwrap();
        assert_eq!(q.snapshot("b").unwrap().jobs[0].ahead, 0)
    }

    #[test]
    fn worker_pool_and_retention() {
        let q = Queue::new(":memory:", 8, 2).unwrap();
        for n in 0..5 {
            q.enqueue(
                &n.to_string(),
                "shared",
                &Input {
                    precision: n == 1,
                    ..Input::default()
                },
            )
            .unwrap();
        }
        assert!(matches!(
            q.enqueue("six", "shared", &Input::default()),
            Err(Error::Busy)
        ));
        let s = q.snapshot("4").unwrap();
        assert_eq!(s.jobs[0].eta_ms, s.estimates[1].min(3 * s.estimates[0]));
        let c = q.conn();
        c.execute("UPDATE jobs SET phase='cancelled',finished=1", [])
            .unwrap();
        clean(&c).unwrap();
        assert_eq!(
            c.query_row("SELECT COUNT(*) FROM jobs", [], |r| r.get::<_, i32>(0))
                .unwrap(),
            0
        );
    }
    #[test]
    fn interrupted_job_recovers() {
        let file = std::env::temp_dir().join(format!("{}.sqlite", Uuid::new_v4()));
        let path = file.to_str().unwrap();
        {
            let q = Queue::new(path, 2, 1).unwrap();
            q.enqueue("owner", "n", &Input::default()).unwrap();
            assert!(Queue::claim(&q.conn()).unwrap().is_some());
        }
        {
            let q = Queue::new(path, 2, 1).unwrap();
            assert_eq!(q.snapshot("owner").unwrap().waiting, 1);
        }
        std::fs::remove_file(file).unwrap();
    }
}
