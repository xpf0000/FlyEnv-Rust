const fs = require("node:fs")
const path = require("node:path")
const assert = require("node:assert/strict")
module.exports = async ({ root, w, js, until, wait }) => {
  const temporalFailure = process.env.FLYENV_CAPTURE_MODE === "temporal-failure"
  if (temporalFailure) {
    w.setContentSize(1200, 800)
    for (const lang of ["zh", "en"]) {
      const query = {module:"temporal", lang, theme:"light", elementPlusLocale:"flyenv"}
      await w.loadFile(path.join(root, "capture-build/index.html"), {query})
      await until("document.querySelectorAll('.el-table__row').length === 2")
      await js("document.querySelector('.el-table__row:first-child button.status.start').click()")
      await until("document.querySelector('button.temporal-ui-button')")
      await js("document.querySelector('button.temporal-ui-button').click()")
      await until("document.querySelector('.el-message--error .wapper')")
      await wait(370)
      const text = await js("document.querySelector('.el-message--error .wapper').innerText")
      assert.equal(text, lang === "zh" ? "文件下载失败" : "Download file failed!")
      assert.deepEqual(await js("window.panelCalls"), ["uiServerInfo", "fetchUiLatest"])
      assert.equal(await js("document.querySelector('.temporal-ui-button').style.color"), "rgb(245, 108, 108)")
      assert.equal(await js("document.querySelectorAll('button.status.running').length"), 1)
      fs.writeFileSync(path.join(root, "original-temporal-" + lang + "-failed.png"), (await w.webContents.capturePage()).toPNG())
      console.log(lang, text)
    }
    return
  }
  const sizes = process.env.FLYENV_CAPTURE_MODE === "full" ?
    [[1200,"en","light"],[800,"zh","dark"],[1480,"zh","light"],[960,"en","light"],[961,"en","light"]] : [[1200,"en","light"]]
  const tabs = ".soft-index-panel > .el-radio-group > .el-radio-button"
  const sources = ".version-manager .el-radio-button"
  const more = ".el-table__row:first-child td:last-child button.status"
  const visibleMenu = ".host-list-poper[aria-hidden=false] .host-list-menu"
  const click = (selector, index = 0) => js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const labels = selector => js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].map(e=>e.innerText.trim())")
  const capture = async name => {
    await wait(340)
    assert.equal(await js("document.querySelectorAll('.aside .top-tool > li').length"), 4, name)
    assert.equal(await js("document.querySelectorAll('.aside .setup-menu > li').length"), 1, name)
    assert.equal(await js("!!document.querySelector('.menu .active .icon-block.run')"), name.endsWith("-running"), name)
    const boxes = await js(`[...document.querySelectorAll(
      ".aside .top-tool,.aside .module-type,.menu .active,.menu .active .icon-block,.menu .active .icon-block svg,.soft-index-panel>.el-radio-group>.el-radio-button,.el-card,.el-card__header,.el-table__row,.el-table-v2__row,th.el-table__cell,.version-manager .el-radio-button,.el-table__empty-text,.el-card__footer,.el-card__footer button,.el-collapse-item__header,.monaco-editor,.card-header .left,.card-header .left button,.card-header .left svg,.module-config .el-card__header .el-radio-button"
    )].filter(e=>e.offsetWidth||e instanceof SVGElement).map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      return [e.classList[0]||e.localName,e.innerText?.trim().slice(0,55),x,y,width,height]
    })`)
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  for (const [width, lang, theme] of sizes) {
    w.setContentSize(width, width === 800 ? 600 : 800)
    for (const module of ["consul","etcd","rnacos","temporal","temporal-cli"]) {
      const query = { module, lang, theme, elementPlusLocale: "flyenv" }
      const key = [module, width, lang, theme].join("-")
      const load = extra => w.loadFile(path.join(root, "capture-build/index.html"), { query: { ...query, ...extra } })
      await load({})
      await until("document.querySelector('.menu .active .icon-block svg') && document.querySelectorAll('.el-table__row').length===2")
      const names = await labels(tabs)
      assert.equal(names.length, module === "etcd" ? 5 : 4)
      assert.equal((await labels("th.el-table__cell")).length, 7)
      await capture(key + "-service")
      if (width === 960 || width === 961) continue
      if (width === 1200) {
        const center = await js("document.querySelector(" + JSON.stringify(more) + ").getBoundingClientRect().toJSON()")
        w.webContents.sendInputEvent({ type: "mouseMove", x: Math.floor(center.x + center.width / 2),
          y: Math.floor(center.y + center.height / 2) })
        await until("document.querySelector(" + JSON.stringify(visibleMenu) + ")")
        const items = await labels(visibleMenu + " > li")
        assert.deepEqual(items, ["Add To PATH", "Set Alias"])
        await capture(key + "-menu")
        const panel = await js("document.querySelector(" + JSON.stringify(visibleMenu) + ").getBoundingClientRect().toJSON()")
        const frame = ({ x, y, width, height }) => [x, y, width, height]
        console.log(key, "menu", JSON.stringify({ items, trigger: frame(center), panel: frame(panel) }))
        w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
        await until("!document.querySelector(" + JSON.stringify(visibleMenu) + ")")
      }
      await click(".el-table__row:first-child button.status.start")
      await until("document.querySelector('button.status.running') && document.querySelector('.menu .active .icon-block.run')")
      await capture(key + "-running")
      await click(".el-table__row:first-child button.status.running")
      await until("document.querySelector('.el-table__row:first-child button.status.start') && !document.querySelector('.menu .active .icon-block.run')")
      await click(tabs, 1)
      await until("document.querySelectorAll('.el-table-v2__row').length===2")
      const brew = ["consul","etcd","rnacos"].includes(module)
      assert.deepEqual(await labels(sources), module === "consul" ? ["Static","Homebrew","MacPorts"] : brew ? ["Static","Homebrew"] : ["Static"])
      await capture(key + "-static")
      if (brew) {
        await click(sources, 1)
        await until("document.querySelector('.version-manager .el-table__row')")
        await capture(key + "-brew")
      }
      if (module === "consul") {
        await click(sources, 2)
        await until("document.querySelector('.version-manager .el-table__row')")
        await capture(key + "-port")
      }
      for (let i = 2; i < names.length; i++) {
        await click(tabs, i)
        await until("visibleEditorValues().some(t=>t.trim())")
        await capture(key + "-tab" + i)
        const buttons = ".module-config .el-card__header .el-radio-button"
        const sections = await labels(buttons)
        const expected = module === "temporal" ? (i === 2 ? ["Server", "UI"] : ["server-out", "server-error", "ui-out", "ui-error"]) :
          module === "rnacos" && i === 3 ? (lang === "zh" ? ["日志", "错误日志"] : ["Log", "Error Log"]) : []
        assert.deepEqual(sections, expected)
        for (let j = 1; j < sections.length; j++) {
          const before = await js("visibleEditorValues()[0]")
          await click(buttons, j)
          await until("visibleEditorValues().some(t=>t.trim() && t!==" + JSON.stringify(before) + ")")
          await capture(key + "-tab" + i + "-" + j)
        }
      }
      await load({ empty:"1" })
      await until("document.querySelector('.el-table-v2__row')")
      await click(tabs,0)
      await until("document.querySelector('.el-table__empty-text')")
      assert.equal(await js("document.querySelectorAll(" + JSON.stringify(more) + ").length"), 0)
      await capture(key + "-empty")
    }
  }
}
