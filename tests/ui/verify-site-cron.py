"""Route from real Site rows to private, disabled tasks. Never touches the user crontab."""
from pathlib import Path
import json
import tempfile

from native_window import live_window
from site_window import nav, prepare, press, wait


def run(base):
    home = base / "app"
    env = prepare(home, base)
    env["SHELL"] = "/bin/sh"
    sites = home / "hosts/host.json"
    first = "a0000000000000000000000000000031"
    second = 31
    folders = [base / "one", base / "two"]
    for directory in folders:
        directory.mkdir()
    rows = [dict(id=key, name="same.test", root=str(folders[index]),
                 port=dict(nginx=18231 + index), type="php")
            for index, key in enumerate([first, second])]
    sites.write_text(json.dumps(rows))
    original = sites.read_bytes()
    catalog = home / "cron/cron-jobs.json"
    def route(identity):
        return (press("site-menu-" + str(identity)) + press("site-cron-" + str(identity)) + wait("cron-site-filter")
                + 'await app.waitUntil(()=>app.enabled("id:cron-add"))\n')
    def check_add(index):
        return (press("cron-add") + wait("cron-command")
                + f'expect(app.value("id:cron-workDir")).toBe({json.dumps(str(folders[index]))})\n')
    def save(name):
        return (f'await app.type("id:cron-name","{name}")\n'
                'await app.paste("id:cron-command",{text:"printf private"})\n'
                + press("cron-save") + f'await app.waitFor("text:{name}")\n')
    with live_window("App.tsx", home, env=env, startup_timeout=900, reject_log=("rebuilt App.tsx","Rust code changed")) as step:
        step(nav + route(first))
        step(check_add(0) + save("Private first"))
        first_job, = json.loads(catalog.read_text())[first]
        assert first_job["hostId"] == first and first_job["scope"] == "host"
        step(press("nav-hosts") + route(second)
             + 'expect(app.texts().includes("Private first")).toBe(false)\n')
        step(check_add(1) + save("Private second") + 'expect(app.texts().includes("Private first")).toBe(false)\n')
        second_job, = json.loads(catalog.read_text())[str(second)]
        assert second_job["hostId"] == second and second_job["scope"] == "host"
        step(press("nav-hosts") + route(first) + wait("cron-name-" + first_job["id"])
             + 'expect(app.texts().includes("Private second")).toBe(false)\n'
             + press("cron-site-filter") + 'await app.press("text:All Tasks")\n'
             + wait("cron-name-" + second_job["id"]) + wait("cron-name-" + first_job["id"]))
        step('app.onDialog(()=>"Confirm")\n' + press("sidebar-exit"), expect_exit=True)
    assert original == sites.read_bytes()
    print("PASS Site/Cron route: same name, two identities, default root, private save, filters and return")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="flyenv-site-cron-") as temp:
        run(Path(temp).resolve())
