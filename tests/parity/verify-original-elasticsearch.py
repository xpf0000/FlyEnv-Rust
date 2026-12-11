"""Run two real macOS distributions against private config, logs and indexes."""
import argparse
from contextlib import contextmanager
import http.client
import json
import os
from pathlib import Path
import shutil
import signal
import socket
import ssl
import subprocess
import tempfile
import time


def request(port, method, path, body=None):
    client = http.client.HTTPConnection("127.0.0.1", port, timeout=2)
    try:
        client.request(method, path, body=json.dumps(body) if body is not None else None,
                       headers={"Content-Type": "application/json"})
        result = client.getresponse()
        return result.status, result.getheader("X-Elastic-Product"), json.loads(result.read())
    finally:
        client.close()


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def setup(distribution, area, index):
    home = area/str(index)
    home.mkdir(mode=0o700)
    # Copy launchers so their own SCRIPT-based ES_HOME points inside the fixture.
    # Expose only distribution code and its bundled JDK. Never copy a real keystore
    # or an existing data, config, logs, or third-party plugins directory.
    shutil.copytree(distribution/"bin", home/"bin")
    for name in ("lib", "modules", "jdk.app"):
        subprocess.run(["/bin/cp", "-cR", distribution/name, home/name], check=True)
    for name in ("data", "logs", "config", "plugins", "tmp", "user"):
        (home/name).mkdir(mode=0o700)
    (home/"config/jvm.options.d").mkdir()
    port, transport = free_port(), free_port()
    while port == transport:
        transport = free_port()
    (home/"config/elasticsearch.yml").write_text(
        f"cluster.name: elasticsearch\nnode.name: private-{index}\npath.data: {home}/data\npath.logs: {home}/logs\n"
        f"http.port: {port}\ntransport.port: {transport}\nnetwork.host: 127.0.0.1\n"
        "discovery.type: single-node\nxpack.security.enabled: false\nxpack.security.autoconfiguration.enabled: false\n"
        "xpack.ml.enabled: false\ningest.geoip.downloader.enabled: false\ncluster.routing.allocation.disk.threshold_enabled: false\n")
    (home/"tmp/hosts").write_text("127.0.0.1 localhost\n::1 localhost\n")
    (home/"config/jvm.options").write_text("-Xms256m\n-Xmx256m\n-XX:ActiveProcessorCount=2\n"
        f"-Djava.io.tmpdir={home}/tmp\n-Djdk.net.hosts.file={home}/tmp/hosts\n-Duser.home={home}/user\n"
        "-Dhttp.proxyHost=127.0.0.1\n-Dhttp.proxyPort=9\n-Dhttps.proxyHost=127.0.0.1\n-Dhttps.proxyPort=9\n")
    (home/"config/log4j2.properties").write_text(
        "status = error\nname = private\nappender.log.type = File\nappender.log.name = FILE\n"
        f"appender.log.fileName = {home}/logs/elasticsearch.log\nappender.log.layout.type = PatternLayout\n"
        "appender.log.layout.pattern = %p %m%n\nrootLogger.level = info\nrootLogger.appenderRef.log.ref = FILE\n")
    return home, port, transport


