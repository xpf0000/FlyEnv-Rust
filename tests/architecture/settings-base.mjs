// Node 24+. Exercise the actual General controllers. No OS preferences,
// login items, terminal commands or remote services are changed by this test.
import assert from "node:assert/strict"
import { registerHooks } from "node:module"
import { quickProxy } from "../../src/modules/Setup/General/ProxyCommand.ts"

function signal(value) {
  const read = () => value
  read.set = next => { value = next }
  read.update = update => read.set(update(value))
  return read
}
const settle = () => new Promise(resolve => setImmediate(resolve))
const args = []
const errors = []
const success = []
const events = []
const releases = []
const app = {}
const platform = { os: "macos" }
const f = globalThis.general = {
  signal, platform, app, errors, success, events, releases,
  locale: signal("en"), languagePack: signal(), channel: {}, win: {},
}
const mocks = {
  "nsh": "export const { signal, platform } = globalThis.general; export const localeSettings = () => ({languages:['fr-CA']})",
  "nsh/base": "export const AlertDialog = {show: options => globalThis.general.showAlert(options)}",
  "nsh/updater": "export const checkForUpdate = (...args) => globalThis.general.checkForUpdate(...args)",
  "nsh/desktop": "export const Application = globalThis.general.app; export const Window = globalThis.general.win; export const Tray = {}, Menu = {}",
  "nsh/i18n": "export const setLocale = code => globalThis.general.events.push(['locale',code])",
  "flyenv-native": "export const FlyEnv = {setDockVisibility: state => globalThis.general.events.push(['dock',state])}",
  "theme": "export const accents = {blue:'#409eff'}; export const applyAppearance = (_, accent) => accent",
  "lang": "export const { locale, languagePack } = globalThis.general; export const t = key => key; export const registerMessages = () => {}; export const localizedLabel = label => label.en",
  "bridge": "export const request = (...args) => globalThis.general.request(...args); export class BackendError extends Error { constructor(code) {super(code); this.code=code} }",
  "terminal": "export const nativeTerminalChannel = globalThis.general.channel",
  "notify": "export const messageError = reason => globalThis.general.errors.push(reason); export const fail = messageError; export const briefMessage = messageError; export const messageSuccess = key => globalThis.general.success.push(key)",
  "windows": "export const windowsPrivilege = {login:(...args) => globalThis.general.windowsLogin(...args)}; export const privilegeError = reason => globalThis.general.errors.push(reason)",
  "./TrayPanel": "export const openTrayPanel = () => {}",
  "image": "export default ''",
}
mocks.nsh += "; export const openUrl = url => globalThis.general.openUrl(url); export const computed = x => x, cleanup = action => globalThis.general.releases.push(action), effect = () => {}"
registerHooks({ resolve(name, context, next) {
  const key = name.endsWith("/lang") || name.endsWith("/lang/index") ? "lang"
    : name.endsWith("/theme/index") ? "theme" : name.endsWith("/bridge") ? "bridge"
    : name.endsWith("/Terminal/Provider") ? "terminal" : name.endsWith("/core/Notification") ? "notify"
    : name.endsWith("/WindowsController") ? "windows" : name.endsWith(".png") ? "image" : name
  if (Object.hasOwn(mocks, key)) return { shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(mocks[key]) }
  if (name.endsWith("/store/Preferences") || name.endsWith("/Terminal/Session")) return next(name+".ts", context)
  return next(name,context)
} })

const floating = await import("../../src/store/FloatingActions.ts")
assert.equal(floating.floatingActionsVisible(),true)
floating.hideFloatingActionsWhileEditing()
floating.hideFloatingActionsWhileEditing()
assert.equal(floating.floatingActionsVisible(),false)
releases.shift()()
assert.equal(floating.floatingActionsVisible(),false)
releases.shift()()
assert.equal(floating.floatingActionsVisible(),true)

const prefs = await import("../../src/store/Preferences.ts")
const { readLogin, changeLogin, login } = await import("../../src/modules/Setup/General/Login.ts")
const { MacPortsController } = await import("../../src/modules/Setup/General/MacPorts.ts")
const { applyStartupVisibility, showMain } = await import("../../src/app/Tray.ts")

