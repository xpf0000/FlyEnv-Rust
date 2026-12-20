const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')

module.exports = async ({ root, w, js, until, wait }) => {
  const pane = '.host-edit.tools'
  async function open(tool, width, theme, lang) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, 'capture-build/index.html'), {
      query: { tool, width: String(width), theme, lang },
    })
    await until(`!!document.querySelector(${JSON.stringify(pane)})`)
  }
  async function shot(name, selectors) {
    await wait(300)
    console.log(name, await js(`JSON.stringify({width:innerWidth,height:innerHeight,boxes:
      ${JSON.stringify(selectors)}.flatMap(s=>[...document.querySelectorAll(s)].map(n=>{
      const {x,y,width,height}=n.getBoundingClientRect();return {s,x,y,width,height}}))})`))
    fs.writeFileSync(path.join(root, 'original-tools-' + name + '.png'), (await w.webContents.capturePage()).toPNG())
  }
  for (const [width, theme, lang] of [[800, 'dark', 'zh'], [1200, 'light', 'en']]) {
    await open('Capturer', width, theme, lang)
    await until("!!document.querySelector('.host-edit.tools .el-card')")
    await shot('capturer-' + width, [pane, ...['.el-card', '.el-form-item', '.el-input', 'button'].map(s => pane + ' ' + s)])
    await js(`{
      const name = document.querySelectorAll('.host-edit.tools input')[1]
      name.focus()
      name.setSelectionRange(0,6)
      document.querySelectorAll('.host-edit.tools .el-form-item')[2].querySelector('button').click()
    }`)
    assert.equal(await js("document.activeElement.value"), '{index}-capturer-{timestamp}')
    assert.equal(await js("document.activeElement.selectionStart"), 7)
  }
}
