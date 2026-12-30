import assert from "node:assert/strict"
import { registerHooks } from "node:module"
import { test } from "node:test"

const inline = code => ({url: "data:text/javascript," + encodeURIComponent(code), shortCircuit: true})
registerHooks({
  resolve(id, context, next) {
    if (id === "nsh") return inline(`
      export const platform = {os: 'linux'}
      export const signal = v => {
        const read = () => v
        read.set = x => { v = x }
        read.update = fn => { v = fn(v) }
        return read
      }
    `)
    if (id === "nsh/base") return inline("export const AlertDialog = {}")
    if (id === "flyenv-native") return inline("export const FlyEnv = {}")
    if (id === "../../bridge/SelectedFiles") return inline("export const resumeNative = () => {}")
    if (id === "./Controller" || id === "./Reason" || id === "../UI/confirm") return next(id + ".ts",context)
    if (id === "../Terminal/Provider") return inline("export const nativeTerminalChannel = {}")
    if (id === "../Terminal/Session" || id === "../../lang/index") return next(id + ".ts",context)
    if (["../../lang", "../lang", "../../bridge"].includes(id)) return next(id + "/index.ts", context)
    if (["./common", "./lang", "../../core/Notification", "../lang/index"].includes(id))
      return next(id + ".ts", context)
    return next(id, context)
  },
})
const { createHelper, installerSelection } = await import("../../src/components/FlyEnvHelper/Controller.ts")
const { createWindowsPrivilege } = await import("../../src/components/FlyEnvHelper/WindowsController.ts")
const { BackendError, backendError, nativeFailure, onHelperUnavailable, request } = await import("../../src/bridge/index.ts")
const { FlyEnv } = await import("flyenv-native")
const { locale } = await import("../../src/lang/index.ts")
const { message, messageError, messageWarning, messageSuccess, windowMessages } =
  await import("../../src/core/Notification.ts")
function prepare(ctx) {
  ctx.mock.timers.enable({apis: ["setTimeout"]})
  ctx.after(() => windowMessages().forEach(item => item.dismiss()))
}
const latest = () => message(windowMessages().at(-1).event)
const needs = "FlyEnv needs to install a helper program"
const socket = "connect ENOENT /run/flyenv-helper/helper.sock"

