const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const tools = ".module-config .tool"
  const group = tools + " .el-radio-button"
  const buttons = tools + " .el-button"
  const card = ".module-config .grid .el-card"
  const config = "/private/tmp/flyenv-node-fixture/.npmrc"
  const click = (selector, i = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + i + "].click()")
  const ready = () => until("document.querySelectorAll('.module-config .grid .el-card').length===8")
  const disabled = () => js(`[...document.querySelectorAll("${buttons}")].map(b=>b.disabled)`)
  const values = () => js(`[...document.querySelectorAll("${card}")].map(e => [
    e.querySelector(".truncate").innerText,
    e.querySelector(".el-checkbox input").checked,
    e.querySelector(".el-select__selected-item:last-child")?.innerText,
  ])`)
  const shot = async name => {
    await wait(420)
    const dimensions = await js(`[...document.querySelectorAll(".el-radio-button,.module-config,.module-config>.el-card,.monaco-editor,.grid,.grid .el-card,.grid .el-card:first-child :is(.el-card__header,.el-card__body,.truncate,.el-checkbox__inner,svg,.el-select__wrapper),.tool,.tool .el-button,.el-select-dropdown__item,.el-message")].filter(e=>e.offsetWidth&&getComputedStyle(e).visibility!=="hidden").map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      const s=getComputedStyle(e)
      return [e.classList[0]||e.localName,e.innerText.trim().slice(0,45),x,y,width,height,s.fontSize,s.lineHeight,s.color,s.backgroundColor]
    })`)
    console.log(name, JSON.stringify(dimensions))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    const prefix = lang + "-node-npmrc"
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, "capture-build/index.html"), {
      query: { module: "composer", lang, theme },
    })
    await until("document.querySelectorAll('.soft-index-panel>.el-radio-group .el-radio-button').length===5")
    await click(tabs, 3)
    await until("visibleEditorValues()[0]===fixture.raw")
    assert.deepEqual(await disabled(), [false,false,false,false])
    assert.equal(await js("record.reads[0]"), config)
    await shot(prefix)
    await click(buttons)
    assert.deepEqual(await js("record.revealed"), [config])
    await click(group, 1)
    await ready()
    const fields = await values()
    console.log("fields", JSON.stringify(fields))
    assert.deepEqual(fields.map(v => v[0]), ["registry","disturl","sass_binary_site","phantomjs_cdnurl",
      "chromedriver_cdnurl","operadriver_cdnurl","electron_mirror","electron_builder_binaries_mirror"])
    assert.deepEqual(fields.map(v => v[1]), [true,true,true,false,true,false,true,false])
    assert.equal(await js("JSON.parse(localStorage.getItem('PWS-CONF-STORE')).types.node"), "common")
    await shot(prefix + "-common")
    await click(card + " .el-select__wrapper")
    await until("document.querySelector('.el-select-dropdown__item')?.offsetWidth")
    const options = await js("[...document.querySelectorAll('.el-select-dropdown__item')].filter(e=>e.offsetWidth).map(e=>e.innerText)")
    assert.deepEqual(options, ["npm","yarn","tencent","cnpm","taobao","npmMirror","huawei"])
    await shot(prefix + "-select")
    await click(".el-select-dropdown__item", 4)
    await until("readModel()[0]?.includes('registry=https://registry.npmmirror.com/')")
    const linked = await js("readModel()[0]")
    console.log("linked", JSON.stringify(linked), JSON.stringify(await values()))
    assert.equal((linked.match(/https:\/\/registry\.npmmirror\.com\//g) ?? []).length, 6)
    assert.match(linked, /^# phantomjs_cdnurl=https:\/\/registry\.npmmirror\.com\/phantomjs$/m)
    assert.deepEqual((await values()).filter(v => v[1]).map(v => v[2]), Array(5).fill("taobao"))
    await shot(prefix + "-linked")
    await click(group)
    await until("visibleEditorValues()[0]===readModel()[0]")
    await shot(prefix + "-draft")
    await click(buttons, 1)
    await until("record.saved.length===1&&document.querySelector('.el-message--success')")
    assert.deepEqual(await js("record.saved[0]"), [config, linked])
    await shot(prefix + "-saved")
    await click(buttons, 1)
    assert.equal(await js("record.saved.length"), 1)
    await click(group, 1)
    await ready()
    await click(card + " .el-checkbox input", 6)
    await click(buttons, 1)
    assert.equal(await js("record.saved.length"), 1)
    await until("!readModel()[0].includes('electron_mirror=')")
    const draft = await js("readModel()[0]")
    assert.match(draft, /^audit=false$/m)
    await click(buttons, 3)
    await until("record.saved.length===2")
    assert.equal(await js("record.saved[1][1]"), draft)
    assert.deepEqual(await js("record.choices[0].filters[0].extensions"), ["conf"])
    await click(group)
    await click(buttons, 2)
    await until("visibleEditorValues()[0]===fixture.imported")
    assert.deepEqual(await js("record.choices[1].properties"), ["openFile","showHiddenFiles"])
    await click(buttons, 1)
    console.log("after import and save", JSON.stringify(await js("record")))
    assert.equal(await js("record.saved.length"), 2)
    await click(tabs, 0)
    await until("!document.querySelector('.module-config')")
    await js("fixture.exists=false")
    await click(tabs, 3)
    await until("visibleEditorValues().length===1")
    assert.deepEqual(await disabled(), [true,true,true,true])
    const missing = await js("visibleEditorValues()[0]")
    assert.equal(missing, lang === "en" ? "No config file found, please reselect the version" : "未找到配置文件, 请重新选择版本")
    await until("!document.querySelector('.el-message')")
    await shot(prefix + "-missing")
    await click(group, 1)
    await wait(150)
    assert.equal((await values()).length, 0)
    assert.deepEqual(await disabled(), [true,true,true,true])
    await shot(prefix + "-missing-common")
    // 1ef3d3ee fixes an empty, existing file. Reopen without changing
    // persisted mode. All cards should return, with no enabled directive.
    await click(tabs, 0)
    await until("!document.querySelector('.module-config')")
    await js("fixture.exists=true;fixture.raw=''")
    await click(tabs, 3)
    await ready()
    assert.deepEqual(await disabled(), [false,false,false,false])
    assert.deepEqual((await values()).filter(v => v[1]), [])
    await shot(prefix + "-empty-common")
    await click(card + " .el-checkbox input", 1)
    await until("readModel()[0]==='disturl=npm'")
    await click(card + ":nth-child(2) .el-select__wrapper")
    await until("[...document.querySelectorAll('.el-select-dropdown__item')].some(e=>e.offsetWidth)")
    await js("[...document.querySelectorAll('.el-select-dropdown__item')].find(e=>e.offsetWidth&&e.innerText==='huawei').click()")
    await until("readModel()[0]==='disturl=https://repo.huaweicloud.com/repository/npm/-/binary/node/'")
    console.log("empty file edit", await js("readModel()[0]"))
    await click(group)
    assert.equal(await js("record.saved.length"), 2)
    console.log("PASS", lang, missing, JSON.stringify(await js("record")))
  }
}
