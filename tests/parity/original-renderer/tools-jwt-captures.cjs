const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')

module.exports = async ({ root, w, js, until, wait }) => {
  for (const [width, theme, lang] of [[800, 'dark', 'zh'], [1280, 'light', 'en']]) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, 'capture-build/index.html'), {
      query: { tool: 'jwt-encoder-decoder', width: String(width), theme, lang },
    })
    await until('document.querySelector(".host-edit.tools .el-alert")?.innerText.includes("Signature verified")')
    async function save(state) {
      await wait(450)
      const shot = `jwt-${width}-${lang}-${theme}-${state}`
      const boxes = await js(`[...document.querySelectorAll('.host-edit.tools :is(.el-card,.el-card__header,.el-select,.el-input,textarea,.el-alert,.el-button)')].map(node=>{
        const {x,y,width,height}=node.getBoundingClientRect()
        return {name:node.classList[0],x,y,width,height}
      })`)
      const cards = boxes.filter(box => box.name === 'el-card')
      assert.equal(cards.length, 2)
      assert.equal(cards[0].y === cards[1].y, width >= 1280)
      fs.writeFileSync(path.join(root, `original-tools-${shot}.png`), (await w.webContents.capturePage()).toPNG())
      console.log(shot, JSON.stringify({ width, height: 800, boxes }))
    }
    await save('default')
    if (width === 1280) {
      assert.ok(await js(`(() => {
        const wrap = document.querySelector('.host-edit.tools .el-scrollbar__wrap')
        wrap.scrollTop = wrap.scrollHeight
        return wrap.scrollTop
      })()`))
      await save('bottom')
      await js(`(() => {
        const input = document.querySelector('textarea[placeholder="Paste JWT here"]')
        input.value = 'bad'
        input.dispatchEvent(new Event('input', { bubbles: true }))
        document.querySelector('.host-edit.tools .el-scrollbar__wrap').scrollTop = 0
      })()`)
      await until('document.querySelector(".host-edit.tools .el-alert")?.innerText.includes("JWT must contain header, payload and signature")')
      assert.equal(await js(`[...document.querySelectorAll('.el-card:last-child textarea[readonly]')].filter(el=>!el.value).length`), 2)
      await save('bad')
    }
  }
}