test("installer copy removes only soft wraps confirmed by its own PTY output", () => {
  const prompt = "[sudo] password for flyenv: "
  const result = "Installed: fixed hosts editing, user service low-port binding, root Pure-Ftpd, PID directory repair."
  const lines = prompt + "\r\n\x1b[31m\x1b[39m" + result + "\r\n"
  for (const width of [61, 96, 97, 125]) {
    const wrapped = result.slice(0, width) + (width < result.length ? "\n" + result.slice(width) : "")
    assert.equal(installerSelection(wrapped, lines), result)
    assert.equal(installerSelection(prompt + "\n" + wrapped, lines), prompt + "\n" + result)
    assert.equal(installerSelection(prompt.trimEnd() + "\n" + wrapped, lines), prompt + "\n" + result)
    assert.equal(installerSelection("link\n" + wrapped, "\x1b]8;;url\x07link\x1b]8;;\x07\r\n" + result), "link\n" + result)
  }
  assert.equal(installerSelection("rep\nair.", lines), "repair.")
  assert.equal(installerSelection("p\nair.", lines), "pair.")
  // The same two letters occur in "password" and at the wrap in "repair".
  // Require grid evidence when matching both sides doesn't identify one site.
  assert.equal(installerSelection("p\na", lines, 96), "pa")
  assert.equal(installerSelection("p\na", lines, 97), "p\na")
  assert.equal(installerSelection("p\na", lines + "p\r\na", 96), "p\na")
  assert.equal(installerSelection("p\na", lines + "p a", 96), "p\na")
  assert.equal(installerSelection("p\na", "pa\r\n字pa", 2), "p\na")
  assert.equal(installerSelection("p\na", "pa\r\n\tpa", 2), "p\na")
  assert.equal(installerSelection("p\na", "pa\r\n12345pa", 3), "pa")
  const mac = "Helper published. FlyEnv will verify the new version and policy health."
  // End in the first whitespace cell on the continued line. The space
  // was selected, the line break wasn't.
  assert.equal(installerSelection("y\n ", mac, 63), "y ")
  assert.equal(installerSelection(mac.slice(32, 63) + "\n ", mac, 63), mac.slice(32, 64))
  assert.equal(installerSelection("binding,\n ", lines, 62), "binding, ")
  assert.equal(installerSelection("y\n ", mac, 62), "y\n ")
  assert.equal(installerSelection("y\n ", mac + "\r\ny\r\n more", 63), "y\n ")
  assert.equal(installerSelection("y\n ", mac + "\r\ny  \r\n more", 63), "y\n ")
  assert.equal(installerSelection(" \nhealth", mac, 64), " health")
  assert.equal(installerSelection(" \nhealth", mac + "\n \nhealth", 64), " \nhealth")
  assert.equal(installerSelection("y\n ", "xxxy    done", 4), "y ")
  // A full scrollback of identical rows is still a single soft-wrapped line.
  const fill = "a".repeat(60)
  assert.equal(installerSelection(Array(1000).fill(fill).join("\n"), fill.repeat(1000), 60), fill.repeat(1000))
  assert.equal(installerSelection("ing\n, root", lines), "ing, root")
  assert.equal(installerSelection("a\na", "aaa"), "a\na")
  assert.equal(installerSelection("p\nair.", "pair.\r\np air."), "p\nair.")
  assert.equal(installerSelection("[sudo] ", lines), "[sudo] ")
  assert.equal(installerSelection("字😀\n符\n\n执\n行", "字😀符\r\n\r\n执\x1b[0m行"), "字😀符\n\n执行")
  assert.equal(installerSelection("\nleft\nright\n", "leftright"), "\nleftright\n")
  assert.equal(installerSelection("line\nend", "line\r\nend"), "line\nend")
  assert.equal(installerSelection("with\nspaces", "with   spaces"), "with   spaces")
  assert.equal(installerSelection("with\n spaces", "with spaces"), "with spaces")
  assert.equal(installerSelection("with\n spaces", "with   spaces"), "with   spaces")
  assert.equal(installerSelection("with\nspaces", "withHIDDENspaces"), "with\nspaces")
  // Old or ambiguous output cannot supply characters, even if another
  // unwrapped occurrence of the same text is still in the history.
  for (const output of ["", "air.", "rep\r\nair.\r\nrepair.", "repair.\r\nrepair."]) {
    assert.equal(installerSelection("rep\nair.", output), "rep\nair.")
  }
})

test("an installer reattaches to the same PTY, focuses new output and never echoes input", async ctx => {
  prepare(ctx)
  const wait = () => new Promise(resolve => setImmediate(resolve))
  const calls = []
  const chunks = ["上一步\r\n", "\x1b[?25l进度\r\n旧进度", "\r\x1b[K\x1b[32m完成\x1b[0m", "\r\n"]
  const owner = createHelper({
    os:"linux", sync:async () => { calls.push("sync") },
    terminal:{
      open:async ({cols,rows}) => { calls.push("open " + cols + "x" + rows); return {id:41,pid:42,resumed:false} },
      channel:{
        read:async (id, after) => {
          assert.equal(id,41)
          const finished = after === chunks.length - 1
          return {data:chunks[after],next:after+1,code:finished ? 0 : null,finished,canceled:false}
        },
        resize:async () => {},
        write:async (id, data) => { assert.equal(id,41); calls.push(data === "\x03" ? "interrupt" : "input") },
        close:async () => { calls.push("close"); return {code:0,canceled:false} },
      },
    },
  })
  let selected = false
  const view = () => ({
    text:"", focusCount:0,
    focus() { this.focusCount++ },
    copySelection() { if (selected) calls.push("copy"); return selected },
    write(data) { this.text += data },
    reset() { this.text = "" },
  })
  await owner.fix()
  const first = view(), second = view()
  const unmount = owner.mountInstallation()
  owner.attach(first, {cols:63, rows:18})
  await wait()
  selected = true
  owner.write("\x03",first)
  selected = false
  owner.write("x")
  owner.write("\x03")
  await wait()
  assert.equal(first.text, chunks[0])
  assert.equal(first.focusCount, 2)
  owner.detach(first)
  for (let n=0; n<2; ++n) { ctx.mock.timers.tick(45); await wait() }
  owner.attach(second)
  owner.write("stale",first)
  const restored = chunks.slice(0,3).join("") + "\x1b[?25h"
  assert.equal(second.text, restored)
  assert.equal(second.focusCount, 1)
  assert.equal(first.text, chunks[0])
  ctx.mock.timers.tick(45)
  await wait()
  assert.equal(second.focusCount, 2)
  assert.equal(second.text, restored + chunks[3])
  assert.equal(owner.phase(), "done")
  assert.equal(owner.terminalVisible(), true)
  owner.write("x")
  selected = true
  owner.write("\x03",second)
  await owner.close()
  unmount()
  assert.equal(owner.terminalVisible(), false)
  assert.deepEqual(calls, ["open 63x18","copy","input","interrupt","sync","copy","close"])
})

