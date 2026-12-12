const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const read = name => fs.readFileSync(path.join(root, name), "utf8")
  const { rows, baseDir } = JSON.parse(read("consul-profiles.json"))
  const major = rows[0].version.split(".")[0]
  const config = "consul-" + major + ".json"
  const directory = path.join(baseDir, "consul", "consul-" + major + "-data")
  const port = Number(JSON.parse(read(config)).ports?.http)
  const http = Number.isInteger(port) && port > 0 && port <= 65535 ? port : 8500
  w.setContentSize(1200, 800)
  const capture = async name => {
    await wait(400)
    const boxes = await js(`[...document.querySelectorAll(".el-card,.el-table__row,.card-header .truncate,.monaco-editor,.el-card__footer")].filter(e=>e.getClientRects().length).map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      return [e.classList[0],x,y,width,height,e.scrollWidth>e.clientWidth]
    })`)
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(path.join(root, "original-consul-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  for (const running of ["", "0"]) {
    await w.loadFile(path.join(root, "capture-build/index.html"), { query: { selected: "0", running, baseDir } })
    await until("document.querySelectorAll('.el-table__row').length === " + rows.length)
    assert.deepEqual(await js("[...document.querySelectorAll('.el-radio-button')].map(el=>el.innerText.trim())"),
      ["Service", "Version", "Configuration", "Log"])
    assert.equal(await js("document.querySelector('.el-table__row .truncate.current').innerText.trim()"), rows[0].version)
    assert.equal(await js("document.querySelector('.el-table__row .path.current').textContent"), rows[0].path)
    assert.equal(await js("!!document.querySelector('.el-table__row .status.running')"), !!running)
    assert.equal(await js("document.querySelectorAll('.card-header .left button').length"), running ? 3 : 1)
    const dir = "document.querySelector('.card-header .left .truncate')"
    assert.equal(await js(dir + "?.textContent"), running ? directory : undefined)
    if (running) {
      await js(dir + ".click()")
      assert.equal(await js("window.requestedDataDir"), directory)
      await js("document.querySelector('.card-header .left .button').click()")
      await until("window.requestedWebUI")
      assert.equal(await js("window.requestedWebUI"), "http://127.0.0.1:" + http + "/ui/")
      console.log("Requested Web UI port", http, "and matching data directory")
    }
    await capture(running ? "running" : "stopped")
  }
  for (const [index, view, name] of [[2, "config", config], [3, "log", "consul.log"]]) {
    const content = read(name)
    assert.ok(content.trim())
    await js("document.querySelectorAll('.el-radio-button')[" + index + "].click()")
    await until("window.visibleEditorValues().length === 1 && window.visibleEditorValues()[0].length === " + content.length)
    assert.ok(await js("window.visibleEditorValues()[0] === " + JSON.stringify(content)), "Editor must match " + name)
    assert.ok(await js("document.querySelector('.monaco-editor.vs-dark') !== null"))
    assert.equal(await js("document.querySelectorAll('.el-card__footer button').length"), index === 2 ? 5 : 3)
    await capture(view)
  }
  console.log("Verified first selected Consul row, stopped/running tools, intercepted directory and Web UI requests, exact configuration and shared log text.")
}
