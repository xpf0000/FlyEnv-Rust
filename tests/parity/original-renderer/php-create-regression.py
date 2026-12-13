"""Replay the pinned macOS directory tests and characterize original collisions in a private root."""
from pathlib import Path
import argparse
import os
import subprocess
import sys
import tempfile

PIN = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
HISTORICAL = "043533fa"
EXTRA = r"""import { moveProjectDirContents } from '../src/fork/module/Project/ProjectDirMover'
import Project from '../src/fork/module/Project'
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import assert from 'node:assert/strict'
const root = import.meta.dirname+'/fixture'
const staging = root+'/flyenv-create-project'
await mkdir(staging+'/vendor',{recursive:true})
await mkdir(root+'/vendor')
await writeFile(root+'/vendor/existing','first')
await writeFile(staging+'/vendor/existing','second')
await moveProjectDirContents(staging,root)
assert.equal(await readFile(root+'/vendor/existing','utf8'),'second')
console.log("Nested collision replaced fixture")
await new Promise((r,j)=>Project.handleProjectDir(root,'laravel').then(r,j))
const env=await readFile(root+'/.env','utf8')
assert.match(env,/^APP_DEBUG=true\nAPP_KEY=[0-9a-f]{32}$/)
console.log("Laravel missing env generated")
await mkdir(staging)
await new Promise((r,j)=>Project.handleProjectDir(root,'laravel').then(r,j))
assert.equal(await readFile(root+'/.env','utf8'),env)
console.log("Laravel existing env preserved")
"""


def run(original):
    def git(*args):
        return subprocess.check_output(["git", "-C", original, *args])

    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flyenv-php-create-regression-") as staging:
        work = Path(staging)
        source = git("archive", PIN, "src", "package.json", "tsconfig.json", "static/sh/macOS/project-new.sh")
        subprocess.run(["tar", "-xf", "-", "-C", work], input=source, check=True)
        (work / "node_modules").symlink_to(original / "node_modules")
        (work / "scripts").mkdir()
        env = dict(PATH=os.environ["PATH"], HOME=staging, CFFIXED_USER_HOME=staging, TMPDIR=staging + "/")

        def check(name, code):
            file = work / "scripts" / (name + ".ts")
            file.write_text(code)
            subprocess.run([work / "node_modules/.bin/tsx", file], cwd=work, env=env, check=True)

        lines = git("show", PIN + ":scripts/renderer-operation-boundaries-test.ts").decode().splitlines()
        check("php-control", "\n".join(lines[:3] + lines[11:13] + lines[481:536]))
        print("PHP renderer checks passed", flush=True)
        old = git("show", HISTORICAL + ":scripts/php-project-directory-test.ts").decode().splitlines()
        check("php-project-directory-test", "\n".join(line for line in old if "'Linux'" not in line and "'Windows'" not in line))
        # Characterize the pinned original only. A nested overwrite is a hazard to avoid in Rust.
        check("php-collision", EXTRA)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--original-checkout", type=Path, default=Path(__file__).resolve().parents[4] / "FlyEnv")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS and the pinned checkout's dependencies")
    run(args.original_checkout.resolve())
