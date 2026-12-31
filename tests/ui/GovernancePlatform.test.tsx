import { expect, open, test } from "nsh/test"

const programs = [
  ["consul", "consul", "Consul"], ["etcd", "etcd", "etcd"], ["rnacos", "rnacos", "R-Nacos"],
  ["temporal", "temporal-server", "Temporal"], ["temporal-cli", "temporal", "Temporal CLI"],
]
for (const os of ["windows", "linux"] as const) {
  test("service governance platform registration, version sources and menu on " + os, async () => {
    const app = await open("./GovernancePlatformProbe.tsx", { platform: os, width: 1200, height: 800 })
    let loads = 0
    for (const [name, exe, label] of programs) {
      const win = os === "windows"
      const bin = win ? "\\\\?\\C:\\FlyEnv Data\\app\\" + name + "\\1.2.3\\" + exe + ".exe" :
        "/srv/FlyEnv/app/" + name + "/1.2.3/" + exe
      const suffix = encodeURIComponent(bin)
      await app.press("id:show-" + name)
      await app.waitFor("id:opened-" + name)
      await app.waitFor("id:details-" + suffix)
      await app.hover("id:details-" + suffix)
      await app.waitFor("id:command-alias-" + suffix)
      expect(app.count("id:command-path-" + suffix)).toBe(1)
      expect(app.count("id:delete-version-" + suffix)).toBe(win ? 1 : 0)
      if (win) {
        await app.press("id:delete-version-" + suffix)
        await app.waitFor("id:version-delete-force")
        expect(app.count("text:windows loads " + loads + " removals 0 unexpected none")).toBe(1)
        await app.press("id:version-delete-cancel")
      } else {
        await app.hover("id:tab-versions")
        await app.wait(280)
      }
      await app.press("id:tab-versions")
      await app.waitFor("id:copy-package-1.2.3")
      expect(app.count("id:tab-brew")).toBe(!win && !name.startsWith("temporal") ? 1 : 0)
      expect(app.count("id:tab-port")).toBe(0)
      expect(app.count("id:tab-static")).toBe(win ? 0 : 1)
      expect(app.count("id:catalog-homepage")).toBe(win ? 1 : 0)
      if (win) expect(app.count("text:" + label)).toBe(1)
      await app.waitFor("text:" + os + " loads " + (++loads) + " removals 0 unexpected none")
    }
    if (os === "windows") {
      await app.press("id:package-1.2.3")
      await app.waitFor("id:version-delete-force")
      await app.press("id:version-delete-force")
      await app.paste("id:version-delete-input", {text:"Force Delete"})
      await app.waitUntil(() => app.enabled("id:version-delete-confirm"))
      await app.press("id:version-delete-confirm")
      await app.waitFor("text:windows loads 6 removals 1 unexpected none")
      expect(app.accessibility("id:package-1.2.3")?.label?.startsWith("Install ")).toBe(true)
    }
  })
}
