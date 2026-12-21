const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  for (const [width, height, lang, theme] of [[1200,800,"en","light"], [800,600,"zh","dark"]]) {
    w.setContentSize(width, height)
    await w.loadFile(path.join(root, "capture-build/index.html"), {query:{selected:"1",lang,theme,elementPlusLocale:"flyenv"}})
    const capture = async name => {
      await wait(500)
      const layout = await js(`[...document.querySelectorAll(".main-right-panel,.el-card,.el-card__header,.el-card__footer,th,.el-table__row,.el-table-v2__row,.monaco-editor")].filter(e=>e.offsetWidth).map(e=>[e.className,...["x","y","width","height"].map(k=>e.getBoundingClientRect()[k])])`)
      assert.deepEqual(await js("[innerWidth,innerHeight]"), [width,height])
      console.log(width,name,JSON.stringify(layout))
      fs.writeFileSync(path.join(root, "original-mongodb-" + width + "-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
    }
    const tab = i => js("document.querySelectorAll('.soft-index-panel>.el-radio-group .el-radio-button')[" + i + "].click()")
    await until("document.querySelectorAll('.el-table__row').length===2")
    await capture("service")
    await tab(2)
    await until("visibleEditorValues().some(t=>t.includes('/data-7.0'))")
    await capture("config")
    await tab(3)
    await until("visibleEditorValues().some(t=>t.includes('Waiting for connections'))")
    await capture("log")
    await tab(1)
    await until("document.querySelector('.version-manager')")
    await js("document.querySelectorAll('.version-manager .el-radio-button')[1].click()")
    await until("document.body.innerText.includes('6.0.7')")
    await capture("port")
  }
}
