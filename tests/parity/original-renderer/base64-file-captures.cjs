const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')

module.exports = async ({root, w, js, until, wait}) => {
  for (const [width, theme, lang] of [[800,'dark','zh'],[1200,'light','en'],[1440,'light','en']]) {
    w.setContentSize(width,800)
    await w.loadFile(path.join(root,'capture-build/index.html'), {
      query: {tool:'home',width:String(width),theme,lang}
    })
    const title = lang === 'zh' ? 'Base64 文件转换器' : 'Base64 File Converter'
    await until('document.body.innerText.includes('+JSON.stringify(title)+')')
    await js(`[...document.querySelectorAll('*')].reverse().find(n=>n.textContent.trim()==='${title}').click()`)
    await until("!!document.querySelector('.host-edit.tools .el-card')")
    async function shot(state) {
      await wait(350)
      console.log(width,state,await js(`JSON.stringify([...document.querySelectorAll('.host-edit.tools :is(.el-card,.el-textarea__inner,#selectDir,.el-button,.text-3xl)')].map(n=>[n.className,n.getBoundingClientRect()]))`))
      fs.writeFileSync(path.join(root,`original-tools-base64-file-${width}-${state}.png`),(await w.webContents.capturePage()).toPNG())
    }
    await shot('empty')
    await js(`const t=document.querySelector('.host-edit.tools textarea'); t.value='AB=='; t.dispatchEvent(new Event('input',{bubbles:true}))`)
    await until("!!document.querySelector('.el-form-item__error')")
    await js("document.querySelector('.host-edit.tools .el-card button').click()")
    await until("document.body.innerText.includes('Invalid base 64 string image')")
    assert.equal(await js("document.querySelectorAll('.host-edit.tools textarea')[1].readOnly"),true)
    await shot('invalid')
  }
}
