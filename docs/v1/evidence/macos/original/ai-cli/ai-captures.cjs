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
    await wait(355)
    const boxes = await js(`[...document.querySelectorAll(
      '#container,.aside,.aside .icon-block,.aside .icon-block svg,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.table-header,.table-header .left,.status,.table-header button,.el-table-v2__row-cell,.dialog-footer button,.path-choose,.path-choose input,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,th,.el-table__row,.el-table__empty-text,.el-table-v2__header-cell,.el-table-v2__row,.monaco-editor,.minimap,.tool,.el-card__footer button,.el-message,.el-dialog,.el-dialog__footer button,.el-form-item,.el-form-item__error,.el-select,.el-input,.el-select-dropdown__item,.el-table__expanded-cell,.el-dropdown-menu__item,.el-message-box,.el-drawer,.el-switch,.command-btn,.el-collapse-item__header,.app-html-block,.el-form-item__label,.el-button'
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
    console.log("AI_LAYOUT " + JSON.stringify({name, lang, theme, viewport, boxes}))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const windows = [[1200, "en", "light"], [900, "zh", "dark"]]
  for (const [width, lang, theme] of windows) {
    w.setContentSize(width, height)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    for (const flag of ["kimi","claudeCode","codex","openCode","antigravity","copilotCli"]) {
      const extras=flag==="kimi"?["logs","sessions","mcp"]:
        ["claudeCode","codex"].includes(flag)?["sessions","plugins","mcp"]:
        flag==="openCode"?["sessions","mcp","stats","providers"]:["sessions","mcp","skills"]
      const label=[lang,width,theme,flag].join("-")
      const take=s=>shot(label+"-"+s,width,lang,theme)
      await live(theme,lang,flag,true,false)
      await until(visible(".app-html-block"))
      assert.equal((await labels(tabs)).length,extras.length+2)
      await take("missing")
      await js("aiProbe.installed=true")
      await click(".card-header > button")
      await until(visible(".command-btn"))
      await take("installed")
      for(const i of [1,2])await click(".el-collapse-item__header",i)
      await until("document.querySelectorAll('.el-collapse-item.is-active').length===3")
      await take("commands")
      await click(tabs,1)
      const switches=".el-card__footer .el-radio-button"
      if(!["openCode","copilotCli"].includes(flag)){
        await until(visible(switches))
        if(await js("document.querySelectorAll('.el-card__footer .el-radio-button')[1].classList.contains('is-active')")) await click(switches,0)
      }
      await model("preview")
      await take("config")
      if(!["openCode","copilotCli"].includes(flag)){
        await click(".el-card__footer .el-radio-button",1)
        await take("common")
      }
      for(const [i,name] of extras.entries()){
        await click(tabs,i+2)
        await wait(100)
        if(name==="sessions"){
          await until(visible(".el-collapse-item__header"))
          await click(".el-collapse-item__header")
          await until(visible(".el-table-v2__row"))
        } else if(name==="logs") await model("Session opened")
        else await until("document.body.innerText.includes("+JSON.stringify(({plugins:"Sample",mcp:"preview",skills:"review",stats:"24",providers:"demo"})[name])+")")
        await take(name)
        if(name==="mcp"){
          await click(".card-header .left button")
          await until(visible(".el-dialog"))
          await take("mcp-add")
          await click(".el-dialog__footer button")
          await wait(365)
        }
      }
      console.log("AI_PASS "+label)
    }
  }
}
