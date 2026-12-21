"""Capture the original MariaDB views with read-only service and empty SQL fixtures."""
import importlib.util
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

here = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("proof", here.parent / "verify-original-renderer.py")
proof = importlib.util.module_from_spec(spec)
spec.loader.exec_module(proof)
rows = []
for version, path in [("12.3.2", "/opt/homebrew/Cellar/mariadb/12.3.2"), ("11.8.8", "/opt/homebrew/Cellar/mariadb@11.8/11.8.8")]:
    binary = path + "/bin/mariadbd"
    assert version in subprocess.check_output([binary, "--no-defaults", "--version"], text=True)
    rows.append(dict(version=version, series=version.rsplit(".", 1)[0], path=path, bin=binary, typeFlag="mariadb"))

with tempfile.TemporaryDirectory() as workspace:
    tmp = Path(workspace)
    proof.RESOURCES = tmp / "proof"
    shutil.copytree(here, proof.RESOURCES)
    vite = proof.RESOURCES / "vite.proof.mjs"
    vite.write_text(vite.read_text().replace(r'|Mysql\/Manage\/index', '').replace(' || id.endsWith("/Manage/index.vue")', '').replace(
        'name: "mysql-family-fixture-boundaries", enforce: "pre",\n    resolveId(id, from = "") {',
        '''name: "mysql-family-fixture-boundaries", enforce: "pre",
    resolveId(id, from = "") {
      if (from.includes("/Mysql/Manage/") && id === "./manage") return resolve("mysql-family-adapters.mjs")
      if (from.includes("/Mysql/Manage/") && id.endsWith("/phpMyAdmin.vue")) return "\\0closed-sql-page"''').replace(
        r'Mysql\/Manage\/manage)|util\/AsyncComponent', r'Mysql\/Manage\/manage)|util\/(?:AsyncComponent|Host)'))
    captures = proof.RESOURCES / "mysql-family-captures.cjs"
    captures.write_text(captures.read_text().replace('open("mysql", "9.6", "9.6")', 'open("mariadb", "12.3", "12.3")')
                        .replace('capture("mysql-', 'capture("mariadb-'))
    profiles = {"mysql": {"base": "", "rows": [], "manage": True}, "mariadb": {"base": "/mariadb", "rows": rows}}
    (tmp / "profiles.json").write_text(json.dumps(profiles))
    for row in rows:
        for suffix in ("config", "error-log", "slow-log"):
            (tmp / f"mariadb-{row['series']}-{suffix}.txt").touch()
    proof.run(proof.ROOT.parent / "FlyEnv", proof.ROOT / "docs/v1/evidence/macos/mariadb-ui",
              "mysql-family", None, None, mysql_family_fixtures=tmp)
