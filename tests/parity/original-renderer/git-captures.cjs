const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const click = selector => js("document.querySelector(" + JSON.stringify(selector) + ").click()")
  const read = selector => js("document.querySelector(" + JSON.stringify(selector) + ")?.innerText.trim()")
  const footer = ".el-card__footer button"
  const refresh = ".el-card__header button"
  const install = ".el-card__body button.el-button--primary"
  const missing = "!!document.querySelector('pre.app-html-block a')"
  const status = "document.querySelectorAll('.el-table__row').length===4"
  const shot = async name => {
    await wait(400)
    const measurement = await js(`[...document.querySelectorAll("aside,aside .title,.el-radio-group,.el-radio-button,.el-card,.el-card__header,.el-card__body,.el-card__footer,.el-card__footer button,pre,.el-form-item__label,.el-form-item__content button,.el-table th,.el-table tr,.el-tag,.xterm")].filter(e=>e.offsetWidth).map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      const s=getComputedStyle(e)
      return [e.classList[0]||e.localName,e.innerText.trim().slice(0,48),x,y,width,height,s.fontSize,s.color]
    })`)
    console.log(name,JSON.stringify(measurement))
    fs.writeFileSync(path.join(root, "original-git-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  const expectedText = (lang, en, zh) => lang === "zh" ? zh : en
  const choices = () => js("[...document.querySelectorAll('.el-form .el-radio-button')].map(x=>[x.innerText.trim(),x.classList.contains('is-disabled'),x.classList.contains('is-active')])")
  const choose = index => click(".el-form .el-radio-button:nth-child(" + index + ") input")
  const gitOps = () => js("gitFixture.ops.filter(x=>x[0]==='app-fork:git').map(x=>x[1])")
  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    const load = async extra => {
      w.setContentSize(width, 800)
      await w.loadFile(path.join(root, "capture-build/index.html"), { query: { lang, theme, elementPlusLocale:"flyenv", ...extra } })
      assert.deepEqual(await js("[innerWidth,innerHeight]"), [width,800])
      await until("!!document.querySelector('.el-card__header button')")
      assert.equal(await read(".soft-index-panel > .el-radio-group"), "Git")
      assert.equal(await read(".el-card__header"), "Git Environment")
      assert.equal(await js("document.querySelector('aside').getBoundingClientRect().width"), width < 960 ? 45 : 280)
      assert.equal(await js("!!document.querySelector('aside .title').offsetWidth"), width >= 960)

      assert.equal(await js("!!document.querySelector('aside li.active')"), true)
    }
    await load({ available: "true", hold: "installed" })
    await until("!!document.querySelector('.el-loading-mask')")
    assert.deepEqual(await gitOps(), ["checkInstalled"])
    assert.equal(await js("document.querySelector('.el-card__header button').disabled"), false)
    await shot(lang + "-initial")
    await js("gitFixture.hold='diagnostics'; gitFixture.ready()")
    await until("document.querySelector('.el-card__header button:disabled .fa-spin')")
    assert.deepEqual(await gitOps(), ["checkInstalled", "check"])
    await shot(lang + "-checking")
    await js("gitFixture.hold=''; gitFixture.ready()")
    await until(status)
    assert.deepEqual(await js("[...document.querySelectorAll('thead th')].map(x=>x.innerText.trim())"), ["Item","Status","Command / Path","Result"])
    assert.deepEqual(await js("[...document.querySelectorAll('.el-table__row')].map(x=>[x.cells[0].innerText.trim(),x.cells[1].innerText.trim()])"),
      [["Git Version","OK"],["Git Path","OK"],["SSH","OK"],["Git LFS","Missing"]])
    await shot(lang + "-status")
    await js("gitFixture.diagnosticsFailure=true")
    await click(refresh)
    await until("gitFixture.errors.length===1")
    assert.deepEqual(await gitOps(), ["checkInstalled", "check", "checkInstalled", "check"])
    assert.equal(await js(status), true)
    await js("gitFixture.available=false")
    await click(refresh)
    await until(missing)
    assert.deepEqual(await gitOps(), ["checkInstalled", "check", "checkInstalled", "check", "checkInstalled"])
    assert.equal(await read("pre"), expectedText(lang,"Install Git","安装Git"))
    assert.equal(await read(".el-form-item__label"), expectedText(lang,"Installation","安装方式"))
    assert.equal(await read(install), expectedText(lang,"Install","安装"))
    assert.equal(await js("document.querySelector('pre a').getAttribute('onclick')"), "openUrl('https://git-scm.com')")
    assert.deepEqual(await choices(),[[expectedText(lang,"Official","官方"),false,true],["Homebrew",false,false],["Macports",false,false]])
    await shot(lang + "-missing")
    await click(install)
    await until("gitFixture.commands.length===1")
    assert.deepEqual(await js("gitFixture.commands.map(({lines,oneFile,reportExitCode})=>({lines,oneFile,reportExitCode}))"),
      [{lines:["(brew install git || xcode-select --install)"],oneFile:false,reportExitCode:false}])
    assert.equal(await read(footer), expectedText(lang,"Cancel","取消"))
    assert.equal(await js("document.querySelector('.el-card__header button').disabled"), true)
    await shot(lang + "-terminal")
    await js("showGit(false)")
    await until("!document.querySelector('.xterm')")
    await js("showGit(true)")
    await until("!!document.querySelector('.xterm')")
    assert.equal(await js("gitFixture.commands.length"), 1)
    assert.equal(await js("gitFixture.ops.filter(x=>x[0]==='NodePty:init').length"), 1)
    await js("gitFixture.available=true; gitFixture.finish()")
    await until("document.querySelector('.el-card__footer button.el-button--primary')?.offsetWidth")
    assert.equal(await read(footer), expectedText(lang,"OK","确定"))
    await shot(lang + "-completed")
    await click(footer)
    await until(status)
    assert.equal(await js("document.querySelectorAll('.el-card__footer').length"), 0)
    await load({managers:"missing"})
    await until(missing)
    assert.deepEqual(await choices(),[[expectedText(lang,"Official","官方"),false,true],["Homebrew",true,false],["Macports",true,false]])
    await shot(lang + "-manager-unavailable")
    await load({proxy:"fixture"})
    await until(missing)
    const initialChecks = await gitOps()
    for (const [index, command] of [[2,"brew install git"], [3,"sudo port install git"]]) {
      await choose(index)
      await click(install)
      await until("gitFixture.commands.length===" + (index - 1))
      const actual = await js("gitFixture.commands.at(-1).lines")
      assert.deepEqual(actual, ['export https_proxy="http://example.invalid:8888"',command])
      if (index === 2) {
        await js("gitFixture.finish()")
        await until("!!document.querySelector('.el-card__footer .el-button--primary')")
        await click(footer)
        await until(missing)
      } else {
        await click(footer)
        await until("gitFixture.stops.length===1")
        await until(missing)
      }
    }
    console.log(lang, "isolated flow", JSON.stringify({ initialChecks, events: await gitOps(), state: await js(
      "({commands:gitFixture.commands,stops:gitFixture.stops})") }))
  }
}
