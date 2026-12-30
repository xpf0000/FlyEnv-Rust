"""Check client authentication on the loopback instance created by meilisearch_service."""
import http.client
import json
from pathlib import Path
import runpy
import ssl
import sys


def health(port, client):
    context = ssl.create_default_context(cafile="server.pem")
    if client:
        context.load_cert_chain("config/node.pem", "config/node.key")
    connection = http.client.HTTPSConnection("127.0.0.1", port, context=context, timeout=5)
    try:
        connection.request("GET", "/health")
        response = connection.getresponse()
        assert response.status == 200 and json.loads(response.read())["status"] == "available"
    finally:
        connection.close()


if __name__ == "__main__":
    if sys.argv[1] == "prepare":
        # A fresh test-only CA for the client, independent of the server key.
        Path("config").mkdir(mode=0o700)
        issuer = runpy.run_path(str(Path(__file__).with_name("verify-original-elasticsearch-auth.py")))
        issuer["make_certificate"](Path.cwd())
    else:
        mode, raw_port = sys.argv[1].split(":")
        port = int(raw_port)
        if mode == "server":
            health(port, False)
            sys.exit(0)
        assert mode == "mutual"
        try:
            health(port, False)
        except (ssl.SSLError, ConnectionResetError, http.client.RemoteDisconnected):
            pass
        else:
            raise AssertionError("anonymous client accepted with ssl_require_auth")
        health(port, True)
