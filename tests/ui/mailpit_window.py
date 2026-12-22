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
