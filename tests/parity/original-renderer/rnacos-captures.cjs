const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const read = name => fs.readFileSync(path.join(root, name), "utf8")
  const { rows, baseDir, expectedWebPort = 10848 } = JSON.parse(read("rnacos-profiles.json"))
  const { version } = rows[0]
  w.setContentSize(1200, 800)
  const capture = async name => {
    await wait(420)
    const boxes = await js(`[...document.querySelectorAll(".el-card,.el-card__header,.el-table__row,.monaco-editor,.el-card__footer,.el-table-v2__row,.el-dialog")].filter(e=>e.getClientRects().length).map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      return [e.classList[0],x,y,width,height,e.scrollWidth>e.clientWidth]
    })`)
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(path.join(root, "original-rnacos-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  const click = (selector, index = 0) => js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const loadService = async running => {
    await w.loadFile(path.join(root, "capture-build/index.html"), { query: { selected: "0", running, baseDir } })
    await until("document.querySelectorAll('.el-table__row').length === " + rows.length)
    assert.deepEqual(await js("[...document.querySelectorAll('.el-radio-button')].map(el=>el.innerText.trim())"),
      ["Service", "Version", "Configuration", "Log"])
    assert.equal(await js("document.querySelector('.el-table__row .truncate.current').innerText.trim()"), version)
    assert.equal(await js("document.querySelector('.el-table__row .path.current').textContent"), rows[0].path)
    assert.equal(await js("!!document.querySelector('.el-table__row .status.running')"), !!running)
    assert.equal(await js("document.querySelectorAll('.card-header .left button').length"), running ? 2 : 1)
    if (running) {
      await click(".card-header .left .button")
      await until("window.link")
      assert.equal(await js("window.link"), "http://127.0.0.1:" + expectedWebPort + "/rnacos/")
      console.log("Intercepted Web UI port", expectedWebPort)
    }
  }
  const captureEditor = async (view, name) => {
    const content = read(name)
    await until("window.readFiles.includes(" + JSON.stringify(path.join(baseDir, "rnacos", name)) + ")")
    await until("window.visibleEditorValues().length === 1 && window.visibleEditorValues()[0].length === " + content.length)
    assert.ok(await js("window.visibleEditorValues()[0] === " + JSON.stringify(content)), "Editor must match " + name)
    assert.ok(await js("document.querySelector('.monaco-editor.vs-dark') !== null"))
    assert.equal(await js("document.querySelectorAll('.el-card__footer button').length"), view === "config" ? 6 : 3)
    if (view === "config") {
      await until("window.readFiles.includes('/visual-static/tmpl/rnacos.env')")
      await click(".el-card__footer button", 5)
      assert.equal(await js("window.link"), "https://r-nacos.github.io/docs/env_config/")
    } else {
      assert.deepEqual(await js("[...document.querySelectorAll('.el-card__header .el-radio-button')].map(el=>el.innerText.trim())"),
        ["Log", "Error Log"])
      assert.equal(await js("document.querySelector('.el-card__header .el-radio-button.is-active').innerText.trim()"),
        view === "out" ? "Log" : "Error Log")
    }
    await capture(view)
  }
  await loadService("")
  await capture("stopped")
  await click(".el-radio-button", 2)
  await captureEditor("config", "rnacos.env")

  await loadService("0")
  await capture("running")
  await click(".el-radio-button", 3)
  await captureEditor("out", "rnacos-" + version + "-start-out.log")
  await click(".el-card__header .el-radio-button", 1)
  await captureEditor("error", "rnacos-" + version + "-start-error.log")

  await loadService("")
  await click(".el-radio-button", 1)
  await until("document.querySelectorAll('.el-table-v2__row').length === 4")
  assert.deepEqual(await js("[...document.querySelectorAll('.version-manager .el-radio-button')].map(el=>el.innerText.trim())"),
    ["Static", "Homebrew"])
  assert.deepEqual(await js("[...document.querySelectorAll('.el-table-v2__row .truncate')].map(el=>el.innerText).filter(n=>n.startsWith('R-Nacos-'))"),
    ["0.8.9", "0.7.10", "0.6.22", "0.5.23"].map(v=>"R-Nacos-" + v))
  assert.deepEqual(await js("[...document.querySelectorAll('.el-table-v2__row button')].map(el=>el.innerText.trim())"),
    Array(4).fill("Install"))
  await click(".card-header .left button")
  assert.equal(await js("window.link"), "https://github.com/r-nacos/r-nacos/releases")
  await capture("static")
  await click(".el-table-v2__row .cursor-pointer")
  assert.equal(await js("window.copied"), "https://github.com/nacos-group/r-nacos/releases/download/v0.8.9/rnacos-aarch64-apple-darwin-v0.8.9.tar.gz")
  await until("!document.querySelector('.el-message')")
  await click(".version-manager .el-radio-button", 1)
  await until("document.querySelector('.el-table__row .cursor-pointer')?.innerText === 'r-nacos'")
  assert.ok(await js("document.querySelector('.el-table__row').innerText.includes('0.8.6')"))
  assert.equal(await js("document.querySelector('.el-table__row button').innerText.trim()"), "Install")
  console.log("Brew columns", JSON.stringify(await js("[...document.querySelectorAll('th.el-table__cell')].map(el=>[el.innerText,el.clientWidth])")))
  await capture("brew")
  await click(".el-table__row .cursor-pointer")
  assert.equal(await js("window.copied"), "brew install r-nacos")
  await until("!document.querySelector('.el-message')")
  await click(".version-manager .el-radio-button")
  await until("document.querySelectorAll('.el-table-v2__row').length === 4")
  await js("markInstalled()")
  await until("document.querySelector('.el-table-v2__row button').innerText.trim() === 'Uninstall'")
  await capture("installed")
  await click(".el-table-v2__row button")
  await until("document.querySelector('.el-dialog .el-button--warning')")
  await click(".el-dialog .el-button--warning")
  await until("document.getElementById('version-force-delete-input')")
  assert.equal(await js("document.querySelector('.version-delete-path').innerText"), path.join(baseDir, "rnacos", "0.8.9"))
  const disabled = "document.querySelector('.el-dialog .el-button--danger').disabled"
  assert.equal(await js(disabled), true)
  for (const phrase of ["Force Delete ", "Force Delete"]) {
    await js(`{ const el = document.getElementById('version-force-delete-input')
      el.focus(); el.value = ${JSON.stringify(phrase)}; el.dispatchEvent(new Event("input", { bubbles: true })) }`)
    assert.equal(await js(disabled), phrase !== "Force Delete")
  }
  await capture("confirmed")
  await js("document.querySelector('.el-button--danger').previousElementSibling.click()")
  await until("!document.querySelector('.el-button--danger').getClientRects().length")
  await js("document.querySelector('.el-button--warning').nextElementSibling.click()")
  await until("!document.querySelector('.el-dialog')")
  assert.equal(await js("document.querySelector('.el-table-v2__row button').innerText.trim()"), "Uninstall")
  console.log("Verified R-Nacos service states, exact configuration and both startup logs, Static and Homebrew entries, intercepted requests, managed confirmation and cancellation.")
}
