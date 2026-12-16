"""Exercise the normal OpenClaw AppKit entry with isolated files, PTYs and CLI outputs."""
import argparse
import json
from pathlib import Path
import runpy
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation

helpers = runpy.run_path(str(Path(__file__).with_name("verify-temporal.py")))
wait, press, capture, contains = (helpers[key] for key in ("wait", "press", "capture", "contains"))


def write(path, text, executable=False):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    path.chmod(0o700 if executable else 0o600)

def profiles(root):
    config = root / ".openclaw/openclaw.json"
    write(config, json.dumps(dict(gateway=dict(mode="local", port=18789),
          agents=dict(defaults=dict(workspace="~/projects"))), indent=2) + "\n")
    (root / "bin").mkdir()
    write(root / "input", "#!/bin/sh\nexec /bin/sleep 45\n", True)
    write(root / "install", """#!/bin/sh
set -eu
echo "$2" > "$HOME/install-request"
echo "Installing OpenClaw"
/bin/sleep 2
/bin/cp "$HOME/sample" "$HOME/bin/openclaw"
echo Completed
""", True)
    write(root / "install-gateway", """#!/bin/sh
set -eu
echo "$1" > "$HOME/gateway-request"
test "$2" = "$HOME/bin/openclaw"
echo "Installing gateway"
/bin/sleep 2
/usr/bin/touch "$HOME/installed"
echo Completed
""", True)
    write(root / "bin/launchctl", """#!/bin/sh
set -eu
test "$1" = bootstrap
test "$2" = "gui/$(id -u)"
test "$3" = "$HOME/Library/LaunchAgents/ai.openclaw.gateway.plist"
echo bootstrap >> "$HOME/requests"
if test ! -e "$HOME/fail"; then touch "$HOME/running";fi
""", True)
    write(root / "sample", """#!/bin/sh
set -eu
echo "$*" >> "$HOME/requests"
case "$*" in
 '--version') echo 'OpenClaw 2026.7.1-2';;
 'gateway status')
   if test ! -e "$HOME/installed"; then echo 'Service: Scheduled Task (missing)'; exit 0;fi
   echo 'Service: LaunchAgent (loaded)'
   if test ! -e "$HOME/no-url"; then echo 'Dashboard: http://127.0.0.1:18789/';fi
   if test -e "$HOME/running"; then echo 'Connectivity probe: ok';else echo 'RPC probe: failed';fi;;
 'gateway start') exit 1;;
 'gateway stop') /bin/sleep 1.5; /bin/rm "$HOME/running";;
 'help'|'gateway install'|'update') echo "openclaw $*"; /bin/sleep 1.8; echo Completed;;
 *) exit 90;;
esac
""", True)
    return config


