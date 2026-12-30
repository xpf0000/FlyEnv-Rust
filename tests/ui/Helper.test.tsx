import { open, test, expect } from "nsh/test"
const start = () => open("./HelperProbe.tsx", {width:1200,height:800,platform:"macos"})
test("healthy and missing-binary checks do not launch an installer or sync hosts", async () => {
  const app = await start()
  for (const mode of ["healthy","helper_binary_missing"]) {
    await app.press("id:" + mode)
    await app.waitFor("text:check idle")
    expect(app.shows("id:helper-pty")).toBe(false)
  }
})
test("one terminal owns verification, close is blocked while running, success syncs once", async () => {
  const app = await start()
  await app.press("id:manual")
  await app.waitFor("id:helper-confirm")
  expect(app.accessibility("id:helper-confirm")?.disabled).toBe(true)
  expect(app.shows("id:helper-close")).toBe(false)
  await app.keyboard.press("escape")
  expect(app.shows("id:helper-pty")).toBe(true)
  await app.waitFor("id:helper-close", {timeout:10000})
  await app.press("id:helper-confirm")
  await app.waitFor("text:check open sync close idle")
  expect(app.shows("id:helper-pty")).toBe(false)
})
for (const state of ["running", "complete"]) {
  test("unmounting the installer while " + state + " releases the finished session once", async () => {
    const app = await start()
    await app.press("id:unmount-" + state)
    await app.waitFor("text:check open sync close idle", {timeout:10000})
    expect(app.shows("id:helper-install")).toBe(false)
    expect(app.shows("id:helper-pty")).toBe(false)
  })
}
test("zero exit with rejected health closes PTY, skips sync and leaves dialog dismissible", async () => {
  const app = await start()
  await app.press("id:verify")
  await app.waitFor("id:helper-close", {timeout:10000})
  expect(app.shows("id:helper-pty")).toBe(false)
  await app.press("id:helper-close")
  await app.waitFor("text:check open close idle")
})
test("permission prompts merge, cancel is silent, special errors never relaunch, fallback uses one PTY", async () => {
  const app = await start()
  for (const [id, state] of [["cancel","ask idle"],["elevation_cancelled","ask install idle"],
    ["diagnostic","ask install trim idle"],["helper_signature_invalid","ask install info idle"],["elevation_status_timeout","ask install info idle"],
    ["auto","ask install sync idle"]]) {
    await app.press("id:" + id)
    await app.waitFor("text:" + state)
    expect(app.shows("id:helper-pty")).toBe(false)
  }
  await app.press("id:fallback")
  await app.waitFor("id:helper-close", {timeout:10000})
  await app.press("id:helper-close")
  await app.waitFor("text:ask install open sync close idle")
})
test("manual exit and interruption show the actual PTY code without syncing or reopening", async () => {
  for (const [mode, code] of [["interrupt", "130"], ["exit", "7"]]) {
    const app = await start()
    await app.press("id:linux")
    if (mode === "exit") await app.press("id:dark")
    await app.press("id:" + mode)
    await app.waitFor("id:helper-close", {timeout:10000})
    const prefix = mode === "exit" ? "帮助程序安装失败。" : "Helper program installation failed."
    expect(app.texts().includes(prefix + ": Error: Terminal exited with code " + code)).toBe(true)
    await app.press("id:helper-close")
    await app.waitFor("text:open close idle")
  }
})
test("Linux maintenance skips preflight and the secondary sync failure cannot reverse installation", async () => {
  const app = await start()
  await app.press("id:linux")
  await app.press("id:dark")
  await app.press("id:sync")
  await app.waitFor("text:安装帮助程序")
  await app.waitFor("id:helper-close", {timeout:10000})
  expect(app.texts().includes("系统Hosts保存失败, 请查看文件是否存在, 文件权限是否正确: Error: Hosts rejected")).toBe(true)
  await app.press("id:helper-confirm")
  await app.waitFor("text:open sync close idle")
})
test("native question cancels or approves one request even when two consumers fail together", async () => {
  const app = await start()
  for (const action of ["cancel","close","approve"]) {
    await app.press("id:prompt")
    await app.waitFor("id:helper-question-approve")
    await app.press("id:helper-question-" + action)
    await app.waitFor(action === "approve" ? "text:install sync idle" : "text:idle")
    await app.wait(300)
    expect(app.shows("id:helper-question-approve")).toBe(false)
    expect(app.shows("id:helper-pty")).toBe(false)
  }
})
test("a lost close acknowledgement retains the same PTY for the next close", async () => {
  const app = await start()
  await app.press("id:close-retry")
  await app.waitFor("id:helper-close", {timeout:10000})
  await app.press("id:helper-confirm")
  await app.waitFor("text:check open sync close done")
  expect(app.shows("id:helper-pty")).toBe(true)
  await app.press("id:helper-confirm")
  await app.waitFor("text:check open sync close close idle")
})

