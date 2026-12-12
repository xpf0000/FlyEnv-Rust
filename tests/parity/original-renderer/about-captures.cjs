const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({root, w, until, js, wait}) => {
  for (const [theme, width, height] of [["light",1200,800],["dark",860,640]]) {
    w.setContentSize(width, height)
    await w.loadFile(path.join(root,"capture-build","index.html"), {query:{theme}})
    await until("document.querySelector('.el-card__header')?.innerText.includes('Version 4.21.2')")
    await wait(350)
    const result = await js("window.inspectAbout()")
    assert.deepEqual(result.viewport, [width,height])
    assert.equal(result.tabs.length, 6)
    assert.equal(result.actions.length, 2)
    assert.deepEqual(result.links.map(link => link.text), ["FlyEnv - https://flyenv.com",
      "https://github.com/xpf0000/FlyEnv", "https://flyenv.com/license.html"])
    assert.ok(result.rows.every(row => row.box.height > 0))
    assert.equal(result.logo.width, 128)
    console.log(theme, JSON.stringify(result))
    const image = await w.webContents.capturePage(result.card)
    fs.writeFileSync(path.join(root,"original-about-"+theme+".png"), image.toPNG())
  }
}
