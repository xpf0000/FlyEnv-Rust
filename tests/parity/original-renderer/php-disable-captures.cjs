const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const click = (selector, i = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + i + "].click()")
  const input = async (selector, value) => {
    await js(`(() => { const field=document.querySelector(${JSON.stringify(selector)})
      field.value=${JSON.stringify(value)}
      field.dispatchEvent(new Event('input',{bubbles:true}))
    })()`)
    await wait(200)
  }
  const shot = async (name) => {
    await wait(480)
    const boxes =
      await js(`[...document.querySelectorAll(".el-drawer,.host-vhost .nav,.host-vhost .title,.host-vhost .main-wapper,.el-drawer .el-card,.el-drawer .el-card__header,.el-drawer .el-input,.el-drawer th,.el-drawer tbody tr:nth-child(-n+3),.el-drawer tbody tr:first-child td,.el-drawer tbody tr:first-child .el-button,.el-drawer .nav .el-button,.el-message-box,.el-message-box__errormsg")].filter(e=>e.offsetWidth&&getComputedStyle(e).visibility!=="hidden").map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      const s=getComputedStyle(e)
      return [e.classList[0]||e.localName,e.innerText.trim().slice(0,70),x,y,width,height,s.fontSize,s.lineHeight,s.color]
    })`)
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  const menu = ".el-table__row td:last-child .status"
  const open = async () => {
    const [x, y] = await js(`(()=>{const r=document.querySelector("${menu}").getBoundingClientRect()
      return [Math.round(r.x+r.width/2),Math.round(r.y+r.height/2)]})()`)
    w.webContents.sendInputEvent({ type: "mouseMove", x, y })
    await until("[...document.querySelectorAll('.host-list-menu')].some(e=>e.offsetWidth)")
    await js("[...document.querySelectorAll('.host-list-menu li')].filter(e=>e.offsetWidth)[2].click()")
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    await until("document.querySelector('.el-drawer tbody tr')?.offsetWidth")
    await wait(550)
  }
  const rows = () => js("[...document.querySelectorAll('.el-drawer tbody tr')].map(e=>e.innerText.trim())")
  const close = async () => {
    await click(".el-drawer .nav .left")
    await until("!document.querySelector('.el-drawer')")
  }
  const prompt = ".el-message-box input"
  const confirm = ".el-message-box .el-button--primary"
  const search = ".el-drawer .el-card__header input"
  for (const [width, lang, theme] of [
    [1200, "en", "light"],
    [900, "zh", "dark"],
  ]) {
    const prefix = lang + "-php-disable"
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, "capture-build/index.html"), {
      query: { module: "composer", lang, theme },
    })
    await until("document.querySelectorAll('.soft-index-panel>.el-radio-group .el-radio-button').length===5")
    await click(".soft-index-panel>.el-radio-group .el-radio-button", 1)
    await until("document.querySelectorAll('.el-table__row').length===2")
    await open()
    assert.equal((await rows()).length, 170)
    assert.deepEqual((await rows()).slice(0, 3), ["exec", "hidden_fixture", "system"])
    await shot(prefix)
    // An ini-only function renders action icons, both commands return without a dialog.
    await click(".el-drawer tbody tr:nth-child(2) .el-button", 0)
    await click(".el-drawer tbody tr:nth-child(2) .el-button", 1)
    await wait(150)
    assert.equal(await js("document.querySelectorAll('.el-message-box').length"), 0)
    await input(search, "  SySTem-wide ")
    assert.deepEqual(await rows(), ["system"])
    await shot(prefix + "-search")
    await click(".el-drawer tbody tr .el-checkbox input")
    await input(search, "")
    await click(".el-drawer .el-card__header button")
    await until("document.querySelector('.el-message-box input')?.offsetWidth")
    for (const invalid of ["   ", "exec"]) {
      await input(prompt, invalid)
      await click(confirm)
      await until("document.querySelector('.el-message-box__errormsg')?.innerText.trim().length")
    }
    await input(prompt, "9foo")
    await click(confirm)
    await shot(prefix + "-invalid")
    await input(prompt, "new_fixture")
    await click(confirm)
    await until("!document.querySelector('.el-message-box')")
    assert.equal((await js("candidates()"))[0], "new_fixture")
    assert.deepEqual((await rows()).slice(0, 4), ["exec", "hidden_fixture", "system", "new_fixture"])
    await until("!document.querySelector('.el-message')")
    await click(".el-drawer tbody tr:nth-child(4) .el-button", 0)
    await until("document.querySelector('.el-message-box input')?.value==='new_fixture'")
    await shot(prefix + "-edit")
    await input(prompt, "New_Fixture")
    await click(confirm)
    await until("!document.querySelector('.el-message-box')")
    assert.equal((await js("candidates()"))[0], "New_Fixture")
    assert.equal((await rows())[3], "New_Fixture")
    await until("!document.querySelector('.el-message')")
    await click(".el-drawer tbody tr:nth-child(4) .el-button", 1)
    await until("document.querySelector('.el-message-box')?.offsetWidth")
    await shot(prefix + "-delete")
    await click(confirm)
    await until("!document.querySelector('.el-message-box')")
    assert.equal((await js("candidates()")).length, 169)
    // The php.ini drawer is distinct, and it still sees the saved value before Apply.
    await until("!document.querySelector('.el-message')")
    await click(".el-drawer .nav .el-button", 0)
    await until(
      "document.querySelectorAll('.el-drawer').length===2 && visibleEditorValues().some(s=>s.includes('hidden_fixture'))",
    )
    assert.equal(await js("visibleEditorValues().some(s=>s.includes('hidden_fixture,system'))"), false)
    await shot(prefix + "-ini")
    await click(".el-drawer .nav .left", 1)
    await until("document.querySelectorAll('.el-drawer').length===1")
    assert.deepEqual((await rows()).slice(0, 3), ["exec", "hidden_fixture", "system"])
    await click(".el-drawer .nav .el-button", 1)
    await until("record.saved.length===1")
    assert.ok(await js("record.saved[0][1].includes('disable_functions = exec,hidden_fixture,system')"))
    await until("!document.querySelector('.el-message')")
    await close()
    await js("showFpm(true)")
    await until("document.querySelectorAll('.soft-index-panel>.el-radio-group .el-radio-button').length===2")
    await open()
    assert.deepEqual((await rows()).slice(0, 3), ["exec", "hidden_fixture", "system"])
    assert.equal(await js("document.querySelectorAll('.el-drawer .el-checkbox.is-checked').length"), 3)
    await shot(prefix + "-fpm")
    assert.deepEqual(await js("record.actions"), [])
    console.log("PASS", lang, await js("JSON.stringify(record)"))
  }
}
