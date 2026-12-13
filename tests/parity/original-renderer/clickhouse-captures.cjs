const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const selectors = ".module-config .el-card__header .el-radio-button"
  const chui = ".service-table" // Only present in the Service tab.
  const button = ".main-block .card-header .left button.button"
  const click = (selector, index = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const labels = selector => js(
    "[...document.querySelectorAll(" + JSON.stringify(selector) + ")].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())")
  const model = value => until("visibleEditorValues().some(text => text.includes(" + JSON.stringify(value) + "))")
  const shot = async (name, width, lang, theme) => {
    await wait(350)
    const boxes = await js(`[...document.querySelectorAll(
      '#container,.aside,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,th,.el-table__row,.el-table__empty-text,.el-table-v2__header-cell,.el-table-v2__row,.monaco-editor,.minimap,.host-vhost .tool,.el-card__footer button,.el-message'
    )].filter(e=>e.offsetWidth && getComputedStyle(e).visibility!=='hidden').map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect(), s=getComputedStyle(e)
      return {name:e.className.baseVal || e.className || e.localName,text:e.innerText?.trim().slice(0,72),x,y,width,height,
        fontFamily:s.fontFamily,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,
        clientWidth:e.clientWidth,scrollWidth:e.scrollWidth,disabled:e.disabled || undefined}
    })`)
    const viewport = await js("[innerWidth,innerHeight,devicePixelRatio]")
    const png = (await w.webContents.capturePage()).toPNG()
    assert.equal(png.readUInt32BE(16), width * viewport[2])
    assert.equal(png.readUInt32BE(20), 800 * viewport[2])
    console.log("CLICKHOUSE_LAYOUT " + JSON.stringify({ name, lang, theme, viewport, boxes }))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }

  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    const capture = name => shot(lang + "-clickhouse-" + name, width, lang, theme)
    w.setContentSize(width, 800)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    await w.loadFile(path.join(root, "capture-build/index.html"), { query: { module: "clickhouse", lang, theme, elementPlusLocale: "flyenv" } })
    await until("document.querySelectorAll('.el-table__row').length===2")
    assert.deepEqual(await js("[innerWidth,innerHeight]"), [width, 800])
    assert.equal(await js("document.querySelector('.aside').classList.contains('fold')"), width < 960)
    assert.deepEqual(await labels(tabs), lang === "en" ? ["Service", "Version", "Configuration", "Log"]
      : ["服务", "版本管理", "配置文件", "日志"])
    assert.equal((await labels("th")).length, 7)
    assert.equal(await js("document.querySelectorAll(" + JSON.stringify(button) + ").length"), 0)
    await capture("service-stopped")

    // The Vue service menu changes only the in-memory fixture. The CH-UI button is unmodified Vue.
    await click(".el-table__row:first-child button.status.start")
    assert.deepEqual(await js("clickhouseProbe.serviceActions"), [["26.11.19.9", "start"]])
    await until("document.querySelector(" + JSON.stringify(button) + ")")
    assert.equal(await js("getComputedStyle(document.querySelector(" + JSON.stringify(button) + ")).color"), "rgb(1, 204, 116)")
    await capture("service-running")
    await click(button)
    await js("clickhouseProbe.replyCHUI(200)")
    await until("document.querySelector(" + JSON.stringify(button + " .is-loading") + ")")
    assert.ok(await js("document.querySelector(" + JSON.stringify(button) + ").disabled"))
    await capture("service-chui-opening")
    await click(button)
    assert.deepEqual(await js("clickhouseProbe.requests.map(x=>x.method)"), ["openCHUI"])
    assert.deepEqual(await js("clickhouseProbe.opens"), [])
    await click(tabs, 1)
    await until("document.querySelector('.el-table-v2__row')")
    assert.deepEqual(await labels(".version-manager .el-radio-button"), ["Static"])
    assert.equal(await js("document.querySelectorAll('.el-table-v2__row').length"), 5)
    assert.deepEqual(await js("clickhouseProbe.catalogs"), [])
    await capture("version-static")
    await click(".version-manager .card-header > button")
    await until("document.querySelectorAll('.el-table-v2__row').length===5")
    assert.deepEqual(await js("clickhouseProbe.catalogs"), ["static"])
    await click(".version-manager .card-header .left button")
    assert.deepEqual(await js("clickhouseProbe.opens"), ["https://github.com/ClickHouse/ClickHouse/releases"])
    await click(tabs, 0)
    await until("document.querySelector(" + JSON.stringify(chui) + ") && document.querySelector(" + JSON.stringify(button + " .is-loading") + ")")
    await js("clickhouseProbe.replyCHUI(0)")
    await until("!document.querySelector(" + JSON.stringify(button) + ").disabled")
    assert.deepEqual(await js("clickhouseProbe.opens"), [
      "https://github.com/ClickHouse/ClickHouse/releases", "http://127.0.0.1:3488",
    ])
    await click(button)
    await js("clickhouseProbe.replyCHUI(1)")
    await until("document.querySelector('.el-message')?.innerText.includes('CH-UI visual fixture failure')")
    await capture("service-chui-error")
    assert.ok(await js("!document.querySelector(" + JSON.stringify(button) + ").disabled"))
    assert.equal(await js("clickhouseProbe.opens.length"), 2)
    await click(".el-message__closeBtn")
    await until("!document.querySelector('.el-message')")

    await click(tabs, 2)
    await model("<listen_host>127.0.0.1</listen_host>")
    assert.deepEqual(await labels(selectors), ["config.xml", "users.xml"])
    assert.equal(await js("clickhouseProbe.requests.at(-1).method"), "initConfig")
    assert.ok(await js("clickhouseProbe.fileChecks.some(p=>p.endsWith('/config.xml.default'))"))
    await capture("config-xml")
    await click(selectors, 1)
    await model("<profiles>")
    assert.ok(await js("clickhouseProbe.fileChecks.some(p=>p.endsWith('/users.xml.default'))"))
    assert.ok(await js("!visibleEditorValues().some(v=>v.includes('<listen_host>'))"))
    await capture("users-xml")

    await click(tabs, 3)
    const logNames = ["server", "error", "start-out", "start-error", "ch-ui-start-out", "ch-ui-start-error"]
    const logFiles = ["log/server.log", "log/server.err.log", "log/server.start.out.log", "log/server.start.err.log",
      "ch-ui/log/ch-ui.start.out.log", "ch-ui/log/ch-ui.start.err.log"]
    const logValues = ["ClickHouse visual fixture", "", "processed configuration", "fixture stderr",
      "CH-UI visual fixture", lang === "en" ? "No Logs" : "当前无日志"]
    await model(logValues[0])
    assert.deepEqual(await labels(selectors), logNames)
    for (let index = 0; index < logNames.length; index++) {
      if (index) await click(selectors, index)
      await until("clickhouseProbe.fileChecks.some(p=>p.endsWith(" + JSON.stringify(logFiles[index]) + "))")
      if (index === 1)
        await until("visibleEditorValues().length===1 && visibleEditorValues()[0]===''")
      else
        await model(logValues[index])
      assert.equal(await js("document.querySelector(" + JSON.stringify(selectors + ".is-active") + ").innerText.trim()"), logNames[index])
      if (index < 5)
        assert.ok(await js("clickhouseProbe.fileReads.some(p=>p.endsWith(" + JSON.stringify(logFiles[index]) + "))"))
      else
        assert.ok(await js("!clickhouseProbe.fileReads.some(p=>p.endsWith(" + JSON.stringify(logFiles[index]) + "))"))
      await capture("log-" + logNames[index])
    }
    assert.deepEqual(await js("clickhouseProbe.requests.map(x=>x.method)"), ["openCHUI", "openCHUI", "initConfig"])
    assert.equal(await js("clickhouseProbe.closed.length"), 3)
    console.log("CLICKHOUSE_REQUESTS " + await js("JSON.stringify(clickhouseProbe)"))
    await w.loadFile(path.join(root, "capture-build/index.html"), { query: { module: "clickhouse", lang, theme, elementPlusLocale: "flyenv", empty: "1" } })
    await until("document.querySelectorAll('.el-table-v2__row').length===5")
    assert.deepEqual(await labels(".soft-index-panel>.el-radio-group .is-active"), [lang === "en" ? "Version" : "版本管理"])
    assert.deepEqual(await labels(".version-manager .el-radio-button"), ["Static"])
    await capture("no-installation-default")
    await click(tabs, 0)
    await until("document.querySelector('.el-table__empty-text')")
    assert.deepEqual(await labels(".el-table__empty-text"), [lang === "en" ? "No Data" : "暂无数据"])
    assert.equal(await js("document.querySelectorAll('.el-table__row').length"), 0)
    assert.equal((await labels("th")).length, 7)
    assert.equal(await js("document.querySelectorAll(" + JSON.stringify(button) + ").length"), 0)
    assert.deepEqual(await js("clickhouseProbe.requests"), [])
    await capture("no-installation-service")
  }
}
