const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  for (const width of [800, 1200, 1500]) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, "capture-build", "index.html"), {query:{selected:"0", elementPlusLocale:"flyenv"}})
    await until("document.querySelectorAll('.el-table__row').length === 1 && document.querySelector('.aside .active .icon-block svg')?.getBoundingClientRect().width > 0")
    assert.equal(await js("document.querySelectorAll('.el-radio-button').length"), 5)
    async function capture(tab) {
      await wait(350)
      fs.writeFileSync(path.join(root, "original-nginx-" + width + "-" + tab + ".png"), (await w.webContents.capturePage()).toPNG())
    }
    await capture("service")
    await js("document.querySelectorAll('.el-radio-button')[4].click()")
    await until("document.querySelector('.module-config .monaco-editor')")
    await capture("access")
  }
}
