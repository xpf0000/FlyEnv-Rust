"""Replay pinned Vue controller tests and host generation regressions without launching external apps."""
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[3]
ORIGINAL = ROOT.parent / "FlyEnv"
PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
SOURCE = ROOT / "src/plugins/CommandShortcuts"

with tempfile.TemporaryDirectory() as temp:
    root = Path(temp)
    plugin = root / "plugins/CommandShortcuts"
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
    shutil.copy(SOURCE.parent / "reactiveBind.ts", plugin.parent)
    shutil.copy(Path(__file__).with_name("manager.test.ts.in"), tests / "manager.test.ts")
    (root / "bridge.ts").write_text("""
export class BackendError extends Error {}
let respond
export function useBridge(fn) { respond = fn }
export async function request(channel, {method}) {
  if (channel !== "plugins.shortcuts") throw Error(channel)
  return respond(method)
}
""")
    (render / "lang.ts").write_text("export const ShortcutsT = x => x")
    (root / "core").mkdir()
    (root / "core/Notification.ts").write_text("export function notify() {}")
    nsh = root / "node_modules/nsh"
    nsh.mkdir(parents=True)
    (nsh / "index.js").write_text("exports.signal = x => Object.assign(() => x, {set: v => x = v})")
    subprocess.run([ORIGINAL / "node_modules/.bin/tsx", "--test", *sorted(tests.glob("*.ts"))],
                   cwd=root, check=True)
