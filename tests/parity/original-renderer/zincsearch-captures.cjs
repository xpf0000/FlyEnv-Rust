const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const sharedWidths = process.env.FLYENV_CAPTURE_MODE === "shared-widths"
  const height = sharedWidths ? 600 : 800
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const web = ".main-block .card-header .left button.button"
  const click = (selector, index = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const labels = selector =>
    js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())")
  const model = value => until("visibleEditorValues().some(t=>t.includes(" + JSON.stringify(value) + "))")
  const visible = selector => "document.querySelector(" + JSON.stringify(selector) + ")?.offsetWidth"
  const open = target => until("zincsearchProbe.opens.at(-1)===" + JSON.stringify(target))
  const live = (theme, lang, empty) => w.loadFile(path.join(root, "capture-build/index.html"), {
    query: { module: "zincsearch", theme, lang, elementPlusLocale: "flyenv", empty: empty ? "1" : "0" },
  })

  const shot = async (name, width, lang, theme) => {
    await wait(330)
    const boxes = await js(`[...document.querySelectorAll(
      '#container,.aside,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,th,.el-table__row,.el-table__empty-text,.el-table-v2__header-cell,.el-table-v2__row,.monaco-editor,.minimap,.tool,.el-card__footer button,.el-message'
    )].filter(e=>e.offsetWidth && getComputedStyle(e).visibility!=='hidden').map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect(),s=getComputedStyle(e)
      return {name:e.className.baseVal || e.className || e.localName,text:e.innerText?.trim().slice(0,84),
        x,y,width,height,fontFamily:s.fontFamily,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,
        clientWidth:e.clientWidth,scrollWidth:e.scrollWidth,disabled:e.disabled || undefined}
    })`)
    const viewport = await js("[innerWidth,innerHeight,devicePixelRatio]")
    assert.deepEqual(viewport.slice(0,2), [width, height])
    const png = (await w.webContents.capturePage()).toPNG()
    assert.equal(png.readUInt32BE(16), width * viewport[2])
    assert.equal(png.readUInt32BE(20), height * viewport[2])
    console.log("ZINCSEARCH_LAYOUT " + JSON.stringify({name, lang, theme, viewport, boxes}))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const windows = sharedWidths
    ? [[800, "en", "light"], [960, "en", "light"], [960, "zh", "dark"]]
    : [[1200, "en", "light"], [900, "zh", "dark"]]
  for (const [width, lang, theme] of windows) {
    w.setContentSize(width, height)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    const label = sharedWidths ? width + "-" + lang : lang
    const take = name => shot(label + "-zincsearch-" + name, width, lang, theme)
    const tabNames = lang === "en" ? ["Service", "Version", "Configuration", "Log", "Error Log"]
      : ["服务", "版本管理", "配置文件", "日志", "错误日志"]
    const fileTools = ".module-config .el-card__footer button"

    await live(theme, lang, false)
    const expectedRows = sharedWidths ? 1 : 2
    await until("document.querySelectorAll('.el-table__row').length===" + expectedRows)
    assert.deepEqual(await labels(tabs), tabNames)
    assert.equal(await js("document.querySelector('.aside').classList.contains('fold')"), width < 960)
    assert.equal((await labels("th")).length, 7)
    assert.ok(!await js(visible(web)))
    if (sharedWidths) {
      await take("service")
      await click(tabs, 1)
      await until("document.querySelectorAll('.el-table-v2__row').length===5")
      await take("static")
      continue
    }
    await take("service-stopped")

    await click(".el-table__row:first-child button.status.start")
    await until(visible(web))
    assert.ok(await js(visible(".el-table__row:first-child button.status.running")))
    assert.ok(await js(visible(".el-table__row:first-child button.status.refresh")))
    assert.deepEqual(await js("zincsearchProbe.serviceActions"), [["1.0.0", "start"]])
    assert.equal(await js("getComputedStyle(document.querySelector(" + JSON.stringify(web) + ")).color"), "rgb(1, 204, 116)")
    await take("service-running")
    await click(web)
    await open("http://127.0.0.1:4080/")
    await js("zincsearchProbe.setAddress('0.0.0.0', 4198)")
    await click(web)
    await open("http://127.0.0.1:4198/")
    await js("zincsearchProbe.setAddress('::', 4199)")
    await click(web)
    await open("http://127.0.0.1:4199/")
    await js("zincsearchProbe.setAddress('127.0.0.2', 4200)")
    await click(web)
    await open("http://127.0.0.2:4200/")
    assert.deepEqual(await js("zincsearchProbe.requests"), [])
    await js("zincsearchProbe.removeConfig()")

    await click(tabs, 1)
    await until("document.querySelectorAll('.el-table-v2__row').length===5")
    assert.deepEqual(await labels(".version-manager .el-radio-button"), ["Static"])
    await take("version-static")
    await click(".version-manager .card-header .left button")
    await open("https://github.com/zincsearch/zincsearch/releases")
    await click(".version-manager .card-header > button")
    await until("zincsearchProbe.catalogs.length===1")
    assert.deepEqual(await js("zincsearchProbe.catalogs"), ["static"])

    await click(tabs, 2)
    await model("ZINC_SERVER_PORT=4080")
    assert.deepEqual(await js("zincsearchProbe.requests.map(r => r.method)"), ["initConfig"])
    assert.equal(await js("zincsearchProbe.closed.length"), 1)
    assert.ok(await js("zincsearchProbe.fileChecks.some(p=>p.endsWith('/zincsearch.env.default'))"))
    await take("config")

    await click(tabs, 3)
    await model("ZincSearch visual fixture")
    assert.ok(await js("zincsearchProbe.fileReads.some(p=>p.endsWith('/zincsearch-1.0.0-start-out.log'))"))
    await until("[...document.querySelectorAll(" + JSON.stringify(fileTools) + ")].length===3")
    assert.deepEqual(await js("[...document.querySelectorAll(" + JSON.stringify(fileTools) + ")].map(b=>b.disabled)"),
      [false, false, false])
    await take("log")

    await click(tabs, 4)
    await model(lang === "en" ? "No Logs" : "当前无日志")
    assert.ok(await js("zincsearchProbe.fileChecks.some(p=>p.endsWith('/zincsearch-1.0.0-start-error.log'))"))
    assert.ok(await js("!zincsearchProbe.fileReads.some(p=>p.endsWith('/zincsearch-1.0.0-start-error.log'))"))
    assert.deepEqual(await js("[...document.querySelectorAll(" + JSON.stringify(fileTools) + ")].map(b=>b.disabled)"),
      [true, true, true])
    assert.deepEqual(await labels(".module-config .el-card__header .el-radio-button"), [])
    await take("error-log")
    console.log("ZINCSEARCH_REQUESTS " + await js("JSON.stringify(zincsearchProbe)"))

    await live(theme, lang, true)
    await until("document.querySelectorAll('.el-table-v2__row').length===5")
    assert.deepEqual(await labels(tabs + ".is-active"), [tabNames[1]])
    assert.deepEqual(await labels(".version-manager .el-radio-button"), ["Static"])
    await take("no-installation-default")
    await click(tabs, 0)
    await until(visible(".el-table__empty-text"))
    assert.deepEqual(await labels(".el-table__empty-text"), [lang === "en" ? "No Data" : "暂无数据"])
    assert.equal((await labels("th")).length, 7)
    assert.ok(!await js(visible(web)))
    await take("no-installation-service")
    await click(tabs, 2)
    await model("ZINC_SERVER_PORT=4080")
    await take("no-installation-config")
    assert.deepEqual(await js("zincsearchProbe.requests.map(r=>r.method)"), ["initConfig"])
    await click(tabs, 4)
    await model(lang === "en" ? "No Logs" : "当前无日志")
    await take("no-installation-error-log")
    console.log("ZINCSEARCH_REQUESTS " + await js("JSON.stringify(zincsearchProbe)"))
  }
}
