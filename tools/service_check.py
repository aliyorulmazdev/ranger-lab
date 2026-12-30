"""Local black-box contract checks using a disposable database."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
from pathlib import Path
import json, os, secrets, socket, subprocess, tempfile, time
from urllib.request import Request, urlopen
from urllib.error import HTTPError

binary = Path("target/release") / ("ranger-lab.exe" if os.name == "nt" else "ranger-lab")
with closing(socket.socket()) as sock:
    sock.bind(('127.0.0.1', 0))
    addr = '127.0.0.1:' + str(sock.getsockname()[1])

def request(path, user='', body=None, method='GET'):
    headers = {'Content-Type': 'application/json'}
    if user:
        headers['Authorization'] = 'Bearer ' + user
    req = Request('http://' + addr + '/api/' + path,
                  data=json.dumps(body).encode() if body is not None else None,
                  headers=headers, method=method)
    try:
        with urlopen(req, timeout=10) as response:
            assert 'no-store' in response.headers['Cache-Control']
            assert "default-src 'self'" in response.headers['Content-Security-Policy']
            return response.status, json.loads(response.read() or b'{}')
    except HTTPError as err:
        return err.code, {}

def launch(db):
    server = subprocess.Popen([str(binary.resolve())], env={**os.environ,
        'RANGER_BIND':addr, 'RANGER_DB':db, 'RANGER_CAPACITY':'3', 'RANGER_WORKERS':'1'})
    for _ in range(100):
        try:
            return server, request('catalog')[1]['defaults']
        except OSError:
            time.sleep(.05)
    server.kill()
    raise RuntimeError('No local server')

def stop(server):
    server.terminate()
    server.wait(10)

with tempfile.TemporaryDirectory() as folder:
    db = str(Path(folder)/'jobs.sqlite')
    a,b,c,d = [secrets.token_hex(32) for _ in range(4)]
    proc,default = launch(db)
    try:
        send=lambda token:request('jobs',token,{**default,'precision':True},'POST')
        assert request('jobs')[0]==401
        with ThreadPoolExecutor(max_workers=2) as pool:
            jobs = list(pool.map(send,[a,a]))
        assert jobs[0]==jobs[1] and jobs[0][0]==202
        first=jobs[0][1]['id']
        second=send(b)[1]['id']
        assert send(c)[0]==202
        assert send(d)[0]==503
        view=request('jobs',c)[1]
        assert len(view['jobs'])==1 and view['jobs'][0]['ahead']>=1
        assert view['jobs'][0]['eta_ms']>0
        assert request('jobs/'+first,b,method='DELETE')[0]==404
        assert request('jobs/'+second,b,method='DELETE')[0]==204
        assert send(d)[0]==429
    finally:
        stop(proc)
    proc,default=launch(db)
    try:
        assert request('jobs',b)[1]['jobs'][0]['phase']=='cancelled'
        assert request('jobs',a,{**default,'ap':-1},'POST')[0]==422
        assert request('jobs',a,{**default,'extra':[]},'POST')[0]==422
        assert request('jobs',a,{'extra':'A'*6000},'POST')[0]==413
        for _ in range(50):
            if request('jobs',a)[1]['jobs'][0]['phase']=='done':
                break
            time.sleep(.25)
        url='jobs/'+first
        assert request(url+'/result',b)[0]==404
        assert request(url+'/replay/0/0',b)[0]==404
        report=request(url+'/result',a)[1]
        assert report['simulations']>0
        outcome,replay=request(url+'/replay/0/0',a)[1]
        assert outcome['clear']==report['picks'][0]['test']['times'][0]
        assert len(replay['frames'])==(outcome['clear'] or 900)
        assert request(url+'/replay/999/0',a)[0]==404
        print('PASS: ownership, capacity, ETA, rate limits, deduplication, validation, restart, replay')
    finally:
        stop(proc)
