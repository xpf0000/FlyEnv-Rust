const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')

module.exports = async ({root, w, js, until, wait}) => {
  w.webContents.debugger.attach()
  const timezone = timezoneId => w.webContents.debugger.sendCommand('Emulation.setTimezoneOverride', {timezoneId})
  const picker = '.tool-timestamp .el-date-editor input'
  const timestamp = '.tool-timestamp .path-choose:nth-child(2) .left .el-input input'
  const unix = '.tool-timestamp .path-choose:nth-child(3) .right .el-input input'
  const date = '.tool-timestamp .path-choose:nth-child(2) .right input'
  const value = selector => `document.querySelector(${JSON.stringify(selector)}).value`
  async function open(width, height, theme, lang) {
    w.setContentSize(width, height)
    await w.loadFile(path.join(root, 'capture-build/index.html'), {
      query: {tool:'Timestamp', width:String(width), theme, lang},
    })
    await until(`!!document.querySelector(${JSON.stringify(picker)})`)
  }
  async function input(selector, text) {
    await js(`{const field=document.querySelector(${JSON.stringify(selector)});field.focus();
      field.value=${JSON.stringify(text)};field.dispatchEvent(new Event('input',{bubbles:true}));}`)
  }
  async function key(code) {
    await js(`document.querySelector(${JSON.stringify(picker)}).dispatchEvent(
      new KeyboardEvent('keydown',{key:${JSON.stringify(code)},code:${JSON.stringify(code)},bubbles:true}));`)
  }
  async function shot(name) {
    await wait(350)
    const state = await js(`({
      timezone:Intl.DateTimeFormat().resolvedOptions().timeZone,
      width:innerWidth,height:innerHeight,
      current:getComputedStyle(document.querySelector('.tool-timestamp .current')).color,
      rows:[...document.querySelectorAll('.tool-timestamp .path-choose')].map(row=>{
        const {x,y,width,height}=row.getBoundingClientRect();return [x,y,width,height]
      })
    })`)
    assert.equal(state.current, 'rgb(1, 204, 116)')
    assert.equal(state.rows.length, 3)
    console.log(name, JSON.stringify(state))
    fs.writeFileSync(path.join(root, `original-tools-${name}.png`),
      (await w.webContents.capturePage()).toPNG())
  }

  await timezone('America/New_York')
  await open(1200, 800, 'light', 'en')
  await shot('timestamp-1200-en-light-empty')
  assert.equal(await js('Intl.DateTimeFormat().resolvedOptions().timeZone'), 'America/New_York')
  assert.equal(await js(`document.querySelector(${JSON.stringify(picker)}).readOnly`), false)
  await input(timestamp, '0x10')
  await until(`${value(date)} === new Date(16000).toLocaleString()`)
  await input(picker, '1969-12-31 18:59:59')
  assert.equal(await js(value(unix)), '')
  await key('Enter')
  await until(`${value(unix)} === '-1'`)
  await input(picker, '2024-03-10 02:30:00')
  await key('Enter')
  await until(`${value(unix)} === '1710055800'`)
  assert.equal(await js(value(picker)), '2024-03-10 03:30:00')
  await input(picker, '2024-11-03 01:30:00')
  await js(`{const field=document.querySelector(${JSON.stringify(picker)});
    field.dispatchEvent(new Event('change',{bubbles:true}));field.blur();}`)
  console.log('Timestamp after change and blur', await js(`[${value(picker)},${value(unix)}]`))
  await until(`${value(unix)} === '1730611800'`)
  await input(picker, 'not a date')
  await key('Enter')
  assert.equal(await js(value(unix)), '1730611800')
  assert.equal(await js(value(picker)), 'not a date')
  await key('Escape')
  await until(`${value(picker)} === '2024-11-03 01:30:00'`)
  await input(picker, 'not a date')
  await js(`{const field=document.querySelector(${JSON.stringify(picker)});
    field.dispatchEvent(new Event('change',{bubbles:true}));field.blur();}`)
  await until(`${value(picker)} === '2024-11-03 01:30:00'`)
  assert.equal(await js(value(unix)), '1730611800')
  await shot('timestamp-1200-en-light')
  await js(`document.querySelector(${JSON.stringify(picker)}).click()`)
  await until("document.querySelector('.el-picker-panel')")
  await shot('timestamp-1200-en-light-calendar')
  await js("document.body.click()")
  await input(picker, '')
  await key('Enter')
  await until(`${value(unix)} === ''`)
  await input(picker, '2024-00-00 00:00:00')
  await key('Enter')
  await until(`${value(picker)} === '2024-01-01 00:00:00'`)
  await input(picker, '2024-11-03T01:30:00Z')
  await key('Enter')
  await until(`${value(picker)} === '2024-11-03 01:30:00'`)
  assert.equal(await js(value(unix)), '1730611800')

  await input(picker, '2024-11-05 12:34:56')
  await key('Enter')
  await until(`${value(picker)} === '2024-11-05 12:34:56'`)
  await js(`document.querySelector(${JSON.stringify(picker)}).click()`)
  await until("document.querySelector('.el-date-picker__time-header')")
  await js("document.querySelector('.el-date-picker__time-header input[placeholder=\"Select time\"]').dispatchEvent(new FocusEvent('focus'))")
  await until("document.querySelector('.el-time-panel')?.getBoundingClientRect().height > 0")
  await shot('timestamp-1200-en-light-clock')

  await timezone('UTC')
  await open(800, 600, 'dark', 'zh')
  await js(`document.querySelector(${JSON.stringify(picker)}).dispatchEvent(new FocusEvent('focus'))`)
  await until("document.querySelector('.el-date-picker .el-date-table')?.getBoundingClientRect().height > 0")
  await shot('timestamp-800-zh-dark-calendar-empty')
  await key('Escape')
  await input(timestamp, '0x10')
  await until(`${value(date)} === new Date(16000).toLocaleString()`)
  await input(picker, '2024-11-03 01:30:00')
  await key('Enter')
  await until(`${value(unix)} === '1730597400'`)
  await shot('timestamp-800-zh-dark')
  console.log('Timestamp typed input, Enter, blur, Escape, clearing, and DST passed.')
}