test("terminal replay stays bounded at Unicode boundaries and a missing batch drops old text", async ctx => {
  prepare(ctx)
  const wait = () => new Promise(resolve => setImmediate(resolve))
  const frames = ["discarded😀", "行".repeat(32767), "列".repeat(32768), "\x1b[32mnew\x1b[0m"]
  let starts = 0, stops = 0
  const owner = createHelper({
    os:"linux", sync:async () => {},
    terminal:{
      open:async () => { starts++; return {id:1,pid:2,resumed:false} },
      channel:{
        read:async (_id, after) => {
          const finished = after === frames.length - 1
          return {data:frames[after],truncated:finished,next:after+1,code:finished ? 0 : null,finished,canceled:false}
        },
        resize:async () => {},
        close:async () => { stops++; return {code:0,canceled:false} },
      },
    },
  })
  const view = () => ({
    text:"", focus() {}, write(data) { this.text += data }, reset() { this.text = "" },
  })
  await owner.fix()
  const first = view(), next = view(), final = view()
  const unmount = owner.mountInstallation()
  owner.attach(first)
  await wait()
  for (let n=0; n<2; ++n) { ctx.mock.timers.tick(45); await wait() }
  assert.ok(first.text.startsWith(frames[0]))
  owner.detach(first)
  owner.attach(next)
  assert.ok(next.text === frames[1] + frames[2] + "\x1b[?25h")
  ctx.mock.timers.tick(45)
  await wait()
  owner.detach(next)
  owner.attach(final)
  assert.equal(final.text,frames[3] + "\x1b[?25h")
  assert.equal(next.text,frames[3])
  await owner.close()
  unmount()
  assert.deepEqual([starts,stops],[1,1])
})

for (const mode of ["early", "running", "completed", "failed", "reattached", "lost-close"]) {
  test("installer dialog cleanup for " + mode, async ctx => {
    prepare(ctx)
    const wait = () => new Promise(resolve => setImmediate(resolve))
    const calls = []
    const owner = createHelper({
      os:"linux", sync:async () => { calls.push("sync") },
      terminal:{
        open:async () => { calls.push("open"); return {id:21,pid:22,resumed:false} },
        channel:{
          read:async (_id, after) => ({
            data: after ? "result" : "prompt", next:after+1, canceled:false,
            finished:!!after, code:after ? (mode==="failed" ? 1 : 0) : null,
          }),
          resize:async () => {},
          close:async () => {
            const first = !calls.includes("close")
            calls.push("close")
            if (mode==="lost-close" && first) throw Error("reply lost")
            return {code:0,canceled:false}
          },
        },
      },
    })
    const view = () => ({text:"",focus(){},reset(){},write(data){ this.text += data }})
    await owner.fix()
    const first = view(), unmount = owner.mountInstallation()
    if (mode==="early") {
      unmount()
      owner.attach(first)
      await wait()
      assert.equal(owner.phase(),"idle")
      assert.equal(owner.terminalVisible(),false)
      assert.deepEqual(calls,[])
      return
    }
    owner.attach(first)
    await wait()
    assert.equal(first.text,"prompt")
    if (mode!=="completed") {
      owner.detach(first)
      unmount()
      await wait()
      assert.deepEqual(calls,["open"])
    }
    const second = view()
    if (mode==="reattached") {
      owner.mountInstallation()
      owner.attach(second)
      unmount() // Late cleanup of the old dialog must not detach the new one.
    }
    ctx.mock.timers.tick(45)
    await wait()
    if (mode==="completed" || mode==="reattached") {
      assert.equal(owner.phase(),"done")
      assert.deepEqual(calls,["open","sync"])
      if (mode==="completed") unmount()
      else {
        assert.equal(second.text,"prompt\x1b[?25hresult")
        await owner.close()
      }
      await wait()
    }
    if (mode==="lost-close") {
      assert.equal(owner.phase(),"done")
      assert.deepEqual(calls,["open","sync","close"])
      owner.mountInstallation()
      owner.attach(second)
      await owner.close()
    }
    assert.equal(owner.phase(),"idle")
    assert.equal(owner.terminalVisible(),false)
    assert.deepEqual(calls,mode==="failed" ? ["open","close"] :
      mode==="lost-close" ? ["open","sync","close","close"] : ["open","sync","close"])
  })
}

