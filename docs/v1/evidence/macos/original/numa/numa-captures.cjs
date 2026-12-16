const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const height = 800
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const web = ".main-block .card-header .left button.button"
  const click = (selector, index = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const labels = selector =>
    js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())")
  const model = value => until("visibleEditorValues().some(t=>t.includes(" + JSON.stringify(value) + "))")
  const visible = selector => "document.querySelector(" + JSON.stringify(selector) + ")?.offsetWidth"
  const open = target => until("numaProbe.opens.at(-1)===" + JSON.stringify(target))
  const live = (theme, lang, empty) => w.loadFile(path.join(root, "capture-build/index.html"), {
    query: { module: "numa", theme, lang, elementPlusLocale: "flyenv", empty: empty ? "1" : "0" },
  })

  const shot = async (name, width, lang, theme) => {
    await wait(330)
    const boxes = await js(`[...document.querySelectorAll(
      '#container,.aside,.aside .icon-block,.aside .icon-block svg,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,th,.el-table__row,.el-table__empty-text,.el-table-v2__header-cell,.el-table-v2__row,.monaco-editor,.minimap,.tool,.el-card__footer button,.el-message'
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
    console.log("NUMA_LAYOUT " + JSON.stringify({name, lang, theme, viewport, boxes}))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const windows = [[1200, "en", "light"], [900, "zh", "dark"]]
  for (const [width, lang, theme] of windows) {
    w.setContentSize(width, height)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    const label = lang + "-" + width + "-" + theme
    const take = name => shot(label + "-numa-" + name, width, lang, theme)
    const tabNames = lang === "en" ? ["Service", "Version", "Configuration", "Log"]
      : ["服务", "版本管理", "配置文件", "日志"]
    const fileTools = ".module-config .el-card__footer button"

    await live(theme, lang, false)
    const expectedRows = 2
    await until("document.querySelectorAll('.el-table__row').length===" + expectedRows)
    assert.deepEqual(await labels(tabs), tabNames)
    assert.equal(await js("document.querySelector('.aside').classList.contains('fold')"), width < 960)
    assert.equal((await labels("th")).length, 7)
    assert.ok(!await js(visible(web)))
    await take("service-stopped")

    await click(".el-table__row:first-child button.status.start")
    await until(visible(web))
    assert.ok(await js(visible(".el-table__row:first-child button.status.running")))
    assert.ok(await js(visible(".el-table__row:first-child button.status.refresh")))
    assert.deepEqual(await js("numaProbe.serviceActions"), [["0.25.4", "start"]])
    assert.equal(await js("getComputedStyle(document.querySelector(" + JSON.stringify(web) + ")).color"), "rgb(1, 204, 116)")
    await take("service-running")
    await click(web)
    await open("http://127.0.0.1:5380")
    await js("numaProbe.setPort(15380)")
    await click(web)
    await open("http://127.0.0.1:15380")
    await js("numaProbe.removeConfig()")

    await click(tabs, 1)
    await until("document.querySelectorAll('.el-table-v2__row').length===5")
    const sources = ".version-manager .el-radio-button"
    assert.deepEqual(await labels(sources), ["Static", "Homebrew"])
    await take("version-static")
    await click(".version-manager .card-header .left button")
    await open("https://github.com/razvandimescu/numa/releases")
    await click(".version-manager .card-header > button")
    await until("numaProbe.catalogs.includes('static')")
    await click(sources, 1)
    await until("document.querySelector('.version-manager .el-table__row')?.innerText.includes('numa')")
    await take("version-brew")

    await click(tabs, 2)
    await model("api_port = 5380")
    await model("/server/numa/data")
    assert.deepEqual(await js("numaProbe.requests.map(r => r.method)"), ["initConfig"])
    assert.equal(await js("numaProbe.closed.length"), 1)
    assert.ok(await js("numaProbe.fileReads.some(p=>p.endsWith('/tmpl/numa" + (lang === "zh" ? ".zh" : "") + ".toml'))"))
    await take("config")

    await click(tabs, 3)
    await model("Numa visual fixture")
    assert.ok(await js("numaProbe.fileReads.some(p=>p.endsWith('/numa-0.25.4-start-error.log'))"))
    await until("[...document.querySelectorAll(" + JSON.stringify(fileTools) + ")].length===3")
    assert.deepEqual(await js("[...document.querySelectorAll(" + JSON.stringify(fileTools) + ")].map(b=>b.disabled)"),
      [false, false, false])
    await take("log")

    await live(theme, lang, true)
    await until("document.querySelectorAll('.el-table-v2__row').length===5")
    assert.deepEqual(await labels(tabs + ".is-active"), [tabNames[1]])
    assert.deepEqual(await labels(sources), ["Static", "Homebrew"])
    await take("no-installation-default")
    await click(tabs, 0)
    await until(visible(".el-table__empty-text"))
    assert.deepEqual(await labels(".el-table__empty-text"), [lang === "en" ? "No Data" : "暂无数据"])
    assert.equal((await labels("th")).length, 7)
    assert.ok(!await js(visible(web)))
    await take("no-installation-service")
    await click(tabs, 3)
    await model(lang === "en" ? "No Logs" : "当前无日志")
    await take("no-installation-log")
    console.log("NUMA_PASS " + [lang, theme, width, "9 frames"].join(" "))
  }
}
