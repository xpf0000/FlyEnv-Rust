const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const click = (selector) => js("document.querySelector(" + JSON.stringify(selector) + ").click()")
  const labels = (selector) =>
    js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())")
  const shot = async (name, selector) => {
    await wait(450)
    const boxes =
      await js(`[...document.querySelectorAll(${JSON.stringify(selector)})].filter(e=>e.offsetWidth).map(e=>{
        const {x,y,width,height}=e.getBoundingClientRect()
        const s=getComputedStyle(e)
        return [e.classList[0]||e.localName,e.innerText.trim().slice(0,52),x,y,width,height,s.fontSize,s.color]
      })`)
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(
      path.join(root, "original-" + name + ".png"),
      (await w.webContents.capturePage()).toPNG(),
    )
  }

  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    const prefix = lang + "-php-create"
    w.setContentSize(width, 800)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    await w.loadFile(path.join(root, "capture-build/index.html"), {
      query: { module: "composer", lang, theme },
    })
    await until("document.querySelectorAll('.el-radio-button').length===5")
    await click(".el-radio-button:last-child")
    await until("document.querySelectorAll('.el-collapse-item').length===6")
    assert.equal(await js("tabs.php"), 4)
    await shot(prefix, ".el-radio-button,.el-card,.el-autocomplete,.el-collapse-item__header,.grid>div")
    const frameworks = ["CakePHP","ClassicPress","CodeIgniter","Contao","Laravel","Slim","Symfony","ThinkPHP","WordPress","Yii2"]
    assert.deepEqual(await labels(".grid>div"), frameworks)
    const open = async name => {
      await js("[...document.querySelectorAll('.grid>div')].find(e => e.innerText.trim()===" + JSON.stringify(name) + ").click()")
      await until("document.querySelector('.el-dialog')?.offsetWidth")
      await wait(330)
    }
    const search = async value => {
      await js(`(() => {
        const field=document.querySelector('.el-autocomplete input')
        field.focus()
        field.value=${JSON.stringify(value)}
        field.dispatchEvent(new Event("input",{bubbles:true}))
      })()`)
      await wait(420)
    }
    const choose = async (index, option, count, state) => {
      await js("document.querySelectorAll('.el-select__wrapper')[" + index + "].click()")
      await until("Array.from(document.querySelectorAll('.el-select-dropdown__item')).some(e=>e.offsetWidth)")
      await wait(240)
      const values = await labels(".el-select-dropdown__item")
      assert.equal(values.length, count, values.join(","))
      if (state) await shot(prefix + "-" + state, ".el-select__wrapper,.el-select-dropdown__item")
      await js("[...document.querySelectorAll('.el-select-dropdown__item')].filter(e=>e.offsetWidth)[" + option + "].click()")
      await wait(330)
      return values
    }
    const ok = ".dialog-footer button:last-child"
    const cancel = ".dialog-footer button:first-child"
    const directory = ".path-choose .icon-block"
    const terminal = ".el-dialog,.el-dialog__body,.xterm,.dialog-footer button,.el-message"
    const closed = () => until("!document.querySelector('.el-dialog')")
    const [x, y] = await js(`(() => {
      const r = document.querySelector('.grid>div').getBoundingClientRect()
      return [Math.round(r.x+20), Math.round(r.y+20)]
    })()`)
    w.webContents.sendInputEvent({ type: "mouseMove", x, y })
    await until("document.querySelector('.grid button')?.offsetWidth")
    await click(".grid button")
    assert.equal(await js("window.link"), "https://packagist.org/packages/cakephp/app")
    assert.equal(await js("!!document.querySelector('.el-dialog')"), false)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    await click(".el-collapse-item__header")
    await wait(390)
    assert.deepEqual(await labels(".grid>div"), frameworks.slice(4))
    await click(".el-collapse-item__header")
    await wait(390)
    await search("pHp")
    assert.deepEqual(await labels(".grid>div"), ["CakePHP", "ThinkPHP"])
    assert.deepEqual(await labels(".el-autocomplete-suggestion li"), ["ThinkPHP", "CakePHP"])
    await shot(prefix + "-search", ".el-autocomplete input,.el-autocomplete-suggestion li,.grid>div")
    await search("laravel 12")
    assert.deepEqual(await labels(".grid>div"), ["Laravel"])
    await click(".el-autocomplete-suggestion li")
    await wait(350)
    await open("Laravel")
    assert.equal(await js("document.querySelector('.dialog-footer button:last-child').disabled"), true)
    await shot(prefix + "-form", ".el-dialog,.el-dialog__header,.path-choose,.park,.el-select,.dialog-footer button")
    await click(directory)
    assert.deepEqual(await js("probe.options.properties"), ["openDirectory","createDirectory","showHiddenFiles"])
    assert.deepEqual(await js("probe.scans"), ["php","composer"])
    const php = await choose(0, 1, 4, "php")
    assert.deepEqual(php.slice(1), [
      "8.4.23-/private/tmp/flyenv-php/php-8.4.23/bin/php84",
      "8.3.32-/private/tmp/flyenv-php/php-8.3.32/bin/php",
      "8.2.0-/private/tmp/flyenv-php/php-8.2.0/bin/php",
    ])
    await choose(1, 1, 3)
    const versions = await choose(2, 1, 9, "framework")
    assert.equal(versions.at(-1), "laravel 5")
    await click(ok)
    await until("probe.commands.length===1")
    assert.equal(await js("probe.moves.length"), 0)
    await shot(prefix + "-running", terminal)
    await click(".el-dialog__headerbtn")
    await closed()
    await open("Laravel")
    await until("document.querySelector('.xterm')?.offsetWidth")
    assert.equal(await js("probe.commands.length"), 1)
    await js("probe.conflict=true; finish()")
    await until("document.querySelector('.el-message')?.offsetWidth")
    await shot(prefix + "-failed", terminal)
    await click(".el-message__closeBtn")
    await until("!document.querySelector('.el-message')")
    await js("probe.conflict=false")
    await click(ok)
    await until("probe.commands.length===2")
    await js("finish()")
    await until("probe.moves.length===2 && !document.querySelector('.installing')")
    await shot(prefix + "-created", terminal)
    await click(ok)
    await until("!!window.draft")
    assert.equal(await js("draft.root"), "/private/tmp/flyenv-php/New Site/public")
    assert.ok(await js("draft.nginx.rewrite.includes('$is_args$query_string')"))
    await closed()
    await search("WordPress")
    await click(".el-autocomplete-suggestion li")
    await wait(320)
    await open("WordPress")
    await click(directory)
    await choose(2, 1, 4)
    await click(ok)
    await until("probe.commands.length===3")
    await js("finish()")
    await until("!document.querySelector('.installing')")
    const trace = await js("probe")
    assert.deepEqual(trace.commands[0].slice(2), [false, false])
    assert.deepEqual(trace.commands[0][1].slice(0, 2),
      ['export https_proxy="http://127.0.0.1:3128"', 'cd "/private/tmp/flyenv-php/New Site"'])
    assert.deepEqual(trace.commands[0], trace.commands[1])
    assert.deepEqual(trace.moves[0], ["handleProjectDir", "/private/tmp/flyenv-php/New Site", "laravel"])
    assert.equal(trace.commands[0][1].at(-1),
      '"/private/tmp/flyenv-php/php-8.4.23/bin/php84" "/private/tmp/flyenv-php/composer-2.8.7/composer.phar" create-project --prefer-dist "laravel/laravel" "flyenv-create-project" "12.*"')
    assert.deepEqual(trace.commands[2][1].slice(-2), ["composer self-update", "composer update"])
    assert.equal(trace.moves.length, 2)
    const manifest = JSON.parse(trace.writes[0][1])
    assert.equal(manifest.require["johnpbloch/wordpress"], "6.*")
    assert.equal(manifest.config["allow-plugins"]["johnpbloch/wordpress-core-installer"], true)
    const laravel = await js("draft")
    await click(ok)
    await until("window.draft.root.endsWith('/wordpress')")
    const wordpress = await js("draft")
    assert.ok(wordpress.nginx.rewrite.includes("wp-admin"))
    await closed()
    await open("WordPress")
    await click(directory)
    await choose(0, 2, 4)
    await choose(2, 0, 4)
    await click(ok)
    await until("probe.commands.length===4")
    await click(cancel)
    await closed()
    assert.ok(await js("probe.closed.includes('NodePty:stop')"))
    assert.deepEqual(await js("probe.commands[3][1].slice(-2)"), ["composer self-update", "composer update"])
    await search("CodeIgniter")
    await click(".el-autocomplete-suggestion li")
    await wait(320)
    await open("CodeIgniter")
    await click(directory)
    await choose(1, 2, 3)
    await choose(2, 0, 1)
    await click(ok)
    await until("probe.commands.length===5")
    await js("finish()")
    await until("probe.moves.length===3 && !document.querySelector('.installing')")
    await click(ok)
    await until("window.draft.root.endsWith('New Site')")
    const codeIgniter = await js("draft")
    assert.equal(codeIgniter.nginx.rewrite, "")
    assert.ok(await js("probe.commands[4][1].at(-1).startsWith('php ')"))
    await closed()
    await search("WordPress")
    await click(".el-autocomplete-suggestion li")
    await wait(320)
    await js("openHostPicker()")
    await until("document.querySelector('.el-dialog .el-autocomplete')?.offsetWidth")
    assert.deepEqual(await labels(".el-dialog .grid>div"), ["WordPress"])
    await shot(prefix + "-host", ".el-dialog,.el-dialog__header,.el-dialog .el-autocomplete,.el-dialog .grid>div")
    console.log(prefix + "-commands", JSON.stringify({ trace: await js("probe"), laravel, wordpress, codeIgniter }))
  }
}
