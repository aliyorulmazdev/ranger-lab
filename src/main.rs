use uuid::Uuid;
mod model;
mod optimize;
mod queue;
mod rrl;
mod sim;

use axum::{
    Json, Router,
    extract::{ConnectInfo, DefaultBodyLimit, Path, Request, State},
    http::{HeaderMap, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get},
};
use model::{Input, db};
use queue::{Error, Queue};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    env,
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;
use tower_http::{compression::CompressionLayer, services::ServeDir};

struct App {
    queue: Arc<Queue>,
    limiter: Mutex<HashMap<IpAddr, Bucket>>,
    proxy: Option<IpAddr>,
    salt: String,
    requests: Semaphore,
    replays: Arc<Semaphore>,
    catalog: String,
}
type Shared = Arc<App>;
struct Bucket {
    last: Instant,
    tokens: [f64; 3],
}
impl Bucket {
    fn spend(&mut self, slot: usize, at: Instant) -> bool {
        let elapsed = at.duration_since(self.last).as_secs_f64();
        self.last = at;
        for (i, (size, rate)) in [(60., 3.), (5., 0.1), (15., 1.5)].iter().enumerate() {
            self.tokens[i] = (self.tokens[i] + elapsed * rate).min(*size)
        }
        if self.tokens[slot] < 1. {
            return false;
        }
        self.tokens[slot] -= 1.;
        true
    }
}
#[derive(Clone)]
struct User {
    key: String,
    net: String,
}
fn error(status: StatusCode, message: &str) -> Response {
    let mut r = (status, Json(json!({"error":message}))).into_response();
    if status == StatusCode::TOO_MANY_REQUESTS || status == StatusCode::SERVICE_UNAVAILABLE {
        r.headers_mut()
            .insert(header::RETRY_AFTER, "10".parse().unwrap());
    }
    r
}
impl IntoResponse for Error {
    fn into_response(self) -> Response {
        match self {
            Error::Full => error(
                StatusCode::SERVICE_UNAVAILABLE,
                "Queue full. Please try again shortly.",
            ),
            Error::Busy => error(
                StatusCode::TOO_MANY_REQUESTS,
                "Too many active jobs. Wait for a run or cancel one.",
            ),
            Error::Storage => error(StatusCode::INTERNAL_SERVER_ERROR, "Storage unavailable."),
            Error::Missing => error(
                StatusCode::NOT_FOUND,
                "This job is unavailable or no longer active.",
            ),
        }
    }
}
fn source(ip: IpAddr, proxy: Option<IpAddr>, h: &HeaderMap) -> IpAddr {
    let ip = if Some(ip) == proxy {
        h.get("x-real-ip")
            .and_then(|s| s.to_str().ok()?.parse().ok())
            .unwrap_or(ip)
    } else {
        ip
    }
    .to_canonical();
    match ip {
        IpAddr::V6(v) => IpAddr::V6((u128::from(v) & (u128::MAX << 64)).into()),
        _ => ip,
    }
}
async fn guard(
    State(app): State<Shared>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    mut req: Request,
    next: Next,
) -> Response {
    let Ok(_permit) = app.requests.try_acquire() else {
        return Error::Full.into_response();
    };
    let path = req.uri().path();
    let ip = source(peer.ip(), app.proxy, req.headers());
    let slot = if req.method() == "POST" {
        1
    } else if path.contains("/replay/") {
        2
    } else {
        0
    };
    {
        let mut map = app.limiter.lock().unwrap();
        let now = Instant::now();
        if map.len() >= 8192 && !map.contains_key(&ip) {
            return Error::Full.into_response();
        }
        if !map
            .entry(ip)
            .or_insert(Bucket {
                last: now,
                tokens: [60., 5., 15.],
            })
            .spend(slot, now)
        {
            return error(
                StatusCode::TOO_MANY_REQUESTS,
                "Request limit reached. Retry in 10 seconds.",
            );
        }
    }
    if path != "/api/catalog" && path != "/api/health" {
        let Some(key) = req
            .headers()
            .get("authorization")
            .and_then(|v| v.to_str().ok()?.strip_prefix("Bearer "))
            .filter(|v| v.len() == 64 && v.bytes().all(|c| c.is_ascii_hexdigit()))
        else {
            return error(StatusCode::UNAUTHORIZED, "Private browser key required.");
        };
        let user = User {
            key: format!("{:x}", Sha256::digest(key)),
            net: format!("{:x}", Sha256::digest(format!("{}:{ip}", app.salt))),
        };
        req.extensions_mut().insert(user);
    }
    tokio::time::timeout(Duration::from_secs(8), next.run(req))
        .await
        .unwrap_or_else(|_| error(StatusCode::REQUEST_TIMEOUT, "Request timed out."))
}
async fn headers(req: Request, next: Next) -> Response {
    let api = req.uri().path().starts_with("/api/");
    let mut r = next.run(req).await;
    let h = r.headers_mut();
    h.insert("x-content-type-options", "nosniff".parse().unwrap());
    h.insert("referrer-policy", "no-referrer".parse().unwrap());
    h.insert("x-frame-options", "DENY".parse().unwrap());
    h.insert("content-security-policy","default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'".parse().unwrap());
    if api {
        h.insert(header::CACHE_CONTROL, "private, no-store".parse().unwrap());
    }
    r
}
async fn submit(
    State(app): State<Shared>,
    axum::Extension(user): axum::Extension<User>,
    body: Result<Json<Input>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let o = match body {
        Ok(Json(v)) if v.valid() => v,
        Err(e) if e.status() == StatusCode::PAYLOAD_TOO_LARGE => {
            return error(e.status(), "Maximum payload is 4 KiB.");
        }
        _ => {
            return error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "Invalid simulation profile. Check the field limits.",
            );
        }
    };
    match app.queue.enqueue(&user.key, &user.net, &o) {
        Ok(id) => (StatusCode::ACCEPTED, Json(json!({"id":id}))).into_response(),
        Err(e) => e.into_response(),
    }
}
async fn replay(
    State(app): State<Shared>,
    axum::Extension(user): axum::Extension<User>,
    Path((id, rank, trial)): Path<(String, usize, usize)>,
) -> Result<Response, Error> {
    let permit = app
        .replays
        .clone()
        .try_acquire_owned()
        .map_err(|_| Error::Full)?;
    let report = app.queue.report(&user.key, &id)?;
    let pick = report.picks.get(rank).ok_or(Error::Missing)?;
    if trial >= pick.test.times.len() {
        return Err(Error::Missing);
    }
    let q = pick.route.clone();
    let o = report.input;
    let payload = tokio::task::spawn_blocking(move || {
        let _p = permit;
        let (outcome, replay) = sim::simulate(&o, &q, optimize::TEST_SEED + trial as u32, true);
        serde_json::to_vec(&(outcome, replay))
    })
    .await
    .map_err(|_| Error::Storage)?
    .map_err(|_| Error::Storage)?;
    Ok(([(header::CONTENT_TYPE, "application/json")], payload).into_response())
}
fn router(app: Shared) -> Router {
    let api = Router::new()
        .route(
            "/api/catalog",
            get(|State(a): State<Shared>| async move {
                (
                    [(header::CONTENT_TYPE, "application/json")],
                    a.catalog.clone(),
                )
            }),
        )
        .route(
            "/api/health",
            get(|| async { Json(json!({"status":"ok","engine":model::VERSION})) }),
        )
        .route(
            "/api/jobs",
            get(
                |State(a): State<Shared>, axum::Extension(u): axum::Extension<User>| async move {
                    a.queue.snapshot(&u.key).map(Json)
                },
            )
            .post(submit),
        )
        .route(
            "/api/jobs/{id}",
            delete(
                |State(a): State<Shared>,
                 axum::Extension(u): axum::Extension<User>,
                 Path(id): Path<String>| async move {
                    a.queue.cancel(&u.key, &id).map(|_| StatusCode::NO_CONTENT)
                },
            ),
        )
        .route(
            "/api/jobs/{id}/result",
            get(
                |State(a): State<Shared>,
                 axum::Extension(u): axum::Extension<User>,
                 Path(id): Path<String>| async move {
                    a.queue.report(&u.key, &id).map(Json)
                },
            ),
        )
        .route("/api/jobs/{id}/replay/{rank}/{trial}", get(replay))
        .layer(DefaultBodyLimit::max(4096))
        .layer(middleware::from_fn_with_state(app.clone(), guard))
        .with_state(app);
    api.fallback_service(ServeDir::new("web/dist"))
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(headers))
}
fn setting(k: &str, v: usize, max: usize) -> usize {
    env::var(k)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(v)
        .clamp(1, max)
}
#[tokio::main(worker_threads = 2)]
async fn main() {
    let args = env::args().collect::<Vec<_>>();
    let data = db();
    if args.get(1).is_some_and(|s| s == "bench") {
        let mut o = Input {
            precision: args.iter().any(|s| s == "--deep"),
            ..Input::default()
        };
        if let Some(i) = args.iter().position(|x| x == "--zone") {
            let id = args
                .get(i + 1)
                .and_then(|x| x.parse::<u32>().ok())
                .expect("provide a zone ID");
            o.zone = data
                .zones
                .iter()
                .position(|z| z.id == id)
                .expect("unknown zone ID");
            o.ap = data.zones[o.zone].cap;
        }
        let report = optimize::compute(o, |_| true).unwrap();
        println!("{}", serde_json::to_string(&report).unwrap());
        return;
    }
    let address = env::var("RANGER_BIND").unwrap_or_else(|_| "127.0.0.1:4180".into());
    let database = env::var("RANGER_DB").unwrap_or_else(|_| "ranger.sqlite".into());
    // Acquire before recovery so a second process cannot requeue live work.
    let _lease = std::fs::File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(format!("{database}.lock"))
        .expect("open database lease");
    _lease.try_lock().expect("this queue is already in use");
    let q = Queue::new(
        &database,
        setting("RANGER_CAPACITY", 48, 256),
        setting("RANGER_WORKERS", 1, 4),
    )
    .expect("open queue");
    let catalog = json!({
        "zones":data.zones, "skills":data.skills, "effects":data.effects,
        "routes":data.pool.len(), "defaults":Input::default(), "version":model::VERSION
    });
    let app = Arc::new(App {
        queue: q.clone(),
        limiter: Mutex::new(HashMap::new()),
        proxy: env::var("RANGER_PROXY_IP")
            .ok()
            .map(|x| x.parse().expect("exact proxy IP")),
        salt: Uuid::new_v4().to_string(),
        requests: Semaphore::new(48),
        replays: Arc::new(Semaphore::new(2)),
        catalog: catalog.to_string(),
    });
    let listener = tokio::net::TcpListener::bind(&address).await.expect("bind");
    q.start();
    let state = app.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(60)).await;
            state
                .limiter
                .lock()
                .unwrap()
                .retain(|_, b| b.last.elapsed() < Duration::from_secs(600))
        }
    });
    println!("Ranger Lab · http://{address} · {} worker(s)", q.workers);
    axum::serve(
        listener,
        router(app).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    })
    .await
    .unwrap()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forged_header_is_ignored() {
        let mut h = HeaderMap::new();
        h.insert("x-real-ip", "1.1.1.1".parse().unwrap());
        let ip = "127.0.0.1".parse().unwrap();
        assert_eq!(source(ip, None, &h), ip);
        assert_ne!(source(ip, Some(ip), &h), ip)
    }
    #[test]
    fn bounded_tokens() {
        let now = Instant::now();
        let mut b = Bucket {
            last: now,
            tokens: [0., 1., 0.],
        };
        assert!(b.spend(1, now));
        assert!(!b.spend(1, now));
        assert!(b.spend(1, now + Duration::from_secs(11)))
    }
}
