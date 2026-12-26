import { expect, open, test } from "nsh/test"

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
