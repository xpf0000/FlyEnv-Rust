const fs = require("node:fs")
const path = require("node:path")
const assert = require("node:assert/strict")
module.exports = async ({ root, w, until, js, wait }) => {
  const states = JSON.parse(fs.readFileSync(path.join(root, "project-rows.json")))
  for (const [size, width, height] of [["wide", 1519, 934], ["narrow", 860, 640]]) {
    const rows = states[size]
    w.setContentSize(width, height)
    await w.loadFile(path.join(root, "capture-build", "index.html"), { query: { size } })
    await until("document.querySelectorAll('.el-table__row').length === " + rows.length)
    await wait(450)
    const state = await js(`(() => {
      const list = sel => Array.from(document.querySelectorAll(sel))
      const r = document.querySelector(".version-manager").getBoundingClientRect()
      return { viewport: [innerWidth, innerHeight], scale: devicePixelRatio,
        box: { x: Math.round(r.x), y: Math.round(r.y), width: Math.floor(r.width), height: Math.floor(r.height) },
        title: document.querySelector(".card-header .left span").textContent.trim(),
        headers: list(".el-table__header th .cell").map(el => el.innerText.trim()),
        rows: list(".el-table__row").map(row => Array.from(row.cells, td => td.innerText.trim())),
        rowHeight: list(".el-table__row")[0].getBoundingClientRect().height,
      }
    })()`)
    assert.deepEqual(state.rows.map(cells => cells[0]), rows.map(r => r.path))
    assert.deepEqual(state.rows.map(cells => cells[4]), rows.map(r => r.comment))
    assert.ok(state.rows.some(cells => cells[1].includes("127.0.0.1:3001") && cells[1].includes("+2")))
    assert.deepEqual(state.viewport, [width, height])
    fs.writeFileSync(path.join(root, "original-node-projects-" + size + ".png"), (await w.webContents.capturePage(state.box)).toPNG())
    await js(`const input = document.querySelector('.card-header input'); input.value = 'third entry'; input.dispatchEvent(new Event('input', { bubbles: true }))`)
    await until("document.querySelectorAll('.el-table__row').length === 1")
    assert.ok((await js("document.querySelector('.el-table__row').innerText")).includes("third entry"))
    console.log(size, JSON.stringify(state), "filter=third entry:1")
  }
}
