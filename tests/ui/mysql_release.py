"""Identify the expected SQL series without executing a server with the shell's library paths."""
import subprocess


def release(server):
    tool = server.with_name("mysql") if server.name == "mysqld" else server
    text = subprocess.check_output([tool, "--no-defaults", "-V"], text=True)
    # Older mysql clients report their protocol version before the server release.
    marker = "Distrib " if "Distrib " in text else "Ver "
    return text.split(marker, 1)[1].split()[0].rstrip(",").split("-")[0]
