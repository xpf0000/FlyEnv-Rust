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
  const open = target => until("ollamaProbe.opens.at(-1)===" + JSON.stringify(target))
  const live = (theme, lang, empty) => w.loadFile(path.join(root, "capture-build/index.html"), {
    query: { module: "ollama", theme, lang, elementPlusLocale: "flyenv", empty: empty ? "1" : "0" },
  })

  const shot = async (name, width, lang, theme) => {
    await wait(330)
    const boxes = await js(`[...document.querySelectorAll(
      '#container,.aside,.aside .icon-block,.aside .icon-block svg,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,th,.el-table__row,.el-table__empty-text,.el-table-v2__header-cell,.el-table-v2__row,.monaco-editor,.minimap,.tool,.grid,.el-checkbox,.el-input,.el-tag,.xterm,.el-table-v2__row button,.el-card__footer button,.el-message'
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
    console.log("OLLAMA_LAYOUT " + JSON.stringify({name, lang, theme, viewport, boxes}))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const windows = [[1200, "en", "light"], [900, "zh", "dark"]]
  for (const [width, lang, theme] of windows) {
    w.setContentSize(width, height)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    const label = lang + "-" + width + "-" + theme
    const take = name => shot(label + "-ollama-" + name, width, lang, theme)
    const tabNames = lang === "en" ? ["Service", "Version", "Models", "Configuration", "Log"]
      : ["服务", "版本管理", "模型", "配置文件", "日志"]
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
    await until(visible(".el-table__row:first-child button.status.running"))
    assert.ok(await js(visible(".el-table__row:first-child button.status.running")))
    assert.ok(await js(visible(".el-table__row:first-child button.status.refresh")))
    assert.deepEqual(await js("ollamaProbe.serviceActions"), [["0.13.4", "start"]])
    assert.ok(!await js(visible(web)))
    await take("service-running")

    await click(tabs, 1)
    await until("document.querySelectorAll('.el-table-v2__row').length===5")
    const sources = ".version-manager .el-radio-button"
    assert.deepEqual(await labels(sources), ["Static", "Homebrew"])
    await take("version-static")
    await click(".version-manager .card-header .left button")
    await open("https://ollama.com/download")
    await click(".version-manager .card-header > button")
    await until("ollamaProbe.catalogs.includes('static')")
    await click(sources, 1)
    await until("document.querySelector('.version-manager .el-table__row')?.innerText.includes('ollama')")
    await take("version-brew")

    const rows = ".el-table-v2__row"
    const count = (selector, n) => until("document.querySelectorAll(" + JSON.stringify(selector) + ").length===" + n)
    const action = rows + " button.el-button"
    const footer = ".version-manager .el-card__footer button"
    const search = async value => {
      await js("(()=>{const e=document.querySelector('.name-cell input');e.value=" + JSON.stringify(value) +
        ";e.dispatchEvent(new Event('input',{bubbles:true}))})()")
    }
    await click(tabs, 2)
    await count(".el-table__row", 2)
    assert.deepEqual(await labels(sources), lang === "en" ? ["Local", "Library"] : ["本地", "库"])
    const cached = await js("!!localStorage.getItem('fetchVerion-ollama-models')")
    await take("models-local")
    await click(web)
    await open("https://ollama.com/search")
    await click(".version-manager .card-header > button")
    await until("ollamaProbe.requests.filter(r=>r.method==='allModel').length===2")
    await click(sources, 1)
    await count(rows, 3)
    await take("models-library")
    await click(".version-manager .card-header > button")
    assert.equal(await js("ollamaProbe.requests.filter(r=>r.method==='fetchAllModels').length"), cached ? 0 : 1)
    assert.ok(await js("JSON.parse(localStorage.getItem('fetchVerion-ollama-models')).expire-Date.now()/1000>3590"))
    await click(".el-table-v2__expand-icon")
    await count(action, 3)
    await count(rows + " .el-tag", 3)
    for (const type of ["success", "warning", "danger"]) assert.ok(await js(visible(".el-tag--" + type)))
    await take("models-expanded")
    await search(" 4B ")
    await count(rows, 5)
    await take("models-search")
    await search("absent")
    await count(rows, 0)
    await take("models-no-match")
    await search("qwen3")
    await count(action, 3)
    await click(rows + " span.cursor-pointer", 1)
    await click(rows + " span.cursor-pointer", 2)
    const prefix = 'cd "/private/tmp/flyenv-ollama-preview/app/ollama/0.13.4" && ./ollama '
    assert.deepEqual(await js("ollamaProbe.copied"), [prefix + "rm qwen3:0.6b", prefix + "pull qwen3:4b"])
    await js("document.querySelectorAll('.el-message .el-message__closeBtn').forEach(b=>b.click())")
    await click(action, 0)
    await until("ollamaProbe.requests.some(r=>r.channel==='NodePty:exec')")
    await until(visible(".xterm"))
    await take("models-remove")
    await click(footer)
    await until("ollamaProbe.requests.some(r=>r.channel==='NodePty:stop')")
    await until(visible(".el-table-v2__expand-icon"))
    if (!await js(visible(action))) await click(".el-table-v2__expand-icon")
    await count(action, 3)
    await click(action, 1)
    await until("!!ollamaProbe.complete")
    await take("models-pull")
    await js("ollamaProbe.complete()")
    await until(visible(footer + ".el-button--primary"))
    assert.deepEqual(await js("ollamaProbe.requests.filter(r=>r.channel==='NodePty:exec').map(r=>r.args[0][0])"),
      [prefix + "rm qwen3:0.6b", prefix + "pull qwen3:4b"])
    await take("models-complete")
    await click(footer)
    await until("ollamaProbe.requests.filter(r=>r.method==='allModel').length===3")
    await click(sources, 0)
    await count(".el-table__row", 3)
    await take("models-refreshed")

    const configModes = ".module-config .tool .el-radio-button"
    await click(tabs, 3)
    await model("OLLAMA_KEEP_ALIVE=10m")
    await take("config")
    await click(configModes, 1)
    await count(".grid .el-checkbox", 14)
    assert.ok(!await js("document.querySelector('.grid').innerText.includes('OLLAMA_HOST')"))
    await take("config-common")
    await click(configModes, 0)
    await model("OLLAMA_KEEP_ALIVE=10m")
    await click(tabs, 4)
    await model("Ollama visual fixture")
    assert.ok(await js("ollamaProbe.fileReads.some(p=>p.endsWith('/ollama-0.13.4-start-error.log'))"))
    assert.deepEqual(await js("[...document.querySelectorAll(" + JSON.stringify(fileTools) + ")].map(b=>b.disabled)"),
      [false, false, false])
    await take("log")

    await live(theme, lang, true)
    await count(rows, 5)
    assert.deepEqual(await labels(tabs + ".is-active"), [tabNames[1]])
    assert.deepEqual(await labels(sources), ["Static", "Homebrew"])
    await take("no-installation-default")
    await click(tabs, 0)
    await until(visible(".el-table__empty-text"))
    assert.deepEqual(await labels(".el-table__empty-text"), [lang === "en" ? "No Data" : "暂无数据"])
    assert.equal((await labels("th")).length, 7)
    await take("no-installation-service")
    await click(tabs, 3)
    await until("ollamaProbe.requests.some(r=>r.method==='initConfig')")
    await until("ollamaProbe.fileReads.some(p=>p.endsWith('/ollama.conf'))")
    await until(visible(".monaco-editor"))
    await take("no-installation-config")
    await click(tabs, 4)
    await model(lang === "en" ? "No Logs" : "当前无日志")
    await take("no-installation-log")
    await click(tabs, 2)
    await until(visible(".el-table__empty-text"))
    assert.ok(!await js("ollamaProbe.requests.some(r=>r.method==='allModel')"))
    await take("no-installation-models")
    await click(sources, 1)
    await count(rows, 3)
    await search("qwen3")
    await count(action, 3)
    await click(action)
    await until(visible(".el-message--error"))
    assert.ok(!await js("ollamaProbe.requests.some(r=>r.channel.startsWith('NodePty:'))"))
    await take("models-service-required")
    console.log("OLLAMA_PASS " + [lang, theme, width, "22 frames"].join(" "))
  }
}
