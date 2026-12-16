const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const height = 800
  const tabs = ".main-block .shrink-0 button.cursor-pointer"
  const live = (theme, lang, flag, empty, rows) =>
    w.loadFile(path.join(root, "capture-build/index.html"), {
      query: {
        module: flag,
        rows: rows ? "1" : "0",
        theme,
        lang,
        elementPlusLocale: "flyenv",
        empty: empty ? "1" : "0",
      },
    })

  const shot = async (name, width, lang, theme) => {
    await wait(355)
    const boxes = await js(`[...document.querySelectorAll(
      '#container,.aside,.soft-index-panel,[role=tablist],[role=tab],.main-block,.main-block>div,.main-block>div>div,.main-block h2,.main-block p,.main-block button,.el-scrollbar,.el-scrollbar__wrap,.el-scrollbar__view,.el-message,.el-switch,.el-message-box,.el-message-box__message,.el-message-box button,.el-tag,.el-alert,.el-empty,.el-input,.space-y-3>div,.space-y-3 .font-semibold,.space-y-3 .select-none'
    )].filter(e=>e.getBoundingClientRect().width && getComputedStyle(e).visibility!=='hidden').map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect(),s=getComputedStyle(e)
      return {name:e.className.baseVal || e.className || e.localName,text:e.innerText?.trim().slice(0,84),
        x,y,width,height,fontFamily:s.fontFamily,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,
        clientWidth:e.clientWidth,scrollWidth:e.scrollWidth,disabled:e.disabled || undefined,opacity:s.opacity,gradient:s.backgroundImage!=="none" ? s.backgroundImage : undefined,active:e.getAttribute("aria-selected") ?? undefined}
    })`)
    const viewport = await js("[innerWidth,innerHeight,devicePixelRatio]")
    assert.deepEqual(viewport.slice(0, 2), [width, height])
    const png = (await w.webContents.capturePage()).toPNG()
    assert.equal(png.readUInt32BE(16), width * viewport[2])
    assert.equal(png.readUInt32BE(20), height * viewport[2])
    console.log("MARKET_LAYOUT " + JSON.stringify({ name, lang, theme, viewport, boxes }))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const windows = [
    [1200, "en", "light"],
    [900, "zh", "dark"],
  ]
  for (const [width, lang, theme] of windows) {
    w.setContentSize(width, height)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    const flag = "plugin-market",
      label = [lang, width, theme, flag].join("-")
    const take = (s) => shot(label + "-" + s, width, lang, theme)
    const shown = (s) =>
      "[...document.querySelectorAll(" +
      JSON.stringify(s) +
      ")].filter(e=>e.getBoundingClientRect().width && getComputedStyle(e).visibility!=='hidden')"
    const hit = (s, i = 0) => js(shown(s) + "[" + i + "].click()")
    const count = (s, n) => until(shown(s) + ".length===" + n)
    const consoleErrors = []
    const trace = e => { if (e.level === "error") consoleErrors.push(e.message) }
    w.webContents.on("console-message", trace)
    const refresh = ".main-block .shrink-0 .el-button"
    const actions = ".space-y-3 .el-button"
    const switches = ".space-y-3 .el-switch"
    const modal = ".el-message-box"
    const source = "https://example.invalid/plugins.json"
    const tab = async i => { await hit(tabs,i); await wait(60) }
    const mutationCount = () => js("probe.calls.filter(r=>['install','toggle','uninstall'].includes(r[0])).length")
    const decide = async ok => {
      await count(modal,1)
      await hit(".el-message-box__btns button",ok ? 1 : 0)
      await count(modal,0)
    }
    const gate = cmd => js("probe.hold="+JSON.stringify(cmd))
    const resume = async () => {
      await until("typeof probe.resume==='function'")
      await js("probe.resume()")
      await wait(50)
    }
    const fill = async value => {
      await js(`(() => {
        const input = document.querySelector('.main-block .el-input input')
        input.focus()
        input.value = ${JSON.stringify(value)}
        input.dispatchEvent(new Event("input",{bubbles:true}))
      })()`)
    }
    const error = async state => {
      await count(".el-message--error",1)
      await take(state)
      await count(".el-message",0)
    }
    const enter = () => js('document.querySelector(".main-block .el-input input").dispatchEvent(new KeyboardEvent("keyup",{code:"Enter",key:"Enter",bubbles:true}))')
    const scroll = pixels => js("document.querySelector('.el-scrollbar__wrap').scrollTop="+pixels)
    await live(theme,lang,flag,true,false)
    await count(tabs,3)
    await count("[role=tab]",6)
    await until("market.loading && typeof probe.resume==='function'")
    await take("loading")
    await resume()
    await until("!market.loading")
    await take("official-empty")
    await tab(1)
    await take("installed-empty")
    await tab(2)
    await count(".el-empty",2)
    await take("sources-empty")
    await tab(0)
    await js("probe.fail='market-list'")
    await hit(".el-scrollbar .el-button")
    await error("refresh-error")
    await js("probe.empty=false;probe.fail=''")
    await hit(refresh)
    await count(actions,4)
    await take("locked")
    await hit(actions)
    await count(modal,1)
    await take("license-confirm")
    await decide(false)
    assert.equal(await js("settings.tab"),"plugins")
    await hit(actions)
    await decide(true)
    await until("settings.tab==='licenses' && document.querySelectorAll('[role=tab]')[3].getAttribute('aria-selected')==='true'")
    assert.equal(await mutationCount(),0)
    await js("settings.isActive=true")
    await hit("[role=tab]",5)
    await until("settings.tab==='plugins' && !market.loading")
    await count(actions,4)
    await take("official")
    await hit(actions,3)
    assert.equal(await mutationCount(),0)
    await gate("install")
    await hit(actions,1)
    await until("market.busyById['local.clock']")
    await take("updating")
    await resume()
    await until("market.catalog[1].installed==='2.1.0' && probe.reloads===1")
    await take("updated")
    await js("probe.fail='install'")
    await hit(actions)
    await error("install-error")
    await js("probe.fail=''")
    await tab(1)
    await count(switches,2)
    await take("installed")
    await gate("toggle")
    await hit(switches)
    await until("market.busyById['local.clock']")
    await take("disabling")
    await resume()
    await until("!market.installed[0].enabled && probe.reloads===2")
    await take("disabled")
    await js("probe.reloadError=true")
    await hit(switches)
    await count(modal,1)
    await take("restart-confirm")
    await decide(false)
    await until("market.restartRequired && market.installed[0].enabled")
    await take("restart-required")
    await hit(switches,1)
    await decide(true)
    await until("probe.relaunch.length===1")
    await js("probe.reloadError=false")
    await hit(switches,1)
    await until("!market.restartRequired && !market.installed[1].enabled")
    await hit(actions)
    await count(modal,1)
    await take("uninstall-confirm")
    await decide(false)
    assert.equal(await js("market.installed.length"),2)
    await gate("uninstall")
    await hit(actions)
    await decide(true)
    await until("market.busyById['local.clock']")
    await take("uninstalling")
    await resume()
    await count(switches,1)
    await take("removed")
    await tab(2)
    await fill("   ")
    await enter()
    assert.equal(await js("probe.calls.some(r=>r[0]==='source-add')"),false)
    await fill("  "+source+"  ")
    await js("probe.fail='source-add'")
    await hit(".el-scrollbar .el-button--primary")
    await error("source-error")
    await js("probe.fail=''")
    await gate("source-add")
    await enter()
    await until("typeof probe.resume==='function'")
    await take("source-adding")
    await resume()
    await count(actions,2)
    await until("!document.querySelector('.el-input input').value")
    await take("sources")
    await scroll(9999)
    await take("third-party")
    await hit(actions)
    await count(modal,1)
    await take("trust-confirm")
    await decide(false)
    assert.equal(await js("market.acknowledgedSources.has('"+source+"')"),false)
    await hit(actions)
    await decide(true)
    await until("market.catalog[4].installed==='1.1.0' && probe.reloads===7")
    assert(await js("market.acknowledgedSources.has('"+source+"')"))
    await hit(actions,1)
    await until("market.catalog[5].installed==='1.0.2' && probe.reloads===8")
    await count(modal,0)
    await take("third-installed")
    await tab(1)
    await count(switches,3)
    await take("installed-mixed")
    await tab(2)
    await scroll(0)
    await gate("source-remove")
    await hit(".space-y-2 .el-button")
    await until("typeof probe.resume==='function'")
    await take("source-removing")
    await resume()
    await count(".el-empty",2)
    await until("probe.calls.length===probe.off")
    const record = await js("JSON.parse(JSON.stringify(probe))")
    assert.equal(record.reloads,8)
    assert.deepEqual(record.errors,[])
    assert.equal(consoleErrors.length,2)
    assert(consoleErrors.every(msg=>msg.includes("[Plugin] hot reload failed") && msg.includes("Preview hot sync failure")))
    record.expectedHotSyncErrors = consoleErrors.length
    console.log("MARKET_PASS "+label+" "+JSON.stringify(record))
    w.webContents.off("console-message",trace)
  }
}
