const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")
const { createHash } = require("node:crypto")

module.exports = async ({ root, w, js, until, wait }) => {
  const { rows } = JSON.parse(fs.readFileSync(path.join(root, "apache-profiles.json"), "utf8"))
  assert.equal(new Set(rows.map(row => row.bin)).size, 2)
  w.setContentSize(1200, 800)
  async function open(selected) {
    await w.loadFile(path.join(root, "capture-build", "index.html"), { query: { selected, running: "0" } })
    await until("document.querySelectorAll('.el-table__row').length === 2")
    assert.equal(await js("document.querySelectorAll('.el-radio-button').length"), 5)
    assert.equal(await js("document.querySelector('.el-table__row span.truncate.current').textContent.trim()"), rows[Number(selected)].version)
    assert.ok((await js("document.querySelector('.el-table__row .status.running').closest('tr').innerText")).includes(rows[0].version))
    assert.equal(await js("document.querySelectorAll('.el-table__row .status.start:not(:disabled)').length"), 1)
    for (const row of rows)
      assert.ok((await js("document.body.innerText")).includes(row.version))
  }
  async function capture(name) {
    await wait(200)
    fs.writeFileSync(path.join(root, "original-apache-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  async function inspect(tab, view, file) {
    await js("document.querySelectorAll('.el-radio-button')[" + tab + "].click()")
    const bytes = fs.readFileSync(path.join(root, file))
    await until("window.readModel().includes(" + JSON.stringify(bytes.toString("utf8")) + ")")
    if (view) await capture(view)
    console.log(file, bytes.length, createHash("sha256").update(bytes).digest("hex"))
  }
  await open("0")
  await capture("service")
  await inspect(2, "config", "apache-0.conf")
  await inspect(3, "error-log", "apache-error.log")
  await inspect(4, "access-log", "apache-access.log")
  await open("1")
  await capture("cross-selection")
  await inspect(2, null, "apache-1.conf")
  console.log("Two installed rows, five original tabs, per-bin config and shared error/access logs matched")
}
