import { expect, open, test } from "nsh/test"

for (const platform of ["windows", "linux", "macos"] as const) {
  test(platform + " General selects the platform controls, initial tray and committed proxy", async () => {
    const app = await open("./GeneralPlatformsProbe.tsx", { platform, width: 1200, height: 800, clipboard: "unrelated" })
    await app.waitFor("id:settings-language")
    expect(app.count("id:settings-brew")).toBe(platform === "macos" ? 1 : 0)
    expect(app.count("id:settings-macports")).toBe(platform === "macos" ? 1 : 0)
    expect(app.count("id:settings-legacy-preferences")).toBe(0)
    expect(app.count("id:legacy-versions")).toBe(0)
    await app.press("id:settings-proxy-copy")
    expect(app.clipboard()).toBe('export http_proxy="http://proxy.invalid:8080"')
    await app.scroll("id:setup-base-scroll", 1000)
    await app.wait(500)
    expect(app.shows("id:auto-start-service")).toBe(true)
    expect(app.shows("id:auto-launch")).toBe(true)
    expect(app.shows("id:helper-settings")).toBe(platform !== "windows")
    expect(app.shows("id:helper-windows-settings")).toBe(platform === "windows")
    for (const choice of ["modern", "classic"]) {
      const selected = choice === (platform === "linux" ? "classic" : "modern")
      expect(String(app.accessibility("id:settings-tray-" + choice)?.checked)).toBe(String(selected))
    }
  })
}