test("only a lost launch receipt can reconnect, and the existing PTY is never relaunched",async()=>{
  const app=await start()
  await app.press("id:open-lost")
  await app.waitFor("text:check open resume sync done",{timeout:10000})
  await app.press("id:helper-confirm")
  await app.waitFor("text:check open resume sync close idle")
  await app.press("id:rejected")
  await app.waitFor("text:check open done")
  await app.press("id:helper-confirm")
  await app.waitFor("text:check open idle")
})
test("a lost reply after deletion settles only on the matching terminal missing error",async()=>{
  const app=await start()
  await app.press("id:close-gone")
  await app.waitFor("id:helper-close",{timeout:10000})
  await app.press("id:helper-confirm")
  await app.waitFor("text:check open sync close done")
  await app.press("id:helper-confirm")
  await app.waitFor("text:check open sync close close idle")
  expect(app.shows("id:helper-pty")).toBe(false)
})
test("preflight success uses a brief message without a close button",async()=>{
  const app=await start()
  await app.press("id:healthy")
  await app.waitFor("id:message-success")
  expect(app.shows("id:message-close")).toBe(false)
  await app.waitUntil(()=>!app.shows("id:message-success"),{timeout:4500})
})
test("Windows reports a completed install once and distinguishes recovery or a settings action",async()=>{
  const app=await start()
  for(const name of ["windows-ready","windows-setting","windows-install"]) {
    await app.press("id:"+name)
    await app.waitFor(name === "windows-setting" ? "text:install sync idle" : "text:ask install sync idle")
    const shown=app.texts().some(text=>text==="Helper program installation succeeded")
    expect(shown).toBe(name==="windows-install")
  }
})

test("graphical installation success has its own close button and expires after three seconds",async()=>{
  const app=await start()
  await app.press("id:auto")
  await app.waitFor("id:message-success")
  expect(app.shows("id:message-close")).toBe(true)
  await app.waitUntil(()=>!app.shows("id:message-success"),{timeout:3800})
})

test("the Linux terminal scrolls to its last row while the footer stays fixed",async()=>{
  const app=await start()
  await app.setViewport(800,640)
  await app.press("id:linux")
  await app.press("id:dark")
  await app.press("id:manual")
  await app.waitFor("id:helper-pty")
  const footer=app.layout("id:helper-confirm")
  const before=app.layout("id:helper-pty")
  if (!footer || !before) throw Error("missing terminal or footer")
  await app.scroll("id:helper-install-body",1000)
  await app.waitUntil(()=>{
    const pty=app.layout("id:helper-pty"), body=app.layout("id:helper-install-body")
    return !!pty && !!body && pty.y < before.y && pty.y + pty.height <= body.y + body.height + 1
  })
  expect(app.layout("id:helper-confirm")?.y).toBe(footer.y)
  await app.waitFor("id:helper-close",{timeout:10000})
  await app.press("id:helper-confirm")
  await app.waitFor("text:open sync close idle")
})
