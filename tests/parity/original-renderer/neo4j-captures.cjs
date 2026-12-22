const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const selectors = ".module-config .el-card__header .el-radio-button"
  const browser = ".main-block .card-header .left button.button"
  const row = ".el-table__body .el-table__row"
  const select = row + " .el-select__wrapper"
  const options = ".el-select-dropdown__item"
  const first = row + ":first-child"
  const repeat = (selector, i = 0) => "document.querySelectorAll(" + JSON.stringify(selector) + ")[" + i + "]"
  const click = (selector, index) => js(repeat(selector, index) + ".click()")
  const labels = selector => js(
    "[...document.querySelectorAll(" + JSON.stringify(selector) + ")].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())")
  const model = value => until("visibleEditorValues().some(text => text.includes(" + JSON.stringify(value) + "))")
  const load = (lang, theme, mode = {}) =>
    w.loadFile(path.join(root, "capture-build/index.html"), { query: { module: "neo4j", lang, theme, elementPlusLocale: "flyenv", ...mode } })

  const shot = async (name, width, lang, theme) => {
    await wait(350)
    const boxes = await js(`[...document.querySelectorAll(
      '#container,.aside,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,th,.el-table__row,.el-table__empty-text,.el-table-v2__header-cell,.el-table-v2__row,.el-select__wrapper,.el-select-dropdown__item,.monaco-editor,.minimap,.el-card__footer .tool,.el-card__footer button,.el-message'
    )].filter(e=>e.offsetWidth && getComputedStyle(e).visibility!=='hidden').map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect(), s=getComputedStyle(e)
      return {name:e.className.baseVal || e.className || e.localName,text:e.innerText?.trim().slice(0,90),x,y,width,height,
        fontFamily:s.fontFamily,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,
        clientWidth:e.clientWidth,scrollWidth:e.scrollWidth,disabled:e.disabled || undefined}
    })`)
    const viewport = await js("[innerWidth,innerHeight,devicePixelRatio]")
    assert.deepEqual(viewport.slice(0, 2), [width, 800])
    const png = (await w.webContents.capturePage()).toPNG()
    assert.equal(png.readUInt32BE(16), width * viewport[2])
    assert.equal(png.readUInt32BE(20), 800 * viewport[2])
    console.log("NEO4J_LAYOUT " + JSON.stringify({ name, lang, theme, viewport, boxes }))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const widths = process.env.FLYENV_CAPTURE_MODE === "service-widths"
  const cases = widths ? [800, 959, 960, 1440].map(w => [w, "en", "light"]) :
    [[1200, "en", "light"], [900, "zh", "dark"]]
  for (const [width, lang, theme] of cases) {
    const capture = name => shot(lang + "-neo4j-" + name, width, lang, theme)
    w.setContentSize(width, 800)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    await load(lang, theme)
    await until("document.querySelectorAll('.el-table__row').length===3 && neo4jProbe.storageWrites.length===1")
    assert.equal(await js("document.querySelector('.aside').classList.contains('fold')"), width < 960)
    assert.deepEqual(await labels(tabs), lang === "en" ? ["Service", "Version", "Configuration", "Log"]
      : ["服务", "版本管理", "配置文件", "日志"])
    const headings = await labels("th")
    assert.equal(headings.length, 8)
    assert.equal(headings[3], "Java")
    assert.equal(await js("document.querySelectorAll('th')[3].getBoundingClientRect().width"), 160)
    assert.ok(await js(repeat(select) + ".closest('.el-select').classList.contains('w-[140px]')"))
    assert.equal(await js(repeat(select) + ".getBoundingClientRect().width"), 134)
    assert.ok(await js(repeat(first) + ".innerText.includes('Java 21')"))
    assert.ok(await js("document.querySelector('.el-table__row:last-child').innerText.includes('Unsupported Neo4j version')"))
    assert.equal(await js("document.querySelectorAll(" + JSON.stringify(browser) + ").length"), 0)
    if (widths) {
      await capture("service-" + width)
      continue
    }
    await capture("service-stopped")

    await click(select)
    await until("document.querySelector('.el-select-dropdown__item')?.offsetWidth > 0")
    const choices = await labels(options)
    assert.deepEqual(choices.map(option => option.match(/^Java \d+/)[0]), ["Java 25", "Java 21", "Java 21"])
    assert.match(choices[1], /21\.0\.8/)
    assert.match(choices[2], /21\.0\.6/)
    await capture("java-dropdown")
    await click(options)
    await until("neo4jProbe.storageWrites.length===2 && " + repeat(first) + ".innerText.includes('Java 25')")
    const writes = await js("neo4jProbe.storageWrites")
    assert.equal(writes[1].key, "flyenv-neo4j-java-bindings")
    assert.equal(Object.values(writes[1].bindings).find(entry => entry.javaMajor === 25).javaHome,
      "/visual/java/25.0.1.jdk/Contents/Home")

    await click(first + " button.status.start")
    await until("neo4jProbe.actions[0]?.parameters")
    assert.equal(await js("neo4jProbe.actions[0].parameters[0].javaHome"), "/visual/java/25.0.1.jdk/Contents/Home")
    assert.match(await js("neo4jProbe.actions[0].parameters[0].neo4jInstanceDir"), /\/instances\/[0-9a-f]{16}$/)
    assert.ok(await js(repeat(select) + ".classList.contains('is-disabled')"))
    await capture("service-starting")
    await js("neo4jProbe.ready()")
    await until(repeat(browser))
    assert.equal(await js("getComputedStyle(" + repeat(browser) + ").color"), "rgb(1, 204, 116)")
    assert.ok(await js(repeat(select) + ".classList.contains('is-disabled')"))
    await capture("service-running")
    await click(browser)
    await js("neo4jProbe.replyPort(200)")
    await until("document.querySelector(" + JSON.stringify(browser + " .is-loading") + ")")
    assert.ok(await js(repeat(browser) + ".disabled"))
    assert.equal(await js("neo4jProbe.opens.length"), 0)
    await capture("browser-opening")

    await click(tabs, 1)
    await until("document.querySelectorAll('.el-table-v2__row').length===4")
    assert.deepEqual(await labels(".version-manager .el-radio-button"), ["Static"])
    await capture("version-static")
    await click(".version-manager .card-header > button")
    await until("neo4jProbe.catalogs.length===1")
    assert.deepEqual(await js("neo4jProbe.catalogs"), ["static"])
    await click(".version-manager .card-header .left button")
    assert.deepEqual(await js("neo4jProbe.opens"), ["https://neo4j.com/deployment-center/"])

    await click(tabs, 0)
    await until(repeat(browser) + "?.disabled")
    await js("neo4jProbe.replyPort(0, 17474)")
    await until(repeat(browser) + " && !" + repeat(browser) + ".disabled")
    assert.deepEqual(await js("neo4jProbe.opens"),
      ["https://neo4j.com/deployment-center/", "http://127.0.0.1:17474"])
    assert.ok(await js("neo4jProbe.requests[0].method === 'portinfo' && neo4jProbe.requests[0].sensitive"))

    await click(tabs, 2)
    await model("server.http.listen_address=:17474")
    assert.deepEqual(await labels(selectors), [])
    assert.equal(await js("neo4jProbe.requests.at(-1).method"), "initConfig")
    await until("neo4jProbe.fileChecks.some(p=>p.endsWith('/neo4j.conf.default'))")
    const toolButtons = ".module-config .el-card__footer button"
    assert.equal(await js("document.querySelectorAll(" + JSON.stringify(toolButtons) + ").length"), 6)
    assert.ok(await js(repeat(toolButtons, 2) + ".disabled"))
    await capture("config")

    await click(tabs, 3)
    await until("document.querySelectorAll(" + JSON.stringify(selectors) + ")[0]?.innerText.trim()==='start-out'")
    assert.deepEqual(await labels(selectors), ["start-out", "start-error", "neo4j.log", "debug.log"])
    assert.deepEqual(await labels(selectors + ".is-active"), ["neo4j.log"])
    await model("Neo4j Browser available")
    await capture("log-neo4j")
    await click(selectors, 0)
    await model("Neo4j Bootstrap fixture 2026.11.0")
    await capture("log-start-out")
    await click(selectors, 1)
    await until("visibleEditorValues().length===1 && visibleEditorValues()[0]===''")
    await capture("log-start-error")
    await click(selectors, 3)
    await model(lang === "en" ? "No Logs" : "当前无日志")
    assert.ok(await js("[...document.querySelectorAll(" + JSON.stringify(toolButtons) + ")].every(button=>button.disabled)"))
    await capture("log-debug")
    console.log("NEO4J_REQUESTS " + JSON.stringify({ lang, mode: "normal", trace: JSON.parse(await js("JSON.stringify(neo4jProbe)")) }))

    await load(lang, theme, { java: "25" })
    await until("document.body.innerText.includes('Install compatible Java') && neo4jProbe.storageWrites.length===1")
    assert.ok(await js(repeat(first) + ".innerText.includes('Java 25')"))
    assert.ok(await js("document.querySelector('.el-table__row:last-child').innerText.includes('Unsupported Neo4j version')"))
    await capture("java-missing-and-unsupported")
    const noJava = row + ":nth-child(2) button.el-button--warning"
    await click(noJava)
    assert.deepEqual(await js("neo4jProbe.routes"), ["/java"])
    console.log("NEO4J_REQUESTS " + JSON.stringify({ lang, mode: "java-25-only", trace: JSON.parse(await js("JSON.stringify(neo4jProbe)")) }))

    await load(lang, theme, { empty: "1" })
    await until("document.querySelectorAll('.el-table-v2__row').length===4")
    assert.deepEqual(await labels(tabs + ".is-active"), [lang === "en" ? "Version" : "版本管理"])
    await capture("no-installation-default")
    await click(tabs, 0)
    await until("document.querySelector('.el-table__empty-text')")
    assert.deepEqual(await labels('.el-table__empty-text'), [lang === 'zh' ? '暂无数据' : 'No Data'])
    assert.equal((await labels("th")).length, 8)
    assert.equal(await js("document.querySelectorAll('.el-table__row').length"), 0)
    await capture("no-installation-service")
    await click(tabs, 2)
    await model(lang === "en" ? "No config file found" : "未找到配置文件")
    await capture("no-installation-config")
    await click(tabs, 3)
    await model(lang === "en" ? "No Logs" : "当前无日志")
    assert.deepEqual(await labels(selectors), [])
    await capture("no-installation-log")
    assert.deepEqual(await js("neo4jProbe.requests"), [])
    console.log("NEO4J_REQUESTS " + JSON.stringify({ lang, mode: "empty", trace: JSON.parse(await js("JSON.stringify(neo4jProbe)")) }))
  }
}
