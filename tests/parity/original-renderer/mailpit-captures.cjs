const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")
module.exports = async ({ root, w, until, js, wait }) => {
  const rows = JSON.parse(fs.readFileSync(path.join(root, "mailpit-rows.json")))
  assert.equal(rows.filter(row => row.run).length, 1)
  w.setContentSize(1200, 800)
  await w.loadFile(path.join(root, "capture-build", "index.html"))
  await until("document.querySelectorAll('.service-table .el-table__row').length===2")
  const actual = await js("Array.from(document.querySelectorAll('.el-table__row'), row => row.innerText)")
  rows.forEach((row, i) => { assert.ok(actual[i].includes(row.version)); assert.ok(actual[i].includes(row.path)) })
  const chosen = await js("document.querySelector('.service-table .current').innerText")
  assert.equal(chosen.trim(), rows.find(row => row.run).version)
  const tabs = await js("Array.from(document.querySelectorAll('.el-radio-button__inner'), el => el.innerText)")
  assert.equal(tabs.length, 4)
  await until("!!document.querySelector('.card-header .left button.button svg')")
  await wait(250)
  fs.writeFileSync(path.join(root, "original-mailpit-service.png"), (await w.webContents.capturePage()).toPNG())
  await w.loadFile(path.join(root, "capture-build", "index.html"), { query: { state: "stopped" } })
  await until("document.querySelectorAll('.service-table .el-table__row').length===2")
  assert.equal(await js("!!document.querySelector('.card-header .left button.button')"), false)
  for (const width of [800, 1440]) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, "capture-build", "index.html"), {
      query: { state: "stopped", lang: "zh", theme: "dark", single: "1" },
    })
    await until("document.querySelectorAll('.service-table .el-table__row').length===1")
    assert.equal((await js("document.querySelector('.service-table .current').innerText")).trim(), rows[0].version)
    await wait(400)
    fs.writeFileSync(path.join(root, "original-mailpit-" + width + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  console.log(`Pinned Mailpit service, selected/running ${chosen}, two rows and inbox control. Tabs ${tabs.join(' / ')}`)
}
