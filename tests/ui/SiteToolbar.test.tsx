import { expect, open, test } from "nsh/test"

test("a Windows backup sync shares the switch spinners without locking unrelated commands", async () => {
  const app = await open("./SiteToolbarProbe.tsx",{width:1200,height:800,platform:"windows"})
  const hosts = "id:site-enable-hosts"
  const ipv6 = "id:site-enable-ipv6"
  await app.waitFor(ipv6)
  await app.press("id:import")
  await app.waitFor("id:site-saving-ipv6")
  await app.waitFor("id:site-saving-writeHosts")
  expect(app.enabled(hosts)).toBe(false)
  expect(app.enabled(ipv6)).toBe(false)
  expect(app.enabled("id:site-more")).toBe(true)
  expect(app.enabled("id:site-open-hosts")).toBe(true)
  await app.press("id:import")
  await app.press("id:finish")
  await app.waitUntil(() => app.enabled(hosts) && app.enabled(ipv6) && !app.count("id:site-saving-ipv6"))
  await app.waitFor("text:imports 1")
  await app.press(ipv6)
  await app.waitFor("id:site-saving-writeHosts")
  await app.press("id:import")
  await app.press("id:resolve")
  await app.waitUntil(() => app.enabled(hosts) && app.enabled(ipv6))
  await app.waitFor("text:imports 1")
  await app.waitFor("text:changes 1")
})

test("Site network switches share one pending operation and reload their saved values", async () => {
  const app = await open("./SiteToolbarProbe.tsx",{width:800,height:520,platform:"macos"})
  const hosts = "id:site-enable-hosts"
  const ipv6 = "id:site-enable-ipv6"
  await app.waitFor(ipv6)
  for (const [n,commit] of ["reject","resolve"].entries()) {
    await app.press(ipv6)
    await app.waitFor("id:site-saving-ipv6")
    await app.waitFor("id:site-saving-writeHosts")
    expect(app.enabled(hosts)).toBe(false)
    expect(app.enabled(ipv6)).toBe(false)
    expect(app.enabled("id:site-dns")).toBe(false)
    await app.waitFor("text:changes "+(n+1))
    await app.press("id:"+commit)
    await app.waitUntil(()=>app.enabled(hosts) && !app.count("id:site-saving-ipv6"))
    expect(app.accessibility(ipv6)?.checked).toBe(n===0 ? "true" : "false")
  }
  await app.press(hosts)
  await app.waitFor("id:site-saving-writeHosts")
  await app.press("id:resolve")
  await app.waitUntil(()=>app.enabled(hosts) && !app.count(ipv6))
  await app.waitFor("text:changes 3")
  expect(app.accessibility(hosts)?.checked).toBe("false")
})

test("hosts failures, applied-but-unsaved settings and success keep separate messages without replay", async () => {
  for (const chinese of [false,true]) {
    const app = await open("./SiteToolbarProbe.tsx",{width:900,height:640,platform:chinese ? "windows" : "linux"})
    const hosts = "id:site-enable-hosts"
    await app.waitFor(hosts)
    if (chinese) await app.press("id:chinese")
    const cases = [
      ["socket","error","true",chinese ? "FlyEnv需要安装帮助程序" : "FlyEnv needs to install a helper program"],
      ["warning","warning","false",chinese ? "系统 hosts 已更新，但设置保存失败：Disk full" :
        "System hosts were updated, but saving the settings failed: Disk full"],
      ["resolve","success","true",chinese ? "操作成功" : "Success"],
    ]
    for (const [index,[action,tone,checked,message]] of cases.entries()) {
      await app.press(hosts)
      await app.waitFor("text:changes " + (index + 1))
      await app.press("id:" + action)
      await app.waitFor("id:message-" + tone)
      expect(app.texts().includes(message)).toBe(true)
      expect(app.accessibility(hosts)?.checked).toBe(checked)
      expect(app.enabled(hosts)).toBe(true)
      await app.press("id:message-close")
      await app.waitUntil(()=>!app.shows("id:message-" + tone))
    }
    expect(app.texts().includes("changes 3")).toBe(true)
  }
})
