const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')

module.exports = async ({ root, w, js, until, wait }) => {
  for (const [width, theme, lang] of [[800, 'dark', 'zh'], [1280, 'light', 'en']]) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, 'capture-build/index.html'), {
      query: { tool: 'EncryptDecryptText', width: String(width), theme, lang },
    })
    await until('!!document.querySelector(".host-edit.tools")')

    const values = await js(`JSON.stringify([...document.querySelectorAll('.host-edit.tools textarea')].map(node=>node.value))`)
    const [plain, encrypted, ciphertext, decrypted] = JSON.parse(values)
    assert.equal(plain, 'Lorem ipsum dolor sit amet')
    assert.ok(encrypted.startsWith('U2FsdGVkX1'))
    assert.equal(ciphertext, 'U2FsdGVkX1/EC3+6P5dbbkZ3e1kQ5o2yzuU0NHTjmrKnLBEwreV489Kr0DIB+uBs')
    assert.equal(decrypted, plain)

    const cardPositions = await js(`JSON.stringify([...document.querySelectorAll('.host-edit.tools .el-card')].map(node=>{const r=node.getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height}}))`)
    const cards = JSON.parse(cardPositions)
    assert.equal(cards.length, 2)
    assert.equal(cards[0].y === cards[1].y, width >= 1280)

    await wait(300)
    const shot = `encrypt-decrypt-original-${width}-${lang}-${theme}`
    fs.writeFileSync(path.join(root, `original-tools-${shot}.png`), (await w.webContents.capturePage()).toPNG())
    console.log(shot, JSON.stringify({ width, height: 800, cards }))
  }
  console.log('Pinned EncryptDecryptText defaults, default decryption and responsive cards passed.')
}