for (const stage of ["input", "resize", "stream", "health", "exit"]) {
  test("an installer with a rejected " + stage + " operation uses the authoritative PTY outcome", async ctx => {
    prepare(ctx)
    const wait = () => new Promise(resolve => setImmediate(resolve))
    const calls = []
    const owner = createHelper({
      os:"linux", sync:async () => { calls.push("sync") },
      terminal:{
        open:async () => ({id:42,pid:1,resumed:false}),
        channel:{
          read:async (_id, after) => ({
            data:"", next:after+1, finished:!!after, canceled:false,
            code:after ? (stage==="exit" ? 2 : 0) : null,
            error:!after && stage==="stream" ? "output failed" : null,
            postprocessError:after && stage==="health" ? "health failed" : undefined,
          }),
          resize:async () => { if (stage==="resize") throw Error("size rejected") },
          write:async (_id, text) => {
            if (text==="first" && stage==="input") throw Error("input rejected")
            calls.push(text)
          },
          close:async () => { calls.push("close"); return {code:0,canceled:false} },
        },
      },
    })
    await owner.fix()
    const unmount = owner.mountInstallation()
    owner.attach({focus(){},reset(){}})
    await wait()
    owner.write("first")
    owner.write("next")
    await wait()
    ctx.mock.timers.tick(45)
    await wait()
    const success = stage==="input" || stage==="resize"
    assert.equal(owner.phase(),"done")
    assert.equal(owner.terminalVisible(),success)
    assert.deepEqual(calls,[...(stage==="input" ? [] : ["first"]),"next",success ? "sync" : "close"])
    await owner.close()
    unmount()
    assert.equal(calls.filter(c=>c==="close").length,1)
  })
}

test("Windows startup reports one localized directory failure and only retries on a new request", async ctx => {
  prepare(ctx)
  const prompts = []
  onHelperUnavailable(reason => prompts.push(reason))
  ctx.after(() => onHelperUnavailable(() => {}))
  for (const [language,missing,failed] of [
    ["en","FlyEnv Helper is missing. Please reinstall FlyEnv or repair the Helper.",
      "FlyEnv could not restore its data directory. Please check the Helper and try again."],
    ["zh-CN","FlyEnv 帮助程序文件缺失，请重新安装 FlyEnv 或修复帮助程序。",
      "FlyEnv 无法恢复数据目录，请检查帮助程序后重试。"],
  ]) {
    locale.set(language)
    for (const [code,expected] of [
      ["helper_binary_missing",missing],
      ["permission",failed],
      ["helper_signature_invalid",failed],
      ["helperUncertain",failed],
      ["elevation_uac_cancelled",failed],
      ["helperUnavailable",null],
      ["windows_authorization_required",null],
    ]) {
      const calls = []
      const owner = createWindowsPrivilege({
        snapshot: async () => ({ recovery:"example",method:"helper",choiceVersion:1,revision:1,elevated:false }),
        recover: () => request("settings.windowsRecoverDataDirectory"),
      })
      FlyEnv.request = async route => {
        calls.push(route)
        if (calls.length === 1) throw Error(JSON.stringify({code,message:"raw system diagnostic"}))
        return "true"
      }
      const first = owner.initialize()
      assert.equal(first,owner.initialize())
      assert.equal(await first,false)
      assert.equal(owner.directoryReady(),false)
      assert.deepEqual(calls,["settings.windowsRecoverDataDirectory"])
      assert.deepEqual(prompts.splice(0),code==="helperUnavailable" ? [code] : [])
      assert.deepEqual(windowMessages().map(item => message(item.event)),expected ? [expected] : [])
      windowMessages().forEach(item => item.dismiss())
      assert.equal(await owner.initialize(),true)
      assert.equal(await owner.initialize(),true)
      assert.equal(owner.directoryReady(),true)
      assert.equal(calls.length,2)
    }
  }
})

