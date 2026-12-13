const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const click = (selector, i = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + i + "].click()")
  const tools = ".el-drawer .tool"
  const group = tools + " .el-radio-button"
  const card = ".el-drawer .grid .el-card"
  const boxes = card + " .el-checkbox input"
  const values = () => js(`[...document.querySelectorAll("${card}")].map(e => [
    e.querySelector(".truncate").innerText,
    e.querySelector(".el-checkbox input").checked,
    e.querySelector(".el-select__selected-item:last-child")?.innerText ?? e.querySelector(".el-card__body input").value,
  ])`)
  const shot = async (name) => {
    await wait(420)
    const dimensions = await js(`[...document.querySelectorAll(".el-drawer,.el-drawer .nav,.el-drawer .main-wapper,.el-drawer .grid,.grid .el-card,.grid .el-card:first-child :is(.el-card__header,.el-card__body,.truncate,.el-checkbox__inner,svg,.el-select__wrapper),.grid .el-card:nth-child(2) .el-input,.el-drawer .tool,.tool .el-button,.tool .el-radio-button")].filter(e=>e.offsetWidth&&getComputedStyle(e).visibility!=="hidden").map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      const s=getComputedStyle(e)
      return [e.classList[0]||e.localName,e.innerText.trim().slice(0,28),x,y,width,height,s.fontSize,s.lineHeight,s.color,s.backgroundColor]
    })`)
    console.log(name, JSON.stringify(dimensions))
    // The initial layout already lives under php-service. Keep its measurements here.
    if (!name.endsWith("-common")) {
      fs.writeFileSync(path.join(root, "original-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
    }
  }
  const move = (x = 2, y = 2) => w.webContents.sendInputEvent({ type: "mouseMove", x, y })
  const hover = async (selector) => {
    const [x, y] = await js(`(()=>{const r=document.querySelector("${selector}").getBoundingClientRect()
      return [Math.round(r.x+r.width/2),Math.round(r.y+r.height/2)]})()`)
    move(x, y)
  }
  const open = async (idx) => {
    await hover(".el-table__row td:last-child .status")
    await until("[...document.querySelectorAll('.host-list-menu')].some(e=>e.offsetWidth)")
    await js("[...document.querySelectorAll('.host-list-menu li')].filter(e=>e.offsetWidth)[" + idx + "].click()")
    move()
    await until("document.querySelector('.el-drawer .tool')?.offsetWidth")
    await wait(500)
  }
  const close = async () => {
    await click(".el-drawer .nav .left")
    await until("!document.querySelector('.el-drawer')")
  }
  const ready = () => until("document.querySelectorAll('.el-drawer .grid .el-card').length===17")
  for (const [width, lang, theme] of [
    [1200, "en", "light"],
    [900, "zh", "dark"],
  ]) {
    const prefix = lang + "-php-common"
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, "capture-build/index.html"), {
      query: { module: "composer", lang, theme },
    })
    await until("document.querySelectorAll('.soft-index-panel>.el-radio-group .el-radio-button').length===5")
    await click(".soft-index-panel>.el-radio-group .el-radio-button", 1)
    await until("document.querySelectorAll('.el-table__row').length===2")
    await open(1)
    assert.ok(await js("visibleEditorValues()[0].includes('memory_limit = 128M')"))
    assert.equal(await js("document.querySelectorAll('.el-drawer .tool .el-button')[2].disabled"), true)
    await click(group, 1)
    await ready()
    const fields = await values()
    console.log("fields", JSON.stringify(fields))
    assert.deepEqual(fields.filter(v => v[1]).map(v => v[0]), ["log_errors","error_log","display_errors","memory_limit"])
    assert.deepEqual(fields[8], ["memory_limit",true,"128M"])
    assert.equal(await js("JSON.parse(localStorage.getItem('PWS-CONF-STORE')).types.php"), "common")
    await shot(prefix)
    await click(card + " .el-select__wrapper")
    await until("document.querySelector('.el-select-dropdown__item')?.offsetWidth")
    await shot(prefix + "-select")
    await click(".el-select-dropdown__item", 0)
    await click(boxes, 2)
    await click(boxes, 5)
    await js(`(() => { const input = document.querySelector("${card}:nth-child(9) .el-card__body input")
      input.value = " 240M "
      input.dispatchEvent(new Event("input", { bubbles: true }))
    })()`)
    // Capture the original race. Save reads Monaco before the 500ms watcher has committed.
    await click(tools + " .el-button", 1)
    await until("readModel().some(s=>s.includes('memory_limit = 240M'))")
    console.log("saved before debounce", await js("record.saved.length"))
    assert.equal(await js("record.saved.length"), 0)
    await js("document.querySelector('.el-drawer .el-scrollbar__wrap').scrollTop=3000")
    await wait(200)
    await click(boxes, 15)
    const choose = card + ":nth-child(16) .el-card__body button"
    await click(choose)
    assert.deepEqual((await values())[15][2], fields[15][2])
    await click(choose)
    await until("readModel().some(s=>s.includes('trust store.pem'))")
    await shot(prefix + "-bottom")
    await click(group)
    await until("visibleEditorValues().some(s=>s.includes('240M'))")
    const draft = await js("visibleEditorValues()[0]")
    console.log("draft", JSON.stringify(draft))
    assert.match(draft, /^log_errors = Off$/m)
    assert.doesNotMatch(draft, /display_errors/)
    assert.match(draft, /\[PHP-CGI\]\ncgi.fix_pathinfo = 1/)
    assert.match(draft, /curl.cainfo = ""\/private\/tmp\/flyenv-php\/trust store.pem""/)
    assert.equal(await js("record.saved.length"), 0)
    await shot(prefix + "-draft")
    await click(tools + " .el-button", 1)
    await until("record.saved.length===1")
    assert.equal(await js("record.saved[0][1]"), draft)
    await click(group, 1)
    await ready()
    await close()
    await js("showFpm(true)")
    await until("document.querySelectorAll('.soft-index-panel>.el-radio-group .el-radio-button').length===2")
    await open(4)
    assert.ok(await js("visibleEditorValues()[0].includes('pm.max_children = 20')"))
    assert.equal(await js("document.querySelectorAll('.el-drawer .tool .el-radio-button').length"), 0)
    assert.equal(await js("document.querySelectorAll('.el-drawer .tool .el-button')[2].disabled"), false)
    await click(tools + " .el-button", 2)
    await until("visibleEditorValues()[0].includes('phpwebstudy-php-cgi-84.sock')")
    await shot(prefix + "-fpm-default")
    await close()
    await open(1)
    await ready()
    assert.equal((await values())[8][2], "240M")
    assert.equal(await js("record.saved.length"), 1)
    assert.deepEqual(await js("record.actions"), [])
    const calls = await js("record.calls")
    assert.equal(calls.filter(method => method === "getIniPath").length, lang === "en" ? 1 : 0)
    assert.equal(calls.filter(method => method === "initCACertPEM").length, 2)
    assert.deepEqual(await js("record.choices[0].properties"), ["openFile", "showHiddenFiles"])
    await click(group)
    await close()
    console.log("PASS", lang, await js("JSON.stringify(record)"))
  }
}
