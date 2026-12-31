"""Finding a desktop binary from a private profile must not confer desktop ownership."""
import argparse
from pathlib import Path
import runpy
import shutil
from tempfile import TemporaryDirectory

from governance_window import SIZES, catalog, key, live_fixture, press, profile, wait
from migration_probes import top_error
from native_window import live_window

etcd = runpy.run_path(str(Path(__file__).with_name("verify-etcd-legacy.py")))
panel = runpy.run_path(str(Path(__file__).with_name("verify-temporal-local-ui.py")))


def verify(base, module, releases, proxy):
    _, run, _, bins, ports = live_fixture(base, module, SIZES[0], releases)
    folder = run / "server" / module
    binary = bins[0]
    desktop, _, env = profile(base / "isolated", module)
    home = desktop.rename(base / "private")
    catalog(home, module, [p.parent.name for p in bins])
    env["FLYENV_DATA_ROOT"] = str(run)
    panel["apply_proxy"](env, proxy)
    owner = home / module
    if module == "etcd":
        member, _ = etcd["seed"](base, binary, folder, ports)
        shutil.copyfile(folder / "etcd.yaml", owner / "etcd.yaml")
        watched = [member / "member/snap/db", *(member / "member/wal").glob("*.wal")]
    else:
        ui = run / "app/temporal-ui"
        ui.mkdir()
        for name in ["ui-server", "version.txt"]:
            shutil.copy2(releases / "temporal-ui" / name, ui / name)
        (owner / "data").mkdir(mode=0o700)
        (owner / "config").mkdir()
        for file in (folder / "config").iterdir():
            (owner / "config" / file.name).write_text(file.read_text().replace(str(folder), str(owner)))
        watched = list(ui.iterdir())
    watched.extend(file for file in folder.rglob("*") if file.is_file())
    before = {path: path.stat() for path in watched}
    start, stop = ("service-" + name + "-" + key(binary) for name in ("start", "stop"))
    with live_window("App.tsx", home, env=env, startup_timeout=1800) as step:
        step(press("nav-" + module) + press("tab-service") + wait(start)
             + f'await app.waitUntil(()=>app.enabled("id:{start}"))\n')
        if module == "etcd":
            etcd["rejected"](step, start, "cross-profile etcd member", "Cannot verify")
            assert not list(owner.rglob(".flyenv-legacy-member"))
        else:
            step(press(start) + wait(stop, 60000) + wait("temporal-web"))
            try:
                pid, active = panel["temporal"]["owned_listeners"](binary, ports[0])
                assert set(ports) <= active
                proxy.attempts.clear()
                step(press("temporal-web") + top_error("Download file failed!", window_width=1200)
                     + press("message-close"))
                assert proxy.attempts == ["api.github.com:443"], proxy.attempts
                assert not (folder / "temporal-ui.pid").exists()
                print("Private Temporal could not borrow the desktop UI", flush=True)
            finally:
                step(press(stop) + wait(start, 60000))
            panel["temporal"]["wait_stopped"](active, [pid])
    for path, old in before.items():
        current = path.stat()
        assert (old.st_ino, old.st_mtime_ns, old.st_size) == (current.st_ino, current.st_mtime_ns, current.st_size)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--releases", type=Path, required=True)
    args = parser.parse_args()
    with panel["offline"]() as server:
        for service in ["etcd", "temporal"]:
            with TemporaryDirectory(prefix="flyenv-profile-") as temp:
                verify(Path(temp).resolve(), service, args.releases.resolve(strict=True), server)