test("a disconnected PTY cannot become a successful installation when the error is empty", async ctx => {
  prepare(ctx)
  locale.set("en")
  for (const [mode,expected,sequence] of [
    ["absent","Error: Helper installation failed","open resume"],
    ["empty","Error","open"],
    ["empty-health","Error","open close"],
    ["bad-health","Error: Bad policy","open close"],
  ]) {
    const calls = []
    const batch = { data:"", next:1, finished:true, code:0, canceled:false,
      postprocessError:mode === "empty-health" ? "" : "Bad policy" }
    const owner = createHelper({
      os:"linux", sync:async () => { calls.push("sync") },
      terminal:{
        open:async ({resumeOnly}) => {
          calls.push(resumeOnly ? "resume" : "open")
          if (mode === "absent") return Promise.reject()
          if (mode === "empty") throw backendError(JSON.stringify({code:"terminal",message:""}))
          return {id:33,pid:44,resumed:false}
        },
        channel:{ read:async () => batch, close:async () => { calls.push("close"); return batch }, resize:async()=>{} },
      },
    })
    await owner.fix()
    const unmount = owner.mountInstallation()
    owner.attach({reset(){},focus(){}})
    await new Promise(resolve => setImmediate(resolve))
    assert.equal(calls.join(" "),sequence)
    assert.equal(owner.phase(),"done")
    assert.equal(owner.terminalVisible(), false)
    assert.equal(latest(),"Helper program installation failed.: " + expected)
    await owner.close()
    unmount()
    assert.equal(owner.phase(),"idle")
    assert.equal(calls.join(" "),sequence)
  }
})

for (const step of [1, 2, 3]) {
  test("a broken progress, success or dismiss notice cannot change the installation result, step " + step, async ctx => {
    prepare(ctx)
    const update = windowMessages.update
    let calls = 0, installs = 0, writes = 0
    windowMessages.update = fn => {
      if (++calls === step) throw Error("Window closed")
      update(fn)
    }
    try {
      const owner = createHelper({
        os:"linux",
        install:async () => { installs++; return true },
        sync:async () => { writes++ },
      })
      assert.equal(await owner.repair(), true)
      assert.deepEqual([installs,writes,owner.phase()], [1,1,"idle"])
      assert.equal(await owner.repair(), true)
      assert.deepEqual([installs,writes,owner.phase()], [2,2,"idle"])
    } finally {
      windowMessages.update = update
    }
  })
}

test("unavailable display surfaces never trigger installation or block a later request", async ctx => {
  prepare(ctx)
  const update = windowMessages.update
  let installs = 0
  const broken = () => { throw Error("No display") }
  const owner = createHelper({
    os: "macos", check:async () => true, ask:broken, info:broken,
    install:async () => { installs++; throw new BackendError("helper_signature_invalid", "Not signed") },
  })
  windowMessages.update = broken
  try {
    await owner.fix()
    assert.equal(owner.phase(),"idle")
    assert.equal(await owner.need("helperUnavailable"),false)
    assert.equal(owner.phase(),"idle")
    assert.equal(installs,0)
    assert.equal(await owner.repair(),false)
    assert.equal(owner.phase(),"idle")
    assert.equal(installs,1)
  } finally {
    windowMessages.update = update
  }
})

