const fs = require('node:fs')
const path = require('node:path')
module.exports = async ({root, w, js, until, wait}) => {
  for (const [width, lang, theme] of [[1200,'en','light'], [800,'zh','dark']]) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, 'capture-build/index.html'), {
      query: {tool: 'wifi-qr-code-generator', width: String(width), theme, lang},
    })
    await until("document.querySelector('.el-checkbox')")
    async function shot(state) {
      await wait(400)
      console.log(state,width,await js(`JSON.stringify([...document.querySelectorAll('.host-edit .el-card,.el-form-item,.el-form-item__label,.el-image,.host-edit .el-button')].map(n=>{const {x,y,width,height}=n.getBoundingClientRect();return [x,y,width,height]}))`))
      fs.writeFileSync(path.join(root, `original-tools-wifi-${state}-${width}.png`), (await w.webContents.capturePage()).toPNG())
    }
    await shot('empty')
    await js(`for(const [i,v] of ['Lab','sample123'].entries()){const el=document.querySelectorAll('.host-edit .el-card .el-input__inner')[i];el.value=v;el.dispatchEvent(new Event('input',{bubbles:true}))}`)
    await until("document.querySelector('.el-image img')?.naturalWidth === 1024")
    await shot('valid')
    await js("document.querySelector('.host-edit .el-select__wrapper').click()")
    await until("document.querySelectorAll('.el-select-dropdown__item').length===4")
    await js("document.querySelectorAll('.el-select-dropdown__item')[3].click()")
    await shot('eap')
  }
}