const address = "u'ser:$" + String.fromCharCode(96) + '"\\@host:20/?a=b=c'
const keys = ["https_proxy","http_proxy","all_proxy","HTTPS_PROXY","HTTP_PROXY","ALL_PROXY"]
for (const windows of [false, true]) {
  const result = quickProxy(address, windows)
  const escaped = windows ? "u''ser:$" + String.fromCharCode(96) + '"\\@host:20/?a=b=c'
    : "u'ser:" + String.fromCharCode(92,36,92,96,92,34,92,92) + "@host:20/?a=b=c"
  assert.equal(result, (windows ? "" : "export ") + keys.map(key => {
    const url = (key.toLowerCase() === "all_proxy" ? "socks5://" : "http://") + escaped
    return windows ? "$env:" + key + "='" + url + "'" : key + '="' + url + '"'
  }).join(windows ? "; " : " "))
}

let stored = { locale: "fr", theme: "system", themeInherited: true, accent: "#409eff" }
let version = 1
let failEdit = false
let broken
f.request = async (route, body) => {
  args.push([route,body])
  if (route === "settings.get") return structuredClone(stored)
  if (route === "settings.language") {
    if (body.locale === broken) throw Error("malformed catalog")
    if (body.locale === "zh_TW") return { locale: "zhhant", requestedLocale: body.locale, messages: {}, phrases: {} }
    if (body.locale === "wrong") return { locale: "it", requestedLocale: "another", messages: {}, phrases: {} }
    return { locale: body.locale, messages: {lang: ++version}, phrases: {} }
  }
  assert.equal(route,"settings.patch")
  if (failEdit) throw Error("write rejected")
  const { systemLocale, ...patch } = body
  stored = { ...stored, ...patch }
  return structuredClone(stored)
}
await prefs.loadSettings(() => true)
assert.deepEqual(args[0], ["settings.get", {systemLocale:"fr-CA"}])
assert.equal(f.locale(),"fr")
const fr = f.languagePack()
broken = "zz"
await assert.rejects(prefs.saveSettings({locale:"zz"}), /malformed/)
assert.equal(f.languagePack(),fr)
assert.ok(!args.some(([route]) => route === "settings.patch"))
failEdit = true
await assert.rejects(prefs.saveSettings({locale:"de"}), /rejected/)
assert.equal(f.languagePack(),fr)
assert.equal(stored.locale,"fr")
failEdit = false
stored = { ...stored, locale: "pt", themeInherited: undefined }
await prefs.saveSettings({showTool:false})
assert.deepEqual(args.at(-2), ["settings.patch", {systemLocale:"fr",showTool:false}])
assert.equal(f.locale(),"pt")
assert.equal(f.languagePack().locale,"pt")
const old = f.languagePack()
await prefs.refreshLanguage("pt")
assert.notEqual(f.languagePack(), old)
await Promise.all([prefs.saveSettings({locale:"en"}), prefs.refreshLanguage("pt")])
assert.equal(f.locale(),"en")
assert.equal(f.languagePack(),undefined)
assert.equal(stored.locale,"en")

// An invalid selected custom catalog cannot stop independent initialization.
// Saving an unrelated setting neither retries the catalog nor changes its code.
stored = {...stored,locale:"zz",autoHide:true}
await prefs.loadSettings(() => true, err => errors.push(err))
assert.match(errors.pop().message, /malformed/)
assert.equal(prefs.settings().locale, "zz")
assert.equal(f.locale(),"en")
const before = args.length
await prefs.saveSettings({autoCheck:false})
assert.deepEqual(args.slice(before), [["settings.patch",{autoCheck:false}]])
broken = undefined
await prefs.refreshLanguage("zz")
assert.equal(f.locale(),"zz")
assert.equal(stored.locale,"zz")
await prefs.saveSettings({locale:"zh_TW"})
assert.equal(stored.locale,"zhhant")
assert.equal(f.locale(),"zhhant")
assert.equal(f.languagePack().locale,"zhhant")
await assert.rejects(prefs.saveSettings({locale:"wrong"}),/Mismatched/)
assert.equal(stored.locale,"zhhant")
await prefs.saveSettings({locale:"zz"})
const privateWindow = {hide:() => events.push("hide"), focus:() => events.push("focus")}
f.win.get = key => key === "main" ? privateWindow : undefined
events.length = 0
applyStartupVisibility()
showMain()
showMain()
assert.deepEqual(events, ["hide",["dock","hidden"],["dock","visible"],"focus","focus"])
await prefs.saveSettings({autoHide:false})
events.length = 0
applyStartupVisibility()
assert.deepEqual(events,[])

