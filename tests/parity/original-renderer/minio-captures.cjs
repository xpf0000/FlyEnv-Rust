const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({root, w, until, js, wait}) => {
  const rows = JSON.parse(fs.readFileSync(path.join(root, "minio-rows.json")))
  const active = rows[1]
  const page = path.join(root, "capture-build", "index.html")
  const directory = "/visual-fixture/minio/volumes/release 0"
  const tableReady = "document.querySelectorAll('.service-table .el-table__row').length === 2"
  w.setContentSize(1200, 800)
  await w.loadFile(page)
  await until(tableReady)
  const labels = await js("Array.from(document.querySelectorAll('.el-table__row'), row => row.innerText)")
  rows.forEach((row, i) => assert.ok(labels[i].includes(row.version)))
  assert.equal((await js("document.querySelector('.service-table .current').innerText")).trim(), active.version)
  const tabs = await js("Array.from(document.querySelectorAll('.el-radio-button__inner'), el => el.innerText)")
  assert.equal(tabs.length, 4)
  assert.ok(await js(`document.body.innerText.includes(${JSON.stringify(directory)})`))
  await until("!!document.querySelector('.card-header .left button.button')")
  await js("document.querySelector('.card-header .left button.button').click()")
  await until("window.minioCaptureUrl === 'http://127.0.0.1:62826/'")
  await wait(200)
  fs.writeFileSync(path.join(root, "original-minio-service.png"), (await w.webContents.capturePage()).toPNG())
  await w.loadFile(page, {query: {state: "stopped"}})
  await until(tableReady)
  assert.equal(await js("!!document.querySelector('.card-header .left button.button')"), false)
  assert.ok(await js(`document.body.innerText.includes(${JSON.stringify(directory)})`))
  console.log(`Pinned MinIO service with ${active.version} selected, two rows, four tabs and the configured console address.`)
}
