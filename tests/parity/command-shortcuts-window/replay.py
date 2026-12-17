"""Replay pinned Vue controller tests and host generation regressions without launching external apps."""
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[3]
ORIGINAL = ROOT.parent / "FlyEnv"
PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
SOURCE = ROOT / "plugins/command-shortcuts"

with tempfile.TemporaryDirectory() as temp:
    root = Path(temp)
    plugin = root / "plugins/command-shortcuts"
    render = plugin / "render"
    tests = plugin / "tests"
    render.mkdir(parents=True)
    tests.mkdir()
    for name in ("controller", "avatar"):
        case = f"{name}.test.ts"
        (tests / case).write_bytes(subprocess.check_output(
            ["git", "-C", ORIGINAL, "show", f"{PIN}:plugins/command-shortcuts/tests/{case}"]))
    for name in ("controller", "avatar", "manager", "path"):
        shutil.copy(SOURCE / "render" / f"{name}.ts", render)
    shutil.copy(SOURCE / "shared.ts", plugin)
    (root / "src/plugins").mkdir(parents=True)
    shutil.copy(ROOT / "src/plugins/reactiveBind.ts", root / "src/plugins")
    shutil.copy(SOURCE / "tests/manager.test.ts.in", tests / "manager.test.ts")
    (root / "src/bridge.ts").write_text("""
export class BackendError extends Error {}
let respond
export function useBridge(fn) { respond = fn }
export async function request(channel, {method}) {
  if (channel !== "plugins.shortcuts") throw Error(channel)
  return respond(method)
}
""")
    (render / "host.ts").write_text('export * from "../../../src/bridge"')
    (render / "lang.ts").write_text("export const ShortcutsT = x => x")
    (root / "src/core").mkdir()
    (root / "src/core/Notification.ts").write_text("export function notify() {}")
    nsh = root / "node_modules/nsh"
    nsh.mkdir(parents=True)
    (nsh / "index.js").write_text("exports.signal = x => Object.assign(() => x, {set: v => x = v})")
    subprocess.run([ORIGINAL / "node_modules/.bin/tsx", "--test", *sorted(tests.glob("*.ts"))],
                   cwd=root, check=True)