// Reading a login item never writes it. A late answer cannot revert an edit.
const loginCalls = []
const later = Promise.withResolvers()
app.launchAtLogin = () => later.promise
const stale = readLogin()
const accepted = Promise.withResolvers()
app.setLaunchAtLogin = enabled => { loginCalls.push(enabled); return accepted.promise }
const start = changeLogin(true)
assert.equal(login().disabled,true)
await changeLogin(false)
later.resolve(false)
await stale
assert.equal(stored.autoLaunch,undefined)
accepted.resolve()
await start
assert.equal(login().checked,true)
assert.equal(stored.autoLaunch,true)
assert.equal(login().disabled,false)
app.launchAtLogin = async () => false
await readLogin()
assert.equal(login().checked,false)
assert.equal(stored.autoLaunch,true)
assert.deepEqual(loginCalls,[true])
app.setLaunchAtLogin = async enabled => {loginCalls.push(enabled); throw Error("OS refused")}
const count = args.length
await changeLogin(true)
assert.match(errors.pop().message,/OS refused/)
assert.equal(login().checked,false)
assert.equal(args.length,count)
app.setLaunchAtLogin = async enabled => loginCalls.push(enabled)
failEdit = true
await changeLogin(true)
assert.match(errors.pop().message,/rejected/)
assert.equal(login().checked,true)
assert.deepEqual(loginCalls,[true,true,true])
failEdit = false
platform.os = "windows"
f.windowsLogin = async () => {throw Error("cancelled")}
await changeLogin(false)
assert.match(errors.pop().message,/cancelled/)
assert.equal(stored.autoLaunch,true)
f.windowsLogin = (value,commit) => commit(value)
await changeLogin(false)
assert.equal(stored.autoLaunch,false)
platform.os = "linux"
assert.equal(prefs.trayStyle(),"classic")
platform.os = "macos"
assert.equal(prefs.trayStyle(),"modern")
console.log("PASS General quoting, read/patch order, catalog recovery, login handoff and startup visibility")

// The same controller and real TerminalSession outlive a view. Lost replies
// may reconnect or re-read receipts, but never replay a privileged install.
const ports = new MacPortsController()
const files = [{path:"a",content:"alpha"},{path:"b",content:"beta"}]
const preview = {token:"first", files}
const pending = Promise.withResolvers()
const requests = []
let reports = 0
let complete = false
let batch = Promise.withResolvers()
f.channel.resize = async (id, dimensions) => { events.push(["resize",id,dimensions]) }
f.channel.read = async () => batch.promise
f.channel.write = async (id,data) => { events.push(["write",id,data]) }
f.request = async (route, body) => {
  requests.push([route,body])
  switch (route) {
    case "settings.macPortsPreview":
      if (body.source === "bad") throw Error("bad preview")
      return pending.promise
    case "settings.macPortsApply":
      assert.equal(body.token,"first")
      if (!body.resumeOnly && !complete) throw Error("lost ack")
      return {id:9}
    case "settings.macPortsReport":
      assert.equal(body.token,"first")
      if (++reports === 1) throw Error("lost receipt")
      return { completed:complete, outcomes:files.map(({path}, i) =>
        ({path,status:complete || i === 0 ? "completed" : "failed"})) }
    default: throw Error("unexpected route " + route)
  }
}
const preparing = ports.prepare("first")
await ports.prepare("ignored")
assert.equal(requests.length,1)
assert.ok(ports.busy())
pending.resolve(preview)
await preparing
assert.equal(ports.preview(),preview)
await ports.prepare("bad")
assert.match(errors.pop().message,/bad preview/)
assert.equal(ports.preview(),preview)
const view = { write:chunk => events.push(["output",chunk]), reset:() => {}, focus:() => events.push("focus") }
ports.mount(view)
ports.resize({cols:118,rows:22})
ports.apply()
ports.apply()
await settle()
assert.equal(ports.busy(),true)
assert.deepEqual(requests.slice(2).map(([,body]) => body.resumeOnly),[false,true])
assert.deepEqual(ports.outcomes().map(o => o.status),["unknown","unknown"])
ports.write("input")
await settle()
assert.deepEqual(events.at(-1),["write",9,"input"])
ports.detach(view)
events.length = 0
batch.resolve({ data:"retained log", finished:true, code:1, canceled:false, next:1 })
await settle()
assert.equal(ports.busy(),false)
assert.deepEqual(events,[])
assert.equal(ports.preview(),preview)
assert.deepEqual(ports.outcomes().map(o => o.status),["completed","failed"])
assert.equal(success.length,0)
assert.equal(reports,2)
ports.mount(view)
assert.deepEqual(events,[["output","retained log"]])
assert.equal(errors.pop(),"general.base.fail")
complete = true
batch = Promise.withResolvers()
ports.apply()
await settle()
batch.resolve({ data:"done", finished:true, code:0, canceled:false, next:1 })
await settle()
assert.equal(ports.busy(),false)
assert.equal(ports.preview(),undefined)
assert.deepEqual(ports.outcomes().map(o => o.status),["completed","completed"])
assert.deepEqual(success,["general.base.success"])
assert.equal(requests.filter(([route,body]) => route==="settings.macPortsApply" && !body.resumeOnly).length,2)
assert.deepEqual(errors,[])
console.log("PASS General MacPorts lost acknowledgments, PTY remount, independent receipts and no duplicate apply")

