"""Exercise macOS project trust in the normal app with a disposable HOME."""
import json
from pathlib import Path
import tempfile

from native_window import live_window
from node_window import application_environment, show_node_navigation


with tempfile.TemporaryDirectory(prefix="flyenv-profile-") as tmp:
    base = Path(tmp).resolve()
    root = base / "Library/Application Support/FlyEnv-Native-PoC"
    root.mkdir(parents=True)
    show_node_navigation(root)
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(HOME=str(base), ZDOTDIR=str(base))
    profile = base / ".zshrc"
    profile.write_text("# preserve\n")
    project = base / "private fixture"
    project.mkdir()
    grants = root / "project-shell/bin/.flyenv.dir"
    document = root / "node/projects.json"
    with live_window("App.tsx", root, env=env, private_profile=True, startup_timeout=900) as steps:
        steps(f'''await app.waitFor("id:nav-node")
await app.press("id:nav-node")
await app.waitFor("id:project-add")
await app.press("id:project-add")
await app.waitFor("id:project-directory")
await app.type("id:project-directory",{json.dumps(str(project))})
await app.type("id:project-comment","Private project")
await app.press("id:project-service")
app.onDialog(()=>"Cancel")
await app.press("id:project-save")
await app.waitUntil(()=>app.enabled("id:project-save"))
expect(app.value("id:project-comment")).toBe("Private project")
''')
        assert profile.read_text() == "# preserve\n"
        assert not grants.exists() and not (project / ".flyenv").exists()
        assert json.loads(document.read_text()) == []
        steps('''app.onDialog(()=>"Confirm")
await app.press("id:project-save")
await app.waitUntil(()=>!app.count("id:project-save"))
await app.waitFor("text:Private project")
''')
        assert grants.read_text() == str(project)
        assert (project / ".flyenv").read_bytes() == b""
        assert profile.read_text() == f'# preserve\nsource "{root}/project-shell/server/shell/flyenv.sh"'
        assert not (base / ".bashrc").exists()
        row = json.loads(document.read_text())[0]["id"]
        steps(f'''await app.scroll("id:project-scroll",940)
await app.press("id:project-more-{row}")
await app.waitFor("id:project-remove-{row}")
app.onDialog(()=>"Confirm")
await app.press("id:project-remove-{row}")
await app.waitFor("text:No Data")
''')
        assert grants.read_bytes() == b""
        assert (project / ".flyenv").exists()
        assert profile.read_text().count("source ") == 1
    print("Private macOS profile trust cancellation, confirmation and last-reference removal passed.")
