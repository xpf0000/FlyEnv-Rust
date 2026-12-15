import assert from "node:assert/strict"
import { writeFile, mkdir, mkdtemp, rm } from "node:fs/promises"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { execFile } from "node:child_process"
import { promisify } from "node:util"
const run = promisify(execFile)
const original = process.argv[2]
const root = await mkdtemp(join(tmpdir(), "flyenv-git-env-"))
try {
  const inherited = "/usr/bin:/bin"
  const environment = { ...process.env, PATH: inherited, HOME: root, ZDOTDIR: root,
    CFFIXED_USER_HOME: root, SHELL: "/bin/zsh" }
  const read = await Promise.resolve(`import { shellEnv } from "./node_modules/shell-env/index.js"; const env = await shellEnv(); process.stdout.write(JSON.stringify({ path: env.PATH, inherited: process.env.PATH, home: env.HOME, dot: env.ZDOTDIR }));`)
  const fixtures = [join(root, "fixture-one", "bin"), join(root, "fixture-two", "bin")]
  for (const entry of fixtures) {
    await mkdir(entry,{recursive:true})
    await writeFile(join(root, ".zprofile"), `export PATH="${entry}:$PATH"\n`)
    const {stdout} = await run(process.execPath, ["--input-type=module","-e", read], {cwd:original,env:environment})
    const data = JSON.parse(stdout)
    assert.equal(data.path.split(":")[0],entry)
    assert.equal(data.inherited,inherited)
    assert.equal(data.home,root)
    assert.equal(data.dot,root)
  }
  console.log("PASS pinned shell-env sees virtual-user .zprofile changes while inherited PATH stays /usr/bin:/bin")
} finally {
  await rm(root, {recursive:true,force:true})
}
