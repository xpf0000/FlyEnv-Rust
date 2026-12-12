const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const read = name => fs.readFileSync(path.join(root, name), "utf8")
  const { rows, selected, baseDir, staticInstalled } = JSON.parse(read("qdrant-profiles.json"))
  const { version, bin } = rows[selected]
  const tabs = ["Service", "Version", "Configuration", "Log", "Error Log"]
  const configDir = path.join(path.dirname(bin), "config")
  const documentation = "https://github.com/qdrant/qdrant/blob/master/config/config.yaml"
  w.setContentSize(1200, 800)
  const capture = async name => {
    await wait(420)
    const boxes = await js(`[...document.querySelectorAll(".el-card,.el-card__header,.el-table__row,.monaco-editor,.el-card__footer,.el-table-v2__row,.el-dialog")].filter(e=>e.getClientRects().length).map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      return [e.classList[0],x,y,width,height,e.scrollWidth>e.clientWidth]
    })`)
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(path.join(root, "original-qdrant-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  const click = (selector, index = 0) => js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const loadService = async (running, missing = false) => {
    const query = { baseDir, selected: String(selected), running: running ? String(selected) : "", missing: missing ? "1" : "0" }
    await w.loadFile(path.join(root, "capture-build/index.html"), { query })
    await until("document.querySelectorAll('.el-table__row').length === " + rows.length)
    assert.deepEqual(await js("[...document.querySelectorAll('.el-radio-button')].map(el=>el.innerText.trim())"), tabs)
    assert.deepEqual(await js(`[...document.querySelectorAll('.el-table__row')].map(el=>[
      el.querySelector('.truncate').innerText.trim(), el.querySelector('.path').textContent,
      !!el.querySelector('.path.current'), !!el.querySelector('.status.running')])`),
      rows.map((row, i) => [row.version, row.path, selected === i, running && selected === i]))
    assert.ok(await js("[...document.querySelectorAll('.status.start:not(.current)')].every(e=>getComputedStyle(e).display==='none')"))
    assert.equal(await js("document.querySelectorAll('.card-header .left button').length"), running ? 2 : 1)
    if (running) {
      assert.equal(await js("getComputedStyle(document.querySelector('.card-header .left .button')).color"),
        "rgb(1, 204, 116)")
      await click(".card-header .left .button")
      assert.equal(await js("window.link"), "http://127.0.0.1:6333/dashboard")
      console.log("Intercepted original dashboard request", await js("window.link"))
    }
  }
  const editor = async (text, language, readOnly) => {
    await until("window.visibleEditorValues().length === 1 && window.visibleEditorValues()[0].length === " + text.length)
    assert.ok(await js("window.visibleEditorValues()[0] === " + JSON.stringify(text)), "Expected exact fixture text")
    assert.deepEqual(await js("window.qdrantEditor()"), [{ language, readOnly }])
    assert.ok(await js("document.querySelector('.monaco-editor.vs-dark') !== null"))
  }
  const verifyRead = file => until("window.readFiles.includes(" + JSON.stringify(file) + ")")
  const buttons = () => js("[...document.querySelectorAll('.el-card__footer button')].map(e=>e.disabled)")
  const config = async missing => {
    await click(".el-radio-button", 2)
    if (missing) {
      await until("window.qdrantEditor()[0]?.readOnly === true && document.querySelectorAll('.el-card__footer button:disabled').length === 5")
      await wait(400)
      const value = await js("window.visibleEditorValues()[0]")
      assert.ok(["", "No config file found, please reselect the version"].includes(value))
      console.log("Missing YAML, read only, five file controls disabled, visible message", JSON.stringify(value))
      await editor(value, "yaml", true)
    } else {
      await verifyRead(path.join(configDir, "config.yaml"))
      await editor(read("config.yaml"), "yaml", false)
    }
    assert.deepEqual(await buttons(), [missing, missing, missing, missing, missing, false])
    await click(".el-card__footer button", 5)
    assert.equal(await js("window.link"), documentation)
    await capture(missing ? "missing" : "config")
    if (!missing) {
      await click(".el-card__footer button", 2)
      await verifyRead(path.join(configDir, "config.default.yaml"))
      await editor(read("config.default.yaml"), "yaml", false)
      await wait(420)
    }
  }

  await loadService(false, true)
  await capture("stopped")
  if (rows.length > 1) {
    await click(".el-table__row td:first-child .truncate", selected === 0 ? 1 : 0)
    assert.equal(await js("document.querySelector('.el-table__row .path.current').textContent"), rows[selected].path)
  }
  await config(true)
  await loadService(true)
  await capture("running")
  await config(false)
  for (const [index, stream] of [[3, "out"], [4, "error"]]) {
    await click(".el-radio-button", index)
    const file = "qdrant-" + version + "-start-" + stream + ".log"
    await verifyRead(path.join(baseDir, "qdrant", file))
    assert.equal(await js("document.querySelector('.el-radio-button.is-active').innerText.trim()"), tabs[index])
    await editor(read(file), "ini", true)
    assert.deepEqual(await buttons(), [false, false, false])
    await capture(stream)
  }
  await click(".el-radio-button", 0)
  await until("document.querySelector('.el-table__row .status.running')")
  await click(".el-radio-button", 1)
  await until("document.querySelectorAll('.el-table-v2__row').length >= 4")
  assert.deepEqual(await js("[...document.querySelectorAll('.version-manager .el-radio-button')].map(el=>el.innerText.trim())"),
    ["Static"])
  const entries = await js(`[...document.querySelectorAll('.el-table-v2__row')].map(row=>[
    row.querySelector('.truncate').innerText.trim(),row.querySelector('button').innerText.trim()])`)
  assert.deepEqual(entries.slice(0, 4).map(row=>row[0]), ["Qdrant-1.20.3", "Qdrant-1.19.2", "Qdrant-1.18.3", "Qdrant-1.17.1"])
  for (const [name, action] of entries) assert.equal(action, staticInstalled.includes(name.slice("Qdrant-".length)) ? "Uninstall" : "Install")
  await click(".card-header .left button")
  assert.equal(await js("window.link"), "https://github.com/qdrant/qdrant/releases")
  await capture("static")
  await click(".el-table-v2__row .cursor-pointer", 2)
  assert.equal(await js("window.copied"), "https://github.com/qdrant/qdrant/releases/download/v1.18.3/qdrant-aarch64-apple-darwin.tar.gz")

  await loadService(false)
  await click(".el-radio-button", 1)
  await until("document.querySelectorAll('.el-table-v2__row').length >= 4")
  const managed = "document.querySelectorAll('.el-table-v2__row button')[2]"
  await js("markInstalled()")
  await until(managed + ".innerText.trim() === 'Uninstall'")
  await capture("installed")
  for (const phrase of ["Force Delete ", "Force Delete"]) {
    await js(managed + ".click()")
    await until("document.querySelector('.el-dialog .el-button--warning')")
    await click(".el-dialog .el-button--warning")
    await until("document.getElementById('version-force-delete-input')")
    assert.equal(await js("document.querySelector('.version-delete-path').innerText"), path.join(baseDir, "qdrant", "1.18.3"))
    const disabled = "document.querySelector('.el-button--danger').disabled"
    assert.equal(await js(disabled), true)
    assert.equal(await js("document.getElementById('version-force-delete-input').value"), "")
    await js(`{ const input = document.getElementById('version-force-delete-input')
      input.focus(); input.value = ${JSON.stringify(phrase)}; input.dispatchEvent(new Event('input', { bubbles: true })) }`)
    assert.equal(await js(disabled), phrase !== "Force Delete")
    if (phrase === "Force Delete") await capture("confirmed")
    await js("document.querySelector('.el-button--danger').previousElementSibling.click()")
    await until("!document.querySelector('.el-button--danger').getClientRects().length")
    await js("document.querySelector('.el-button--warning').nextElementSibling.click()")
    await until("!document.querySelector('.el-dialog')")
    assert.equal(await js(managed + ".innerText.trim()"), "Uninstall")
  }
  console.log("Verified Qdrant service states, five tabs, missing and editable YAML, in-memory default, both logs, Static only, links, copy and repeated managed confirmation with cancellation.")
}
