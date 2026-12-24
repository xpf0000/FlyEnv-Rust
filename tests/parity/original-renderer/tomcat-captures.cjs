const fs = require("node:fs")
const path = require("node:path")

// Capture the actual Vue sidebar and service table before any row action.
module.exports = async ({root, w, js, until, wait}) => {
  if (process.env.FLYENV_TOMCAT_NAVIGATION === "1") {
    w.setContentSize(1200, 800)
    await w.loadFile(path.join(root, "capture-build/index.html"), {
      query: {selected: "0", running: "0", elementPlusLocale: "flyenv"},
    })
    await until("document.querySelector('.aside li.active .icon-block.run svg') && document.querySelector('.el-table__row .status.running')")
    async function capture(name) {
      await wait(450)
      fs.writeFileSync(path.join(root, 'original-' + name + '.png'), (await w.webContents.capturePage()).toPNG())
    }
    await capture("running")
    const [x, y] = await js("(() => {const r=document.querySelectorAll('.el-radio-button')[2].getBoundingClientRect();return [Math.round(r.x+r.width/2),Math.round(r.y+r.height/2)]})()")
    w.webContents.sendInputEvent({type: "mouseMove", x, y})
    await js("document.querySelector('.el-radio-button input').focus()")
    console.log("selected control", await js("document.activeElement.closest('.el-radio-button').innerText"))
    await capture("hover")
    for (const [index, name] of ["service", "versions", "server", "web", "logs"].entries()) {
      if (!index) continue
      await js("document.querySelectorAll('.el-radio-button')[" + index + "].click()")
      await until("document.querySelectorAll('.el-radio-button')[" + index + "].classList.contains('is-active')")
      console.log(name, await js("document.querySelector('.el-radio-button.is-active').innerText"))
      await capture("tab-" + name)
    }
    return
  }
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
