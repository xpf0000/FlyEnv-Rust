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
    console.log("N8N_LAYOUT " + JSON.stringify({name, lang, theme, viewport, boxes}))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const windows = [[1200, "en", "light"], [900, "zh", "dark"]]
  for (const [width,lang,theme] of windows) {
    w.setContentSize(width,height)
    w.webContents.sendInputEvent({type:"mouseMove",x:2,y:2})
    const label = [lang,width,theme,"n8n"].join("-")
    const take = name => shot(label+"-"+name,width,lang,theme)
    const shown = sel => "[...document.querySelectorAll("+JSON.stringify(sel)+")].filter(e=>e.offsetWidth && getComputedStyle(e).visibility!=='hidden')"
    const hit = (sel,i=0) => js(shown(sel)+"["+i+"].click()")
    const count = (sel,n) => until(shown(sel)+".length==="+n)
    const rows = ".el-table__row", actions = rows+" .el-dropdown button"
    const items = ".el-dropdown-menu__item", dlg = ".el-dialog"
    const close = async () => {
      await hit(".el-dialog__footer button")
      await count(dlg,0)
    }
    const dialog = async name => {
      await count(dlg,1)
      await take(name)
      await close()
    }
    await live(theme,lang,"n8n",true,false)
    await count(tabs,5)
    await count(rows,5)
    assert.equal(await js("document.querySelector('.aside').classList.contains('fold')"), width<960)
    assert.deepEqual(await js("n8nProbe.requests"),["fetchAllOnlineVersion"])
    await take("missing")
    await hit(tabs)
    await count(".service-table",1)
    await count(rows,0)
    await take("service-empty")
    await live(theme,lang,"n8n",false,false)
    await count(rows,2)
    await count(".status.start.current",1)
    await take("service")
    await hit(".status.start")
    await count(".status.running",1)
    await take("running")
    await hit(".status.running")
    await hit(tabs,1)
    await count(rows,5)
    await take("versions")
    await js("n8nProbe.noVersions = true")
    await hit(".card-header > button")
    await count(rows,0)
    await take("versions-empty")
    await js("n8nProbe.hold = true")
    await hit(".card-header > button")
    await until("!!n8nProbe.release")
    await take("loading")
    await js("n8nProbe.hold=false; n8nProbe.release()")
    await count(rows,5)
    await hit(".el-table__row button")
    await until("!!n8nProbe.finish")
    await count(".xterm",1)
    await take("install")
    await js("n8nProbe.finish()")
    await count(".el-card__footer button.el-button--primary",1)
    await take("done")
    await hit(".el-card__footer button")
    await count(rows,5)
    await hit(tabs,2)
    const modes = ".el-card__footer .el-radio-button"
    await count(modes,2)
    if (await js(shown(modes)+"[1].classList.contains('is-active')")) await hit(modes)
    await model("N8N_PORT=5678")
    await take("config")
    await hit(modes,1)
    await count(".grid .el-input",13)
    await take("common")
    await js("document.querySelector('.module-config .el-button--danger').scrollIntoView({block:'nearest'})")
    await until("document.querySelector('.module-config .el-button--danger').getBoundingClientRect().bottom < 740")
    await take("common-bottom")
    await hit(".module-config .el-button--danger")
    await count(".el-message-box",1)
    await take("reset")
    await hit(".el-message-box__btns button")
    await count(".el-message-box",0)
    await hit(modes,0)
    await hit(tabs,3)
    await count(actions,3)
    await take("users")
    await hit(".app-base-el-card .el-card__header button")
    await dialog("scan")
    await hit(".app-base-el-card .el-card__body button",1)
    await count(dlg,1)
    await take("add")
    await hit(".el-dialog .el-select__wrapper")
    await count(".el-select-dropdown__item",2)
    await take("role-options")
    await hit(".el-select-dropdown__item",1)
    await count(".el-select-dropdown__item",0)
    await close()
    await hit(".app-base-el-card .el-card__body button",2)
    await dialog("owner-password")
    await hit(actions)
    await count(items,2)
    await take("owner-menu")
    await hit(items,0)
    await dialog("name")
    for(const [index,name] of [[1,"password"],[2,"role"],[4,"delete"]]){
      await hit(actions,2)
      await count(items,5)
      if(index===1) await take("menu")
      await hit(items,index)
      await dialog(name)
    }
    await js("n8nProbe.noUsers=true")
    await hit(".app-base-el-card .el-card__body button")
    await count(rows,0)
    await take("users-empty")
    await hit(tabs,4)
    await model("n8n ready")
    await take("logs")
    assert.deepEqual(await js("n8nProbe.errors"),[])
    assert.deepEqual(await js("n8nProbe.commands"),["npm install -g n8n@2.3.0"])
    console.log("N8N_PASS "+label+" "+(await js("JSON.stringify(n8nProbe)")))
  }
}
