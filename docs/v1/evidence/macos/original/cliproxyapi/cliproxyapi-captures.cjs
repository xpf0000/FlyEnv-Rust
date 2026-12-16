const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const height = 800
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const click = (selector, index = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const labels = selector =>
    js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())")
  const model = value => until("visibleEditorValues().some(t=>t.includes(" + JSON.stringify(value) + "))")
  const visible = selector => "document.querySelector(" + JSON.stringify(selector) + ")?.getBoundingClientRect().width"
  const live = (theme, lang, flag, empty, rows) => w.loadFile(path.join(root, "capture-build/index.html"), {
    query: { module: flag, rows: rows ? "1" : "0", theme, lang, elementPlusLocale: "flyenv", empty: empty ? "1" : "0" },
  })

  const shot = async (name, width, lang, theme) => {
    await wait(420)
    const boxes = await js(`[...document.querySelectorAll(
      '#container,.aside,.aside .icon-block,.aside .icon-block svg,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.table-header,.table-header .left,.status,.table-header button,.el-table-v2__row-cell,.dialog-footer button,.path-choose,.path-choose input,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,th,.el-table__row,.el-table__empty-text,.el-table-v2__header-cell,.el-table-v2__row,.monaco-editor,.minimap,.tool,.el-card__footer button,.el-message,.el-dialog,.el-dialog__footer button,.el-form-item,.el-form-item__error,.el-select,.el-input,.el-select-dropdown__item,.el-table__expanded-cell,.el-dropdown-menu__item,.el-message-box,.el-drawer,.el-button--danger,.el-switch,.el-tag,.grid,.el-divider,.xterm,.el-dialog__header,.el-dialog__body,.el-radio,.el-dialog__footer,.app-base-el-card button'
    )].filter(e=>e.getBoundingClientRect().width && getComputedStyle(e).visibility!=='hidden').map(e=>{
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
    console.log("CLIPROXYAPI_LAYOUT " + JSON.stringify({name, lang, theme, viewport, boxes}))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const windows = [[1200, "en", "light"], [900, "zh", "dark"]]
  for (const [width,lang,theme] of windows) {
    w.setContentSize(width,height)
    w.webContents.sendInputEvent({type:"mouseMove",x:2,y:2})
    const label = [lang,width,theme,"cliproxyapi"].join("-")
    const take = name => shot(label+"-"+name,width,lang,theme)
    const shown = sel => "[...document.querySelectorAll("+JSON.stringify(sel)+")].filter(e=>e.offsetWidth && getComputedStyle(e).visibility!=='hidden')"
    const hit = (sel,i=0) => js(shown(sel)+"["+i+"].click()")
    const count = (sel,n) => until(shown(sel)+".length==="+n)
    const rows=".el-table__row", releases=".el-table-v2__row"
    await live(theme,lang,"cliproxyapi",true,false)
    await count(tabs,5)
    await count(releases,5)
    await take("missing")
    await hit(tabs)
    await count(".service-table",1)
    await count(rows,0)
    await take("service-empty")
    await hit(tabs,4)
    await count(".module-config",1)
    await take("logs-empty")
    assert.deepEqual(await js("cliproxyapiProbe.errors"),[])
    await live(theme,lang,"cliproxyapi",false,false)
    await count(rows,2)
    await count(".status.start.current",1)
    await take("service")
    await hit(".status.start")
    await count(".status.running",1)
    await take("running")
    const manage=".main-block .card-header .left button.button"
    await hit(manage)
    await until("cliproxyapiProbe.opens.length===1")
    await hit(tabs,1)
    await count(releases,5)
    const source=".version-manager .el-radio-button"
    assert.deepEqual(await labels(source),["Static","Homebrew"])
    await take("versions")
    await hit(".version-manager .card-header > button")
    await hit(".version-manager .card-header .left button")
    await hit(source,1)
    await count(rows,1)
    await take("brew")
    await hit(tabs,2)
    await model("port: 8317")
    await take("config")
    const tools=".module-config .tool button"
    await hit(tools,5)
    await hit(tabs,3)
    await model("CLIProxyAPI Environment Variables")
    await take("env")
    await hit(tools,5)
    await hit(tabs,4)
    await model("CLIProxyAPI ready")
    await take("logs")
    await hit(".module-config .el-radio-button",1)
    await model("example log entry")
    await take("logs-error")
    await js("cliproxyapiProbe.changePort()")
    await hit(tabs)
    await count(".status.running",1)
    await hit(manage)
    await until("cliproxyapiProbe.opens.length===5")
    await hit(".status.running")
    await count(".status.start.current",1)
    assert.deepEqual(await js("cliproxyapiProbe.errors"),[])
    console.log("CLIPROXYAPI_PASS "+label+" "+(await js("JSON.stringify(cliproxyapiProbe)")))
  }
}
