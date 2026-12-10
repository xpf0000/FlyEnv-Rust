const fs = require("node:fs")
const path = require("node:path")
const assert = require("node:assert/strict")
const { createHash } = require("node:crypto")

module.exports = async ({ root, w, until, js, wait }) => {
  w.setContentSize(860, 640)
  for (const major of ["7", "8"]) {
    for (const name of ["config", "log"]) {
      const mode = "redis-" + name
      await w.loadFile(path.join(root, "capture-build", "index.html"), { query: { mode, major, theme: "light" } })
      const text = fs.readFileSync(path.join(root, "redis-" + major + (name === "log" ? ".log" : ".conf")), "utf8")
      if (name === "config") {
        await until("document.querySelectorAll('.el-radio-button').length === 2")
        await js("document.querySelectorAll('.el-radio-button')[1].click()")
        await until("document.querySelectorAll('.grid .el-input input').length === 6")
      } else {
        await until("document.querySelector('.view-lines')?.textContent.includes('Redis')")
        assert.equal(await js("readModel()[0]"), text)
      }
      await wait(400)
      const state = await js("inspectPane()")
      if (name === "config") {
        assert.deepEqual(state.values, [text.match(/^port (\d+)$/m)[1], "300", "10000", "16", "", "0"])
        assert.deepEqual(state.checked, [true, true, false, true, false, false])
      } else {
        assert.ok(state.readOnly && state.minimap && state.footer === 3)
      }
      console.log(mode, major, JSON.stringify(state), createHash("sha256").update(text).digest("hex"))
      fs.writeFileSync(path.join(root, "original-redis-" + major + "-" + name + ".png"), (await w.webContents.capturePage(state.box)).toPNG())
    }
  }
}
