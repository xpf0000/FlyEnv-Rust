"""Exercise FrankenPHP file views without installing packages or starting a service."""
from hashlib import sha256
from pathlib import Path
import subprocess
import sys
import tempfile

# git -C ../FlyEnv show c39c72dfa6bbfcd61c65fae29231b99460e8bc7c:static/tmpl/<name>
TEMPLATES = {
    "frankenphp.Caddyfile": "3fa4b9a26257382411c518c967fc86013f9cb693b05e03ba7a2458393f1e4d71",
    "frankenphp.zh.Caddyfile": "723f7d5d14dbda6d8af23e1964fdf0844ede7eda317b6ae38d2b50b21a885067",
}


def verify_templates(directory):
    for name, expected in TEMPLATES.items():
        if sha256((directory / name).read_bytes()).hexdigest() != expected:
            raise ValueError(f"{name} differs from FlyEnv c39c72df")


def run():
    ui = Path(__file__).resolve().parent
    verify_templates(ui.parents[1] / "crates/modules/caddy/src")
    with tempfile.TemporaryDirectory(prefix="franken-files-") as tmp:
        base = Path(tmp).resolve()
        binaries = []
        for version, php, caddy in (("1.10.1", "8.4.16", "2.10.2"), ("1.12.2", "8.5.5", "2.11.2")):
            binary = base / version / "frankenphp"
            binary.parent.mkdir()
            # Saving a stopped selection still runs adapt and validate. Only
            # simulate the empty-site contract here. Never allow a launch.
            binary.write_text(
                '#!/bin/sh\ncase "$1" in\n'
                f"  --version) echo 'FrankenPHP v{version} PHP {php} Caddy v{caddy} h1:fixture' ;;\n"
                '  adapt) test -s "$5" || exit 1; echo \'{"apps":{"frankenphp":{}}}\' ;;\n'
                '  validate) test -s "$3" ;;\n'
                "  *) exit 1 ;;\nesac\n"
            )
            binary.chmod(0o700)
            binaries.append(binary)
        python = [sys.executable, "-E", "-B"]
        subprocess.run([*python, ui / "verify-caddy-actions.py", "defaults", base / "config",
                        "--frankenphp", binaries[0]], check=True)
        subprocess.run([*python, ui / "verify-franken-native.py", "--mode", "logs",
                        "--screenshots-dir", base / "logs", "--frankenphp", *binaries], check=True)


if __name__ == "__main__":
    run()
