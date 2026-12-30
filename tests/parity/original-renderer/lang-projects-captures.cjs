const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const click = (selector) => js("document.querySelector(" + JSON.stringify(selector) + ").click()")
  const labels = (selector) =>
    js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())")
  const shot = async (name, selector) => {
    await wait(460)
    const boxes =
      await js(`[...document.querySelectorAll(${JSON.stringify(selector)})].filter(e=>e.offsetWidth).map(e=>{
        const {x,y,width,height}=e.getBoundingClientRect()
        const s=getComputedStyle(e)
        return [e.classList[0]||e.localName,e.innerText.trim().slice(0,52),x,y,width,height,s.fontSize,s.color]
      })`)
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(
      path.join(root, "original-" + name + ".png"),
      (await w.webContents.capturePage()).toPNG(),
    )
  }

  const move = (x = 2, y = 2) => w.webContents.sendInputEvent({ type: "mouseMove", x, y })
  const hover = async selector => {
    const xy = await js("(() => {const r=document.querySelector(" + JSON.stringify(selector) +
      ").getBoundingClientRect();return [Math.round(r.x+r.width/2),Math.round(r.y+r.height/2)]})()")
    move(...xy)
  }
  const menu = async () => {
    await hover(".el-table__row td:last-child .status")
    await until("document.querySelector('.host-list-menu')?.offsetWidth")
  }
  const closeDrawer = async () => {
    await click(".el-drawer .nav .left")
    await until("!document.querySelector('.el-drawer')")
  }
  if (process.env.FLYENV_CAPTURE_MODE === "files") {
    for (const [kind, width, height, titles, target, body, buttons] of [
      ["config", 1200, 800, ["First", "Second", "External"], 1, "active=1\n", 5],
      ["log", 860, 640, ["Log", "Error Log", "Audit"], 2, "project 0 audit.log\n", 3],
    ]) {
      w.setContentSize(width, height)
      await w.loadFile(path.join(root, "capture-build/index.html"), {
        query: { module: "composer", language: "node", lang: "en", theme: "light", documents: "1" },
      })
      await until("document.querySelectorAll('.el-table__row').length===2")
      await js("window.openProjectFile(" + JSON.stringify(kind) + ")")
      const tabs = ".el-drawer .el-radio-group .el-radio-button"
      await until("document.querySelectorAll('" + tabs + "').length===3")
      assert.deepEqual(await labels(tabs), titles)
      await js("document.querySelectorAll('" + tabs + "')[" + target + "].click()")
      await until("window.visibleEditorValues()[0]===" + JSON.stringify(body))
      assert.deepEqual(await js("[innerWidth,innerHeight]"), [width, height])
      assert.equal(await js("document.querySelector('.el-drawer').offsetWidth"), width * 0.75)
      assert.equal((await labels(".el-drawer .el-button")).length, buttons)
      await shot("node-project-" + kind, ".el-drawer,.el-drawer .el-radio-group,.el-drawer .el-button,.el-drawer .monaco-editor")
    }
    return
  }
  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    for (const language of ["node", "python", "golang"]) {
      const prefix = lang + "-" + language
      w.setContentSize(width, 800)
      move()
      await w.loadFile(path.join(root, "capture-build/index.html"), {
        query: { module: "composer", language, lang, theme },
      })
      await until("document.querySelectorAll('.el-table__row').length===2")
      assert.deepEqual(await js("[innerWidth,innerHeight]"), [width,800])
      assert.equal(await js("tabs." + language), 0)
      const tabs = await labels(".soft-index-panel>.el-radio-group .el-radio-button")
      assert.equal(tabs.length, language === "python" ? 4 : 5)
      assert.equal(tabs[0], await js("document.querySelector('.card-header .left span').innerText.trim()"))
      assert.ok(await js("document.querySelector('.el-table__row').innerText.includes('http://127.0.0.1:3000')"))
      assert.equal((await labels("thead th")).length, 7)
      await shot(prefix + "-list", ".card-header,.el-radio-button,th,.el-table__row,.project-list-cell-id,.el-button")
      if (language === "node") {
        await click(".card-header button")
        await until("document.querySelector('.host-edit .nav button')?.offsetWidth")
        assert.equal(await js("document.querySelector('.host-edit .port-set input').value"), "3000")
        await shot(prefix + "-add", ".el-drawer,.host-edit .nav,.plant-title,.main-wapper .main,.host-edit input,.host-edit textarea")
        await closeDrawer()
        await click(".el-table__row .el-dropdown button")
        await until("document.querySelectorAll('.el-dropdown-menu__item').length===3")
        await shot(prefix + "-ports", ".el-dropdown-menu,.el-dropdown-menu__item")
        await click(".card-header .left span")
        await until("!document.querySelector('.el-dropdown-menu')?.offsetWidth")
      }
      await js("document.querySelector('.el-table__row td:nth-child(4)').dispatchEvent(new MouseEvent('dblclick',{bubbles:true}))")
      await until("document.querySelector('.el-table__row .el-select__wrapper')?.offsetWidth")
      await click(".el-table__row .el-select__wrapper")
      await until("document.querySelector('.el-select-dropdown__item')?.offsetWidth")
      const choices = await labels(".el-select-dropdown__item")
      assert.equal(choices.length, 3)
      assert.ok(choices[1].includes("/" + language + "/"))
      await shot(prefix + "-quick", ".el-table__row input,.el-table__row .el-select__wrapper,.el-select-dropdown__item")
      await js("document.querySelector('input[inputmode=numeric]').dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}))")
      await until("!document.querySelector('.el-table__row .el-select__wrapper')")
      await js("(() => {const w=document.querySelector('.el-table__body-wrapper .el-scrollbar__wrap'); w.scrollLeft=w.scrollWidth})()")
      await wait(220)
      await menu()
      const items = await labels(".host-list-menu li")
      assert.equal(items.length, 14)
      assert.ok(items.some(item => item.includes(({node:"package.json",python:"PyCharm",golang:"GoLand"})[language])))
      await shot(prefix + "-menu", ".host-list-poper,.host-list-menu li,.el-table__row .status")
      await click(".host-list-menu li:nth-child(2)")
      move()
      await until("document.querySelector('.host-edit .nav button')?.offsetWidth")
      assert.equal(await js("document.querySelector('.host-edit input').value"), "Local API")
      await shot(prefix + "-edit", ".el-drawer,.host-edit .nav,.plant-title,.main-wapper .main,.host-edit input,.host-edit textarea")
      await closeDrawer()
      if (language === "node") {
        await menu()
        await click(".host-list-menu li:nth-child(3)")
        move()
        await until("document.querySelector('.host-vhost')?.innerText.includes('^5.1.0')")
        await shot(prefix + "-package", ".el-drawer,.host-vhost .nav,.host-vhost .el-card,.host-vhost th")
        await closeDrawer()
      }
      await menu()
      await click(".host-list-menu li:nth-last-child(2)")
      move()
      await until("document.querySelector('.host-sort .el-slider__runway')?.offsetWidth")
      await shot(prefix + "-sort", ".host-sort-poper,.host-sort .el-slider__runway,.host-sort .el-slider__button")
    }
  }
}
