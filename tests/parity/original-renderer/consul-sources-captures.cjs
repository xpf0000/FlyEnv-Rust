const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  w.setContentSize(1200, 800)
  const capture = async name => {
    await wait(420)
    const boxes = await js(`[...document.querySelectorAll(".version-manager,.el-table-v2__row,.el-table__row,.el-dialog")].filter(el=>el.getClientRects().length).map(el=>{
      const {x, y, width, height} = el.getBoundingClientRect()
      return [x, y, width, height]
    })`)
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(path.join(root, "original-consul-versions-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  const click = selector => js("document.querySelector(" + JSON.stringify(selector) + ").click()")
  const copy = async (selector, expected) => {
    await click(selector)
    assert.equal(await js("window.copied"), expected)
    console.log("Library copy", JSON.stringify(expected))
    await until("!document.querySelector('.el-message')")
  }
  await w.loadFile(path.join(root, "capture-build/index.html"))
  await until("document.querySelectorAll('.el-table-v2__row').length === 7")
  assert.deepEqual(await js("[...document.querySelectorAll('.version-manager .el-radio-button')].map(el=>el.innerText.trim())"),
    ["Static", "Homebrew", "MacPorts"])
  assert.deepEqual(await js("[...document.querySelectorAll('.el-table-v2__row .truncate')].map(el=>el.innerText).filter(n=>n.startsWith('Consul-'))"),
    ["2.1.1","2.0.4","1.22.7","1.21.5","1.20.6","1.19.2","1.18.2"].map(v=>"Consul-" + v))
  await click(".card-header .left button")
  assert.equal(await js("window.link"), "https://developer.hashicorp.com/consul/install")
  await capture("catalog")
  await copy(".el-table-v2__row .cursor-pointer", "https://releases.hashicorp.com/consul/2.1.1/consul_2.1.1_darwin_arm64.zip")
  await js("markInstalled()")
  await until("document.querySelector('.el-table-v2__row button').innerText.trim() === 'Uninstall'")
  await capture("installed")
  await click(".el-table-v2__row button")
  await until("document.querySelector('.el-dialog .el-button--warning') && document.querySelector('.version-note-delete')?.innerText.includes('Release test')")
  await capture("manual")
  await click(".el-dialog .el-button--warning")
  await until("document.getElementById('version-force-delete-input')")
  const disabled = "document.querySelector('.el-dialog .el-button--danger').disabled"
  assert.ok(await js("document.querySelector('.version-delete-path').innerText.endsWith('/consul-2.1.1')"))
  assert.equal(await js(disabled), true)
  await capture("empty")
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

  for (const [index, name, formula, version, command] of [
    [1, "brew", "hashicorp/tap/consul", "2.1.1", "brew install hashicorp/tap/consul"],
    [2, "port", "consul", "1.22.7", "sudo port clean -v consul\nsudo port install -v consul"],
  ]) {
    await js("document.querySelectorAll('.version-manager .el-radio-button')[" + index + "].click()")
    await until("document.querySelector('.el-table__row .cursor-pointer')?.innerText === " + JSON.stringify(formula))
    assert.ok(await js("document.querySelector('.el-table__row').innerText.includes(" + JSON.stringify(version) + ")"))
    assert.equal(await js("document.querySelector('.el-table__row button').innerText.trim()"), "Install")
    console.log(name, await js("[...document.querySelectorAll('th.el-table__cell')].map(el=>[el.innerText,el.clientWidth])"))
    await capture(name)
    await copy(".el-table__row .cursor-pointer", command)
  }
}
