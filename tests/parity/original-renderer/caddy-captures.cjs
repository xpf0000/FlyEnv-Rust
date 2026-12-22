const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  for (const width of [800, 1200, 1440]) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, "capture-build", "index.html"), {query:{selected:"0", elementPlusLocale:"flyenv"}})
    await until("document.querySelectorAll('.el-table__row').length === 2 && document.querySelector('.aside .active .icon-block svg')?.getBoundingClientRect().width > 0")
    assert.equal(await js("document.querySelectorAll('.el-radio-button').length"), 4)
    async function capture(tab) {
      await wait(350)
      fs.writeFileSync(path.join(root, "original-caddy-" + width + "-" + tab + ".png"), (await w.webContents.capturePage()).toPNG())
    }
    await capture("service")
    if (width !== 1200) continue
    for (const [tab, file] of [[2, "Caddyfile"], [3, "caddy.log"], [1, "versions"]]) {
      await js("document.querySelectorAll('.el-radio-button')[" + tab + "].click()")
      if (tab !== 1) await until("window.readModel().includes(" + JSON.stringify(fs.readFileSync(path.join(root, file), "utf8")) + ")")
      else await until("document.body.innerText.includes('Caddy-2.11.9')")
      await capture(file)
    }
  }
}
