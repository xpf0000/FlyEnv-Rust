const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const snapshots = JSON.parse(fs.readFileSync(path.join(root, "bun-deno-snapshots.json"), "utf8"))
  w.setContentSize(1200, 800)
  const click = (selector, index = 0) => js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const buttonLabels = selector => js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].map(el=>el.innerText.trim())")
  const headers = () => buttonLabels("th.el-table__cell")
  const capture = async name => {
    await wait(450)
    const boxes = await js(`[...document.querySelectorAll(".el-card,.el-card__header,.el-table__row,.el-table-v2__row,.el-table__empty-text,.el-drawer,.monaco-editor")].filter(e=>e.getClientRects().length).map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      return [e.classList[0],x,y,width,height,e.scrollWidth>e.clientWidth]
    })`)
    const columns = await js("[...document.querySelectorAll('th.el-table__cell')].map(e=>[e.innerText,e.clientWidth])")
    console.log(name, JSON.stringify(columns), JSON.stringify(boxes))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  for (const module of ["bun", "deno"]) {
    const bun = module === "bun"
    const title = bun ? "Bun" : "Deno"
    const { rows, projects, staticInstalled, brewVersion } = snapshots[module]
    await w.loadFile(path.join(root, "capture-build/index.html"), { query: { module } })
    await until("document.querySelector('.card-header input')")
    assert.deepEqual(await buttonLabels(".el-radio-button"), [title + " Projects", "Service", "Version"])
    assert.deepEqual(await headers(), ["Path", "Links", "Port", "Version", "Comment", "Service", "Operation"])
    assert.equal(await js("document.querySelector('.card-header .left span').innerText.trim()"), title + " Projects")
    assert.equal(await js("document.querySelector('.card-header input').placeholder"), "Search")
    await until("document.querySelectorAll('.el-table__row').length === " + projects.length)
    assert.deepEqual(await buttonLabels(".project-list-cell-id"), projects.map(row => row.path))
    if (!projects.length) await until("document.querySelector('.el-table__empty-text')?.innerText.trim() === 'No Data'")
    const services = projects.filter(row => row.isService && !row.deling && !row.state?.running)
    const active = services.filter(row => row.state?.isRun)
    assert.equal(await js("document.querySelectorAll('.el-table__row .status.start').length"), services.length - active.length)
    assert.equal(await js("document.querySelectorAll('.el-table__row .status.running').length"), active.length)
    assert.equal(await js("document.querySelectorAll('.el-table__row .status.refresh').length"), active.length)
    if (snapshots[module].projectEdit) {
      await require("./project-edit-captures.cjs")({ w, js, wait, until, capture, click, buttonLabels, profile: snapshots[module] })
      continue
    }
    if (snapshots[module].projectActions) {
      await require("./project-row-captures.cjs")({ w, js, wait, until, capture, click, buttonLabels, profile: snapshots[module] })
      continue
    }
    await capture(module + "-projects")
    if (projects.length) {
      const query = projects[0].path
      const filtered = projects.filter(row => [row.path, row.comment, row.binVersion].some(text => text?.includes(query)))
      await js(`{ const input = document.querySelector('.card-header input')
        input.value = ${JSON.stringify(query)}; input.dispatchEvent(new Event("input", {bubbles:true})) }`)
      await until("document.querySelectorAll('.el-table__row').length === " + filtered.length)
      assert.deepEqual(await buttonLabels(".project-list-cell-id"), filtered.map(row=>row.path))
    }

    await click(".el-radio-button", 1)
    await until("document.querySelectorAll('.el-table__row .path').length === " + rows.length)
    assert.equal(await js("window.requestedVersions"), module)
    assert.deepEqual(await headers(), ["Version", "Path", "Remark", "Env", "Alias", "Action"])
    assert.deepEqual(await js(`[...document.querySelectorAll('.el-table__row')].map(row=>[
      row.querySelector('.truncate').innerText.trim(), row.querySelector('.path').textContent])`), rows.map(row=>[row.version, row.path]))
    assert.equal(await js("document.querySelectorAll('.el-table__row td:last-child .status').length"), rows.length)
    assert.equal(await js("document.querySelectorAll('.status.start,.status.running,.status.refresh').length"), 0)
    await capture(module + "-service")

    await click(".el-radio-button", 2)
    const versions = bun ? ["1.4.5", "1.3.14", "1.2.23", "1.1.45", "1.0.36"]
      : ["2.9.9", "2.8.3", "2.7.14", "2.6.10", "2.5.7", "2.4.5", "2.3.7", "2.2.15", "2.1.14", "2.0.6"]
    await until("document.querySelectorAll('.el-table-v2__row').length === " + versions.length)
    assert.deepEqual(await buttonLabels(".version-manager .el-radio-button"), bun ? ["Static"] : ["Static", "Homebrew"])
    assert.deepEqual(await js(`[...document.querySelectorAll('.el-table-v2__row')].map(row=>[
      row.querySelector('.truncate').innerText.trim(), row.querySelector('button').innerText.trim()])`),
      versions.map(version=>[title + "-" + version, staticInstalled.includes(version) ? "Uninstall" : "Install"]))
    await click(".card-header .left button")
    assert.equal(await js("window.link"), bun ? "https://github.com/oven-sh/bun/releases/" : "https://github.com/denoland/deno/releases/")
    await capture(module + "-static")
    await click(".el-table-v2__row .cursor-pointer")
    assert.equal(await js("window.copied"), bun ? "https://github.com/oven-sh/bun/releases/download/bun-v1.4.5/bun-darwin-aarch64.zip"
      : "https://github.com/denoland/deno/releases/download/v2.9.9/deno-aarch64-apple-darwin.zip")
    if (!bun) {
      await until("!document.querySelector('.el-message')")
      await click(".version-manager .el-radio-button", 1)
      await until("document.querySelector('.el-table__row .cursor-pointer')?.innerText === 'deno'")
      assert.deepEqual(await headers(), ["Library", "Available version", "Installed", "Action"])
      assert.ok(await js("document.querySelector('.el-table__row').innerText.includes(" + JSON.stringify(brewVersion) + ")"))
      assert.equal(await js("document.querySelector('.el-table__row button').innerText.trim()"), "Install")
      await capture("deno-brew")
      await click(".el-table__row .cursor-pointer")
      assert.equal(await js("window.copied"), "brew install deno")
    }
    const { log } = snapshots[module]
    if (log) {
      assert.ok(projects.some(row => row.id === log.id))
      await w.loadFile(path.join(root, "capture-build/index.html"), { query: { module } })
      await until("document.querySelectorAll('.el-table__row').length === " + projects.length)
      await js("window.showProjectLog()")
      await until("window.logRead && window.visibleEditorValues().length === 1")
      assert.equal(await js("window.logRead"), "/service-proof/module-customer/" + log.id + "-out.log")
      assert.deepEqual(await buttonLabels(".el-drawer .el-radio-button"), ["Log", "Error Log"])
      await until("window.visibleEditorValues()[0] === " + JSON.stringify(log.text))
      assert.equal(await js("document.querySelectorAll('.el-drawer .tool button').length"), 3)
      await capture(module + "-log")
    }
    console.log("Verified", title, "project view, runtime table, source tabs, catalog rows, copy and link requests.")
  }
}
