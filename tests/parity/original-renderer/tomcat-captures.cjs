const fs = require("node:fs")
const path = require("node:path")

// Capture the actual Vue sidebar and service table before any row action.
module.exports = async ({root, w, js, until, wait}) => {
  for (const width of [1200, 1440, 800]) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, "capture-build/index.html"), {
      query: {selected: "0", running: "none", elementPlusLocale: "flyenv"},
    })
    await until("document.querySelector('.aside li.active svg') && document.querySelector('.el-table__row')")
    await wait(500)
    const measures = await js(`[...document.querySelectorAll('.aside li.active svg,.el-radio-button,.el-table__header th')]
      .map(el => [el.textContent.trim(), el.getBoundingClientRect().width, el.getBoundingClientRect().height])`)
    console.log(width, JSON.stringify(measures))
    fs.writeFileSync(path.join(root, 'original-service-' + width + '.png'), (await w.webContents.capturePage()).toPNG())
  }
}
