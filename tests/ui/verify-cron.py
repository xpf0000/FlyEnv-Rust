"""Create and run a private disabled Cron job in the regular macOS window."""
import argparse
import json
from pathlib import Path
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
args = parser.parse_args()


def shot(name):
    if not args.screenshots_dir:
        return ""
    args.screenshots_dir.mkdir(parents=True, exist_ok=True)
    return f'await app.screenshot({json.dumps(str((args.screenshots_dir / name).resolve()))})\n'


with tempfile.TemporaryDirectory(prefix="flyenv-cron-appkit-") as temporary:
    base = Path(temporary).resolve()
    home = base / "data"
    home.mkdir()
    work = base / "private-job"
    work.mkdir()
    show_node_navigation(home)
    visibility = home / "module-visibility.json"
    state = json.loads(visibility.read_text())
    state["showItem"].update({"cron": True, "node": False})
    visibility.write_text(json.dumps(state))
    env = application_environment(base, base / "fnm", base / "nvm")
    env["SHELL"] = "/bin/sh"
    catalogue = home / "cron" / "cron-jobs.json"
    enter = ('await app.waitFor("id:nav-cron")\nawait app.press("id:nav-cron")\n'
             'await app.waitUntil(()=>app.accessibility("id:cron-add")?.disabled===false)\n')
    command = "printf 'private stdout'; printf 'private stderr' >&2; printf written > run-receipt; exit 7"
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + 'await app.press("id:cron-add")\nawait app.waitFor("id:cron-command")\n'
              'await app.type("id:cron-name","Private Cron job")\n'
              f'await app.paste("id:cron-workDir",{{text:{json.dumps(str(work))}}})\n'
              f'await app.paste("id:cron-command",{{text:{json.dumps(command)}}})\n'
              + shot("cron-edit.png") + 'await app.press("id:cron-save")\n'
              'await app.waitFor("text:Private Cron job")')
        job = json.loads(catalogue.read_text())["0"][0]
        assert job["command"] == command and not job["enabled"] and job["workDir"] == str(work)
        assert not (work / "run-receipt").exists()
        target = job["id"]
        steps(f'await app.press("id:cron-run-{target}")\n'
              'await app.waitFor("text:private stdout")\nawait app.waitFor("text:private stderr")\n'
              'await app.waitUntil(()=>app.texts().some(v=>v.startsWith("Exit code 7")))\n'
              + shot("cron-run.png") + 'await app.press("id:cron-history-close")\n')
        assert (work / "run-receipt").read_text() == "written"
        history = home / "cron" / "runs" / (target + ".jsonl")
        run = json.loads(history.read_text())
        assert run["exitCode"] == 7 and run["output"] == "private stdout" and run["error"] == "private stderr"
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(enter + f'await app.press("id:cron-history-{target}")\nawait app.waitFor("text:private stdout")\n'
              'await app.press("id:cron-history-close")\napp.onDialog(()=>"Cancel")\n'
              f'await app.press("id:cron-remove-{target}")\nawait app.waitFor("text:Private Cron job")\n'
              f'app.onDialog(()=>"Confirm")\nawait app.press("id:cron-remove-{target}")\n'
              'await app.waitFor("text:No scheduled tasks")')
        assert json.loads(catalogue.read_text())["0"] == []
        assert json.loads(history.read_text())["exitCode"] == 7
    print("Normal Cron window saved, ran, reopened, showed real stderr/stdout and removed the registered job.")
