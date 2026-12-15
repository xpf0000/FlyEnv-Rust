const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const invoke = (fn, ...args) => js("(" + fn.toString() + ")(..." + JSON.stringify(args) + ")")
  const file = path.join(root, "capture-build/index.html")
  const tabs = ".soft-index-panel > .el-radio-group .el-radio-button"
  const sources = ".version-manager .el-radio-button"
  const projectRows = ".el-table__body .el-table__row"
  const form = ".host-edit"
  const scroll = form + " .el-scrollbar__wrap"
  const menu = ".host-list-poper .host-list-menu"
  const lead = ".card-header, .el-table__header th, .el-table__row, .el-table__empty-text"
  const defaultBoxes = "#container, .aside, .aside li, .aside .el-switch, .soft-index-panel, " + tabs + ", .main-block, "
  const measure = (selectors) => invoke(list => {
    return Object.fromEntries(list.map(selector => {
      const nodes = [...document.querySelectorAll(selector)].filter(e => e.offsetWidth && e.offsetHeight)
      return [selector, nodes.map(el => {
        const rect = el.getBoundingClientRect()
        const style = getComputedStyle(el)
        return { text: el.innerText.trim().slice(0, 130), x: rect.x, y: rect.y, width: rect.width,
          height: rect.height, color: style.color, background: style.backgroundColor, font: style.fontSize,
          weight: style.fontWeight, visible: rect.bottom > 0 && rect.top < innerHeight && rect.left < innerWidth }
      })]
    }))
  }, selectors.split(", "))
  const labels = selector => invoke(sel => [...document.querySelectorAll(sel)]
    .filter(e => e.offsetWidth && e.offsetHeight).map(e => e.innerText.trim()), selector)
  const click = (selector, at = 0) => invoke((s, i) => document.querySelectorAll(s)[i].click(), selector, at)
  const shot = async (prefix, state, selectors) => {
    await wait(320)
    const record = {
      prefix, state,
      viewport: await js("[innerWidth, innerHeight, devicePixelRatio]"),
      tableScrollWidth: await js("document.querySelector('.el-table__body-wrapper .el-scrollbar__wrap')?.scrollWidth ?? null"),
      boxes: await measure(defaultBoxes + selectors),
    }
    console.log("FLUTTER_LAYOUT " + JSON.stringify(record))
    const png = (await w.webContents.capturePage()).toPNG()
    fs.writeFileSync(path.join(root, "original-" + prefix + "-" + state + ".png"), png)
  }
  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    const prefix = lang + "-" + width + "-" + theme
    w.setContentSize(width, 800)
    await w.loadFile(file, { query: { module: "flutter", lang, theme, elementPlusLocale: "flyenv" } })
    await until("document.querySelectorAll('.fg-sc').length===5")
    assert.deepEqual(await labels(tabs), lang === "en" ?
      ["General","Flutter Projects","Service","Version","Android"] : ["General","Flutter 项目","服务","版本管理","Android"])
    assert.match(await js("document.body.innerText"), /5\/7 ready/)
    const dashboard = ".fg-sc, .el-card, .el-tabs__item, .el-button"
    await shot(prefix, "general", dashboard)
    await click(".fg-search-head button")
    await until("document.querySelector('.fg-search-list')?.offsetWidth")
    await shot(prefix,"search",dashboard+", .fg-search-list")
    await click(".fg-search-head button")
    await invoke(s => { const e=document.querySelector(s);e.scrollTop=e.scrollHeight }, ".fg-left .el-scrollbar__wrap")
    await shot(prefix,"snapshot",dashboard)
    await invoke(s => { document.querySelector(s).scrollTop=0 }, ".fg-left .el-scrollbar__wrap")
    for (const pane of ["pub","build","quality","doctor-cmd"]) {
      await click("#tab-" + pane)
      await shot(prefix, pane, dashboard)
    }
    await click(tabs, 1)
    await until("document.querySelector('.el-table__empty-text')?.offsetWidth")
    await shot(prefix, "empty", lead)
    await js("window.showProjects()")
    await until("document.querySelectorAll('.el-table__body .el-table__row').length === 2")
    await shot(prefix, "projects", lead)
    const drawer = async (name, size) => {
      await until("document.querySelector('.host-edit .nav')?.offsetWidth")
      await wait(600)
      assert.equal(await js("document.querySelector('.host-edit').closest('.el-drawer').offsetWidth"),size)
      const targets = ".host-edit-drawer, .host-edit .nav, .host-edit .el-button, .host-edit .el-input"
      await shot(prefix,name,targets)
      await invoke(sel=>{const e=document.querySelector(sel);e.scrollTop=e.scrollHeight},scroll)
      await shot(prefix,name+"-bottom",targets)
      await click(form + " .nav .left")
      await until("!document.querySelector('.host-edit')")
    }
    await click(".card-header button")
    await drawer("create",520)
    await js("const wrap=document.querySelector('.el-table__body-wrapper .el-scrollbar__wrap'); wrap.scrollLeft=wrap.scrollWidth")
    await wait(200)
    const [x,y] = await js("(()=>{const r=document.querySelector('.el-table__row td:last-child .status').getBoundingClientRect();return [Math.floor(r.x+r.width/2),Math.floor(r.y+r.height/2)]})()")
    w.webContents.sendInputEvent({ type: "mouseMove", x, y })
    await until("document.querySelector('.host-list-poper .host-list-menu')?.offsetWidth")
    await invoke(selector=>[...document.querySelectorAll(selector)].find(e=>e.innerText.includes("(Flutter)")).click(),menu+" li")
    await drawer("edit",620)
    await click(tabs,2)
    await until("document.querySelectorAll('.el-table__body .el-table__row').length === 3")
    assert.equal(await js("window.requestedVersions"), "flutter")
    await shot(prefix,"service",lead)
    await click(tabs,3)
    await until("document.querySelector('.el-table-v2__row')")
    const items = ".el-table-v2__row .truncate"
    assert.ok((await labels(items)).includes("3.41.9"))
    await shot(prefix,"stable",sources+", .el-table-v2__row")
    await invoke(sel=>[...document.querySelectorAll(sel)].find(e=>e.innerText.trim()==="Beta").click(),sources)
    await wait(350)
    assert.ok((await labels(items)).includes("3.42.0-0.1.pre"))
    await shot(prefix,"beta",sources+", .el-table-v2__row")
    await click(tabs,4)
    await until("document.body.innerText.includes('Android Toolchain')")
    await shot(prefix,"android",lead+", .el-button")
    const android = ".version-manager .el-scrollbar.p-5 > .el-scrollbar__wrap"
    await invoke(s => { document.querySelector(s).scrollTop=480 }, android)
    await shot(prefix,"android-devices",lead+", .el-button")
    await invoke(s => { const e=document.querySelector(s);e.scrollTop=e.scrollHeight }, android)
    await shot(prefix,"android-doctor",lead+", .el-button")
    await click(tabs,0)
    await js("window.missingSDK()")
    await click(tabs,4)
    await until("document.querySelector('.el-alert')?.offsetWidth")
    await shot(prefix,"android-missing",lead+", .el-alert, .el-button")
    console.log("FLUTTER_PASS " + prefix)
  }
}