test("pre-dispatch Helper errors keep the cause, prompt once and do not replay the operation", async ctx => {
  const prompts = []
  onHelperUnavailable(code => prompts.push(code))
  ctx.after(() => onHelperUnavailable(() => {}))
  let attempts = 0
  for (const [language, expected] of [["zh-CN","FlyEnv需要安装帮助程序"], ["en",needs]]) {
    locale.set(language)
    for (const message of [
      "FlyEnv Helper authorization or connection unavailable",
      "The FlyEnv Helper is not installed",
      "Pure-FTPd requires the authorized FlyEnv macOS Helper for this account.",
      "Pure-FTPd requires the authorized FlyEnv Linux Helper for this account.",
    ]) {
      const native = Error(JSON.stringify({ code:"helperUnavailable", message }))
      FlyEnv.request = async () => { attempts++; throw native }
      await assert.rejects(request("test.operation"), error => {
        assert(error instanceof BackendError)
        assert.equal(error.code, "helperUnavailable")
        assert.equal(error.message, expected)
        assert.equal(String(error), expected)
        assert.equal(error.cause.message, message)
        assert.equal(error.cause.code, error.code)
        assert.equal(nativeFailure(error), error)
        return true
      })
      assert.equal(nativeFailure(native, false).message, expected)
      assert.deepEqual(prompts.splice(0), ["helperUnavailable"])
    }
  }
  assert.equal(attempts, 8)
  const failure = nativeFailure(JSON.stringify({code:"helperUnavailable",
    causeCode:"helper_key_invalid", message:"The key changed"}))
  assert.equal(failure.message,needs)
  assert.equal(failure.code,"helperUnavailable")
  assert.equal(failure.cause.code,"helper_key_invalid")
  assert.equal(failure.cause.message,"The key changed")
  assert.deepEqual(prompts.splice(0),["helperUnavailable"])
  for (const causeCode of ["missing", "permission", "helperUnavailable"]) {
    for (const code of ["siteNetwork", "helperUnavailable"]) {
      const failure = backendError(JSON.stringify({
        code,causeCode,message:"FlyEnv Helper authorization or connection unavailable",
      }))
      assert.equal(failure.message,needs)
      assert.equal(failure.cause.code,causeCode)
    }
  }
  const denied = nativeFailure(JSON.stringify({code:"helper_acl_invalid",message:"Missing trusted roots"}))
  assert.equal(denied.message,"Missing trusted roots")
  assert.deepEqual(prompts,[])
  for (const [code, message] of [
    ["helperUnavailable", "helper_key_missing:No task"],
    ["helperUnavailable", "Account saved locally. The Helper could not confirm the active user database."],
    ["helperUncertain", "The FlyEnv Helper is not installed"],
    ["helperRejected", socket],
    ["siteNetwork", "Linux Helper is not enrolled for this directory"],
  ]) assert.equal(backendError(JSON.stringify({ code, message })).message, message)
})

test("an unavailable Helper during post-install sync keeps the saved result and never prompts again", async ctx => {
  prepare(ctx)
  locale.set("en")
  const prompts = []
  onHelperUnavailable(code => prompts.push(code))
  ctx.after(() => onHelperUnavailable(() => {}))
  const owner = createHelper({
    os: "linux", install: async () => true, sync: async () => {
      throw nativeFailure(JSON.stringify({code:"siteNetwork", message:"FlyEnv Helper authorization or connection unavailable"}))
    },
  })
  assert.equal(await owner.repair(), true)
  assert.deepEqual(prompts, [])
  assert.equal(windowMessages().length, 2)
  assert.ok(latest().endsWith(": Error: " + needs), latest())
})

test("messages preserve surrounding errors and only localize the three Helper endpoints", ctx => {
  prepare(ctx)
  locale.set("en")
  const pipe = String.raw`\\.\pipe\FlyEnv.Helper.0A1234567890abcdef0123456789abcd`
  const partial = `Saved. Error: AppHelperError: ${socket}; failed to restart (connect ECONNREFUSED ${pipe})`
  messageError(new Error(partial), "")
  assert.equal(latest(), `Saved. ${needs}; failed to restart (${needs})`)
  messageWarning("", "Error: connect ECONNREFUSED /private/var/run/flyenv-helper/helper.sock")
  assert.equal(latest(), needs)
  for (const unrelated of [socket + ".old", socket.replace("ENOENT", "EACCES"),
    "connect ENOENT " + pipe + "a", "connect ENOENT /tmp/other.sock"]) {
    messageError(unrelated, "")
    assert.equal(latest(), unrelated)
  }
  messageSuccess(socket)
  assert.equal(latest(), socket)
  ctx.mock.timers.tick(3000)
  assert.equal(windowMessages().length, 0)
})

test("host sync rejection is a second notice, with its own localized Error and no reinstall", async ctx => {
  prepare(ctx)
  locale.set("zh-CN")
  const actions = []
  const owner = createHelper({
    os: "linux",
    install: async () => { actions.push("install"); return true },
    sync: async () => { actions.push("sync"); throw Error("Hosts rejected") },
  })
  assert.equal(await owner.repair(), true)
  assert.equal(owner.phase(), "idle")
  assert.deepEqual(actions, ["install", "sync"])
  assert.deepEqual(windowMessages().map(item => message(item.event)), [
    "帮助程序安装成功",
    "系统Hosts保存失败, 请查看文件是否存在, 文件权限是否正确: Error: Hosts rejected",
  ])
  ctx.mock.timers.tick(3000)
})

