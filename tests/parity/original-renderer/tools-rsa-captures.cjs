const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')

module.exports = async ({ root, w, js, until, wait }) => {
  for (const [width, theme, lang] of [[800, 'dark', 'zh'], [1280, 'light', 'en']]) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, 'capture-build/index.html'), {
      query: { tool: 'rsa-key-generator', width: String(width), theme, lang },
    })
    await until('!!document.querySelector(".host-edit.tools")')
    await wait(500)
    const cardPositions = await js(`JSON.stringify([...document.querySelectorAll('.host-edit.tools .el-card')].map(node=>{const r=node.getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height}}))`)
    const cards = JSON.parse(cardPositions)
    assert.equal(cards.length, 2)
    assert.equal(cards[0].y === cards[1].y, width >= 1280)

    const shot = `rsa-${width}-${lang}-${theme}`
    fs.writeFileSync(path.join(root, `original-tools-${shot}.png`), (await w.webContents.capturePage()).toPNG())
    console.log(shot, JSON.stringify({ width, height: 800, cards }))
  }
}
