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
  const query = {baseDir: "/visual-fixture", elementPlusLocale: "flyenv", lang: "en"}
  await w.loadFile(page, {query})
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
  await w.loadFile(page, {query: {...query, state: "stopped"}})
  await until(tableReady)
  assert.equal(await js("!!document.querySelector('.card-header .left button.button')"), false)
  assert.ok(await js(`document.body.innerText.includes(${JSON.stringify(directory)})`))
  console.log(`Pinned MinIO service with ${active.version} selected, two rows, four tabs and the configured console address.`)

  const config = [
    "MINIO_ADDRESS=127.0.0.1:9000", "MINIO_CONSOLE_ADDRESS=127.0.0.1:9001", "MINIO_BROWSER=on",
    "MINIO_ROOT_USER=<stored-credential>", "MINIO_ROOT_PASSWORD=<stored-credential>", "",
  ].join("\n")
  fs.writeFileSync(path.join(root, "minio.conf"), config)
  fs.writeFileSync(path.join(root, "minio-error.log"), "")
  const tab = async index => js(`document.querySelectorAll('.soft-index-panel > .el-radio-group .el-radio-button__inner')[${index}].click()`)
  const capture = async (name, width) => {
    await wait(500)
    const geometry = await js(`[...document.querySelectorAll('.main-block > .el-card, .module-config > .el-card, .el-collapse-item:first-child .el-card, .el-table-v2__row, .el-card__footer')].map(el => {
      const {x,y,width,height} = el.getBoundingClientRect()
      return [x,y,width,height]
    })`)
    assert.ok(geometry.length)
    console.log(name, width, JSON.stringify(geometry))
    fs.writeFileSync(path.join(root, `original-minio-${name}-${width}.png`), (await w.webContents.capturePage()).toPNG())
  }
  for (const width of [1200, 800, 1500]) {
    w.setContentSize(width, 800)
    await w.loadFile(page, {query: {...query, state: "stopped"}})
    await until(tableReady)
    await tab(1)
    await until("document.querySelectorAll('.el-table-v2__row').length === 2")
    assert.deepEqual(await js("[...document.querySelectorAll('.version-manager .el-radio-button')].map(el => el.innerText.trim())"), ["Static", "Homebrew"])
    await capture("versions", width)
    await tab(2)
    if (width !== 1200) {
      await until("document.querySelectorAll('.el-collapse .el-card').length === 29")
      await js("document.querySelector('.module-config .el-radio-button__inner').click()")
    }
    await until(`visibleEditorValues().includes(${JSON.stringify(config)})`)
    await capture("raw", width)
    await js("document.querySelectorAll('.module-config .el-radio-button__inner')[1].click()")
    await until("document.querySelectorAll('.el-collapse .el-card').length === 29")
    assert.equal(await js("document.querySelectorAll('.el-collapse .el-checkbox.is-checked').length"), 5)
    assert.deepEqual(await js("[...document.querySelectorAll('.el-collapse input.el-input__inner:enabled')].map(el=>el.value)"),
      ["127.0.0.1:9000", "127.0.0.1:9001", "<stored-credential>", "<stored-credential>"])
    await capture("common", width)
    await js("document.querySelector('.el-collapse-item:last-child').scrollIntoView({block:'end'})")
    await capture("common-end", width)
    await tab(3)
    await until("visibleEditorValues().includes('') && document.querySelectorAll('.module-config .el-card__footer button:enabled').length === 3")
    await capture("logs", width)
  }
}
