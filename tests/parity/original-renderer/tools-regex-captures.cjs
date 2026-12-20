const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')

module.exports = async ({ root, w, js, until, wait }) => {
  for (const [width, theme, lang] of [[800, 'dark', 'zh'], [1280, 'light', 'en']]) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, 'capture-build/index.html'), {
      query: { tool: 'regex-tester', width: String(width), theme, lang },
    })
    await until('document.querySelector(".host-edit.tools .el-alert")?.innerText.includes("No match")')
    async function save(state) {
      await wait(450)
      const shot = `regex-${width}-${lang}-${theme}-${state}`
      const boxes = await js(`[...document.querySelectorAll('.host-edit.tools :is(.el-card,.el-card__header,.el-checkbox,textarea,.el-alert)')].map(node=>{
        const {x,y,width,height}=node.getBoundingClientRect()
        return {name:node.classList[0],x,y,width,height}
      })`)
      assert.equal(boxes.filter(box => box.name === 'el-card').length, 4)
      fs.writeFileSync(path.join(root, `original-tools-${shot}.png`), (await w.webContents.capturePage()).toPNG())
      console.log(shot, JSON.stringify(boxes))
    }
    await save('default')
    const edit = (i,value) => js(`(() => {
      const input = document.querySelectorAll('.host-edit.tools textarea')[${i}]
      input.value = ${JSON.stringify(value)}
      input.dispatchEvent(new Event('input', { bubbles: true }))
    })()`)
    await edit(0,'(ab)(12)')
    await edit(1,'ab12 ab12')
    await until('document.querySelectorAll(".el-table__row").length===2')
    await js('document.querySelector(".host-edit.tools .el-scrollbar__wrap").scrollTop=3000')
    await save('bottom')
    if (width === 1280) {
      await js('document.querySelector(".host-edit.tools .el-scrollbar__wrap").scrollTop=0')
      await edit(0,'[')
      await until('document.querySelector(".el-form-item__error")')
      await save('invalid')
    }
  }
}
