import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import time
from urllib.request import ProxyHandler, build_opener

for argument in sys.argv[1:]:
    exe=Path(argument).resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="flyenv-caddy-original-") as tmp, socket.socket() as occupied:
        root=Path(tmp).resolve()
        opened = build_opener(ProxyHandler({}))
        version=subprocess.check_output([exe,"version"],text=True).split()[0]
        (root/"public").mkdir()
        (root/"public"/"index.html").write_text(f"private Caddy {version}")
        occupied.bind(("127.0.0.1",0))
        occupied.listen()
        port=occupied.getsockname()[1]
        state={"HOME":tmp,"XDG_CONFIG_HOME":tmp,"XDG_DATA_HOME":tmp,"PATH":"/usr/bin:/bin"}
        config=root/"Caddyfile"
        log=root/"caddy.log"
        config.write_text(f"""{{
            admin off
            auto_https off
            skip_install_trust
        }}
        http://127.0.0.1:{port} {{
            bind 127.0.0.1
            root * "{root / "public"}"
            file_server
            log {{
                output stderr
            }}
        }}
        """)
        opts=["--config",config,"--adapter","caddyfile"]
        raw=subprocess.check_output([exe,"adapt",*opts],env=state,cwd=root,stderr=subprocess.PIPE)
        server=next(iter(json.loads(raw)["apps"]["http"]["servers"].values()))
        assert server["listen"]==[f"127.0.0.1:{port}"]
        subprocess.run([exe,"validate",*opts],env=state,cwd=root,check=True,capture_output=True,timeout=12)
        blocked=subprocess.run([exe,"run",*opts],env=state,cwd=root,capture_output=True,timeout=8)
        assert blocked.returncode and b"address already in use" in blocked.stderr
        occupied.close()
        with log.open("wb") as stdout:
            process=subprocess.Popen([exe,"run",*opts,"--watch"],env=state,cwd=root,stdout=stdout,stderr=subprocess.STDOUT)
            try:
                until=time.monotonic()+10
                while True:
                    try:
                        with opened.open(f"http://127.0.0.1:{port}/",timeout=2) as response:
                            assert response.status==200 and response.read().decode()==f"private Caddy {version}"
                        break
                    except OSError:
                        if process.poll() is not None or time.monotonic()>until:
                            raise
                        time.sleep(0.1)
                until=time.monotonic()+5
                while time.monotonic()<until and "handled request" not in log.read_text():
                    time.sleep(0.07)
                assert "handled request" in log.read_text()
            finally:
                process.terminate()
                assert process.wait(timeout=8)==0
        print(version,"real adapt, occupied-port rejection, HTTP 200, foreground PID",process.pid,"and access journal")
