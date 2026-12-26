import { expect, open, test } from "nsh/test"

for (const family of ["mysql", "maria"] as const) {
  test(family + " registers once, only observes network state and preserves instance binding", async () => {
    const app = await open("./SiteAdminProbe.tsx", {width:1000,height:720,platform:"macos"})
    const click = async (id:string) => {
      await app.waitUntil(() => app.count("id:"+id) > 0 && app.enabled("id:"+id))
      await app.press("id:"+id)
    }
    const calls = async (expected: string) => {
      await app.waitFor("text:calls "+expected)
      expect(app.texts().filter(t=>t.startsWith("calls ")).join("")).toBe("calls "+expected)
    }
    const mysql = family === "mysql"
    const start = (id:string) => click(family+"-"+id)
    const enrolled = "sites,adminSiteInstall,siteCertificateAuthority,saveSite,siteDnsStatus"
    const bind = "sites,adminSiteStatus,bindAdminSite"
    const initial = mysql ? "closed" : "healthy"
    await start(initial)
    await app.waitFor("id:mysql-admin-dialog")
    expect(app.texts().some(t=>t.includes(mysql ? "according to your site settings" : "按站点设置同步"))).toBe(true)
    await click("mysql-admin-cancel")
    await app.waitUntil(()=>!app.count("id:mysql-admin-dialog"))
    await calls("sites")
    await start("existing")
    await calls(bind)
    for (const mode of mysql ? [initial,"conflict","unknown"] : [initial,"hosts","web"]) {
      await start(mode)
      await click("mysql-admin-confirm")
      if (mode === "web") {
        await app.waitUntil(()=>app.texts().some(s=>s.includes("Web apply failed") && s.includes("站点已保存")))
        await calls(enrolled)
      } else {
        await app.waitFor("text:100%")
        await calls(enrolled+",sites")
        expect(app.count("id:mysql-site-warning")).toBe(mode===initial ? 0 : 1)
        if (mode !== initial) {
          const detail = mysql ? (mode==="unknown" ? "Could not check" : "finish syncing") : "站点已保存"
          expect(app.texts().some(t=>t.includes(detail))).toBe(true)
        }
        await click("mysql-admin-confirm")
        await calls(enrolled+","+bind)
      }
      expect(app.texts().some(s=>s.includes("sensitive detail") || s.includes("private path"))).toBe(false)
      await start("again")
      await calls(bind)
    }
  })
}
