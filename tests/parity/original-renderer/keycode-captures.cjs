const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')

module.exports = async ({root, w, js, until, wait}) => {
  const inputs = "document.querySelectorAll('.host-edit.tools input')"
  for (const [width, theme, lang] of [[800,'dark','zh'],[1200,'light','en']]) {
    w.setContentSize(width,800)
    await w.loadFile(path.join(root,'capture-build/index.html'), {
      query: {tool:'home',width:String(width),theme,lang}
    })
    const title = lang === 'zh' ? 'Keycode信息' : 'Keycode Info'
    await until('document.body.innerText.includes('+JSON.stringify(title)+')')
    await js(`[...document.querySelectorAll('*')].reverse().find(n=>n.textContent.trim()==='${title}').click()`)
    await until("!!document.querySelector('.host-edit.tools .el-card')")
    assert.equal(await js(inputs+'.length'),0)
    async function shot(state) {
      await wait(350)
      console.log(width,state,await js(`JSON.stringify([...document.querySelectorAll('.host-edit.tools :is(.el-card,.el-input,.el-input-group__prepend,.el-button,.text-3xl)')].map(n=>[n.className,n.getBoundingClientRect()]))`))
      fs.writeFileSync(path.join(root,`original-tools-keycode-${width}-${state}.png`),(await w.webContents.capturePage()).toPNG())
    }
    await shot('empty')
    w.webContents.sendInputEvent({type:'keyDown',keyCode:'A',modifiers:['shift']})
    await until(inputs+'.length===5')
    const values = ['A','65','KeyA','0','Shift']
    assert.deepEqual(await js(`[...${inputs}].map(n=>n.value)`),values)
    await shot('shift')
    for (const [i,value] of values.entries()) {
      await js(`document.querySelectorAll('.host-edit.tools .el-input button')[${i}].click()`)
      await until(`window.proofCopied===${JSON.stringify(value)} && !!window.proofSuccess`)
    }
    await js("window.proofSelectTool('home')")
    await until("!document.querySelector('.host-edit.tools')")
  }
}
