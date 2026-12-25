"""Verify a PHP formula install and removal through the real Homebrew manager."""
import json
import hashlib
import os
from pathlib import Path
import shutil
import tempfile
import time
import uuid
import subprocess

from native_window import live_window
from node_window import application_environment, show_node_navigation


FORMULA = "php@8.4"
VERSION = "8.4.29"
BREW = Path("/opt/homebrew/bin/brew")
BACKUP_PATHS = (
    Path("/opt/homebrew/etc/php/8.4"),
    Path("/opt/homebrew/share/pear@8.4"),
)
PRESERVE_PATHS = (*BACKUP_PATHS,
    Path("/opt/homebrew/lib/php/pecl"),
    Path("/opt/homebrew/var/log/php-fpm.log"),
)


def fingerprint(path):
    if not os.path.lexists(path):
        return None
    digest = hashlib.sha256()
    entries = [path]
    if path.is_dir() and not path.is_symlink():
        entries.extend(sorted(path.rglob("*")))
    for entry in entries:
        relative = entry.relative_to(path.parent)
        info = entry.lstat()
        digest.update(str(relative).encode() + b"\0")
        digest.update(f"{info.st_mode}:{info.st_uid}:{info.st_gid}".encode())
        if entry.is_symlink():
            digest.update(os.readlink(entry).encode())
        elif entry.is_file():
            digest.update(entry.read_bytes())
    return digest.hexdigest()


def formula_installed(env):
    result = subprocess.run([BREW, "list", "--formula"], env=env,
                            check=True, capture_output=True, text=True)
    return FORMULA in result.stdout.splitlines()


def formula_command_running():
    output = subprocess.check_output(["ps", "-axo", "command"], text=True)
    needle = "brew.rb install --formula --verbose homebrew/core/php@8.4"
    return any(needle in line for line in output.splitlines())


def press(name):
    return f'await app.waitFor("id:{name}",{{timeout:60000}})\nawait app.press("id:{name}")\n'


