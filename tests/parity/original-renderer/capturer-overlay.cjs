const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
module.exports = async ({root,w,js,until,wait}) => {
  w.setContentSize(800,600)
  await w.loadFile(path.join(root,'capture-build/index.html'))
  await until('window.ready?.()')
  assert.deepEqual(await js('[innerWidth,innerHeight,devicePixelRatio]'),[800,600,2])
  await js(`for(const [type,clientX,clientY] of [['mousedown',140,100],['mousemove',660,400],['mouseup',660,400]]) {
    window.dispatchEvent(new MouseEvent(type,{clientX,clientY,bubbles:true}))
  }`)
  await until("!!document.querySelector('.tool-item')")
  const mask = process.env.FLYENV_MASK_PROBE === '1'
  await js(`document.querySelectorAll('.tool-item')[${mask ? 4 : 0}].click()`)
  await until("!!document.querySelector('.tool-item.active')")
  await wait(500)
  assert.deepEqual(await js(`(() => {
    const {x,y,width,height} = document.querySelector('#app-capturer-selector').getBoundingClientRect()
    return [x,y,width,height]
  })()`),[140,100,520,300])
  if (mask) {
    await js(`document.querySelector('#app-capturer-selector canvas').dispatchEvent(
      new MouseEvent('mousedown',{clientX:230,clientY:160,bubbles:true}))
      window.dispatchEvent(new MouseEvent('mousemove',{clientX:520,clientY:320,bubbles:true}))`)
    await wait(300)
    const preview = await w.webContents.capturePage()
    fs.writeFileSync(path.join(root,'original-overlay-mask.png'),preview.toPNG({scaleFactor:2}))
    return
  }
  const image = await w.webContents.capturePage()
  fs.writeFileSync(path.join(root,'original-overlay.png'), image.toPNG({scaleFactor:2}))
}