test("the 300 s renderer timeout detaches the request but a late Unix success is still broadcast", async ctx => {
  prepare(ctx)
  locale.set("en")
  const messages = []
  const job = Promise.withResolvers()
  let calls = 0, writes = 0
  const owner = createHelper({
    os: "linux",
    install: () => { calls++; return job.promise },
    sync: async () => { writes++ },
    info: async value => messages.push(value),
  })
  const first = owner.repair()
  assert.equal(owner.repair(), first)
  const pending = windowMessages().find(item => item.event.pending)
  assert.ok(pending)
  pending.dismiss()
  ctx.mock.timers.tick(299999)
  assert.deepEqual(messages, [])
  assert.equal(owner.phase(), "installing")
  ctx.mock.timers.tick(1)
  assert.equal(await first, false)
  job.resolve(true)
  await new Promise(resolve => setImmediate(resolve))
  assert.equal(calls, 1)
  assert.equal(writes, 0)
  assert.equal(owner.phase(), "idle")
  const timeout = "Timed out waiting for the installation result. The installation may still be running in the background. Use the helper repair button again to check the result."
  assert.deepEqual(messages, [timeout + "\n\n" + timeout])
  assert.deepEqual(windowMessages().map(item => message(item.event)), ["Helper program installation succeeded"])
})

for (const os of ["linux","macos"]) {
  test(os + " declines another business prompt during an outstanding graphical install", async ctx => {
    prepare(ctx)
    const job = Promise.withResolvers()
    let questions = 0, calls = 0, writes = 0
    const owner = createHelper({
      os,
      ask: async () => { questions++; return false },
      install: () => { calls++; return job.promise },
      sync: async () => { writes++ },
      info: async () => {},
    })
    for (let i = 0; i < 2; i++) {
      const request = owner.repair()
      ctx.mock.timers.tick(300000)
      assert.equal(await request, false)
      assert.equal(await owner.need("helperUnavailable"), false)
      assert.equal(questions, 0)
      assert.equal(calls, 1)
    }
    job.resolve(true)
    await new Promise(resolve => setImmediate(resolve))
    assert.equal(writes, 0)
    assert.equal(await owner.need("helperUnavailable"), false)
    assert.equal(questions, 1)
  })

  test(os + " attaches a second graphical request to the ongoing authorization after a timeout", async ctx => {
    prepare(ctx)
    locale.set("en")
    const job = Promise.withResolvers()
    let calls = 0, writes = 0, alerts = 0
    const owner = createHelper({
      os,
      install: () => { calls++; return job.promise },
      sync: async () => { writes++ },
      info: async () => { alerts++ },
    })
    const first = owner.repair()
    ctx.mock.timers.tick(300000)
    assert.equal(await first, false)
    const retry = owner.repair()
    assert.equal(owner.repair(), retry)
    assert.equal(calls, 1)
    job.resolve(true)
    assert.equal(await retry, true)
    assert.equal(alerts, 1)
    assert.equal(writes, 1)
    assert.deepEqual(windowMessages().map(item => message(item.event)), ["Helper program installation succeeded"])
    assert.equal(await owner.repair(), true)
    assert.equal(calls, 2)
    assert.equal(writes, 2)
  })
}

test("Linux asks again only after the previous authorization has ended", async ctx => {
  prepare(ctx)
  const job = Promise.withResolvers()
  let questions = 0, calls = 0, writes = 0
  const owner = createHelper({
    os:"linux", install: () => ++calls === 1 ? job.promise : Promise.resolve(true),
    ask: async () => ++questions === 2,
    info: async () => {},
    sync: async () => { writes++ },
  })
  const first = owner.repair()
  ctx.mock.timers.tick(300000)
  assert.equal(await first, false)
  assert.equal(await owner.need("helperUnavailable"), false)
  assert.equal(questions, 0)
  assert.equal(calls, 1)
  job.reject(new BackendError("elevation_cancelled", "cancelled"))
  await new Promise(resolve => setImmediate(resolve))
  assert.equal(owner.phase(), "idle")
  assert.equal(await owner.need("helperUnavailable"), false)
  assert.equal(questions, 1)
  assert.equal(writes, 0)
  assert.equal(await owner.need("helperUnavailable"), true)
  assert.equal(questions, 2)
  assert.equal(calls, 2)
  assert.equal(writes, 1)
})

