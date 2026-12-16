const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const height = 800
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const click = (selector, index = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const model = (value) =>
    until("visibleEditorValues().some(t=>t.includes(" + JSON.stringify(value) + "))")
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
      '#container,.aside,.aside .icon-block,.aside .icon-block svg,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.table-header,.table-header .left,.status,.table-header button,.el-table-v2__row-cell,.dialog-footer button,.path-choose,.path-choose input,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,th,.el-table__row,.el-table__empty-text,.el-table-v2__header-cell,.el-table-v2__row,.monaco-editor,.minimap,.tool,.el-card__footer button,.el-message,.el-dialog,.el-dialog__footer button,.el-form-item,.el-form-item__error,.el-select,.el-input,.el-select-dropdown__item,.el-table__expanded-cell,.el-dropdown-menu__item,.el-message-box,.el-drawer,.el-switch,.command-btn,.el-collapse-item__header,.app-html-block,.el-form-item__label,.el-button,.host-list-menu,.host-list-menu li,.el-pagination,.skill-view-content,.xterm,.vp-doc,.el-message-box__btns button'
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
    console.log("Hermes_LAYOUT " + JSON.stringify({ name, lang, theme, viewport, boxes }))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const windows = [
    [1200, "en", "light"],
    [900, "zh", "dark"],
  ]
  for (const [width, lang, theme] of windows) {
    w.setContentSize(width, height)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    const flag = "hermes",
      label = [lang, width, theme, flag].join("-")
    const take = (s) => shot(label + "-" + s, width, lang, theme)
    const shown = (s) =>
      "[...document.querySelectorAll(" +
      JSON.stringify(s) +
      ")].filter(e=>e.getBoundingClientRect().width && getComputedStyle(e).visibility!=='hidden')"
    const hit = (s, i = 0) => js(shown(s) + "[" + i + "].click()")
    const count = (s, n) => until(shown(s) + ".length===" + n)
    const text = (value) => until("document.body.innerText.includes(" + JSON.stringify(value) + ")")
    const input = async (s, v) => {
      await js(
        "(()=>{const e=" +
          shown(s) +
          "[0]; e.value=" +
          JSON.stringify(v) +
          "; e.dispatchEvent(new Event('input',{bubbles:true}))})()",
      )
      await wait(90)
    }
    const rows = ".el-table__row",
      group = ".el-card__header .el-radio-button"
    const items = ".host-list-menu li",
      opener = rows + " td:last-child [aria-describedby], " + rows + " td:last-child [class*='w-[30px]']"
    const hover = (index, type) =>
      js(shown(opener) + "[" + index + "].dispatchEvent(new MouseEvent('" + type + "'))")
    const menu = async (i, n) => {
      await hover(i, "mouseenter")
      await count(items, n)
    }
    const leave = async (i) => {
      await hover(i, "mouseleave")
      await wait(510)
    }
    const cancelDialog = async (name) => {
      await count(".el-message-box", 1)
      await take(name)
      await hit(".el-message-box__btns button")
      await count(".el-message-box", 0)
    }
    const closeDrawer = async () => {
      await js(
        shown(".el-drawer .nav .cursor-pointer") +
          "[0].dispatchEvent(new MouseEvent('click',{bubbles:true}))",
      )
      await count(".el-drawer", 0)
    }
    const task = async (name, footer) => {
      await count(".xterm", 1)
      await until("typeof hermesProbe.finish==='function'")
      await take(name)
      await js("hermesProbe.finish(); delete hermesProbe.finish")
      await count(footer + ".el-button--primary", 1)
      await take(name + "-done")
      await hit(footer)
      await count(".xterm", 0)
    }
    await live(theme, lang, flag, true, false)
    await until(visible(".app-html-block"))
    await count(tabs, 5)
    await take("missing")
    await js("hermesProbe.hold='checkInstalled'")
    await hit(".card-header > button")
    await count(".refresh-icon.fa-spin", 1)
    await take("loading")
    await js("hermesProbe.resume()")
    await until(visible(".app-html-block"))
    const footer = ".el-card__footer button"
    await hit(".card-header .left button")
    await hit(".el-card__body button")
    await task("install", footer)
    await until(visible(".app-html-block"))
    await js("hermesProbe.installed=true")
    await click(".card-header > button")
    await until(visible(".command-btn"))
    await take("installed")
    await hit(".el-collapse-item__header", 1)
    await hit(".el-collapse-item__header", 2)
    await take("commands")
    const headers = ".el-collapse-item__header"
    await count(headers, 12)
    for (let i = 0; i < 3; i++) await hit(headers, i)
    await wait(380)
    await take("collapsed")
    for (const [i, name] of [
      [2, "gateway"],
      [4, "providers"],
      [6, "memory"],
      [8, "logs"],
      [10, "dashboard"],
    ]) {
      await hit(headers, i)
      await hit(headers, i + 1)
      await wait(390)
      await js(shown(headers) + "[" + i + "].scrollIntoView({block:'start',inline:'nearest'})")
      await take("commands-" + name)
      await hit(headers, i)
      await hit(headers, i + 1)
      await wait(330)
    }
    await hit(headers, 0)
    await hit(headers, 1)
    await js(shown(headers) + "[0].scrollIntoView({block:'start',inline:'nearest'})")
    await wait(380)
    await js(shown(".command-btn") + ".find(e=>e.innerText.trim()==='hermes chat -q').click()")
    await count(".xterm", 1)
    await until("hermesProbe.commands.some(s=>s==='hermes chat -q ')")
    await take("command-input")
    await hit(footer)
    await count(".xterm", 0)
    await hit(".command-btn")
    await task("command", footer)
    const gateway = ".el-form-item__content > button"
    await js("hermesProbe.hold='startGateway'")
    await hit(gateway)
    await until("typeof hermesProbe.resume==='function'")
    await take("starting")
    await js("hermesProbe.resume()")
    await count(".aside .icon-block.run", 1)
    await count(".el-message", 0)
    await take("running")
    await hit(lang === "en" ? ".aside .el-switch" : gateway)
    await count(".aside .icon-block.run", 0)
    await js("hermesProbe.failGateway=true")
    await hit(gateway)
    await count(".el-message--error", 1)
    await take("gateway-error")
    await count(".el-message", 0)
    await hit(tabs, 1)
    await count(group, 3)
    for (const [i, name, value] of [
      [0, "config", "preview-model"],
      [1, "env", "PREVIEW_MODE"],
      [2, "soul", "Preview assistant"],
    ]) {
      if (i) await hit(group, i)
      await model(value)
      await take(name)
    }
    await hit(tabs, 2)
    await count(group, 2)
    await model("gateway started")
    await take("gateway-log")
    await hit(group, 1)
    await model("hermes started")
    await take("hermes-log")
    await hit(tabs, 4)
    await count(rows, 3)
    await take("sessions")
    const search = ".el-card__body .el-input input"
    await input(search, "REVIEW")
    await count(rows, 1)
    await take("sessions-filter")
    await hit(rows + " button")
    await cancelDialog("session-delete")
    await hit(rows + " button")
    await count(".el-message-box", 1)
    await hit(".el-message-box__btns button", 1)
    await task("session-task", footer)
    await input(search, "unmatched")
    await count(rows, 0)
    await take("sessions-empty")
    await js("hermesProbe.hold='listSessions'")
    await hit(".card-header button")
    await count(".el-loading-mask", 1)
    await take("sessions-busy")
    await js("hermesProbe.resume()")
    await js("hermesProbe.hold='listInstalledSkills'")
    await hit(tabs, 3)
    await count(".refresh-icon.fa-spin", 1)
    await take("skills-loading")
    await js("hermesProbe.resume()")
    await count(rows, 3)
    await count(group, 8)
    await take("skills")
    await hit(".card-header button")
    await hit(".card-header button", 1)
    await hit(rows + " td:first-child .cursor-pointer")
    await hit(rows + " td:nth-child(2) .cursor-pointer")
    await input(search, "WRITING")
    await count(rows, 1)
    await take("skills-filter")
    await input(search, "empty")
    await count(rows, 0)
    await take("skills-empty")
    await input(search, "")
    await count(rows, 3)
    await menu(0, 3)
    await take("builtin-menu")
    await leave(0)
    await menu(1, 5)
    await take("hub-menu")
    await hit(items, 2)
    await leave(1)
    await cancelDialog("uninstall")
    await menu(0, 3)
    await hit(items, 1)
    await leave(0)
    await cancelDialog("reset")
    await menu(2, 5)
    await take("local-menu")
    await hit(items, 4)
    await leave(2)
    await take("enabled")
    await count(".el-message", 0)
    await menu(1, 5)
    await hit(items)
    await leave(1)
    await model("Review project changes")
    await take("skill-both")
    const views = ".el-drawer .nav > div:last-child > div"
    await hit(views)
    await take("skill-code")
    await hit(views, 2)
    await take("skill-preview")
    await closeDrawer()
    const sources = ["all", "official", "skills-sh", "well-known", "github", "clawhub", "lobehub"]
    for (const [i, name] of sources.entries()) {
      await js(shown(group) + "[" + (i + 1) + "].scrollIntoView({block:'nearest',inline:'nearest'})")
      await hit(group, i + 1)
      await text("check-1")
      await take("skills-" + name)
    }
    await js(shown(group) + "[1].scrollIntoView({block:'nearest',inline:'nearest'})")
    await hit(group, 1)
    await hit(".el-pagination .btn-next")
    await text("check-2")
    await take("skills-page")
    await hit(".el-pagination .el-select__wrapper")
    await count(".el-select-dropdown__item", 3)
    await take("page-sizes")
    await hit(".el-select-dropdown__item")
    await count(".el-select-dropdown__item", 0)
    await input(search, "unmatched")
    await hit(".el-card__body button.el-button--primary")
    await count(rows, 0)
    await take("online-empty")
    await hit(".el-card__body button.el-button", 1)
    await count(rows, 3)
    await input(search, "check")
    await hit(".el-card__body button.el-button--primary")
    await count(rows, 1)
    await take("skills-search")
    await menu(0, 2)
    await take("online-menu")
    await hit(items)
    await leave(0)
    await count(".el-drawer", 1)
    await take("skill-inspect")
    await closeDrawer()
    await menu(0, 2)
    await hit(items, 1)
    await task("skill-install", ".el-card__body button.el-button")
    const record = await js("JSON.parse(JSON.stringify(hermesProbe))")
    assert.deepEqual(record.errors, [])
    assert.equal(record.commands.length, 5)
    console.log("Hermes_PASS " + label + " " + JSON.stringify(record))
  }
}
