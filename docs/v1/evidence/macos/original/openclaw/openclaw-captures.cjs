const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const height = 800
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const click = (selector, index = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const model = (value) =>
    until("visibleEditorValues().some(t=>t.includes(" + JSON.stringify(value) + "))")
  const visible = (selector) =>
    "document.querySelector(" + JSON.stringify(selector) + ")?.getBoundingClientRect().width"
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
      '#container,.aside,.aside .icon-block,.aside .icon-block svg,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,.monaco-editor,.minimap,.tool,.el-card__footer button,.el-message,.el-form-item,.el-switch,.command-btn,.el-collapse-item__header,.app-html-block,.el-form-item__label,.el-button,.xterm'
    )].filter(e=>e.getBoundingClientRect().width && getComputedStyle(e).visibility!=='hidden').map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect(),s=getComputedStyle(e)
      return {name:e.className.baseVal || e.className || e.localName,text:e.innerText?.trim().slice(0,84),
        x,y,width,height,fontFamily:s.fontFamily,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,
        clientWidth:e.clientWidth,scrollWidth:e.scrollWidth,disabled:e.disabled || undefined}
    })`)
    const viewport = await js("[innerWidth,innerHeight,devicePixelRatio]")
    assert.deepEqual(viewport.slice(0, 2), [width, height])
    const png = (await w.webContents.capturePage()).toPNG()
    assert.equal(png.readUInt32BE(16), width * viewport[2])
    assert.equal(png.readUInt32BE(20), height * viewport[2])
    console.log("OpenClaw_LAYOUT " + JSON.stringify({ name, lang, theme, viewport, boxes }))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const windows = [
    [1200, "en", "light"],
    [900, "zh", "dark"],
  ]
  for (const [width, lang, theme] of windows) {
    w.setContentSize(width, height)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    const flag = "openclaw",
      label = [lang, width, theme, flag].join("-")
    const take = (s) => shot(label + "-" + s, width, lang, theme)
    const shown = (s) =>
      "[...document.querySelectorAll(" +
      JSON.stringify(s) +
      ")].filter(e=>e.getBoundingClientRect().width && getComputedStyle(e).visibility!=='hidden')"
    const hit = (s, i = 0) => js(shown(s) + "[" + i + "].click()")
    const count = (s, n) => until(shown(s) + ".length===" + n)
    const task = async (name, footer) => {
      await count(".xterm", 1)
      await until("typeof openclawProbe.finish==='function'")
      await take(name)
      await js("openclawProbe.finish(); delete openclawProbe.finish")
      await count(footer + ".el-button--primary", 1)
      await take(name + "-done")
      await hit(footer)
      await count(".xterm", 0)
    }
    const consoleErrors = []
    const trace = (e) => { if (e.level === "error") consoleErrors.push(e.message) }
    w.webContents.on("console-message", trace)
    await live(theme, lang, flag, true, false)
    await until(visible(".app-html-block"))
    await count(tabs, 2)
    await take("missing")
    await js("openclawProbe.hold='checkInstalled'")
    await hit(".card-header > button")
    await count(".refresh-icon.fa-spin", 1)
    await take("loading")
    await js("openclawProbe.resume()")
    await until(visible(".app-html-block"))
    const footer = ".el-card__footer button"
    await hit(".card-header .left button")
    await hit(".el-card__body button")
    await js("openclawProbe.installed=true")
    await task("install", footer)
    await until(visible(".app-html-block"))
    await take("gateway-missing")
    await hit(".el-card__body button")
    await js("openclawProbe.gateway=true")
    await task("gateway-install", footer)
    await until(visible(".command-btn"))
    await take("installed")
    const headers = ".el-collapse-item__header"
    await count(headers, 14)
    await hit(headers)
    await take("collapsed")
    const catalog = ["basic", "gateway", "browser", "nodes", "skills", "sessions", "plugins"]
    const commands = new Set()
    for (const [pair, name] of catalog.entries()) {
      const i = pair * 2
      await hit(headers, i)
      await hit(headers, i + 1)
      await wait(390)
      await js(shown(headers) + "[" + i + "].scrollIntoView({block:'start',inline:'nearest'})")
      await take("commands-" + name)
      const entries = await js(shown(".command-btn") + ".map(e=>e.innerText.trim())")
      for (const label of entries) commands.add(label)
      await hit(headers, i)
      await hit(headers, i + 1)
      await wait(330)
    }
    assert.equal(commands.size, 119)
    const execute = (label) =>
      js(shown(".command-btn") + ".find(e=>e.innerText.trim()===" + JSON.stringify(label) + ").click()")
    await hit(headers, 0)
    await hit(headers, 1)
    await js(shown(headers) + "[0].scrollIntoView({block:'start',inline:'nearest'})")
    await wait(380)
    await execute("openclaw config get")
    await count(".xterm", 1)
    await until("openclawProbe.commands.some(s=>s==='openclaw config get ')")
    await take("command-input")
    await hit(footer)
    await count(".xterm", 0)
    await execute("openclaw help")
    await task("command", footer)
    await hit(headers, 2)
    await wait(390)
    await execute("openclaw gateway install")
    await task("command-install", footer)
    const buttons = ".el-form-item__content > button"
    await hit(headers, 11)
    await wait(390)
    await execute("openclaw update")
    await task("update", footer)
    const gateway = () => hit(buttons, 1)
    await js("openclawProbe.hold='startGateway';delete openclawProbe.resume")
    await gateway()
    await until("typeof openclawProbe.resume==='function'")
    await take("starting")
    await js("openclawProbe.resume()")
    await count(".aside .icon-block.run", 1)
    await count(".card-header .left button", 2)
    await take("running")
    await hit(".card-header .left button", 1)
    await js("openclawProbe.noDashboard=true")
    await click(".card-header > button")
    await count(".card-header .left button", 1)
    await take("running-no-dashboard")
    await js("openclawProbe.hold='stopGateway';delete openclawProbe.resume")
    await gateway()
    await until("typeof openclawProbe.resume==='function'")
    await take("stopping")
    await js("openclawProbe.resume()")
    await count(".aside .icon-block.run", 0)
    await js("openclawProbe.failGateway=true")
    await gateway()
    await count(".el-message--error", 1)
    await take("gateway-error")
    await count(".el-message", 0)
    await hit(tabs, 1)
    await model("18789")
    await take("config")
    await hit(tabs, 0)
    await js("openclawProbe.failGateway=false;openclawProbe.noDashboard=false")
    await click(".card-header > button")
    await gateway()
    await count(".aside .icon-block.run", 1)
    if (lang === "en") await hit(".aside .el-switch")
    else await gateway()
    await count(".aside .icon-block.run", 0)
    // On this pin Vue unwraps the template ref before the version-row update starts.
    await hit(buttons, 0)
    await count(footer, 1)
    await take("update-ref-error")
    await count(".xterm", 0)
    w.webContents.off("console-message", trace)
    assert.deepEqual(consoleErrors, ["TypeError: Cannot read properties of undefined (reading 'value')"])
    const record = await js("JSON.parse(JSON.stringify(openclawProbe))")
    record.updateErrors = consoleErrors
    assert.deepEqual(record.errors, [])
    console.log("OpenClaw_PASS " + label + " " + JSON.stringify(record))
  }
}
