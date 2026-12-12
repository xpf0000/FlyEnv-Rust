// Replay the pinned macOS launcher. Only git runs. Project storage and child processes are simulated.
import assert from "node:assert/strict"
import { execFileSync } from "node:child_process"
import { EventEmitter } from "node:events"
import { stripTypeScriptTypes } from "node:module"
import { dirname, join, resolve } from "node:path"
import { runInNewContext } from "node:vm"

assert.equal(process.platform, "darwin")
const original = resolve(process.argv[2] ?? "../FlyEnv")
const pin = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
function load(file, symbols, context = {}) {
  const source = execFileSync("/usr/bin/git", ["-C", original, "show", pin + ":" + file], { encoding: "utf8" })
  const code = stripTypeScriptTypes(source)
    .replace(/^import [^'"]+from '[^']+'\s*$/gm, "")
    .replace(/^export default new LanguageProject\(\)/m, "")
    .replace(/^export /gm, "")
  return runInNewContext(code + "\n;({" + symbols + "})", context, { filename: file })
}

const { ForkPromise } = load("src/shared/ForkPromise.ts", "ForkPromise")
const { mergeProcessOptions } = load("src/shared/process-options.ts", "mergeProcessOptions")
const basis = Object.freeze({ PATH: "/base/bin", HOME: "/fixture/home", KEEP: "original" })
const calls = [], reads = [], commands = [], scripts = [], waits = [], removed = []
const files = new Map()
let failLaunch = false, failCleanup = false
const common = {
  ForkPromise, dirname, join,
  global: { Server: { Cache: "/fixture/cache", BaseDir: "/fixture/data" } },
  isMacOS: () => true, isWindows: () => false, isLinux: () => false,
  existsSync: file => files.has(file),
  remove: async file => {
    if (failCleanup && file.endsWith(".scpt")) throw Error("cleanup failed")
    removed.push(file)
    files.delete(file)
  },
  waitPidFile: async file => { waits.push(file); return { pid: "12345" } },
  execPromise: async command => {
    commands.push(command)
    if (command.startsWith("/usr/bin/osascript") && failLaunch) throw Error("dispatch failed")
  },
}
const { spawnPromiseWithEnv } = load("src/shared/child-process.ts", "spawnPromiseWithEnv", {
  ...common, Buffer, mergeProcessOptions,
  EnvSync: { sync: async () => basis },
  timeOperation: (_label, run) => run(),
  promisify: () => () => assert.fail("unexpected exec"), exec: null,
  spawn(program, args, options) {
    calls.push({ program, args, options })
    const child = Object.assign(new EventEmitter(), { stdout: new EventEmitter(), stderr: new EventEmitter() })
    queueMicrotask(() => {
      child.stdout.emit("data", Buffer.from("##FlyEnv-Process-ID12345FlyEnv-Process-ID##"))
      child.emit("exit", 0)
    })
    return child
  },
})
const { customerServiceStartExec } = load("src/fork/util/ServiceStart.ts", "customerServiceStartExec", {
  ...common, spawnPromiseWithEnv, userInfo: () => ({ uid: 1, gid: 1 }),
  process: { chdir: dir => assert.equal(dir, "/fixture/data/module-customer") },
  mkdirp: async () => {}, removeByRoot: async () => {}, waitTime: async () => {},
  ProcessListFetch: async () => [{ PID: 12345 }],
})
const { runMacTerminalCommand } = load("src/fork/util/MacTerminal.ts", "runMacTerminalCommand", {
  ...common, uuid: () => "dispatch", appDebugLog: async () => {},
  writeFile: async (file, text) => { files.set(file, text); scripts.push(text) },
  chmod: async (file, mode) => { assert.equal(mode, "0600"); assert.ok(files.has(file)) },
})
const { LanguageProject } = load("src/fork/module/LanguageProject/index.ts", "LanguageProject", {
  ...common, customerServiceStartExec, runMacTerminalCommand, I18nT: key => key,
  captureServiceProcessIdentity: async pid => ({ pid }),
  readFile: async (file, encoding) => {
    assert.equal(encoding, "utf-8")
    reads.push(file)
    if (!files.has(file)) throw Error("unreadable")
    return files.get(file)
  },
})
const runner = new LanguageProject()
const home = "/fixture/project one"
const dir = "/fixture/runtime/bin"
const envFile = join(home, "project.env")
const runFile = join(home, "run 'one'.sh")
const item = {
  id: "probe", path: home, binPath: "/fixture/runtime", binBin: join(dir, "node"),
  commandType: "command", runCommand: "printf first\nprintf second", runFile,
  envVarType: "none", envVar: "UNUSED=true", envFile, pidPath: "", isSudo: false,
}
for (const file of [home, item.binBin, runFile]) files.set(file, "")
files.set(join(home, ".flyenv"), "export PRIVATE=not-loaded")
files.set(join(home, ".env"), "AUTO=not-loaded")
const start = (overrides, terminal = false) =>
  runner.startService({ ...item, ...overrides }, "node", undefined, terminal)
const ordinary = async overrides => {
  const count = calls.length
  const result = await start(overrides)
  assert.equal(calls.length, count + 1)
  assert.equal(result["APP-Service-Start-PID"], "12345")
  assert.equal(result["APP-Service-Stop-Args"][1], "node")
  const { program, args, options } = calls.at(-1)
  assert.equal(program, "/bin/zsh")
  assert.equal(args[0], "-lc")
  assert.equal(options.cwd, "/fixture/data/module-customer")
  assert.equal(options.shell, "/bin/zsh")
  return { env: { ...options.env }, script: args[1] }
}
const plain = await ordinary({})
assert.deepEqual(plain.env, basis)
assert.deepEqual(reads, [])
assert.ok(plain.script.startsWith([
  "export LC_ALL=en_US.UTF-8", "export LANG=en_US.UTF-8",
  'export PATH="/fixture/runtime/bin:$PATH"', 'cd "/fixture/project one"',
].join("\n")))
assert.ok(plain.script.includes("nohup /bin/zsh -lc '" + item.runCommand + "'"))
assert.ok(plain.script.includes('> "/fixture/data/module-customer/probe-out.log" 2>"/fixture/data/module-customer/probe-error.log" &'))
assert.ok(!plain.script.includes(".start.sh"))
const source = [
  "    ExPoRt\tNOTE='literal $HOME = # value'", "KEEP=", "EMPTY=\"\"", "  BARE=ignored",
  "BAD KEY=x", "A-B=no", "LEADING =no", "Q=\"left", "TAIL=right'", "S=  spaced  ",
  "IGNORED=", "SEP=x\u2028y", "BOUND=x\u2029y", "\ufeffexport BOM=ok",
  "DUP=one", "DUP=two", "PATH=/chosen/path", "CR=x\r", "LAST=ok", "LANG=user",
].join("\n")
const expected = {
  ...basis, NOTE: "literal $HOME = # value", EMPTY: "", Q: "left", TAIL: "right",
  S: "  spaced  ", BOM: "ok", DUP: "two", PATH: "/chosen/path", LAST: "ok", LANG: "user",
}
const direct = await ordinary({ envVarType: "specify", envVar: source })
assert.deepEqual(direct.env, expected)
assert.deepEqual(reads, [])
assert.equal(direct.script, plain.script)
const fileMode = { envVarType: "file" }
assert.deepEqual((await ordinary(fileMode)).env, basis)
files.set(envFile, source)
assert.deepEqual((await ordinary(fileMode)).env, expected)
files.set(envFile, "NEXT=changed")
assert.deepEqual((await ordinary(fileMode)).env, { ...basis, NEXT: "changed" })
assert.deepEqual(reads, [envFile, envFile, envFile])
assert.deepEqual((await ordinary({ ...fileMode, envFile: "" })).env, basis)
assert.equal(reads.length, 3)
assert.ok(!(await ordinary({ binBin: "" })).script.includes("export PATH="))
assert.ok(!(await ordinary({ binBin: "/missing" })).script.includes("export PATH="))
assert.ok((await ordinary({ commandType: "file" })).script.includes('nohup "' + runFile + '"'))
await assert.rejects(start({ commandType: "file", runFile: "" }), /Run File Not Specified/)
await assert.rejects(start({ isSudo: true }), /must run in XTerm/)
const numeric = { envVarType: "specify", envVar: "1K=value" }
assert.equal((await ordinary(numeric)).env["1K"], "value")
await assert.rejects(start(numeric, true), /Invalid environment name/)
assert.equal(scripts.length, 0)

const terminalText = () => JSON.parse(scripts.at(-1).match(/do script ("(?:\\.|[^"\\])*")/)[1])
const pidPath = join(home, "sample.pid")
files.set(pidPath, "previous")
files.set(envFile, source)
const result = await start({ ...fileMode, pidPath }, true)
assert.equal(result["APP-Service-Start-PID"], "12345")
assert.ok(removed.includes(pidPath))
const terminal = terminalText()
assert.ok(terminal.startsWith("cd '/fixture/project one' || exit $?\n"))
assert.ok(terminal.includes("export NOTE='literal $HOME = # value'"))
assert.ok(terminal.includes("export EMPTY=''"))
assert.ok(terminal.includes("export S='  spaced  '"))
assert.ok(!/export (CR|KEEP|UNUSED|PRIVATE)=/.test(terminal))
assert.ok(terminal.endsWith("export PATH='/fixture/runtime/bin':\"$PATH\"\n" + item.runCommand))
assert.ok(terminal.includes("export PATH='/chosen/path'"))
assert.ok(!terminal.includes("sudo"))
files.delete(envFile)
await assert.rejects(start(fileMode, true), /hadOpenInTerminal/)
assert.ok(!terminalText().includes("NOTE="))
await start({ pidPath, isSudo: true, commandType: "file" }, true)
assert.ok(terminalText().startsWith("/usr/bin/sudo -- /bin/zsh -lc '"))
assert.ok(terminalText().includes("run ") && terminalText().includes(".sh"))
assert.ok(!terminalText().includes(item.runCommand))
assert.equal(files.has("/fixture/cache/dispatch.scpt"), false)
const before = waits.length
failLaunch = true
await assert.rejects(start({ pidPath }, true), /dispatch failed/)
assert.equal(waits.length, before)
assert.equal(files.has("/fixture/cache/dispatch.scpt"), false)
assert.equal(commands.filter(s => s.startsWith("/usr/bin/osascript")).length, 4)
failLaunch = false
failCleanup = true
assert.equal((await start({ pidPath }, true))["APP-Service-Start-PID"], "12345")
assert.equal(commands.filter(s => s.startsWith("/usr/bin/osascript")).length, 5)
assert.ok(reads.every(file => file === envFile))
console.log("Pinned macOS project environment, command/file, PATH, terminal and failure checks passed.")
