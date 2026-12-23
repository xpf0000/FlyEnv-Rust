"""Observe upstream INI fallback and startup. No system configuration is changed."""
import subprocess
import sys
import tempfile
from pathlib import Path

binary = Path(sys.argv[1]).resolve(strict=True)
template = (Path(__file__).resolve().parents[2] / "crates/modules/caddy/src/frankenphp.Caddyfile").read_text()
for case, text in (("fallback", None), ("empty", ""), ("legacy-session", "session.sid_length=26\nsession.sid_bits_per_character=5\n")):
    with tempfile.TemporaryDirectory(prefix="franken-ini-") as tmp:
        root = Path(tmp).resolve()
        env = {k: str(root) for k in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "TMPDIR", "PHPRC", "PHP_INI_SCAN_DIR")}
        env.update(PATH="/usr/bin:/bin", LC_ALL="C")
        if text is not None:
            (root / "php.ini").write_text(text)
        script = root / "probe.php"
        script.write_text('<?php echo "loaded=", php_ini_loaded_file(), " length=", ini_get("session.sid_length"), PHP_EOL;')
        result = subprocess.run([binary, "php-cli", script], cwd=binary.parent, env=env, text=True, capture_output=True, timeout=10, check=True)
        print(case, result.stdout.strip().splitlines()[-1].replace(str(root), "<temporary>"), flush=True)
        (root / "sites").mkdir()
        config = root / "Caddyfile"
        config.write_text(template.replace("##VHOST-DIR##", str(root / "sites")).replace(
            "##LOG_FILE##", str(root / "engine.log")).replace("{", "{\n admin off", 1))
        pidfile = root / "engine.pid"
        with subprocess.Popen([binary, "run", "--config", config, "--pidfile", pidfile], cwd=binary.parent,
                              env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as process:
            try:
                output = process.communicate(timeout=2.5)[0]
                print("early exit", process.returncode)
            except subprocess.TimeoutExpired:
                print("alive", pidfile.read_text().strip() == str(process.pid))
                process.terminate()
                try:
                    output = process.communicate(timeout=6)[0]
                except subprocess.TimeoutExpired:
                    process.kill()
                    output = process.communicate()[0]
            print("session warning", b"session.sid_" in output)
