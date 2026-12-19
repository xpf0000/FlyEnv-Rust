const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')

module.exports = async ({ root, w, js, until, wait }) => {
  const pane = '.host-edit.tools'
  const areas = pane + ' textarea'
  const read = i => `document.querySelectorAll(${JSON.stringify(areas)})[${i}]?.value`
  async function open(tool, width, theme, lang) {
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, 'capture-build/index.html'), {
      query: { tool, width: String(width), theme, lang },
    })
    await until(`!!document.querySelector(${JSON.stringify(pane)})`)
  }
  async function input(i, value) {
    await js(`{const n=document.querySelectorAll(${JSON.stringify(areas)})[${i}];n.value=${JSON.stringify(value)};
      n.dispatchEvent(new Event('input',{bubbles:true}));}`)
  }
  async function click(selector, i) {
    await js(`document.querySelectorAll(${JSON.stringify(pane + ' ' + selector)})[${i}].click()`)
  }
  async function shot(name, selectors) {
    await wait(300)
    console.log(name, await js(`JSON.stringify({width:innerWidth,height:innerHeight,boxes:
      ${JSON.stringify(selectors)}.flatMap(s=>[...document.querySelectorAll(s)].map(n=>{
      const {x,y,width,height}=n.getBoundingClientRect();return {s,x,y,width,height}}))})`))
    fs.writeFileSync(path.join(root, 'original-tools-' + name + '.png'), (await w.webContents.capturePage()).toPNG())
  }
  async function copyAssertion(i, value) {
    await js('window.proofCopied = null; window.proofSuccess = null')
    await click('button', i)
    await until(`window.proofCopied === ${JSON.stringify(value)} && !!window.proofSuccess`)
  }

  for (const [width, theme, lang] of [[800, 'dark', 'zh'], [1200, 'light', 'en'], [1519, 'light', 'en']]) {
    await open('escape-html', width, theme, lang)
    await until(`${read(1)} === '&lt;title&gt;FlyEnv&lt;/title&gt;'`)
    assert.equal(await js(read(3)), '<title>FlyEnv</title>')
    const cards = await js(`[...document.querySelectorAll('${pane} .el-card')].map(n=>n.getBoundingClientRect().y)`)
    assert.equal(cards.length, 2)
    assert.equal(cards[0] === cards[1], width >= 1280)
    await shot('escape-html-' + width, [pane, pane + ' .el-card', areas])
    await input(0, '<>&"\'\n汉字😀')
    await input(2, '&amp;lt; &apos; &#x27; &nbsp; &#34; &#39; &quot;')
    const encoded = '&lt;&gt;&amp;&quot;&#39;\n汉字😀'
    const decoded = '&lt; &apos; &#x27; &nbsp; &#34; \' "'
    await until(`${read(1)} === ${JSON.stringify(encoded)} && ${read(3)} === ${JSON.stringify(decoded)}`)
    await copyAssertion(0, encoded)
    await copyAssertion(1, decoded)
    await js("window.proofSelectTool('chmod-calculator')")
    await until(`document.querySelectorAll('${pane} .octal-result').length === 2`)
    await js("window.proofSelectTool('escape-html')")
    await until(`${read(1)} === ${JSON.stringify(encoded)}`)
    assert.equal(await js(read(3)), decoded)
  }

  for (const [width, theme, lang] of [[800, 'dark', 'zh'], [1200, 'light', 'en']]) {
    await open('chmod-calculator', width, theme, lang)
    const results = `[...document.querySelectorAll('${pane} .octal-result')].map(n=>n.textContent.trim())`
    await until(`${results}[0] === '000'`)
    assert.deepEqual(await js(results), ['000', '---------'])
    await shot('chmod-' + width + '-empty', [pane, pane + ' .el-table', pane + ' .octal-result', pane + ' .el-input'])
    // Table order is read owner/group/public, write owner/group/public, execute owner/group/public.
    for (const index of [0, 1, 2, 3, 6, 7]) await click('.el-checkbox', index)
    await until(`${results}[0] === '754'`)
    assert.deepEqual(await js(results), ['754', 'rwxr-xr--'])
    assert.equal(await js(`document.querySelector('${pane} .el-input input').value`), 'chmod 754 path')
    await copyAssertion(0, 'chmod 754 path')
    await shot('chmod-' + width + '-754', [pane, pane + ' .el-table', pane + ' .octal-result'])
    await js("window.proofSelectTool('escape-html')")
    await until(`!!document.querySelector('${areas}')`)
    await js("window.proofSelectTool('chmod-calculator')")
    await until(`${results}[0] === '000'`)
  }

  for (const [width, theme, lang] of [[800, 'dark', 'zh'], [1200, 'light', 'en']]) {
    await open('TokenGenerator', width, theme, lang)
    await until(`${read(0)}?.length === 64`)
    const initial = await js(read(0))
    assert.match(initial, /^[A-MO-Za-mo-z0-9]{64}$/)
    await shot('token-' + width, [pane, pane + ' .el-card', pane + ' .el-switch', pane + ' .el-slider', areas])
    await click('button', 1)
    await until(`${read(0)} !== ${JSON.stringify(initial)}`)
    await copyAssertion(0, await js(read(0)))
    for (const index of [0, 1, 2]) await click('.el-switch', index)
    await until(`${read(0)} === ''`)
    await copyAssertion(0, '')
    await click('.el-switch', 3)
    await until(`${read(0)}?.length === 64`)
    const symbols = ".,;:!?./-\"'#{([-|\\@)]=}*+"
    assert.ok([...await js(read(0))].every(ch => symbols.includes(ch)))
    await js(`document.querySelector('${pane} [role=slider]').dispatchEvent(new KeyboardEvent('keydown',{key:'End',code:'End',bubbles:true}))`)
    await until(`${read(0)}?.length === 512`)
    await shot('token-' + width + '-512', [pane, pane + ' .el-card', pane + ' .el-slider', areas])
    await js("window.proofSelectTool('chmod-calculator')")
    await until(`!!document.querySelector('${pane} .octal-result')`)
    await js("window.proofSelectTool('TokenGenerator')")
    await until(`${read(0)}?.length === 512`)
    await js(`document.querySelector('${pane} [role=slider]').dispatchEvent(new KeyboardEvent('keydown',{key:'Home',code:'Home',bubbles:true}))`)
    await until(`${read(0)}?.length === 1`)
  }
  console.log('EscapeHTML, ChmodCalculator and TokenGenerator original Vue assertions passed.')
}
