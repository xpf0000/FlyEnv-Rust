// Run from the FlyEnv-Rust root. Only git blobs from the pinned checkout are evaluated.
const assert = require("node:assert/strict")
const { execFileSync } = require("node:child_process")
const { createRequire } = require("node:module")
const path = require("node:path")
const { createHash } = require("node:crypto")
const fixtures = require("./fixtures.json")
const checkout = path.resolve(process.argv[2] || "../FlyEnv")
const dependency = createRequire(path.join(checkout, "package.json"))
const ts = dependency("typescript")
const pin = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
const lastTest = "043533fa41973ca81e9bb3863a99314fb637bbe3"
const git = (name, commit = pin) =>
  execFileSync("/usr/bin/git", ["-C", checkout, "show", commit + ":" + name], { encoding: "utf8" })

const timers = new Map()
let clock = 0
const timer = (fire, ms) => {
  timers.set(++clock, { fire, ms })
  return clock
}
const requests = []
const live = new Set()
const ipc = {
  off(key) {
    assert(live.delete(key), "duplicate listener cleanup")
  },
  send(cmd, ...args) {
    const key = requests.length + 1
    const r = { cmd:cmd.slice("application:plugin-".length), args, key }
    assert(cmd.startsWith("application:plugin-"))
    requests.push(r)
    live.add(key)
    return { key, then(cb) {
      r.wait = timers.get(clock)
      r.ok = data => cb(key,{code:0,data})
      r.fail = msg => cb(key,{code:1,msg})
      r.progress = () => cb(key,{code:200})
    }}
  },
}
let reloads = 0
let reloadError = false
const failedSync = []
const locale = { locale:"en" }
const imports = {
  "crypto-js/md5": {default:dependency("crypto-js/md5")},
  "vue": dependency("vue"),
  "@/util/IPC": { default:ipc },
  "@lang/index": {AppI18n: () => ({global:locale})},
  "@/core/AppModules": {
    async syncRendererPluginModules() {
      reloads++
      if (reloadError) throw Error("fixture sync failed")
    },
  },
}
function moduleFrom(name, file) {
  const out = ts.transpileModule(git(file),{
    compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.CommonJS},
  }).outputText
  const exports = {}
  const requireAllowed = id => {
    if (!Object.hasOwn(imports,id)) throw Error("Unmapped dependency " + id)
    return imports[id]
  }
  const scoped = new Function("exports","require","setTimeout","clearTimeout","console",out)
  scoped(exports,requireAllowed,timer,k=>timers.delete(k),{log(){},error:msg=>failedSync.push(msg)})
  imports[name] = exports
  return exports
}
moduleFrom("@/util/Index","src/render/util/Index.ts")
moduleFrom("../mcpToolCatalog","src/shared/mcpToolCatalog.ts")
moduleFrom("./PluginMCP","src/shared/plugin/PluginMCP.ts")
moduleFrom("@shared/plugin/PluginManifest","src/shared/plugin/PluginManifest.ts")
const { PluginMarket:market,comparePluginVersions:cmp,pluginDescription } =
  moduleFrom("Controller","src/render/components/Setup/Plugins/controller.ts")
const tick = () => new Promise(resolve=>setImmediate(resolve))
const latest = () => requests.at(-1)
const group = () => {
  const rows = requests.slice(-3)
  assert.deepEqual(rows.map(r=>r.cmd),["market-list","installed","sources"])
  assert(rows.every(r=>r.wait.ms===120000))
  return (id,fail=false) => {
    if (fail) rows[0].fail("old error")
    else rows[0].ok([{id}])
    rows[1].ok([{id}])
    rows[2].ok([{url:id,official:false}])
  }
}
function snapshot(id) {
  assert.deepEqual([market.catalog[0].id,market.installed[0].id,market.sources[0].url], [id,id,id])
}
function settled() {
  assert.equal(market.loading,false)
  assert.deepEqual(market.busyById,{})
  assert.equal(live.size,0)
  assert.equal(timers.size,0)
  assert.equal(market.inFlight.size,0)
}

