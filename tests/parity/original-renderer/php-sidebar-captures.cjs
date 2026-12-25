const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  for (const width of [1200, 900]) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, "capture-build/index.html"), {
      query: { module: "composer", lang: "en", theme: "light" },
    })
    await until("document.querySelectorAll('.menu > li .icon-block svg use').length === 2")
    await until("[...document.querySelectorAll('.menu .icon-block use')].every(e => e.getBBox().width > 0)")
    await js("document.querySelectorAll('.soft-index-panel>.el-radio-group .el-radio-button')[1].click()")
    await until("document.querySelectorAll('.el-table__row').length===2")
    await wait(500)
    assert.equal(await js("document.querySelector('.menu > li.active .title').textContent"), "PHP")
    const name = width === 1200 ? "php-sidebar" : "php-sidebar-folded"
    const boxes = await js(`[...document.querySelectorAll(".menu > li, .menu .icon-block, .menu .icon-block svg, .menu .title")].map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      return [e.tagName,x,y,width,height,getComputedStyle(e).padding]
    })`)
    console.log(name, JSON.stringify(boxes), await js("devicePixelRatio"))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
}
