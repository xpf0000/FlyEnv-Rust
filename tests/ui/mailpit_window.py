"""Shared NSH steps for the installed Mailpit navigation item."""
enter = """
await app.waitFor("id:sidebar")
if (!app.count("id:nav-mailpit")) {
  await app.scroll("id:sidebar",-6000)
  await app.wait(350)
}
for (let i=0;i<12 && !app.count("id:nav-mailpit");i++) {
  await app.scroll("id:sidebar",400)
  await app.wait(300)
}
await app.waitFor("id:nav-mailpit")
await app.press("id:nav-mailpit")
await app.waitFor("id:mailpit-tabs")
"""
frozen = ("rebuilt App.tsx", "connected, build 2", "hot reload", "Rust code changed")


def paired_clients(output, pid, port, host, *, before=()):
    """Match both ends of one lsof connection. Exclude FlyEnv readiness probes."""
    endpoint = f"127.0.0.1:{port}"
    peers, clients = set(), set()
    for line in output.splitlines():
        row = line.split()
        if len(row) < 5 or row[-1] != "(ESTABLISHED)" or not row[1].isdecimal():
            continue
        local, _, remote = row[-2].partition("->")
        if row[1] == pid and local == endpoint:
            peers.add(remote)
        elif row[1] not in (pid, host) and remote == endpoint:
            clients.add((row[1], row[0], local))
    return {client for client in clients if client[2] in peers and client not in before}
