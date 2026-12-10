"""Run two existing PHP-FPM binaries under the pinned Unix templates, using only private paths."""
import argparse
import contextlib
import http.client
import json
import os
from pathlib import Path
import signal
import socket
import ssl
import subprocess
import tempfile
import time

PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
args = argparse.ArgumentParser(description=__doc__)
args.add_argument("--original-checkout", type=Path, required=True)
args.add_argument("--fpm", action="append", type=Path, required=True)
args.add_argument("--nginx", type=Path, required=True)
args.add_argument("--openssl", type=Path, required=True)
opts = args.parse_args()
if len(opts.fpm) != 2:
    args.error("provide two --fpm executables of different minor versions")


def template(name):
    return subprocess.check_output(["git", "-C", opts.original_checkout, "show",
                                    f"{PIN}:static/tmpl/macOS/{name}"], text=True)


def port():
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def stop(child):
    if child.poll() is None:
        child.send_signal(signal.SIGTERM)
        child.wait(timeout=10)


def wait_for(check, process):
    until = time.monotonic() + 8
    while not check():
        if process.poll() is not None or time.monotonic() > until:
            raise RuntimeError(f"child readiness failure, return code {process.poll()}")
        time.sleep(0.03)


with tempfile.TemporaryDirectory(prefix="flyenv-fpm-", dir="/tmp") as private, contextlib.ExitStack() as active:
    base = Path(private).resolve()
    env = {**os.environ, "HOME": private, "PHP_INI_SCAN_DIR": str(base / "empty")}
    (base / "empty").mkdir()
    crt, key = base / "localhost.crt", base / "localhost.key"
    subprocess.run([opts.openssl, "req", "-x509", "-newkey", "rsa:2048", "-nodes",
                    "-keyout", key, "-out", crt, "-days", "1", "-subj", "/CN=localhost",
                    "-addext", "subjectAltName=DNS:localhost"], env=env, capture_output=True, check=True)
    tls = ssl.create_default_context(cafile=str(crt))
    site = base / "site"
    site.mkdir()
    (site / "proof.php").write_text('<?php echo json_encode([PHP_VERSION, PHP_SAPI, php_ini_loaded_file(), $_GET["proof"]]);')
    (base / "fastcgi.conf").write_text("fastcgi_param QUERY_STRING $query_string;\nfastcgi_param REQUEST_METHOD $request_method;\n")
    (base / "pathinfo.conf").touch()
    servers, versions, fpm_processes = [], [], []
    used_ports = set()
    for bin in opts.fpm:
        version = subprocess.check_output([bin, "-n", "-v"], text=True, env=env).splitlines()[0]
        assert "(fpm-fcgi)" in version, version
        version = version.split()[1]
        minor = "".join(version.split(".")[:2])
        assert minor not in versions
        versions.append(minor)
        config = base / minor / "conf"
        var = base / minor / "var"
        config.mkdir(parents=True)
        for subdir in ("log", "run"):
            (var / subdir).mkdir(parents=True)
        endpoint = var / "run" / "fpm.sock"
        conf = config / "php-fpm.conf"
        ini = config / "php.ini"
        ini.write_text("[PHP]\ndate.timezone=UTC\n")
        conf.write_text(template("php-fpm.conf").replace("/tmp/phpwebstudy-php-cgi-##PHP-CGI-VERSION##.sock", str(endpoint)))
        command = [bin, "-p", var, "-y", conf, "-g", var / "run/php-fpm.pid", "-F", "-c", ini]
        subprocess.run([*command, "-t"], env=env, check=True)
        p = subprocess.Popen(command, env=env)
        active.callback(stop, p)
        wait_for(lambda: endpoint.is_socket() and (var / "run/php-fpm.pid").exists(), p)
        assert int((var / "run/php-fpm.pid").read_text()) == p.pid
        fpm_processes.append(p)
        include = "enable-php-" + minor + ".conf"
        (base / include).write_text(template("enable-php.conf").replace("/tmp/phpwebstudy-php-cgi-##VERSION##.sock", str(endpoint)))
        while True:
            ports = (port(), port())
            if ports[0] != ports[1] and used_ports.isdisjoint(ports):
                used_ports.update(ports)
                break
        plain_port, tls_port = ports
        host = template("nginxSSL.vhost")
        for token, value in {"Port_Nginx": f"127.0.0.1:{plain_port}", "Port_Nginx_SSL": f"127.0.0.1:{tls_port}","Server_Alias": "localhost",
                             "Server_Root": site, "Server_Cert": crt,"Server_CertKey":key, "Rewrite_Path": config,
                             "Server_Name":"localhost", "Log_Path":var/"log"}.items():
            host = host.replace("#" + token + "#", str(value))
        host = host.replace("include enable-php.conf;", "include " + include + ";")
        (config / "localhost.conf").touch()
        (base / (minor + ".conf")).write_text(host)
        servers.append((version, ini, ports))
    nginxconf = base / "nginx.conf"
    nginxconf.write_text("daemon off;\npid nginx.pid;\nerror_log error.log;\nevents {}\nhttp {\n"
                         + "".join(f"{sub}_temp_path {base}/{sub};\n" for sub in
                                   ("client_body", "proxy", "fastcgi", "uwsgi", "scgi"))
                         + "".join(f"include {minor}.conf;\n" for minor in versions) + "}\n")
    command = [opts.nginx, "-p", str(base) + "/", "-c", str(nginxconf), "-e", str(base / "error.log")]
    subprocess.run([*command, "-t"], env=env, check=True)
    nginx = subprocess.Popen(command, env=env)
    active.callback(stop, nginx)
    wait_for(lambda: (base / "nginx.pid").exists() and (base / "nginx.pid").read_text().strip() == str(nginx.pid), nginx)

    def verify(i):
        version, ini, ports = servers[i]
        for scheme, number in zip(("HTTP", "HTTPS"), ports):
            cls = http.client.HTTPConnection if scheme == "HTTP" else http.client.HTTPSConnection
            conn = cls("localhost", number, timeout=4, **({"context": tls} if scheme == "HTTPS" else {}))
            try:
                conn.request("GET", "/proof.php?proof=argument")
                response = conn.getresponse()
                assert response.status == 200
                assert json.loads(response.read()) == [version, "fpm-fcgi", str(ini), "argument"]
            finally:
                conn.close()
            print(scheme, version, "fpm-fcgi", "ini=private", "query=argument", flush=True)

    verify(0)
    verify(1)
    stop(fpm_processes[0])
    verify(1)
    print("Stopping first master left second PHP minor reachable over HTTP and verified TLS.")
