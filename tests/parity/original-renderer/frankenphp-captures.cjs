const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const {createHash} = require('node:crypto')

module.exports = async ({root, w, js, until, wait}) => {
  const {rows} = JSON.parse(fs.readFileSync(path.join(root, 'frankenphp-profiles.json')))
  assert.equal(rows.length, 2)
  w.setContentSize(1200, 800)
  for (const [index, row] of rows.entries()) {
    await w.loadFile(path.join(root, 'capture-build/index.html'), {query: {selected:String(index), running:String(index)}})
    await until("document.querySelectorAll('.el-table__row').length === 2")
    async function shot(name) {
      await wait(180)
      fs.writeFileSync(path.join(root, `original-frankenphp-${row.version}-${name}.png`), (await w.webContents.capturePage()).toPNG())
    }
    const headers = await js("[...document.querySelectorAll('.el-table__header th')].map(c => [c.innerText.trim(),c.getBoundingClientRect().width])")
    assert.equal(headers.find(h => h[0] === 'PHP')[1], 90)
    assert.equal(headers.find(h => h[0] === 'Caddy')[1], 90)
    const running = await js("document.querySelector('.el-table__row .status.running').closest('tr').innerText")
    for (const value of [row.version,row.php,row.caddy]) assert.ok(running.includes(value), running)
    assert.equal(await js("document.querySelector('.el-table__row span.truncate.current').textContent.trim()"),row.version)
    const tabs = await js("[...document.querySelectorAll('.el-radio-button')].map(c=>c.innerText.trim())")
    assert.equal(tabs.length,4)
    console.log(row.version, JSON.stringify({headers,tabs}))
    await shot('service')
    await js("document.querySelectorAll('.el-radio-button')[2].click()")
    const config = fs.readFileSync(path.join(root, row.version + '.Caddyfile'))
    await until('window.readModel().includes(' + JSON.stringify(config.toString()) + ')')
    console.log('Caddyfile', row.version, config.length, createHash('sha256').update(config).digest('hex'))
    await js("document.querySelectorAll('.el-radio-button')[3].click()")
    for (const [i,stream] of ['out','error'].entries()) {
      await until("document.querySelectorAll('.el-radio-button').length === 6")
      await js(`document.querySelectorAll('.el-radio-button')[${4+i}].click()`)
      const file = `frankenphp-${row.version}-start-${stream}.log`
      const bytes = fs.readFileSync(path.join(root,file))
      await until('window.readModel().includes(' + JSON.stringify(bytes.toString()) + ')')
      console.log(file, bytes.length, createHash('sha256').update(bytes).digest('hex'))
      if (stream === 'error') await shot('error')
    }
  }
}
