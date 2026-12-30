const fs = require("node:fs")
const path = require("node:path")
const assert = require("node:assert/strict")
module.exports = async ({ root, w, js, until, wait }) => {
  const sizes = process.env.FLYENV_CAPTURE_MODE === "full" ?
    [[1200,"en","light"],[800,"zh","dark"],[1480,"zh","light"]] : [[1200,"en","light"]]
  const tabs = ".soft-index-panel > .el-radio-group > .el-radio-button"
  const sources = ".version-manager .el-radio-button"
  const more = ".el-table__row:first-child td:last-child button.status"
  const visibleMenu = ".host-list-poper[aria-hidden=false] .host-list-menu"
  const click = (selector, index = 0) => js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const labels = selector => js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].map(e=>e.innerText.trim())")
  const capture = async name => {
    await wait(340)
    assert.equal(await js("document.querySelectorAll('.aside .top-tool > li').length"), 4, name)
    assert.equal(await js("document.querySelectorAll('.aside .setup-menu > li').length"), 1, name)
    assert.equal(await js("!!document.querySelector('.menu .active .icon-block.run')"), name.endsWith("-running"), name)
    const boxes = await js(`[...document.querySelectorAll(
      ".aside .top-tool,.aside .module-type,.menu .active,.menu .active .icon-block,.menu .active .icon-block svg,.soft-index-panel>.el-radio-group>.el-radio-button,.el-card,.el-card__header,.el-table__row,.el-table-v2__row,th.el-table__cell,.version-manager .el-radio-button,.el-table__empty-text,.el-card__footer,.el-card__footer button,.el-collapse-item__header,.monaco-editor,.card-header .left"
    )].filter(e=>e.offsetWidth||e instanceof SVGElement).map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      return [e.classList[0]||e.localName,e.innerText?.trim().slice(0,55),x,y,width,height]
    })`)
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  for (const [width, lang, theme] of sizes) {
    w.setContentSize(width, width === 800 ? 600 : 800)
    for (const module of ["elasticsearch","meilisearch","typesense","zincsearch"]) {
      const query = { module, lang, theme, elementPlusLocale: "flyenv" }
      const key = [module, width, lang, theme].join("-")
      const load = extra => w.loadFile(path.join(root, "capture-build/index.html"), { query: { ...query, ...extra } })
      await load({})
      await until("document.querySelector('.menu .active .icon-block svg') && document.querySelectorAll('.el-table__row').length===2")
      const names = await labels(tabs)
      assert.equal(names.length, module === "elasticsearch" ? 6 : module === "zincsearch" ? 5 : 4)
      assert.equal((await labels("th.el-table__cell")).length, 7)
      await capture(key + "-service")
      if (width === 1200) {
        const center = await js("document.querySelector(" + JSON.stringify(more) + ").getBoundingClientRect().toJSON()")
        w.webContents.sendInputEvent({ type: "mouseMove", x: Math.floor(center.x + center.width / 2),
          y: Math.floor(center.y + center.height / 2) })
        await until("document.querySelector(" + JSON.stringify(visibleMenu) + ")")
        const items = await labels(visibleMenu + " > li")
        assert.deepEqual(items, ["Add To PATH", "Set Alias"])
        await capture(key + "-menu")
        const panel = await js("document.querySelector(" + JSON.stringify(visibleMenu) + ").getBoundingClientRect().toJSON()")
        const frame = ({ x, y, width, height }) => [x, y, width, height]
        console.log(key, "menu", JSON.stringify({ items, trigger: frame(center), panel: frame(panel) }))
        w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
        await until("!document.querySelector(" + JSON.stringify(visibleMenu) + ")")
      }
      await click(".el-table__row:first-child button.status.start")
      await until("document.querySelector('button.status.running') && document.querySelector('.menu .active .icon-block.run')")
      await capture(key + "-running")
      await click(".el-table__row:first-child button.status.running")
      await until("document.querySelector('.el-table__row:first-child button.status.start') && !document.querySelector('.menu .active .icon-block.run')")
      await click(tabs, 1)
      await until("document.querySelectorAll('.el-table-v2__row').length===2")
      const brew = ["meilisearch","typesense"].includes(module)
      assert.deepEqual(await labels(sources), brew ? ["Static","Homebrew"] : ["Static"])
      await capture(key + "-static")
      if (brew) {
        await click(sources, 1)
        await until("document.querySelector('.version-manager .el-table__row')")
        await capture(key + "-brew")
      }
      for (let i = 2; i < names.length; i++) {
        await click(tabs, i)
        await until("visibleEditorValues().some(t=>t.trim())")
        await capture(key + "-tab" + i)
        if (i === 2 && module === "meilisearch") {
          await click(".el-card__footer .el-radio-button", 1)
          await until("document.querySelectorAll('.el-collapse-item').length===6")
          await capture(key + "-common")
          if (width === 1200) {
            // A pause after a space crosses Config.vue's 500 ms debounce.
            await js(`(() => {
              const card = [...document.querySelectorAll(".el-collapse-item .el-card")]
                .find(e => e.querySelector(".el-card__header")?.innerText.includes("http_payload_size_limit"))
              card.querySelector("input[type=checkbox]").click()
            })()`)
            await until(`[...document.querySelectorAll('.el-collapse-item .el-card')].some(e=>
              e.innerText.includes("http_payload_size_limit") && e.querySelector('input[type=text]:enabled'))`)
            const type = (s, clear) => js(`(() => {
              const input = [...document.querySelectorAll(".el-collapse-item .el-card")]
                .find(e => e.innerText.includes("http_payload_size_limit")).querySelector("input[type=text]")
              input.focus()
              input.value = (${clear} ? '' : input.value) + ${JSON.stringify(s)}
              input.dispatchEvent(new Event('input', {bubbles:true}))
            })()`)
            await type("1", true)
            for (const key of "00 ") await type(key, false)
            await wait(650)
            for (const key of "MB ") await type(key, false)
            await wait(650)
          }

          await click(".el-card__footer .el-radio-button", 0)
          await until("visibleEditorValues().some(t=>t.trim())")
          if (width === 1200) {
            const line = await js('visibleEditorValues().join("\\n").split("\\n").find(s => s.startsWith("http_payload_size_limit"))')
            console.log("Meilisearch typed result", JSON.stringify(line))
            assert.match(line, /^http_payload_size_limit\s*=\s*"100 MB"$/)
          }
        }
      }
      if (width === 1200) {
        await load({ unmatched:"1" })
        const badRow = ".el-table__row:nth-child(2)"
        const path = badRow + " .path.error"
        const tip = ".version-error-tips[aria-hidden=false]"
        await until("document.querySelector(" + JSON.stringify(path) + ")")
        const hover = async target => {
          await wait(360)
          const box = await js("document.querySelector(" + JSON.stringify(target) + ").getBoundingClientRect().toJSON()")
          w.webContents.sendInputEvent({ type: "mouseMove", x: Math.floor(box.x + Math.min(box.width / 2, 12)),
            y: Math.floor(box.y + box.height / 2) })
          return box
        }
        const label = await hover(path)
        const full = ".el-popper.is-dark.el-tooltip[aria-hidden=false]"
        await wait(150)
        const text = (await labels(path))[0]
        assert.ok((await labels(full)).includes(text))
        assert.equal((await labels(tip)).length, 0)
        await wait(700)
        console.log("hover path", JSON.stringify(label), await js("[...document.querySelectorAll('.version-error-tips')].map(e=>[e.className, e.getAttribute('aria-hidden'), e.innerText?.slice(0, 44)])"))
        await until("document.querySelector(" + JSON.stringify(tip) + ")")
        assert.match((await labels(tip))[0], /The version has been installed/)
        const hint = await js("document.querySelector(" + JSON.stringify(tip) + ").getBoundingClientRect().toJSON()")
        const overflow = await js("document.querySelector(" + JSON.stringify(full) + ").getBoundingClientRect().toJSON()")
        assert.ok(overflow.bottom < label.top && hint.top > label.bottom)
        assert.ok(Math.abs((hint.left + hint.right) - (label.left + label.right)) <= 1)
        await capture(key + "-unmatched")
        const trigger = await hover(badRow + " td:last-child button.status")
        await until("document.querySelector(" + JSON.stringify(visibleMenu) + ")")
        assert.deepEqual(await labels(visibleMenu + " > li"), ["Add To PATH", "Set Alias"])
        assert.equal(await js("document.querySelectorAll('" + badRow + " .version-note-cell').length"), 1)
        await capture(key + "-unmatched-menu")
        const panel = await js("document.querySelector(" + JSON.stringify(visibleMenu) + ").getBoundingClientRect().toJSON()")
        console.log(key, "invalid", JSON.stringify({ label, overflow, hint, trigger, panel }))
        w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
      }
      await load({ empty:"1" })
      await until("document.querySelector('.el-table-v2__row')")
      await click(tabs,0)
      await until("document.querySelector('.el-table__empty-text')")
      assert.equal(await js("document.querySelectorAll(" + JSON.stringify(more) + ").length"), 0)
      await capture(key + "-empty")
    }
  }
}
