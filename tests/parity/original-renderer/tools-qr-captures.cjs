const fs = require('node:fs')
const path = require('node:path')

module.exports = async ({root, w, js, until, wait}) => {
  for (const [width, lang, theme] of [[1200,'en','light'], [800,'zh','dark']]) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, 'capture-build/index.html'), {
      query: {tool: 'qr-code-generator', width: String(width), theme, lang},
    })
    await until("document.querySelector('.el-image img')?.naturalWidth === 1024")
    await wait(350)
    const frames = await js(`Array.from(document.querySelectorAll('.host-edit .el-card,.el-form-item,.el-image,.host-edit .el-button'), node => {
      const {x,y,width,height} = node.getBoundingClientRect()
      return {x, y, width, height}
    })`)
    console.log('QR', width, JSON.stringify(frames))
    fs.writeFileSync(path.join(root, `original-tools-qr-${width}.png`), (await w.webContents.capturePage()).toPNG())
  }
}
