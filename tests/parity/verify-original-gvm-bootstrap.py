"""Run the stock GVM installer against private macOS profiles."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile


def verify(installer, tree, mirror, preserve):
    with tempfile.TemporaryDirectory(prefix="flyenv-gvm-bootstrap-") as directory:
        root = Path(directory).resolve()
        profile_root = root / "user"
        profile_root.mkdir()
        profiles = {profile_root / name: f"# Private {name}\n"
                    for name in (".zshrc", ".bashrc", ".bash_profile", ".profile")}
        for path, content in profiles.items():
            path.write_text(content)

        proxy_vars = {"http_proxy", "https_proxy", "all_proxy", "no_proxy", "ssl_cert_file", "ssl_cert_dir"}
        env = {name: value for name, value in os.environ.items() if name.lower() in proxy_vars}
        env.update(HOME=str(profile_root), CFFIXED_USER_HOME=str(profile_root), TMPDIR=str(root),
                   PATH="/usr/bin:/bin:/usr/sbin:/sbin", TERM="xterm", LC_ALL="C",
                   GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL="/dev/null", GIT_TERMINAL_PROMPT="0")
        if preserve:
            env["GVM_NO_UPDATE_PROFILE"] = "1"
        jail = ('(version 1) (allow default) (deny file-write*) '
                f'(allow file-write* (subpath {json.dumps(str(root))}) (literal "/dev/null"))')
        if mirror:
            env.update(SRC_REPO=mirror.as_uri(), GIT_ALLOW_PROTOCOL="file")
            jail += " (deny network-outbound)"
        command = ["/usr/bin/sandbox-exec", "-p", jail, "/bin/bash", "--noprofile", "--norc"]

        def run(*args):
            child = subprocess.Popen([*command, *args], cwd=root, env=env,
                                     start_new_session=True, stdout=subprocess.PIPE,
                                     stderr=subprocess.STDOUT, text=True)
            try:
                stdout, _ = child.communicate(timeout=60)
                return child.returncode, stdout
            finally:
                if child.poll() is None:
                    os.killpg(child.pid, signal.SIGKILL)
                    child.wait(timeout=5)

        code, result = run(installer)
        assert code == 0, result
        install = profile_root / ".gvm"
        init = install / "scripts/gvm"
        saved_init = init.read_bytes()
        version = (install / "VERSION").read_text().strip()
        assert version and f"Installed GVM v{version}" in result, result
        git = subprocess.check_output(["/usr/bin/git", f"--git-dir={install / 'git.bak'}", "rev-parse", "HEAD^{tree}"],
                                      cwd=root, env=env, text=True).strip()
        assert git == tree, git
        assert str(install).encode() in saved_init

        updated = []
        for path, content in profiles.items():
            actual = path.read_text()
            if actual != content:
                assert actual.startswith(content) and actual.count(f'source "{init}"') == 1
                updated.append(path.name)
        assert bool(updated) == (not preserve), updated

        code, output = run("-c", '. "$1" && gvm version && gvm list', "flyenv-gvm-bootstrap", init)
        assert code == 0 and version in output, output
        code, repeat = run(installer)
        assert code != 0 and "Already installed" in repeat, repeat
        assert init.read_bytes() == saved_init
        print(f"GVM {version} source tree {tree[:12]} | updated profiles {updated} | repeat guarded", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--installer", type=Path, required=True)
    parser.add_argument("--sha256", required=True)
    parser.add_argument("--tree", required=True)
    parser.add_argument("--repo-mirror", type=Path)
    args = parser.parse_args()
    source = args.installer.resolve(strict=True)
    assert hashlib.sha256(source.read_bytes()).hexdigest() == args.sha256
    repo_mirror = args.repo_mirror.resolve(strict=True) if args.repo_mirror else None
    verify(source, args.tree, repo_mirror, preserve=False)
    verify(source, args.tree, repo_mirror, preserve=True)