const timed = new MacPortsController()
f.request = async () => preview
await timed.prepare("initial")
const previousTimer = globalThis.setTimeout
const previousClear = globalThis.clearTimeout
const delayed = Promise.withResolvers()
let trigger
try {
  globalThis.setTimeout = (fn,ms) => { assert.equal(ms,30000); trigger = fn; return 101 }
  globalThis.clearTimeout = key => assert.equal(key,101)
  let requested
  f.request = (route, body) => { requested = [route, body]; return delayed.promise }
  const operation = timed.prepare("other")
  assert.deepEqual(requested, ["settings.macPortsPreview", { source: "other", previousToken: "first" }])
  assert.equal(timed.busy(),true)
  trigger()
  await operation
  assert.equal(timed.busy(),false)
  assert.match(errors.pop().message,/general.base.fail/)
} finally {
  globalThis.setTimeout = previousTimer
  globalThis.clearTimeout = previousClear
}
delayed.resolve({token:"late",files})
await settle()
assert.equal(timed.preview(),preview)
console.log("PASS General MacPorts preview timeout preserves the last usable preview")

// The native updater owns the installed version, platform and configured feed.
// Only native results can reach the dialog. No test opens a URL.
const { checkAtStartup } = await import("../../src/app/AutoUpdate.ts")
const checks = [], prompts = [], opened = []
let offer = null
let action = "cancel"
f.checkForUpdate = async (...args) => {
  checks.push(args)
  if (offer instanceof Error) throw offer
  return offer
}
f.showAlert = async options => { prompts.push(options); return { action } }
f.openUrl = async url => { opened.push(url); return { opened:true } }
await checkAtStartup(false)
assert.deepEqual(checks, [])
for (offer of [null, new Error("offline"), new Error("invalid manifest")]) {
  await checkAtStartup()
}
assert.deepEqual(checks,[[],[],[]])
assert.deepEqual(prompts,[])
offer = { version:"0.2.0", url:"https://native.invalid/app.dmg", canInstall:true, shell:false }
for (action of ["cancel",null,"log","download"]) await checkAtStartup(true)
assert.equal(prompts.length,4)
for (const prompt of prompts) {
  assert.equal(prompt.title,"general.update.checkForUpdates")
  assert.equal(prompt.description,"general.update.update-available-message")
  assert.equal(prompt.closeOnEscape,true)
  assert.deepEqual(prompt.actions.map(x=>x.id), ["cancel","log","download"])
  assert.deepEqual(prompt.actions.map(x=>x.label), [
    "general.base.cancel", "general.update.view-update-log", "general.update.download-new-version",
  ])
  assert.equal(prompt.actions[0].role,"cancel")
  assert.equal(prompt.actions[1].role,"default")
}
assert.deepEqual(opened,["https://github.com/xpf0000/FlyEnv/releases",offer.url])
assert.ok(checks.every(args => args.length === 0))
console.log("PASS General automatic check opt-out, no feed, errors, cancellation and both external actions")
