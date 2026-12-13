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
    w.setContentSize(width, 800)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    await w.loadFile(path.join(root, "capture-build/index.html"), { query: { module: "composer", lang, theme } })
    const ok = ".dialog-footer button:last-child"
    const cancel = ".dialog-footer button:first-child"
    const directory = ".path-choose .icon-block"
    const terminal = ".el-dialog,.el-dialog__body,.xterm,.dialog-footer button"
    const closed = () => until("!document.querySelector('.el-dialog')")
    const pickVersion = async (index, option, state) => {
      await js("document.querySelectorAll('.el-select__wrapper')[" + index + "].click()")
      await until("Array.from(document.querySelectorAll('.el-select-dropdown__item')).some(e=>e.offsetWidth)")
      await wait(260)
      const values = await labels(".el-select-dropdown__item")
      if (state) await shot(state, ".el-select__wrapper,.el-select-dropdown__item")
      await js("[...document.querySelectorAll('.el-select-dropdown__item')].filter(e=>e.offsetWidth)[" + option + "].click()")
      await wait(320)
      return values
    }
    const search = async value => {
      await js(`(() => {
        const field=document.querySelector('.el-autocomplete input')
        field.focus()
        field.value=${JSON.stringify(value)}
        field.dispatchEvent(new Event("input",{bubbles:true}))
      })()`)
      await wait(490)
    }
    const cards = ".el-card .grid>div"
    const fields = ".el-dialog,.el-dialog__header,.path-choose,.park,.el-select,.dialog-footer button"
    for (const [id, name, tab, count, query, choices, selected, version, binary, link] of [
      ["node","NodeJS",4,13,"v",["Vue","VitePress","Svelte"],"VitePress","24.14.0","node","https://vitepress.dev/"],
      ["python","Python",3,13,"uv",["uv (Modern Manager)"],"Flask","3.13.3","python3","https://flask.palletsprojects.com/"],
      ["golang","Go",3,10,"Gin 1",["Gin"],"Go (Standard)","1.24.1","go","https://golang.org/"],
    ]) {
      const prefix = lang + "-" + id + "-create"
      await js("visitModule(" + JSON.stringify(id) + ")")
      await until("tabs." + id + "===0 && !!document.querySelector('.el-radio-button')")
      await js("document.querySelectorAll('.el-radio-button')[" + tab + "].click()")
      await until("document.querySelectorAll('.el-card .grid>div').length===" + count)
      assert.equal(await js("tabs." + id), tab)
      if (id === "golang") assert.equal((await labels(".el-radio-button")).at(-1), "GVM")
      await shot(prefix, ".el-radio-button,.el-card,.el-autocomplete,.el-collapse-item__header,.grid>div")
      await search(query)
      const shown = await labels(cards)
      assert.deepEqual(shown, choices.toSorted())
      assert.deepEqual(await labels(".el-autocomplete-suggestion li"), choices)
      await shot(prefix + "-search", ".el-autocomplete input,.el-autocomplete-suggestion li,.el-collapse-item__header,.grid>div")
      await search(selected)
      await click(".el-autocomplete-suggestion li")
      await wait(340)
      assert.deepEqual(await labels(cards), [selected])
      const [x, y] = await js(`(() => {
        const r = document.querySelector('.grid>div').getBoundingClientRect()
        return [Math.round(r.x+20), Math.round(r.y+20)]
      })()`)
      w.webContents.sendInputEvent({ type: "mouseMove", x, y })
      await until("document.querySelector('.grid button')?.offsetWidth")
      await click(".grid button")
      assert.equal(await js("probe.visits.at(-1)"), link)
      assert.equal(await js("!!document.querySelector('.el-dialog')"), false)
      w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
      await click(cards)
      await until("document.querySelector('.el-dialog')?.offsetWidth")
      const form = "projects.form." + name
      assert.equal(await js(form+".version"), "*")
      const location = "/private/tmp/flyenv-language/" + id + "-" + version + "/bin"
      assert.equal(await js(form + (id === "node" ? ".node" : ".bin")), location + "/" + binary)
      assert.equal(await js("document.querySelector('.dialog-footer button:last-child').disabled"), true)
      await shot(prefix + "-form", fields)
      await click(directory)
      assert.deepEqual(await js("probe.options.properties"), ["openDirectory","createDirectory","showHiddenFiles"])
      assert.equal(await js("document.querySelector('.dialog-footer button:last-child').disabled"), false)
      const runtime = await pickVersion(0, 1, prefix + "-runtime")
      assert.equal(runtime.length, 3)
      assert.equal(runtime[1], version + "-" + location + "/" + binary)
      assert.deepEqual(await pickVersion(1, 0), ["latest"])
      const launched = await js("probe.commands.length")
      await click(ok)
      await until("probe.commands.length===" + (launched+1))
      const command = await js("probe.commands.at(-1)")
      assert.deepEqual(command.slice(2), [true, false])
      const env = ['export https_proxy="http://127.0.0.1:3128"', 'export PATH="' + location + ':$PATH"']
      if (id === "node") env.push('export npm_config_prefix="' + location + '"',
                                 'export npm_config_cache="/private/tmp/flyenv-language/home/.npm"')
      env.push('cd "/private/tmp/flyenv-language/New Site"')
      assert.deepEqual(command[1].slice(0,env.length), env)
      await shot(prefix + "-running", terminal)
      await click(".el-dialog__headerbtn")
      await closed()
      assert.equal(await js(form + ".running"), true)
      await click(cards)
      await until("document.querySelector('.xterm')?.offsetWidth")
      assert.equal(await js("probe.commands.length"), launched+1)
      await js("finish()")
      await until(form + ".created && document.querySelectorAll('.dialog-footer button').length===1")
      await shot(prefix + "-created", terminal)
      await click(ok)
      await closed()
      assert.equal(await js("probe.opened.at(-1)"), "/private/tmp/flyenv-language/New Site")
      assert.equal(await js(form + ".running"), false)
      assert.equal(await js(form + ".dir"), "/private/tmp/flyenv-language/New Site")
    }

    assert.deepEqual(await js("probe.scans"), ["python","golang"])
    await js("openHostPicker()")
    await until("document.querySelector('.el-dialog .el-autocomplete')?.offsetWidth")
    assert.equal(await js("projects.tab"), "PHP")
    assert.deepEqual(await labels(".el-dialog .el-radio-button"), ["PHP","NodeJS","Python","Go"])
    const hostCards = ".el-dialog .grid>div"
    for (const [index, id, name] of [[1,"node","VitePress"],[2,"python","Flask"],[3,"golang","Go (Standard)"]]) {
      await js("document.querySelectorAll('.el-dialog .el-radio-button')[" + index + "].click()")
      await until("document.querySelector('.el-dialog .grid>div')?.innerText.trim()===" + JSON.stringify(name))
      assert.deepEqual(await labels(hostCards), [name])
      const prefix = lang + "-" + id + "-create-host"
      await shot(prefix, ".el-dialog,.el-dialog__header,.el-dialog .el-radio-button,.el-dialog .el-autocomplete,.el-dialog .grid>div")
      if (index === 1) {
        await click(hostCards)
        await until("document.querySelector('.dialog-footer button')?.offsetWidth")
        assert.equal(await js("document.querySelector('.path-choose input').value"), "/private/tmp/flyenv-language/New Site")
        await pickVersion(0, 0)
        await click(ok)
        await until("probe.commands.length===4")
        assert.equal(await js("probe.commands.at(-1)[1].some(s=>s.includes('npm_config') || s.includes('export PATH'))"), false)
        await click(cancel)
        await until("probe.closed.includes('NodePty:stop') && !!document.querySelector('.path-choose')")
        assert.equal(await js("document.querySelectorAll('.el-dialog').length"), 2)
        await click(cancel)
        await until("document.querySelectorAll('.el-dialog').length===1")
      }
      if (index === 3) {
        await click(hostCards)
        await until("document.querySelector('.dialog-footer button')?.offsetWidth")
        await click(ok)
        await until("probe.commands.length===5")
        await js("finish()")
        await until("projects.form.Go.created")
        await click(ok)
        await until("document.querySelectorAll('.el-dialog').length===1")
        assert.equal(await js("probe.opened.length"), 4)
        assert.deepEqual(await js("probe.handoffs"), [])
      }
    }
    await click(".el-dialog__headerbtn")
    await closed()
    await js("openHostPicker()")
    await until("document.querySelector('.el-dialog .el-autocomplete')?.offsetWidth")
    assert.equal(await js("projects.tab"), "Go")
    console.log(lang + "-language-create-commands", JSON.stringify(await js("probe")))
  }
}