test("a late Mac verification failure reports the notice and diagnostic without a terminal", async ctx => {
  prepare(ctx)
  locale.set("en")
  const job = Promise.withResolvers()
  const alerts = []
  let writes = 0
  const owner = createHelper({
    os:"macos", install: () => job.promise,
    sync: async () => { writes++ },
    info: async value => alerts.push(value),
  })
  const first = owner.repair()
  ctx.mock.timers.tick(300000)
  assert.equal(await first, false)
  job.reject(new BackendError("helper_signature_invalid","late signature mismatch"))
  await new Promise(resolve => setImmediate(resolve))
  assert.equal(alerts.length, 2)
  assert.equal(alerts[1], "Helper program installation failed.\n\nlate signature mismatch")
  assert.deepEqual(windowMessages().map(item => message(item.event)), ["Helper program installation failed."])
  assert.equal(owner.phase(), "idle")
  assert.equal(writes, 0)
})

for (const code of ["cancelled","elevation_cancelled","authorization"]) {
  test("an unattended late Linux " + code + " follows the global notice path only", async ctx => {
    prepare(ctx)
    locale.set("en")
    const job = Promise.withResolvers()
    let alerts = 0
    const owner = createHelper({
      os:"linux", install: () => job.promise,
      sync: async () => assert.fail("late failure must not synchronize hosts"),
      info: async () => { alerts++ },
    })
    const first = owner.repair()
    ctx.mock.timers.tick(300000)
    assert.equal(await first, false)
    job.reject(new BackendError(code,"late response"))
    await new Promise(resolve => setImmediate(resolve))
    assert.equal(alerts, 1)
    assert.equal(owner.phase(), code === "authorization" ? "terminal" : "idle")
    assert.deepEqual(windowMessages().map(item => message(item.event)),
      code === "authorization" ? ["Helper program installation failed."] : [])
  })
}

test("backend timeout and signature diagnostics retain their own detail, localized before truncation", async ctx => {
  prepare(ctx)
  locale.set("en")
  for (const code of ["elevation_status_timeout", "helper_signature_invalid"]) {
    const messages = []
    const original = "partial " + socket + " " + "x".repeat(1100)
    const failure = new BackendError(code, original)
    const owner = createHelper({
      os: "macos",
      install: async () => { throw failure },
      info: async value => messages.push(value),
    })
    assert.equal(await owner.repair(), false)
    assert.equal(messages.length, 1)
    assert.equal(messages[0].split("\n\n").at(-1), ("partial " + needs + " " + "x".repeat(1100)).slice(0, 1024))
    assert.equal(failure.message, original)
    assert.equal(owner.phase(), "idle")
  }
})

test("legacy storage errors translate only the two native messages and never request a helper", ctx => {
  const previous = locale()
  const prompts = []
  onHelperUnavailable(code => prompts.push(code))
  ctx.after(() => {
    locale.set(previous)
    onHelperUnavailable(() => {})
  })
  const failure = (code, message) => nativeFailure(JSON.stringify({ code, message }))
  for (const [code, en, zh] of [
    ["storageInUse", "The original FlyEnv data is in use. Quit it and reopen FlyEnv.", "旧版 FlyEnv 数据正在使用中。请先退出占用数据的 FlyEnv，再重新打开新版。"],
    ["desktopStorage", "Unable to read the existing FlyEnv store", "暂时无法读取旧版 FlyEnv 数据。"],
  ]) {
    locale.set("en")
    assert.equal(failure(code, en).message, en)
    locale.set("zh-CN")
    assert.equal(failure(code, en).code, code)
    assert.equal(failure(code, en).message, zh)
    assert.equal(failure("io", en).message, en)
    assert.equal(failure(code, "needs verification").message, "needs verification")
  }
  assert.equal(failure("io", "dyld failed (exit status: 134)").message, "dyld failed (exit status: 134)")
  assert.deepEqual(prompts, [])
})
