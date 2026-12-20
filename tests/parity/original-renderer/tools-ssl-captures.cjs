const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')

module.exports = async ({ root, w, js, until, wait }) => {
  for (const [width, height, theme, lang] of [[1200, 800, 'light', 'en'], [800, 600, 'dark', 'zh']]) {
    w.setContentSize(width, height)
    await w.loadFile(path.join(root, 'capture-build/index.html'), {
      query: { tool: 'SSLMake', width: String(width), theme, lang },
    })
    await until('document.querySelector(".host-edit.tools textarea")')
    async function save(state) {
      await wait(450)
      const shot = `ssl-${width}-${lang}-${theme}-${state}`
      const boxes = await js(`[...document.querySelectorAll('.host-edit.tools :is(.nav,.text-xl,.el-button,textarea,.el-input)')].map(node=>{
        const {x,y,width,height}=node.getBoundingClientRect()
        return {name:node.classList[0],x,y,width,height,error:node.style.getPropertyValue('--el-input-border-color'),text:node.value || node.innerText}
      })`)
      assert.deepEqual(await js('[innerWidth,innerHeight]'), [width,height])
      assert.equal(boxes.filter(box => box.name === 'el-input').length, 2)
      assert.equal(await js('document.querySelectorAll(".host-edit.tools [style*=cc5441]").length'),state==='required'?2:0)
      fs.writeFileSync(path.join(root, `original-tools-${shot}.png`), (await w.webContents.capturePage()).toPNG())
      console.log(shot, JSON.stringify(boxes))
    }
    await save('default')
    await js('document.querySelector(".host-edit.tools .nav .el-button").click()')
    await save('required')
    const edit = (i,value) => js(`(() => {
      const input = document.querySelectorAll('.host-edit.tools textarea,.host-edit.tools input')[${i}]
      input.value = ${JSON.stringify(value)}
      input.dispatchEvent(new Event('input', { bubbles: true }))
    })()`)
    await edit(0,'*.mydomain.tld\nmydomain.tld')
    await edit(2,'/tmp/SSL Demo')
    await save('filled')
  }
}