@contextmanager
def server(home, port, transport, fetch=request):
    env = {"HOME": str(home/"user"), "TMPDIR": str(home/"tmp"), "ES_TMPDIR": str(home/"tmp"),
           "ES_PATH_CONF": str(home/"config"), "PATH": "/usr/bin:/bin", "LANG": "en_US.UTF-8"}
    # The engine installs its own macOS process sandbox during bootstrap.
    cmd = [str(home/"bin/elasticsearch")]
    version_output = subprocess.run(cmd+["--version"], cwd=home, env=env, capture_output=True, timeout=30)
    assert version_output.returncode == 0, version_output.stderr.decode(errors="replace")[-1000:]
    receipt = home/"search.pid"
    with (home/"launcher.log").open("w") as log:
        launcher = subprocess.Popen(cmd+["-p", str(receipt)], cwd=home, env=env, stdin=subprocess.PIPE,
                                    stdout=log, stderr=log, start_new_session=True)
        try:
            ready = None
            until = time.monotonic()+90
            while time.monotonic()<until and launcher.poll() is None:
                try:
                    pid = int(receipt.read_text())
                    status, product, about = fetch(port,"GET","/")
                    if status == 200 and product == "Elasticsearch":
                        node = next(iter(fetch(port,"GET","/_nodes/_local/process")[2]["nodes"].values()))
                        assert node["process"]["id"] == pid and os.getpgid(pid) == launcher.pid
                        owned = subprocess.run(["/usr/sbin/lsof","-anP","-p",str(pid),f"-iTCP:{port}",
                                                "-sTCP:LISTEN","-Fn"],capture_output=True,text=True)
                        assert f"n127.0.0.1:{port}" in owned.stdout.splitlines()
                        version = about["version"]["number"]
                        assert f"Version: {version}," in version_output.stdout.decode()
                        transport_list = subprocess.run(["/usr/sbin/lsof", "-anP", "-p", str(pid),
                            f"-iTCP:{transport}", "-sTCP:LISTEN", "-Fn"], capture_output=True, text=True)
                        assert f"n127.0.0.1:{transport}" in transport_list.stdout.splitlines()
                        health = fetch(port, "GET", "/_cluster/health?wait_for_status=yellow&timeout=1s")[2]
                        if health.get("status") in ("yellow", "green"):
                            ready = (version, pid, launcher.pid)
                            break
                except ssl.SSLCertVerificationError:
                    raise
                except (OSError,ValueError,http.client.HTTPException):
                    pass
                time.sleep(.2)
            if ready is not None:
                yield ready
                return
            diagnostic = (home/"launcher.log").read_text(errors="replace")[-2200:]
            runtime_log = home/"logs/elasticsearch.log"
            if runtime_log.exists():
                diagnostic += runtime_log.read_text(errors="replace")[-3800:]
            raise RuntimeError("Private service failed to confirm ownership: " + diagnostic)
        finally:
            if launcher.poll() is None:
                os.killpg(launcher.pid,signal.SIGTERM)
                try:
                    launcher.wait(25)
                except subprocess.TimeoutExpired:
                    os.killpg(launcher.pid,signal.SIGKILL)
                    launcher.wait(5)
            launcher.stdin.close()


def run():
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--distribution",nargs=2,type=Path,required=True)
    roots = [p.resolve(strict=True) for p in args.parse_args().distribution]
    with tempfile.TemporaryDirectory(prefix="flyenv-elastic-private-") as tmp:
        profiles = [setup(dist,Path(tmp).resolve(),i) for i,dist in enumerate(roots)]
        versions = set()
        for i, (home, port, transport) in enumerate(profiles):
            for attempt in range(2):
                with server(home, port, transport) as (v, pid, launcher):
                    versions.add(v)
                    if attempt == 0:
                        assert request(port,"GET","/private-books/_doc/1")[0] == 404
                        assert request(port,"PUT","/private-books/_doc/1?refresh=true",{"title":f"book-{i}"})[0] == 201
                    result=request(port,"GET","/private-books/_search")[2]
                    assert [h["_source"]["title"] for h in result["hits"]["hits"]] == [f"book-{i}"]
                    print(f"Elasticsearch {v} HTTP {port} transport {transport} launcher {launcher} JVM {pid} launch {attempt+1}: indexed/searchable",flush=True)
                for endpoint in (port, transport):
                    with socket.socket() as sock:
                        assert sock.connect_ex(("127.0.0.1", endpoint)) != 0
            assert (home/"logs/elasticsearch.log").stat().st_size>0
        assert len(versions)==2


if __name__ == "__main__":
    run()
