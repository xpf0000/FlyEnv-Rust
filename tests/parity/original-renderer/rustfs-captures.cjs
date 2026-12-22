const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const web = ".main-block .card-header .left > button.button"
  const directory = ".main-block .card-header .left > div.flex.items-center.gap-1"
  const pathText = directory + " > span:nth-child(2)"
  const edit = directory + " > button"
  const mode = ".module-config .el-card__footer .el-radio-button"
  const controls = ".module-config .el-collapse-item__content .el-card"
  const groups = ".module-config .el-collapse-item__header"
  const fileTools = ".module-config .el-card__footer button"
  const folder = "/private/tmp/flyenv-rustfs-preview/server/rustfs/data"
  const custom = "/private/tmp/flyenv-rustfs-preview/custom volume 数据 ' store"
  const adminTemplate = "RUSTFS_CONSOLE_ADDRESS=127.0.0.1:4198"
  const click = (selector, index = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const labels = selector =>
    js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())")
  const model = value => until("visibleEditorValues().some(t=>t.includes(" + JSON.stringify(value) + "))")
  const visible = selector => "document.querySelector(" + JSON.stringify(selector) + ")?.offsetWidth"
  const open = target => until("rustfsProbe.opens.at(-1)===" + JSON.stringify(target))
  const live = (theme, lang, empty) => w.loadFile(path.join(root, "capture-build/index.html"), {
    query: { module: "rustfs", theme, lang, elementPlusLocale: "flyenv", empty: empty ? "1" : "0" },
  })

  const shot = async (name, width, lang, theme) => {
    await js("document.querySelectorAll('.el-message .el-message__closeBtn').forEach(e=>e.click())")
    await until("!document.querySelector('.el-message')")
    await wait(330)
    const boxes = await js(`[...document.querySelectorAll(
      '#container,.aside,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,th,.el-table__row,.el-table__empty-text,.el-table-v2__header-cell,.el-table-v2__row,.monaco-editor,.minimap,.tool,.el-card__footer button,.el-message,.card-header .left > div,.module-config .el-collapse-item__header,.module-config .el-collapse-item__content .el-card'
    )].filter(e=>e.offsetWidth && getComputedStyle(e).visibility!=='hidden').map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect(),s=getComputedStyle(e)
      return {name:e.className.baseVal || e.className || e.localName,text:e.innerText?.trim().slice(0,84),
        x,y,width,height,fontFamily:s.fontFamily,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,
        clientWidth:e.clientWidth,scrollWidth:e.scrollWidth,disabled:e.disabled || undefined}
    })`)
    const viewport = await js("[innerWidth,innerHeight,devicePixelRatio]")
    assert.deepEqual(viewport.slice(0,2), [width, 800])
    const png = (await w.webContents.capturePage()).toPNG()
    assert.equal(png.readUInt32BE(16), width * viewport[2])
    assert.equal(png.readUInt32BE(20), 800 * viewport[2])
    console.log("RUSTFS_LAYOUT " + JSON.stringify({name, lang, theme, viewport, boxes}))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  for (const [width, lang, theme] of [[800, "zh", "dark"], [1200, "en", "light"], [1440, "zh", "dark"], [900, "zh", "dark"]]) {
    w.setContentSize(width, 800)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    const take = name => shot(lang + "-rustfs-" + name, width, lang, theme)
    const tabNames = lang === "en" ? ["Service", "Version", "Configuration", "Log", "Error Log"]
      : ["服务", "版本管理", "配置文件", "日志", "错误日志"]
    const groupNames = ["Network", "Security", "General", "Advanced", "Performance"]

    await live(theme, lang, false)
    await until("document.querySelectorAll('.el-table__row').length===2")
    assert.deepEqual(await labels(tabs), tabNames)
    assert.equal(await js("document.querySelector('.aside').classList.contains('fold')"), width < 960)
    assert.equal((await labels("th")).length, 7)
    assert.deepEqual(await labels(pathText), [folder])
    assert.ok(!await js(visible(web)))
    await until("document.querySelector('.aside .icon-block svg')?.getBoundingClientRect().width > 0")
    if (width === 800 || width === 1440) {
      await take(width + "-service-stopped")
      await click(tabs, 2)
      await model("RustFS visual fixture")
      await click(mode, 1)
      await until(visible(controls))
      await take(width + "-common")
      await click(mode, 0)
      await model("RUSTFS_ACCESS_KEY_FILE=")
      continue
    }
    await take("service-stopped")
    await click(pathText)
    await open(folder)

    await js("rustfsProbe.offerChoice(null)")
    await click(edit)
    await until("rustfsProbe.chooser.length===1")
    assert.deepEqual(await labels(pathText), [folder])
    await js("rustfsProbe.offerChoice(" + JSON.stringify(custom) + ")")
    await click(edit)
    await until("rustfsProbe.directory(rustfsProbe.first)===" + JSON.stringify(custom))
    assert.deepEqual(await labels(pathText), [custom])
    await js("rustfsProbe.select(1)")
    await until("document.querySelector(" + JSON.stringify(pathText) + ")?.innerText.trim()===" + JSON.stringify(folder))
    await js("rustfsProbe.select(0)")
    await until("document.querySelector(" + JSON.stringify(pathText) + ")?.innerText.trim()===" + JSON.stringify(custom))
    await until("rustfsProbe.savedDirectories().then(v => v?.[rustfsProbe.first]===" + JSON.stringify(custom) + ")")
    await take("service-custom-volume")

    await click(".el-table__row:first-child button.status.start")
    await until(visible(web))
    assert.ok(await js(visible(".el-table__row:first-child button.status.running")))
    assert.ok(await js(visible(".el-table__row:first-child button.status.refresh")))
    assert.deepEqual(await js("rustfsProbe.serviceActions"), [["1.0.7", "start"]])
    assert.equal(await js("getComputedStyle(document.querySelector(" + JSON.stringify(web) + ")).color"), "rgb(1, 204, 116)")
    await take("service-running")
    await click(web)
    await open("http://127.0.0.1:9001/")
    await js("rustfsProbe.setConfig(" + JSON.stringify(adminTemplate) + ")")
    await click(web)
    await open("http://127.0.0.1:4198/")
    assert.deepEqual(await js("rustfsProbe.requests"), [])
    await click(".el-table__row:first-child button.status.running")
    await until("!" + visible(web))
    await js("rustfsProbe.offerChoice(" + JSON.stringify(folder) + ")")
    await click(edit)
    await until("rustfsProbe.savedDirectories().then(v => v?.[rustfsProbe.first]===" + JSON.stringify(folder) + ")")

    await click(tabs, 1)
    await until("document.querySelectorAll('.el-table-v2__row').length===2")
    assert.deepEqual(await labels(".version-manager .el-radio-button"), ["Static"])
    await take("version-static")
    await click(".version-manager .card-header .left button")
    await open("https://github.com/rustfs/rustfs")
    await click(".version-manager .card-header > button")
    await until("rustfsProbe.catalogs.length===1")
    assert.deepEqual(await js("rustfsProbe.catalogs"), ["static"])

    await js("rustfsProbe.seedConfig()")
    await click(tabs, 2)
    await model("RUSTFS_ACCESS_KEY_FILE=")
    assert.equal((await labels(mode)).length, 2)
    assert.equal(await js("document.querySelectorAll(" + JSON.stringify(fileTools) + ").length"), 5)
    await take("config-code")
    await click(mode, 1)
    await until("document.querySelectorAll(" + JSON.stringify(controls) + ").length === 20")
    assert.deepEqual(await labels(groups), groupNames)
    assert.deepEqual(await js("[...document.querySelectorAll(" + JSON.stringify(groups) + ")].map(e=>e.getAttribute('aria-expanded'))"),
      ["true", "true", "true", "true", "true"])
    await take("config-common")
    await js("document.querySelector(" + JSON.stringify(".module-config .el-scrollbar__wrap") + ").scrollTop = 10000")
    await take("config-common-lower")

    const choose = async (key, path, preference) => {
      const trigger = "[...document.querySelectorAll(" + JSON.stringify(controls) + ")].find(e=>e.querySelector('.el-card__header')?.innerText.trim()===" + JSON.stringify(key) + ")"
      await js("(() => { const e=" + trigger + "; if (!e.querySelector('input[type=checkbox]').checked) e.querySelector('input[type=checkbox]').click() })()")
      await js("rustfsProbe.offerChoice(" + JSON.stringify(path) + ")")
      await js("(" + trigger + ").querySelector('button').click()")
      await until("rustfsProbe.chooser.at(-1).chosen===" + JSON.stringify(path))
      assert.ok(await js("rustfsProbe.chooser.at(-1).properties.includes(" + JSON.stringify(preference) + ")"))
    }
    await choose("RUSTFS_ACCESS_KEY_FILE", "/private/fixture/selected access.txt", "openFile")
    await choose("RUSTFS_TLS_PATH", "/private/fixture/TLS directory", "openDirectory")
    await until("readModel().some(t=>t.includes('RUSTFS_TLS_PATH=/private/fixture/TLS directory'))")
    assert.ok(await js("readModel().some(t=>t.includes('RUSTFS_ACCESS_KEY_FILE=/private/fixture/selected access.txt') && t.includes('RUSTFS_CUSTOM_FIXTURE=unchanged=with-equals'))"))
    await click(mode, 0)
    await model("RUSTFS_TLS_PATH=/private/fixture/TLS directory")
    await click(fileTools, 1)
    await until("rustfsProbe.saves.length===1")
    assert.ok(await js("rustfsProbe.config().includes('RUSTFS_CUSTOM_FIXTURE=unchanged=with-equals')"))

    await click(tabs, 3)
    await model("RustFS visual fixture")
    assert.ok(await js("rustfsProbe.fileReads.some(p=>p.endsWith('/rustfs-1.0.7-start-out.log'))"))
    assert.deepEqual(await js("[...document.querySelectorAll(" + JSON.stringify(fileTools) + ")].map(b=>b.disabled)"),
      [false, false, false])
    await take("log")
    await click(tabs, 4)
    await model(lang === "en" ? "No Logs" : "当前无日志")
    assert.ok(await js("rustfsProbe.fileChecks.some(p=>p.endsWith('/rustfs-1.0.7-start-error.log'))"))
    assert.deepEqual(await js("[...document.querySelectorAll(" + JSON.stringify(fileTools) + ")].map(b=>b.disabled)"),
      [true, true, true])
    await take("error-log-missing")
    await js("rustfsProbe.setErrorLog('')")
    await click(tabs, 3)
    await model("RustFS visual fixture")
    await click(tabs, 4)
    await until("visibleEditorValues().length===1 && visibleEditorValues()[0]===''")
    assert.deepEqual(await js("[...document.querySelectorAll(" + JSON.stringify(fileTools) + ")].map(b=>b.disabled)"),
      [false, false, false])
    await take("error-log-empty")
    console.log("RUSTFS_REQUESTS " + await js("JSON.stringify(rustfsProbe)"))

    await live(theme, lang, true)
    await until("document.querySelectorAll('.el-table-v2__row').length===2")
    assert.deepEqual(await labels(tabs + ".is-active"), [tabNames[1]])
    assert.deepEqual(await labels(".version-manager .el-radio-button"), ["Static"])
    await take("no-installation-default")
    await click(tabs, 0)
    await until(visible(".el-table__empty-text"))
    assert.deepEqual(await labels(".el-table__empty-text"), [lang === "en" ? "No Data" : "暂无数据"])
    assert.deepEqual(await labels(pathText), [lang === "en" ? "Please select a version first" : "请先选择版本"])
    assert.equal((await labels("th")).length, 7)
    assert.ok(!await js(visible(web)))
    await take("no-installation-service")
    await click(tabs, 2)
    await until("visibleEditorValues().length===1 && visibleEditorValues()[0]===''")
    await take("no-installation-config")
    assert.deepEqual(await js("rustfsProbe.requests.map(r=>r.method)"), ["initConfig"])
    await click(tabs, 4)
    await model(lang === "en" ? "No Logs" : "当前无日志")
    await take("no-installation-error-log")
    console.log("RUSTFS_REQUESTS " + await js("JSON.stringify(rustfsProbe)"))
  }
}
