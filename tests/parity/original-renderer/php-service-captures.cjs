const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const click = (selector, i = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + i + "].click()")
  const labels = (selector) =>
    js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].map(e=>e.innerText.trim())")
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const menu = ".el-table__row td:last-child .status"
  const shot = async (name) => {
    await wait(500)
    const boxes =
      await js(`[...document.querySelectorAll(".card-header,.el-radio-button,th,.el-table__row,td,.path,.el-button,.version-error-tips,.host-list-poper,.host-list-menu li,.el-table-v2__row,.el-drawer,.host-vhost .nav,.host-vhost .tool,.monaco-editor,.host-vhost .main-wapper")].filter(e=>e.offsetWidth && getComputedStyle(e).visibility!=="hidden").map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      const s=getComputedStyle(e)
      return [e.classList[0]||e.localName,e.innerText.trim().slice(0,48),x,y,width,height,s.fontSize,s.lineHeight,s.color]
    })`)
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(
      path.join(root, "original-" + name + ".png"),
      (await w.webContents.capturePage()).toPNG(),
    )
  }
  const move = (x = 2, y = 2) => w.webContents.sendInputEvent({ type: "mouseMove", x, y })
  const hover = async (selector = menu) => {
    const [x, y] = await js(
      "(()=>{const r=document.querySelector('" +
        selector +
        "').getBoundingClientRect();return [Math.round(r.x+r.width/2),Math.round(r.y+r.height/2)]})()",
    )
    move(x, y)
    if (selector === menu)
      await until("[...document.querySelectorAll('.host-list-menu')].some(e=>e.offsetWidth)")
    else await until("[...document.querySelectorAll('.version-error-tips')].some(e=>e.offsetWidth)")
  }
  const drawer = async (index, name, file, common = false) => {
    await hover()
    await js(
      "[...document.querySelectorAll('.host-list-menu li')].filter(e=>e.offsetWidth)[" + index + "].click()",
    )
    move()
    await until(
      "document.querySelector('.el-drawer .nav .left')?.offsetWidth && visibleEditorValues().some(v=>v.length>10)",
    )
    assert.ok(await js("record.reads.at(-1).endsWith(" + JSON.stringify(file) + ")"))
    await shot(name)
    if (common) {
      await click(".el-drawer .el-radio-button", 1)
      await until("document.querySelector('.el-drawer').innerText.includes('log_errors')")
      await shot(name + "-common")
      await click(".el-drawer .el-radio-button", 0)
    }
    await click(".el-drawer .nav .left")
    await until("!document.querySelector('.el-drawer')")
    await wait(300)
  }
  const rows = () => until("document.querySelectorAll('.el-table__row').length===2")
  for (const [width, lang, theme] of [
    [1200, "en", "light"],
    [900, "zh", "dark"],
  ]) {
    const prefix = lang + "-php-"
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, "capture-build/index.html"), {
      query: { module: "composer", lang, theme },
    })
    await until("document.querySelectorAll('.soft-index-panel>.el-radio-group .el-radio-button').length===5")
    assert.equal(await js("tabs.php"), 0)
    await click(tabs, 1)
    await rows()
    assert.deepEqual(await js("record.scans"), [true])
    if (lang === "en")
      assert.deepEqual(await labels("th"), ["Version", "Path", "Remark", "Env", "Alias", "Action"])
    await shot(prefix + "service")
    await hover()
    await shot(prefix + "menu")
    assert.equal(
      await js("[...document.querySelectorAll('.host-list-menu li')].filter(e=>e.offsetWidth).length"),
      7,
    )
    await drawer(1, prefix + "ini", "/php.ini", true)
    await drawer(3, prefix + "error", "/php-error.log")
    await click(tabs, 2)
    await until("document.querySelectorAll('.el-table-v2__row').length===2")
    assert.deepEqual(await labels(".card-header .el-radio-button"), ["Static", "Homebrew", "MacPorts"])
    assert.deepEqual(await labels(".card-header .el-radio-button.is-active"), ["Static"])
    await shot(prefix + "version")
    await click(".card-header .el-radio-button", 1)
    await until("document.querySelector('.el-table__row')")
    await js("showFpm(true)")
    await rows()
    assert.deepEqual(await js("[tabs.php,tabs['php-fpm'],record.scans]"), [2, 0, [true]])
    if (lang === "en")
      assert.deepEqual(await labels("th"), ["Version", "Path", "Env", "Alias", "Service", "Action"])
    await shot(prefix + "fpm")
    await hover()
    await shot(prefix + "fpm-menu")
    assert.equal(
      await js("[...document.querySelectorAll('.host-list-menu li')].filter(e=>e.offsetWidth).length"),
      10,
    )
    await drawer(4, prefix + "fpm-conf", "/84/conf/php-fpm.conf")
    await drawer(5, prefix + "fpm-log", "/84/var/log/php-fpm.log")
    await drawer(6, prefix + "fpm-slow", "/84/var/log/php-fpm-slow.log")
    await js(
      "document.querySelector('.status.start svg').dispatchEvent(new MouseEvent('click',{bubbles:true}))",
    )
    await until("record.actions.length===1")
    await shot(prefix + "fpm-busy")
    await js(
      "document.querySelector('.status.refresh svg').dispatchEvent(new MouseEvent('click',{bubbles:true}))",
    )
    assert.deepEqual(await js("record.actions"), [
      ["start", "8.4.23"],
      ["restart", "8.3.32"],
    ])
    await js("settled('8.4.23'); settled('8.3.32')")
    await until("document.querySelectorAll('.status.running').length===2")
    await shot(prefix + "fpm-running")
    await js(
      "document.querySelector('.status.running svg').dispatchEvent(new MouseEvent('click',{bubbles:true}))",
    )
    assert.deepEqual(await js("record.actions.at(-1)"), ["stop", "8.4.23"])
    await js("settled('8.4.23');addInvalid()")
    await until("document.querySelector('.path.error')?.offsetWidth")
    await wait(250)
    await hover(".path.error")
    await shot(prefix + "fpm-invalid")
    move()
    await js("void dropInvalid()")
    await click(tabs, 1)
    await until("document.querySelector('.el-table__row')")
    assert.deepEqual(await labels(".card-header .el-radio-button.is-active"), ["Homebrew"])
    await shot(prefix + "fpm-version")
    await js("showFpm(false)")
    await until("document.querySelectorAll('.soft-index-panel>.el-radio-group .el-radio-button').length===5")
    assert.deepEqual(await js("[tabs.php,tabs['php-fpm']]"), [2, 1])
    assert.deepEqual(await labels(".card-header .el-radio-button.is-active"), ["Homebrew"])
    await click(tabs, 1)
    await rows()
    assert.deepEqual(await js("record.scans"), [true, true])
    console.log("PASS", lang, await js("JSON.stringify(record)"))
  }
}