def main():
    output = Path(os.environ["FLYENV_PHP_WRITE_OUTPUT"]).resolve()
    output.mkdir(parents=True, exist_ok=True)
    if not BREW.is_file() or not os.access(BREW, os.X_OK):
        raise RuntimeError(f"Homebrew is unavailable at {BREW}")
    if formula_installed(os.environ):
        raise RuntimeError(f"{FORMULA} must be absent before the write test")
    if Path(f"/opt/homebrew/opt/{FORMULA}").exists():
        raise RuntimeError(f"/opt/homebrew/opt/{FORMULA} already exists")

    backup = Path("/opt/homebrew") / (".flyenv-php-write-test-" + uuid.uuid4().hex)
    backup.mkdir(mode=0o700)
    saved = []
    fingerprints = {path: fingerprint(path) for path in PRESERVE_PATHS}
    write_started = False
    brew_env = dict(os.environ, HOMEBREW_NO_AUTO_UPDATE="1", HOMEBREW_NO_ANALYTICS="1",
                    HOMEBREW_NO_INSTALL_CLEANUP="1", HOMEBREW_NO_INSTALLED_DEPENDENTS_CHECK="1")
    try:
        for index, original in enumerate(BACKUP_PATHS):
            snapshot = backup / str(index)
            if os.path.lexists(original):
                os.replace(original, snapshot)
                saved.append((original, snapshot))

        with tempfile.TemporaryDirectory(prefix="flyenv-php-real-brew-") as temporary:
            base = Path(temporary).resolve()
            app_home = base / "app"
            app_home.mkdir()
            show_node_navigation(app_home)
            visibility = app_home / "module-visibility.json"
            preferences = json.loads(visibility.read_text())
            preferences["showItem"].update(php=True, **{"php-fpm": True})
            visibility.write_text(json.dumps(preferences))
            env = application_environment(base, base / "fnm", base / "nvm")
            env.update(brew_env, HOME=str(Path.home()))
            key = "change-brew-php%408.4"
            with live_window("App.tsx", app_home, env=env, startup_timeout=900) as steps:
                steps(press("nav-php") + press("tab-versions"))
                (app_home / "php").mkdir(exist_ok=True)
                (app_home / "php" / "brew-initiated.json").write_text("true")
                steps(press("tab-brew")
                      + f'await app.waitUntil(()=>app.accessibility("id:{key}")?.label==="Install",{{timeout:120000}})\n'
                      + f'expect(app.texts().includes("{VERSION}")).toBe(true)\n'
                      + f'app.onDialog(d=>JSON.stringify(d).includes("install --formula --verbose homebrew/core/php@8.4")?"Confirm":"Cancel")\n'
                      + press(key) + 'await app.waitFor("id:terminal-surface",{timeout:90000})\n')
                write_started = True
                steps('await app.waitUntil(()=>app.texts().some(text=>text.includes("Do you want to proceed with the installation? [y/n]")||text.includes("Operation not permitted")),{timeout:25000})\n'
                      + 'console.log("PHP_HOMEBREW_INSTALL_PROMPT",app.texts().slice(-50).join("\\n"))\n'
                      + f'await app.screenshot({json.dumps(str(output / "php-homebrew-install-prompt.png"))})\n'
                      + 'expect(app.texts().some(text=>text.includes("Do you want to proceed with the installation? [y/n]"))).toBe(true)\n'
                      + 'await app.keyboard.press("y")\nawait app.keyboard.press("enter")\n')
                deadline = time.monotonic() + 1200
                while (not Path(f"/opt/homebrew/opt/{FORMULA}/bin/php").exists()
                       or formula_command_running()):
                    if time.monotonic() >= deadline:
                        raise TimeoutError("Homebrew PHP installation did not publish its binary")
                    time.sleep(5)
                php = Path(f"/opt/homebrew/opt/{FORMULA}/bin/php")
                reported = subprocess.check_output([php, "-n", "-v"], env=env, text=True)
                if "PHP 8.4.29" not in reported:
                    raise AssertionError(reported)
                steps('await app.waitUntil(()=>app.texts().some(text=>text.startsWith("Exited (")),{timeout:25000})\n'
                      + 'console.log("PHP_HOMEBREW_INSTALL_EXIT",app.texts().filter(text=>text.startsWith("Exited (")).join(" "))\n'
                      + f'await app.screenshot({json.dumps(str(output / "php-homebrew-install-result.png"))})\n'
                      + 'expect(app.texts().includes("Exited (0)")).toBe(true)\n')
                steps(press("terminal-hide") + 'await app.waitUntil(()=>app.count("id:terminal-surface")===0,{timeout:20000})\n')
                ui_label = subprocess.run(
                    ["/opt/homebrew/bin/brew", "list", "--formula"],
                    env=brew_env, capture_output=True, text=True, check=True,
                ).stdout
                if FORMULA in ui_label:
                    cleanup = subprocess.run(
                        [BREW, "uninstall", "--formula", "--verbose", "homebrew/core/" + FORMULA],
                        env=brew_env, capture_output=True, text=True,
                    )
                    (output / "ui-install-cleanup.log").write_text(cleanup.stdout + cleanup.stderr)
                    if cleanup.returncode:
                        raise RuntimeError(f"Homebrew PHP removal failed with exit {cleanup.returncode}")

        if formula_installed(brew_env) or Path(f"/opt/homebrew/opt/{FORMULA}").exists():
            raise AssertionError(f"{FORMULA} remains installed after removal")
        (output / "result.json").write_text(json.dumps({
            "formula": FORMULA,
            "version": VERSION,
            "install": "PASSED",
            "uninstall": "PASSED",
            "existing_external_paths_preserved": [str(path) for path, _ in saved],
        }, indent=2) + "\n")
    finally:
        cleanup_error = None
        if write_started:
            if formula_installed(brew_env):
                cleanup = subprocess.run(
                    [BREW, "uninstall", "--formula", "--verbose", "homebrew/core/" + FORMULA],
                    env=brew_env, capture_output=True, text=True,
                )
                (output / "cleanup.log").write_text(cleanup.stdout + cleanup.stderr)
                if cleanup.returncode:
                    cleanup_error = RuntimeError(f"Homebrew cleanup failed with exit {cleanup.returncode}")
        restore_error = None
        try:
            for original, snapshot in reversed(saved):
                if os.path.lexists(original):
                    if original.is_dir() and not original.is_symlink():
                        shutil.rmtree(original)
                    else:
                        original.unlink()
                os.replace(snapshot, original)
        except Exception as error:
            restore_error = error
        if not restore_error:
            shutil.rmtree(backup, ignore_errors=True)
        if restore_error:
            raise RuntimeError(f"Could not restore preserved PHP files. Backup remains at {backup}") from restore_error
        if cleanup_error:
            raise cleanup_error
        changed = [str(path) for path in PRESERVE_PATHS if fingerprint(path) != fingerprints[path]]
        if changed:
            raise RuntimeError("Homebrew changed preserved PHP paths: " + ", ".join(changed))
        if write_started and (formula_installed(brew_env)
                              or Path(f"/opt/homebrew/opt/{FORMULA}").exists()):
            raise RuntimeError(f"{FORMULA} remains installed after cleanup")


if __name__ == "__main__":
    main()
