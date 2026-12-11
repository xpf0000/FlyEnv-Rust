const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")
const { createHash } = require("node:crypto")

module.exports = async ({ root, w, js, until, wait }) => {
  const { rows } = JSON.parse(fs.readFileSync(path.join(root, "postgresql-profiles.json"), "utf8"))
  assert.deepEqual(rows.map((row) => row.version.split(".")[0]).sort(), ["17", "18"])
  async function open(selected, running, width, height, compact = false) {
    w.setContentSize(width, height)
    await w.loadFile(path.join(root, "capture-build", "index.html"), { query: { selected, running, compact: String(compact) } })
    await until("document.querySelectorAll('.el-table__row').length === 2")
  }
  async function capture(name) {
    await wait(250)
    fs.writeFileSync(
      path.join(root, "original-postgresql-" + name + ".png"),
      (await w.webContents.capturePage()).toPNG(),
    )
  }
  const header = "document.querySelector('.card-header')"
  const edit = header + ".querySelector('span.cursor-pointer + button')"
  const row = (major) => rows.find((record) => record.version.split(".")[0] === major)
  await open("17", "", 1200, 800)
  assert.equal(
    await js(header + ".querySelector('span.cursor-pointer').innerText.trim()"),
    row("17").directory,
  )
  assert.equal(await js(edit + ".disabled"), false)
  await capture("service")
  await js(edit + ".click()")
  await until("window.profileSaves === 1")
  assert.equal(
    await js(header + ".querySelector('span.cursor-pointer').innerText.trim()"),
    "/read-only-fixture/chosen",
  )
  await open("17", "18", 860, 640)
  // The original computes runningDataDir but its getter still displays the selected installation.
  assert.equal(
    await js(header + ".querySelector('span.cursor-pointer').innerText.trim()"),
    row("17").directory,
  )
  assert.equal(await js(edit + ".disabled"), true)
  assert.equal(await js("document.querySelector('button.status.start').disabled"), false)
  await capture("running")
  for (const major of ["17", "18"]) {
    await open(major, major, 1200, 800)
    await capture(major + "-service")
    for (const [tab, view, suffix] of [
      [2, "config", "conf"],
      [3, "log", "log"],
    ]) {
      // The native shell keeps the collapsed sidebar after the 17-selected/18-running narrow state.
      await open(major, view === "config" ? "" : major, 1200, 800, view === "log" && major === "18")
      await js("document.querySelectorAll('.el-radio-button')[" + tab + "].click()")
      const actual = fs.readFileSync(path.join(root, "postgresql-" + major + "." + suffix), "utf8")
      await until("window.readModel().some(text => text === " + JSON.stringify(actual) + ")")
      await capture(major + "-" + view)
      console.log(
        "PostgreSQL",
        major,
        view,
        Buffer.byteLength(actual),
        createHash("sha256").update(actual).digest("hex"),
      )
    }
  }
  console.log(
    "PostgreSQL original selected and running rows, directory selection/lock, two config files and two log files matched",
  )
}
