"""Replay pinned Python project templates with real interpreters and offline wheels."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile


REVISION = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
SOURCE = "src/render/components/Host/CreateProject/python/version.ts"


def load_templates(original, workspace):
    source = workspace / "python-templates.mjs"
    source.write_bytes(subprocess.check_output(["git", "-C", original, "show", f"{REVISION}:{SOURCE}"]))
    data = subprocess.check_output(["node", "--input-type=module", "-e",
                                    'import source from "./python-templates.mjs"; console.log(JSON.stringify(source))'],
                                   cwd=workspace, text=True, timeout=10)
    return json.loads(data)


def terminal_tail(original):
    source = subprocess.check_output(["git", "-C", original, "show", f"{REVISION}:src/render/util/XTerm.ts"], text=True)
    wait = re.search(r"param\.push\(`(wait;)`\)", source).group(1)
    finish = re.search(r': `(echo "Task-\$\{this\.ptyKey\}-END" && exit 0;)`', source).group(1)
    return f"{wait}\n{finish.replace('${this.ptyKey}', 'flyenv-python')}"


def verify(python, commands, finish, wheel_dir, workspace):
    profile = workspace / "profile"
    engine = workspace / "selected environment"
    project = workspace / "destination with spaces"
    temporary = workspace / "scratch"
    empty_wheels = workspace / "empty wheels"
    for folder in (profile, project, temporary, empty_wheels):
        folder.mkdir(parents=True)
    env = {
        "HOME": str(profile), "TMPDIR": str(temporary), "PATH": f"{engine / 'bin'}:/usr/bin:/bin",
        "LC_ALL": "en_US.UTF-8", "PIP_CONFIG_FILE": "/dev/null", "PIP_NO_INDEX": "1",
        "PIP_FIND_LINKS": str(wheel_dir.as_uri()), "PIP_DISABLE_PIP_VERSION_CHECK": "1",
        "PIP_NO_CACHE_DIR": "1", "PYTHONNOUSERSITE": "1",
    }
    jail = ('(version 1) (allow default) (deny network-outbound) (deny file-write*) '
            f'(allow file-write* (subpath {json.dumps(str(workspace))}) (literal "/dev/null"))')

    def run(*argv, settings=env):
        return subprocess.run(["/usr/bin/sandbox-exec", "-p", jail, *argv], cwd=project,
                              env=settings, capture_output=True, text=True, timeout=60)

    def template(name, source=wheel_dir, *, wrap=False):
        command = commands[name]
        if wrap:
            command = "\n".join([*command.split(";"), finish])
        return run("/bin/bash", "--noprofile", "--norc", "-c", command,
                   settings={**env, "PIP_FIND_LINKS": source.as_uri()})

    init = run(python, "-m", "venv", engine)
    assert init.returncode == 0, init.stderr
    selected = run(engine / "bin/python", "--version")
    assert selected.returncode == 0

    missing = template("Django", empty_wheels)
    assert missing.returncode != 0 and not (project / "mysite").exists()
    assert "No matching distribution" in missing.stderr and "django-admin" in missing.stderr
    masked = template("Django", empty_wheels, wrap=True)
    assert masked.returncode == 0 and "Task-flyenv-python-END" in masked.stdout
    assert "No matching distribution" in masked.stderr and not (project / "mysite").exists()

    django = template("Django")
    assert django.returncode == 0, django.stderr
    manage = project / "mysite/manage.py"
    built = run(engine / "bin/python", manage, "check")
    assert built.returncode == 0 and "no issues" in built.stdout, built.stderr
    settings = project / "mysite/mysite/settings.py"
    original = settings.read_bytes()
    collision = template("Django")
    assert collision.returncode != 0 and settings.read_bytes() == original

    flask_path = project / "my-flask-app"
    flask_path.mkdir()
    (flask_path / "notes.txt").write_text("Existing unrelated file\n")
    flask = template("Flask")
    assert flask.returncode == 0 and "File exists" in flask.stderr, flask.stderr
    assert sorted(item.name for item in flask_path.iterdir()) == ["notes.txt"]
    assert (flask_path / "notes.txt").read_text() == "Existing unrelated file\n"

    streamlit = template("Streamlit", empty_wheels)
    assert streamlit.returncode != 0 and "streamlit" in streamlit.stderr
    assert (project / "app.py").read_text() == "import streamlit as st\nst.write('Hello World')\n"
    packages = run(engine / "bin/python", "-c", "from importlib.metadata import version; print(version('Django'), version('Flask'))")
    assert packages.returncode == 0, packages.stderr
    print(f"{selected.stdout.strip()} | Django/Flask {packages.stdout.strip()} | project check, collisions, partial output and masked exit verified", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original", required=True, type=Path)
    parser.add_argument("--python", nargs=2, required=True, type=Path)
    parser.add_argument("--wheels", required=True, type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="flyenv-python-template-") as directory:
        root = Path(directory).resolve()
        original = args.original.resolve(strict=True)
        templates = load_templates(original, root)
        assert set(templates) == {"FastAPI", "Django", "Flask", "Streamlit", "Masonite", "uv (Modern Manager)",
                                  "Cookiecutter-Django", "Wagtail", "Sanic", "Pynecone (Reflex)", "Litestar", "Mezzanine", "PDM"}
        commands = {name: row["list"][0]["command"] for name, row in templates.items()}
        finish = terminal_tail(original)
        wheelhouse = args.wheels.resolve(strict=True)
        for index, executable in enumerate(args.python):
            verify(executable.resolve(strict=True), commands, finish, wheelhouse, root / str(index))