def run(base, output, language, workflow):
    home = base / "app"
    root = home / "ai-fixture"
    config = profiles(root)
    show_node_navigation(home)
    prefs = home / "module-visibility.json"
    visibility = json.loads(prefs.read_text())
    visibility["showItem"].update(openclaw=True, node=False)
    prefs.write_text(json.dumps(visibility))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), CFFIXED_USER_HOME=str(base), FLYENV_AI_CLI_FIXTURE=str(root),
               FLYENV_AI_TEST_MARKER="must-not-be-inherited")
    english = language == "en"
    (home / "settings.json").write_text(json.dumps(dict(locale="en" if english else "zh-CN",
        theme="light" if english else "dark", accent="#409eff",
        editorConfig=dict(theme="vs-dark", fontSize=16, lineHeight=2))))
    with live_window("App.tsx", home, env=env, startup_timeout=1200) as step:
        def shot(state):
            return capture(output, f"{language}-openclaw-{state}")

        def group(name):
            return press("openclaw-group-" + name)

        def align(name):
            return f"""
await app.hover("id:openclaw-commands")
{{
 const key="id:openclaw-group-{name}"
 const area="id:openclaw-commands"
 if(!app.layout(key)) {{
   await app.scroll(area,{1100 if name == "backup" else -1100})
   await app.wait(750)
 }}
 const dy=()=>app.layout(key).y-app.layout(area).y
 for(let i=0;i<3 && Math.abs(dy())>2;i++) {{
   await app.scroll(area,Math.round(dy()))
   await app.wait(600)
 }}
 await app.hover("id:openclaw-version")
}}
"""

        def task(trigger, name, revisit=False):
            step(press(trigger) + wait("openclaw-cancel") + shot(name)
                 + (press("tab-config") + press("tab-service") if revisit else "")
                 + wait("openclaw-confirm") + shot(name + "-done") + press("openclaw-confirm"))

        def command(label):
            return "openclaw-command-openclaw-" + label.replace(" ", "-")

        settle = 'await app.wait(750)\n'
        print(language, "install", flush=True)
        step(f"await app.setViewport({1200 if english else 900},800)\n" + press("nav-openclaw")
             + wait("openclaw-missing") + 'await app.hover("id:openclaw-service")\n' + shot("missing"))
        write(root / "bin/openclaw", "#!/bin/sh\n/bin/sleep 1.6\nexit 73\n", True)
        step(press("openclaw-refresh") + wait("openclaw-loading") + shot("loading") + wait("notice-close")
             + press("notice-close"))
        (root / "bin/openclaw").unlink()
        step(press("openclaw-refresh") + wait("openclaw-missing"))
        task("openclaw-install", "install", True)
        assert (root / "install-request").read_text().startswith("curl -fsSL https://openclaw.ai/install.sh | bash")
        step(wait("openclaw-gateway-missing") + shot("gateway-missing"))
        task("openclaw-install-gateway", "gateway-install")
        request = (root / "gateway-request").read_text()
        assert request.index("sudo") < request.index("install --force") < request.index("bootstrap") < request.index("status --deep")
        step(wait("openclaw-start") + shot("installed") + group("basicInfo") + settle + shot("collapsed"))
        print(language, "commands", flush=True)
        if not workflow:
            for name, first, second in [
                ("basic", "basicInfo", "configuration"), ("gateway", "category", "agents"),
                ("browser", "browser", "channels"), ("nodes", "nodes", "models"), ("skills", "skills", "system"),
                ("sessions", "sessions", "backup"), ("plugins", "plugins", "other")
            ]:
                step(align(first) + group(second) + group(first) + settle + align(first) + shot("commands-" + name)
                     + group(first) + group(second) + settle)
        step(align("basicInfo") + group("configuration") + group("basicInfo") + settle
             + press(command("config get")) + wait("openclaw-cancel") + shot("command-input")
             + press("openclaw-cancel") + wait("openclaw-version"))
        task(command("help"), "command")
        step(align("category") + group("category") + settle)
        task(command("gateway install"), "command-install")
        step(wait("openclaw-start") + settle + align("backup") + group("backup") + settle)
        task(command("update"), "update")
        print(language, "gateway", flush=True)
        step(wait("openclaw-start") + align("basicInfo") + press("openclaw-start") + shot("starting")
             + wait("openclaw-dashboard") + shot("running"))
        (root / "no-url").touch()
        step(press("openclaw-refresh") + settle
             + 'expect(app.layout("id:openclaw-dashboard")).toBe(null)\n' + shot("running-no-dashboard")
             + press("openclaw-stop") + shot("stopping") + wait("openclaw-start"))
        (root / "fail").touch()
        step(press("openclaw-start") + contains("Gateway start failed" if english else "网关启动失败")
             + shot("gateway-error") + press("notice-close"))
        print(language, "config", flush=True)
        step(press("tab-config") + wait("openclaw-config-editor") + settle + shot("config")
             + 'await app.paste("id:openclaw-config-editor",{text:" "})\nawait app.keyboard.press("mod+a")\n'
             + 'await app.paste("id:openclaw-config-editor",{text:"{}"})\nawait app.wait(900)\n'
             + press("config-save") + settle)
        assert json.loads(config.read_text()) == {}
        step(press("notice-close") + press("tab-service") + wait("openclaw-update"))
        task("openclaw-update", "version-update")
        step(wait("openclaw-version") + settle)
        commands = (root / "requests").read_text().splitlines()
        assert "config get" not in commands and commands.count("update") == 2
        assert commands.count("bootstrap") == 2 and commands.count("gateway stop") == 1
        assert commands.count("gateway install") == 1 and "help" in commands
        assert "--version" in commands[len(commands) - 1 - commands[::-1].index("update"):]
        print(language, "passed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--screenshots-dir", type=Path, required=True)
    parser.add_argument("--workflow-only", action="store_true")
    parser.add_argument("--language", choices=["en", "zh"])
    args = parser.parse_args()
    args.screenshots_dir.mkdir(exist_ok=True, parents=True)
    for locale in ([args.language] if args.language else ["en", "zh"]):
        with tempfile.TemporaryDirectory(prefix="flyenv-openclaw-") as tmp:
            run(Path(tmp).resolve(), args.screenshots_dir.resolve(), locale, args.workflow_only)
