const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const height = 800
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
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
      '#container,.aside,.aside .icon-block,.aside .icon-block svg,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,.monaco-editor,.minimap,.tool,.el-card__footer button,.el-message,.el-form-item,.el-switch,.el-empty,.el-dialog,.el-drawer,.el-table,.el-table__row,.el-dropdown-menu,.el-descriptions,.el-message-box,.el-collapse-item__header,.app-html-block,.el-form-item__label,.el-button,.xterm'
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
    console.log("Podman_LAYOUT " + JSON.stringify({ name, lang, theme, viewport, boxes }))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const windows = [
    [1200, "en", "light"],
    [900, "zh", "dark"],
  ]
  for (const [width, lang, theme] of windows) {
    w.setContentSize(width, height)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    const flag = "podman",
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
      await until("typeof podmanProbe.finish==='function'")
      await take(name)
      await js("podmanProbe.finish(); delete podmanProbe.finish")
      await count(footer + ".el-button--primary", 1)
      await take(name + "-done")
      await hit(footer)
      await count(".xterm", 0)
    }
    const consoleErrors = []
    const trace = (e) => { if (e.level === "error") consoleErrors.push(e.message) }
    w.webContents.on("console-message", trace)
    await live(theme, lang, flag, true, false)
    const stage = (name) => console.log("Podman_STEP "+lang+" "+name)
    const body = ".main-block>.flex>.el-card:last-child"
    const left = ".main-block>.flex>.el-card:first-child"
    const add = left+" .el-card__header button"
    const machine = left+" .group"
    const radio = body+" .el-radio-button"
    const refresh = body+" .el-card__header button.button"
    const controls = body+" .el-card__body>.flex>.flex>button"
    const dialog = ".el-dialog"
    const footer = ".el-dialog__footer button"
    const menu = ".el-dropdown-menu"
    const option = menu+" .el-dropdown-menu__item"
    const rows = ".el-table__row"
    const close = async (index=0) => {await hit(footer,index); await count(dialog,0); await wait(230)}
    const input = (s,value,i=0)=>js("(()=>{const e="+shown(s)+"["+i+"];e.value="+JSON.stringify(value)+";e.dispatchEvent(new Event('input',{bubbles:true}))})()")
    const hover = async (s,i=0) => {
      const pt = await js("(()=>{const b="+shown(s)+"["+i+"].getBoundingClientRect();return {x:Math.round(b.x+b.width/2),y:Math.round(b.y+b.height/2)}})()")
      w.webContents.sendInputEvent({type:"mouseMove", ...pt})
      await wait(190)
    }
    const leave = async () => {
      w.webContents.sendInputEvent({type:"mouseMove",x:2,y:2})
      await wait(490)
    }
    const takeDialog = async name=>{await count(dialog,1);await take(name)}
    const pop = async (i=0)=>{await js(shown(".el-table__row .el-dropdown button")+"["+i+"].scrollIntoView({block:'nearest',inline:'nearest'})");await wait(160);await hover(".el-table__row .el-dropdown button",i);await count(menu,1)}
    const pause = method => js("podmanProbe.hold="+JSON.stringify(method)+";delete podmanProbe.resume")
    const resume = async () => {await until("typeof podmanProbe.resume==='function'");await js("podmanProbe.resume();delete podmanProbe.resume")}
    stage("missing")
    await count(tabs,1)
    await until(visible(".app-html-block"))
    await take("missing")
    await js("setBrew(true)")
    await count(".el-card__body button",1)
    await take("brew")
    await pause("podmanInit")
    await hit(".el-card__header button")
    await until("typeof podmanProbe.resume==='function'")
    await take("refresh-pending")
    await resume()
    await hit(".el-card__body button")
    await js("podmanProbe.installed=true")
    await task("install",".el-card__footer button")
    await count(".el-card",2)
    await take("empty")
    stage("machines")
    await hit(add)
    await takeDialog("machine-add")
    await hit(footer,0)
    await count(".el-message",1)
    await take("machine-invalid")
    await close(1)
    await js("manager.version='5.0.0'")
    await hit(add)
    await takeDialog("machine-legacy")
    await count(".el-dialog .el-switch.is-disabled",1)
    await close(1)
    await js("podmanProbe.empty=false;manager.reinit()")
    await count(".el-descriptions",1)
    await count(radio,4)
    await until("!document.querySelector('.el-message')")
    await take("dashboard")
    await hit(machine)
    await take("stopped")
    await hover(machine)
    await hit(machine+" .el-dropdown>div")
    await count(menu,1)
    await take("machine-menu")
    await hit(option,1)
    await leave()
    await takeDialog("machine-edit")
    await close(1)
    await pause("machineStart")
    await js("document.querySelector("+JSON.stringify(body+" .service.status svg")+").dispatchEvent(new MouseEvent('click',{bubbles:true}))")
    await until("typeof podmanProbe.resume==='function'")
    await take("starting")
    await resume()
    await count(".el-descriptions",1)
    await take("started")
    await js("document.querySelector("+JSON.stringify(body+" .service.status svg")+").dispatchEvent(new MouseEvent('click',{bubbles:true}))")
    await count(".el-descriptions",0)
    await hit(machine,1)
    await count(".el-descriptions",1)
    await hit(refresh)
    stage("compose")
    await hit(radio,1)
    await count(body+" .el-card__body .el-button--primary",1)
    await take("compose-missing")
    await js("podmanProbe.compose=true;manager.checkIsComposeExists()")
    await count(rows,2)
    await take("compose")
    await hit(controls,0)
    await takeDialog("compose-add")
    await close()
    await pop()
    await take("compose-menu")
    await hit(option,2)
    await leave()
    await takeDialog("compose-edit")
    await close()
    await hit(controls,1)
    await takeDialog("build")
    const categories=".el-dialog .el-checkbox-group .el-collapse-item__header"
    const services=".el-dialog .el-checkbox-group .el-checkbox"
    const title=".el-dialog .right .el-collapse-item__header"
    const selected=[]
    const position = async (selector,index=0) => js("(()=>{const e="+shown(selector)+"["+index+"];const box=e.closest('.el-scrollbar__wrap');box.scrollTop+=e.getBoundingClientRect().top-box.getBoundingClientRect().top})()")
    for (let group=0;group<7;group++) {
      await hit(categories,group)
      await wait(360)
      await position(categories,group)
      const countInGroup=await js(shown(services)+".length")
      if(group===0) await take("build-web")
      for(let i=0;i<countInGroup;i++){
        await position(services,i)
        const name=await js(shown(services)+"["+i+"].innerText.trim()")
        selected.push(name)
        const slug=name.toLowerCase().replace(/[^a-z0-9]+/g,"-").replace(/-$/,"")
        await hit(services,i)
        await count(title,1)
        if(!group&&!i) await take("build-base")
        await position(title)
        await wait(130)
        await position(title)
        await take("build-"+slug)
        if(!group&&!i){
          await hit(".el-dialog .right .el-collapse .el-button--primary:not(.is-link)")
          await count(dialog,2)
          await take("yaml")
          await js(shown(dialog)+".at(-1).querySelector('.el-dialog__footer button').click()")
          await count(dialog,1)
          await wait(230)
        }
        await hit(services,i)
        await count(title,0)
      }
      await hit(categories,group)
      await wait(350)
    }
    assert.equal(new Set(selected).size,26)
    await js("podmanProbe.forms="+JSON.stringify(selected))
    await close()
    stage("images")
    await hit(radio,2)
    await count(rows,2)
    await take("images")
    await hit(controls)
    await takeDialog("image-add")
    await hit(".el-dialog .el-cascader .el-input__wrapper")
    await count(".el-cascader-panel",1)
    await take("image-presets")
    await hit(".el-dialog__header")
    await close()
    await pop()
    await take("image-menu")
    await hit(option,2)
    await leave()
    await count(".el-message-box",1)
    await take("image-delete")
    await hit(".el-message-box__btns button.el-button--primary")
    await count(rows,1)
    await take("image-removed")
    await hit(refresh)
    await count(rows,2)
    await pop()
    await hit(option,1)
    await leave()
    await count(".el-message-box",1)
    await take("image-rename")
    await input(".el-message-box input","local/preview:latest")
    await hit(".el-message-box__btns button.el-button--primary")
    await task("image-tag",footer)
    await count(dialog,0)
    stage("containers")
    await hit(radio,3)
    await count(rows,2)
    await take("containers")
    await hit(controls)
    await takeDialog("container-create")
    await hit(".el-dialog .el-select__wrapper")
    await take("container-images")
    await hit(".el-dialog__header")
    await hit(".el-dialog .inline-flex button",0)
    await hit(".el-dialog .inline-flex button",1)
    await hit(".el-dialog .inline-flex button",2)
    await js(shown(".el-dialog .el-form-item")+".at(-1).scrollIntoView({block:'end'})")
    await take("container-options")
    await close()
    await pop()
    await take("container-menu")
    await hit(option,1)
    await leave()
    await takeDialog("container-info")
    await js(shown(".el-dialog .el-descriptions")+".at(-1).scrollIntoView({block:'end'})")
    await take("container-info-end")
    await close()
    await pop(1)
    await take("container-off-menu")
    await leave()
    await hit(refresh)
    await count(rows,2)
    w.webContents.off("console-message", trace)
    const record=await js("JSON.parse(JSON.stringify(podmanProbe))")
    record.consoleErrors=consoleErrors
    console.log("Podman_PASS "+label+" "+JSON.stringify(record))
  }
}
