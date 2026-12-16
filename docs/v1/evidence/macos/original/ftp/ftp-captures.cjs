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
      '#container,.aside,.aside .icon-block,.aside .icon-block svg,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.table-header,.table-header .left,.status,.table-header button,.el-table-v2__row-cell,.dialog-footer button,.path-choose,.path-choose input,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,th,.el-table__row,.el-table__empty-text,.el-table-v2__header-cell,.el-table-v2__row,.monaco-editor,.minimap,.tool,.el-card__footer button,.el-message,.el-dialog,.el-dialog__footer button,.el-form-item,.el-form-item__error,.el-select,.el-input,.el-select-dropdown__item,.el-table__expanded-cell,.el-dropdown-menu__item,.el-message-box,.el-drawer,.el-switch'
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
    console.log("FTP_LAYOUT " + JSON.stringify({name, lang, theme, viewport, boxes}))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const windows = [[1200, "en", "light"], [900, "zh", "dark"]]
  for (const [width, lang, theme] of windows) {
    w.setContentSize(width, height)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    for (const flag of ["pure-ftpd", "ftp-srv"]) {
      const pure = flag === "pure-ftpd"
      const label = [lang,width,theme,flag].join("-")
      const take = suffix => shot(label+"-"+suffix,width,lang,theme)
      const shown = sel => "[...document.querySelectorAll(" + JSON.stringify(sel) + ")].filter(e=>e.offsetWidth)"
      const hit = (sel,i=0) => js(shown(sel)+"["+i+"].click()")
      const count = (sel,n) => until(shown(sel)+".length==="+n)
      const header = ".ftp-service-main .table-header"
      const add = header+" > button"
      const rows = ".el-table-v2__row .user"
      const status = ".table-header .status"
      const hitSvg = sel => js("document.querySelector("+JSON.stringify(sel+" svg")+").dispatchEvent(new MouseEvent('click',{bubbles:true}))")
      const src = ".version-manager .el-radio-button"
      const fields = ".el-dialog .path-choose input"
      const footer = ".el-dialog .dialog-footer button"
      const set = (n,value) => js("(()=>{const e=" + shown(fields) + "[" + n + "];e.value=" +
        JSON.stringify(value) + ";e.dispatchEvent(new Event('input',{bubbles:true}))})()")
      const close = async() => {
        await hit(footer)
        await count(".el-dialog",0)
      }
      await live(theme,lang,flag,pure,false)
      await count(tabs,pure?3:1)
      assert.equal(await js("document.querySelector('.aside').classList.contains('fold')"),width<960)
      if (pure) {
        await count(src,2)
        assert.deepEqual(await labels(src),["Homebrew","MacPorts"])
        await until("document.querySelector('.version-manager .el-table__row')?.innerText.includes('pure-ftpd')")
        await take("brew")
        await hit(src,1)
        await until("document.querySelector('.version-manager .el-table__row')?.innerText.includes('1.0.51')")
        await take("port")
        await hit(tabs)
      }
      await until("ftpProbe.ready")
      await count(add,1)
      await count(rows,0)
      assert.equal(await js("document.querySelector("+JSON.stringify(add)+").disabled"),pure)
      await take("empty")
      await live(theme,lang,flag,false,true)
      await count(rows,2)
      await until(visible(status+" svg"))
      assert.deepEqual(await labels(rows),["preview","editor"])
      assert.deepEqual(await js("ftpProbe.requests"),["getPort","getAllFtp"])
      await take("accounts")
      await hit(rows)
      await hit(".el-table-v2__row .pass")
      await hit(".el-table-v2__row .dir")
      assert.deepEqual(await js("ftpProbe.copied"),["preview","DemoOnly12345678"])
      assert.equal(await js("ftpProbe.opens[0].endsWith('/site')"),true)
      await wait(3200)
      if (pure) {
        await hit(".table-header .el-select__wrapper")
        await count(".el-select-dropdown__item",3)
        await take("versions")
        await hit(".el-select-dropdown__item",1)
        await count(".el-select-dropdown__item",0)
        assert.deepEqual(await js("ftpProbe.edits"),["version"])
      }
      await hit(add)
      await count(fields,3)
      assert.equal(await js(shown(fields)+"[1].value.length"),16)
      await set(1,"SamplePass123456")
      await take("add")
      await set(0,"preview")
      await hit(footer,1)
      await count(fields+".error",2)
      await take("duplicate")
      await set(0,"test-account")
      await hit(".el-dialog .path-choose .icon-block",1)
      await until(shown(fields)+"[2].value.endsWith('/site')")
      await take("ready")
      await hit(footer,1)
      await count(".el-dialog",0)
      await count(rows,3)
      await wait(3200)
      await hit(".setup-icon")
      await count(fields,3)
      assert.ok(await js(shown(fields)+"[0].readOnly"))
      await take("edit")
      await close()
      await hit(".setup-icon",1)
      await count(".el-message-box",1)
      await take("delete")
      await hit(".el-message-box__btns button",0)
      await count(".el-message-box",0)
      await count(rows,3)
      await js("ftpProbe.hold=true")
      await hitSvg(status)
      await count(".table-header button.is-loading",1)
      await take("starting")
      await js("ftpProbe.hold=false;ftpProbe.finish()")
      await count(".table-header .status.running",1)
      await count(".table-header .el-select",pure?2:1)
      await take("running")
      await hit(".table-header .el-select__wrapper")
      await count(".el-select-dropdown__item",3)
      await take("ip")
      await hit(".el-select-dropdown__item",0)
      await until("ftpProbe.copied.at(-1)==='ftp://127.0.0.1:21'")
      await until(visible(".table-header .status.running svg"))
      await hitSvg(".table-header .status.running")
      await count(".table-header .status.running",0)
      if (pure) {
        await hit(tabs,2)
        await model("ChrootEveryone yes")
        await wait(3200)
        await take("config")
      }
      assert.ok(await js("ftpProbe.requests.length===ftpProbe.closed.length"))
      console.log("FTP_PASS "+label+" "+JSON.stringify(await js("ftpProbe.requests")))
    }
  }
}