async function main() {
  // Replay only the historical read-only assertions against the pinned source, not plugin code.
  const historical = git("scripts/plugin-market-ui-test.ts",lastTest)
  assert.equal(createHash("sha256").update(historical).digest("hex"),
    "bea44fdd1288f7ad799c70f643dbab450c1b52096506d1d63493448040f3f3cc")
  const check = new Function("assert","readFile","return (async()=>{\n"+
    historical.replace(/^import .*$/gm,"")+"\n})()")
  await check(assert,async file=>git(file,lastTest))
  const [notes,clockItem,theme] = fixtures.official
  assert.deepEqual([notes,clockItem,theme].map(row=>market.actionFor(row)),["install","update","reinstall"])
  assert.equal(market.actionFor({...theme,version:"1.2.2"}),"reinstall")
  assert(cmp("10.0.1","9.10.3")>0 && cmp("1.0.0","1.0.0-rc.9")>0)
  assert(cmp("1.0.0-rc.2","1.0.0-rc.10")>0)
  assert.equal(cmp("1.0","invalid"),0)
  locale.locale="zh-CN"
  assert.equal(pluginDescription(notes), notes.description.zh)
  locale.locale="fr"
  assert.equal(pluginDescription(notes), notes.description.en)
  assert.equal(pluginDescription({}),"")
  console.log("Actions, pre-release ordering and translation fallbacks passed")

  const a = market.refresh(), b = market.refresh()
  const earlier = group()
  assert.equal(requests.length,3)
  latest().progress()
  assert(market.loading && live.size===3)
  const fresh = market.refresh({fresh:true})
  assert.equal(requests.length,6)
  group()("new")
  await fresh
  earlier("old")
  await Promise.all([a,b])
  snapshot("new")
  settled()

  const old = market.refresh()
  const rejectOld = group()
  const replacement = market.refresh({fresh:true})
  rejectOld("old",true)
  await assert.rejects(old,/old error/)
  assert(market.loading && !market.error)
  const joined = market.refresh()
  assert.equal(requests.length,12)
  group()("current")
  await Promise.all([replacement,joined])
  snapshot("current")
  settled()
  const failed = market.refresh()
  group()("bad",true)
  await assert.rejects(failed,/old error/)
  snapshot("current")
  assert.equal(market.error,"old error")
  settled()
  console.log("Read coalescing, late success, late error and current failure passed")

  const source = fixtures.source
  const listing = market.refresh()
  const release = group()
  const add = market.addSource(source), addAgain = market.addSource(source)
  assert.equal(add,addAgain)
  assert.deepEqual(latest().args,[source])
  latest().ok([{url:source,official:false}])
  await tick()
  group()("with-source")
  await add
  release("before-source")
  await listing
  snapshot("with-source")
  const remove = market.removeSource(source)
  assert.equal(remove,market.removeSource(source))
  latest().ok([])
  await tick()
  group()("removed")
  await remove
  assert.equal(reloads,0)
  settled()
  console.log("URL sharing, forced post-mutation refresh and stale pre-add data passed")

  const third = {...fixtures.thirdParty[0],source,artifact:{url:source+"/demo.zip"}}
  await assert.rejects(market.install(third),/acknowledgement/)
  await assert.rejects(market.install({...third,apiVersion:3},true),/Update FlyEnv/)
  assert(!market.acknowledgedSources.has(source))
  const install = market.install(third,true)
  await tick()
  assert.equal(latest().cmd,"install")
  assert.equal(latest().args[0].source,source)
  assert.equal(latest().wait.ms,600000)
  latest().progress()
  assert(market.busyById[third.id])
  const conflict = market.uninstall(third)
  assert.equal(latest().cmd,"install")
  const first = latest()
  const other = market.toggle(clockItem,false)
  assert.equal(latest().cmd,"toggle")
  assert.equal(latest().wait.ms,600000)
  latest().fail("locked")
  await assert.rejects(other,/locked/)
  assert(!market.busyById[clockItem.id] && market.busyById[third.id])
  first.ok("installed")
  await tick()
  group()("post-install")
  assert.deepEqual(await Promise.all([install,conflict]),["installed","installed"])
  assert.equal(reloads,1)
  settled()
  console.log("API gate, first-source acknowledgement and per-plugin serialization passed")

  reloadError = true
  const repeat = market.install({...third,id:"other.id"})
  await tick()
  latest().ok(true)
  await tick()
  group()("synced-data")
  await repeat
  snapshot("synced-data")
  assert(market.restartRequired && failedSync.length===1)
  reloadError=false
  const update = market.update({...clockItem,official:true,artifact:{url:"https://example.invalid/time.zip"}})
  assert.equal(latest().cmd,"install")
  assert.equal(latest().args[0].source,"official")
  latest().ok(true)
  await tick()
  group()("updated")
  await update
  assert(!market.restartRequired && reloads===3)
  settled()
  console.log("Same-source acknowledgement, hot-reload failure and restart recovery passed")

  for (const [make,timeout] of [
    [()=>market.uninstall(clockItem),600000], [()=>market.removeSource(source),120000],
  ]) {
    const pending=make()
    const timed=latest()
    assert.equal(timed.wait.ms,timeout)
    timed.progress()
    timers.delete(clock)
    timed.wait.fire()
    await assert.rejects(pending,/timed out/)
    timed.ok(true)
    snapshot("updated")
    assert.equal(reloads,3)
    settled()
  }
  console.log("Two- and ten-minute deadlines, detach and late completion passed with simulated time")
}
main().catch(e=>{console.error(e);process.exitCode=1})
