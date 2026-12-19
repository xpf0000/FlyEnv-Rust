const fs = require('node:fs')
const path = require('node:path')

module.exports = async ({root, w, js, until, wait}) => {
  const sample = '{"z":1,"a":{"y":2,"b":3}}'
  for (const width of [800, 1200]) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, 'capture-build/index.html'), {
      query: {tool: 'JsonParse', width: String(width), theme: 'light', lang: 'en'},
    })
    await until('window.proofJsonModels?.().length === 2')
    await js(`proofJsonModels()[0].setValue(${JSON.stringify(sample)})`)
    await until('proofJsonModels()[1].getValue().includes(\'    "z": 1,\')')
    await wait(350)
    const frames = await js(`Array.from(document.querySelectorAll('.json-parse .editor'), node => {
      const {x,y,width,height} = node.getBoundingClientRect()
      return {x, y, width, height}
    })`)
    console.log('JSON Converter', width, JSON.stringify(frames))
    fs.writeFileSync(path.join(root, `original-tools-json-${width}-en-light-json.png`),
      (await w.webContents.capturePage()).toPNG())
  }
}
