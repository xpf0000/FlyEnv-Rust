import assert from "node:assert/strict"
import {registerHooks} from "node:module"
import {readFileSync} from "node:fs"

// Production controller, catalog, message lookup and TerminalSession. Replace
// only signal storage, presentation, native bindings and the transport.
const imports = {
  nsh: "export function signal(v) { const r=()=>v; r.set=x=>{v=x}; r.update=f=>{v=f(v)}; return r }",
  "flyenv-native": "export const FlyEnv = {}",
  "../../../core/Notification": "export function fail(error) { globalThis.errors.push(error) }",
}
imports["../../core/Notification"] = imports["../../../core/Notification"]
registerHooks({resolve(name, context, next) {
  if (name.endsWith(".json")) {
    const data = readFileSync(new URL(name, context.parentURL), "utf8")
    return {shortCircuit: true, url: "data:text/javascript," + encodeURIComponent("export default " + data)}
  }
  if (Object.hasOwn(imports, name)) return {shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(imports[name])}
  if (name.startsWith(".") && !name.endsWith(".ts"))
    return next(name + (/\/(lang|bridge)$/.test(name) ? "/index.ts" : ".ts"), context)
  return next(name, context)
}})
const {Creation} = await import("../../src/modules/PHP/Create/Controller.ts")
const {BackendError} = await import("../../src/bridge/index.ts")
const {frameworks} = await import("../../src/modules/PHP/Create/Frameworks.ts")
const settle = () => new Promise(resolve => setImmediate(resolve))
const opened = {id: 11, resumed: false, pid: null}
const done = {finished: true, code: 0, canceled: false, data: "OK", next: 2}
globalThis.errors = []
function fixture() {
  const open = Promise.withResolvers(), read = Promise.withResolvers()
  const launches = [], writes = [], retries = []
  const provider = {
    installed: async () => [],
    choose: async () => "/tmp/Project name",
    open: args => { launches.push(args); return open.promise },
    retry: async args => { retries.push(args); return true },
    channel: {
      read: () => read.promise, close: async () => done, resize: async () => {},
      write: async (id, data) => { writes.push([id, data]) },
    },
  }
  const state = new Creation(provider)
  state.open("Laravel")
  state.change({version:"12.*", dir:"/tmp/Project name"})
  state.submit()
  state.submit()
  assert.equal(launches.length, 1)
  return {state, open, read, launches, writes, retries, provider}
}
for (const failure of ["write", "resize", "output"]) {
  const {state, open, read, provider, launches} = fixture()
  if (failure !== "output") provider.channel[failure] = async () => { throw Error(failure) }
  open.resolve(opened)
  await settle()
  state.write("input")
  await settle()
  read.resolve(failure === "output" ? {...done, error:failure} : done)
  await settle()
  assert.equal(state.phase(), "created")
  assert.equal(state.error(), failure)
  state.submit()
  assert.equal(launches.length, 1)
  state.dispose()
}
for (const result of [done, {...done, postprocessError:"conflict"}, {...done, canceled:true, code:130}, {...done, code:2}]) {
  const {state, open, read, launches, writes, retries, provider} = fixture()
  state.cancel()
  state.cancel()
  open.resolve(opened)
  await settle()
  assert.deepEqual(writes, [[11, "\x03"]])
  state.hide()
  state.open("WordPress")
  assert.equal(state.draft().framework, "Laravel")
  read.resolve(result)
  await settle()
  assert.equal(state.canceling(), false)
  assert.equal(state.visible(), !result.canceled)
  assert.equal(state.phase(), result.canceled ? "form" : result.code || result.postprocessError ? "failed" : "created")
  if (result.postprocessError) {
    assert.equal(state.error(), "conflict")
    const original = provider.retry
    provider.retry = async () => { throw Error("lost response") }
    state.submit()
    await settle()
    assert.equal(state.error(), "lost response")
    assert.equal(state.phase(), "failed")
    provider.retry = original
    state.submit()
    state.submit()
    await settle()
    assert.equal(state.phase(), "created")
    assert.deepEqual(retries, launches)
    assert.equal(launches.length, 1)
    const replay = []
    state.bind({write: data => replay.push(data)})
    assert.deepEqual(replay, ["OK"])
  }
  state.dispose()
}
{
  const {state, open, read, provider, writes} = fixture()
  open.resolve(opened)
  await settle()
  const original = provider.channel.write
  provider.channel.write = async () => { throw Error("not delivered") }
  state.cancel()
  await settle()
  assert.equal(state.canceling(), false)
  assert.equal(state.error(), "not delivered")
  provider.channel.write = original
  state.cancel()
  assert.deepEqual(writes, [[11, "\x03"]])
  read.resolve(done)
  await settle()
  assert.equal(state.phase(), "created")
  assert.equal(state.error(), "")
}
{
  const {state, open, read, provider, launches} = fixture()
  state.hide()
  open.resolve(opened)
  read.reject(Error("read"))
  await settle()
  assert.equal(state.visible(), false)
  assert.equal(state.phase(), "unknown")
  provider.channel.read = async () => done
  state.open("WordPress")
  state.submit()
  await settle()
  assert.deepEqual(launches[1], {...launches[0], resumeOnly:true})
  assert.equal(state.phase(), "created")
}
{
  const {state, open} = fixture()
  state.hide()
  open.reject(new BackendError("selection", "changed"))
  await settle()
  assert.equal(state.visible(), false)
  assert.equal(state.phase(), "failed")
  state.open("Laravel")
  state.hide()
  assert.equal(state.phase(), "form")
  assert.equal(state.draft().version, "12.*")
  state.open("WordPress")
  assert.equal(state.draft().version, "")
  assert.equal(state.draft().dir, "/tmp/Project name")
  state.cancel()
  assert.equal(state.draft().dir, "")
  const suffixes = {Laravel:"public", WordPress:"wordpress", CakePHP:"webroot", Yii2:"web",
    ThinkPHP:"public", Slim:"public", Symfony:"public"}
  assert.equal(Object.keys(frameworks).length, 10)
  assert.equal(Object.values(frameworks).flatMap(f => f.list).length, 36)
  for (const [framework, item] of Object.entries(frameworks)) {
    state.open(framework)
    await state.choose()
    const suffix = suffixes[framework]
    assert.equal(state.site().root, "/tmp/Project name" + (suffix ? "/" + suffix : ""))
    assert.equal(!!state.site().nginxRewrite, !!suffix)
    assert.equal(state.site().nginxRewrite, item.rewrite ?? "")
    state.hide()
  }
}
for (const postprocessError of ["", "conflict"]) {
  const {state, open, read, provider, launches, retries} = fixture()
  let closes = 0
  provider.channel.close = async id => {
    assert.equal(id, 11)
    throw Error(++closes === 1 ? "connection lost" : "terminal.session_missing")
  }
  open.resolve(opened)
  read.resolve({...done, postprocessError})
  await settle()
  assert.equal(state.phase(), "unknown")
  state.submit()
  await settle()
  assert.equal(closes, 2)
  assert.equal(state.phase(), postprocessError ? "failed" : "created")
  if (postprocessError) {
    state.submit()
    await settle()
    assert.deepEqual(retries, launches)
  }
  assert.equal(state.phase(), "created")
  assert.equal(launches.length, 1)
}
console.log("Passed PHP creation cancellation, directory retry, reconnect, stale view, 10 framework site drafts")
