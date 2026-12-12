const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({root, w, js, until, wait}) => {
  w.setContentSize(1200, 800)
  const capture = async name => {
    await wait(420)
    const boxes = await js(`[...document.querySelectorAll(".version-manager, .el-table-v2__row, .el-dialog")].map(el => {
      const {x, y, width, height} = el.getBoundingClientRect()
      return [x, y, width, height]
    })`)
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(path.join(root, "original-etcd-versions-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  await w.loadFile(path.join(root, "capture-build", "index.html"))
  await until("document.querySelectorAll('.el-table-v2__row').length === 3")
  assert.deepEqual(await js("[...document.querySelectorAll('.version-manager .el-radio-button')].map(el => el.innerText.trim())"), ["Static", "Homebrew"])
  assert.deepEqual(await js("[...document.querySelectorAll('.el-table-v2__row')].map(el => el.querySelector('.truncate').innerText)"), ["etcd-3.7.4", "etcd-3.6.17", "etcd-3.5.36"])
  await capture("catalog")
  await js("showInstalled()")
  const action = "document.querySelector('.el-table-v2__row button')"
  await until(action + ".innerText.trim() === 'Uninstall'")
  await capture("installed")
  const open = async () => {
    await js(action + ".click()")
    await until("document.querySelector('.el-dialog .el-button--warning')")
  }
  await open()
  await capture("manual")
  const force = async input => {
    await js("document.querySelector('.el-dialog .el-button--warning').click()")
    await until("document.getElementById('version-force-delete-input')")
    assert.equal(await js("document.getElementById('version-force-delete-input').value"), "")
    assert.equal(await js("document.querySelector('.el-button--danger').disabled"), true)
    assert.equal(await js("document.querySelector('.el-button--danger').closest('.el-dialog').querySelector('.el-dialog__title').innerText"), "Force Delete")
    assert.ok(await js("document.querySelector('.version-delete-path').innerText.endsWith('/etcd-3.7.4')"))
    await js(`{ const el = document.getElementById("version-force-delete-input")
      el.focus(); el.value = ${JSON.stringify(input)}; el.dispatchEvent(new Event("input", {bubbles:true})) }`)
  }
  await force("force delete")
  assert.equal(await js("document.querySelector('.el-button--danger').disabled"), true)
  await js("document.getElementById('version-force-delete-input').dispatchEvent(new KeyboardEvent('keyup', { key: 'Enter', bubbles: true }))")
  await capture("wrong-phrase")
  assert.ok(await js("document.querySelector('.el-button--danger').getClientRects().length"))
  await js("document.querySelector('.el-button--danger').previousElementSibling.click()")
  await until("!document.querySelector('.el-button--danger').getClientRects().length")
  assert.ok(await js("document.querySelector('.el-dialog .el-button--warning').getClientRects().length"))
  await force("Force Delete")
  await js("document.querySelector('.el-button--danger').previousElementSibling.click()")
  await until("!document.querySelector('.el-button--danger').getClientRects().length")
  assert.equal(await js("document.getElementById('version-force-delete-input').value"), "")
  await js("document.querySelector('.el-dialog .el-button--warning').nextElementSibling.click()")
  await until("!document.querySelector('.el-dialog')")
  await js("showInstalled('Release test')")
  await open()
  await until("document.querySelector('.version-note-delete')?.innerText.includes('Release test')")
  await force("Force Delete")
  assert.equal(await js("document.querySelector('.el-button--danger').disabled"), false)
  await capture("confirmed")
}
