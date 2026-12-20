const assert = require("node:assert/strict")
const { createHash } = require("node:crypto")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, until, js, wait }) => {
  const profiles = JSON.parse(fs.readFileSync(path.join(root, "mysql-family-profiles.json"), "utf8"))
  async function open(family, selected, running) {
    w.setContentSize(1200, 800)
    await w.loadFile(path.join(root, "capture-build", "index.html"), {query: {family, selected, running}})
    await until("document.querySelectorAll('.el-table__row').length === 2")
    if (running) {
      assert.equal(await js("document.querySelector('button.status.running').disabled"), false)
      assert.equal(await js("document.querySelector('button.status.start').disabled"), false)
    }
  }
  async function capture(name) {
    await wait(250)
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  if (profiles.mysql.manage) {
    await open("mysql", "9.6", "9.6")
    await capture("mysql-service")
    await js("document.querySelector('.el-table__row td:last-child button.status').dispatchEvent(new MouseEvent('mouseenter'))")
    await until("Array.from(document.querySelectorAll('.host-list-menu li')).some(li => li.textContent.trim() === 'Manage' && li.offsetWidth)")
    await js("Array.from(document.querySelectorAll('.host-list-menu li')).find(li => li.textContent.trim() === 'Manage' && li.offsetWidth).click()")
    await until("document.querySelector('.el-drawer .el-table__empty-text')")
    await wait(500)
    await capture("mysql-manage")
    await js("Array.from(document.querySelectorAll('.el-drawer button')).find(el => el.textContent.trim() === 'Add database').click()")
    await until("document.querySelector('.el-dialog input')")
    await wait(500)
    await capture("mysql-add")
    return
  }
  for (const family of ["mysql", "mariadb"]) {
    const { rows, order } = profiles[family]
    assert.equal(rows.length, 2)
    assert.equal(new Set(order).size, 2)
    for (const [index, series] of order.entries()) {
      if (index === 1) {
        await open(family, order[0], series)
        await capture(family + "-" + series + "-other-selection")
      }
      await open(family, series, series)
      await capture(family + "-" + series + "-service")
      for (const [tab, view] of [[2, "config"], [3, "error-log"], [4, "slow-log"]]) {
        await open(family, series, view === "config" ? "" : series)
        await js("document.querySelectorAll('.el-radio-button')[" + tab + "].click()")
        const prefix = family + "-" + series + "-" + view
        const expected = fs.readFileSync(path.join(root, prefix + ".txt"), "utf8")
        const matches = "window.readModel().some(text => text === " + JSON.stringify(expected) + ")"
        // Keep failures from dumping lengthy service log text into a terminal.
        await js("void (window.matchesSnapshot = () => " + matches + ")")
        await until("window.matchesSnapshot()")
        if (view !== "config") {
          const needle = view === "error-log" ? "ready for connections" : "flyenv-slow-proof-" + family + "-" + series
          assert.equal(await js("window.showLogMatch(" + JSON.stringify(needle) + ")"), true)
        }
        console.log(prefix, Buffer.byteLength(expected), createHash("sha256").update(expected).digest("hex"))
        await capture(prefix)
      }
    }
  }
}
