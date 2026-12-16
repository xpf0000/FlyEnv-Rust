const fs = require("node:fs")
const path = require("node:path")
const assert = require("node:assert/strict")

module.exports = async ({ w, js, until, wait, shots, width, lang, theme }) => {
  await capture("frpc")
  await w.loadFile(path.join(__dirname, "capture-build/index.html"), {
    query: { lang, theme, module: "frps" },
  })
  await capture("frps")

  async function capture(flag) {
    const client = flag === "frpc"
    const visible = (s) =>
      "Array.from(document.querySelectorAll(" +
      JSON.stringify(s) +
      ")).filter(el=>el.getClientRects().length && getComputedStyle(el).visibility!=='hidden')"
    const count = (s, n = 1) => until(visible(s) + ".length===" + n)
    const click = async (s, index = 0) => {
      await until(visible(s) + ".length>" + index)
      await js(visible(s) + "[" + index + "].click()")
      await wait(90)
    }
    const input = async (s, value) => {
      await js(
        "(()=>{const e=document.querySelector(" +
          JSON.stringify(s) +
          ");e.focus();e.value=" +
          JSON.stringify(value) +
          ";e.dispatchEvent(new Event('input',{bubbles:true}))})()",
      )
    }
    const boxSelector = [
      "#container",
      ".aside",
      ".aside li",
      ".main-right-panel",
      ".main-block",
      ".module-config",
      ".el-radio-button",
      ".card-header",
      ".el-card",
      ".el-card__header",
      ".el-card__body",
      ".el-card__footer",
      ".el-alert",
      ".el-select",
      ".el-input",
      ".el-input-number",
      ".el-empty",
      ".el-message",
      ".el-message-box",
      ".el-loading-mask",
      ".el-select-dropdown__item",
      ".el-table__row",
      ".el-table-v2__row",
      ".el-drawer",
      ".frpc-toolbar",
      ".frpc-note",
      ".host-edit .nav",
      ".host-edit .input",
      ".host-edit textarea",
      ".path-choose",
      ".el-table th",
      ".el-form-item",
      ".el-form-item__label",
      ".monaco-editor",
      ".tool",
      "button",
    ].join()
    const states = []
    async function shot(state, delay = 405) {
      await wait(delay)
      const name = "original-" + [lang, width, theme, flag, state].join("-")
      const boxes = await js(
        visible(boxSelector) +
          ".map(e=>{const {x,y,width,height}=e.getBoundingClientRect(),s=getComputedStyle(e);return {name:(e.id.startsWith('el-id-')?'':e.id)||e.className||e.localName,text:e.matches('button,.el-message,.el-empty,.el-message-box,.el-select-dropdown__item,.el-radio-button,.el-card__header,.el-alert,.el-select,.el-table__row,.el-table-v2__row')?e.innerText.trim().slice(0,80):undefined,x,y,width,height,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,disabled:e.disabled||undefined,selected:e.getAttribute('aria-pressed')??undefined}})",
      )
      const viewport = await js("[innerWidth,innerHeight,devicePixelRatio]")
      assert.deepEqual(viewport.slice(0, 2), [width, 800])
      assert.deepEqual(await js("probe.errors"), [])
      const image = await w.webContents.capturePage()
      const png = image.resize({ width, quality: "best" }).toPNG()
      assert.equal(png.readUInt32BE(16), width)
      assert.equal(png.readUInt32BE(20), 800)
      fs.appendFileSync(
        path.join(shots, "layout.jsonl"),
        JSON.stringify({ name, lang, theme, viewport, boxes }) + "\n",
      )
      fs.writeFileSync(path.join(shots, name + ".png"), png)
      states.push(state)
      console.log(lang, state)
    }
    const tabs = ".soft-index-panel > .el-radio-group .el-radio-button"
    const model = (text) => until("models().some(s=>s.includes(" + JSON.stringify(text) + "))")
    const rows = ".el-table__row"
    const menu = ".el-select-dropdown__item"
    const dashboard = ".card-header .left button.button"
    const add = ".frpc-toolbar button"
    const submit = ".host-edit .nav button"
    const dismiss = ".host-edit .nav .left"
    const field = ".host-edit input.input"
    const buttons = rows + " button"
    const confirm = ".el-message-box__btns button"
    const clear = () => count(".el-message", 0)
    const read = (s) => js("document.querySelector(" + JSON.stringify(s) + ").value")
    const tab = (index) => click(tabs, index)
    await count(tabs, client ? 6 : 4)
    await count(rows)
    await count(dashboard, 0)
    await shot("service-stopped")
    await js("probe.status(true)")
    await count(dashboard, client ? 0 : 1)
    await shot("service-running")
    if (!client) {
      await js("probe.defer=true")
      await click(dashboard)
      await count(dashboard + ".is-loading")
      await shot("dashboard-opening")
      await js("probe.release()")
      await until("probe.requests.at(-1).method==='shell'")
      await js("probe.dashboard=''")
      await click(dashboard)
      await count(".el-message--info")
      await shot("dashboard-disabled")
      await clear()
    }
    await js("probe.status(true,true)")
    await count(dashboard, 0)
    await shot("service-busy")
    await js("probe.status(false)")
    await tab(1)
    await count(".el-table-v2__row", 2)
    await count(".version-manager .el-radio-button")
    await shot("version-static")
    if (client) {
      await js("probe.defer=true;probe.empty=true")
      await tab(2)
      await count(".el-loading-mask")
      await count(add + ":disabled")
      await shot("proxies-loading")
      await js("probe.release()")
      await count(".el-table__empty-text")
      await count(add + ":enabled")
      await shot("proxies-empty")
      await tab(0)
      await js("probe.empty=false")
      await tab(2)
      await count(rows, 3)
      assert.deepEqual(await js(visible(buttons) + ".map(e=>e.disabled)"), [
        false,
        false,
        false,
        false,
        true,
        false,
      ])
      await shot("proxies-list")
      await click(buttons, 2)
      await count(".path-choose", 2)
      await click(".path-choose .icon-block")
      await click(".path-choose .icon-block", 1)
      assert.equal(await read(".path-choose input"), "/fixture/docs.crt")
      await shot("proxy-edit-https")
      await click(dismiss)
      await count(".el-drawer", 0)
      await click(add)
      await count(".el-drawer")
      await shot("proxy-add")
      await click(submit)
      await count(".el-message--error")
      await shot("proxy-required")
      await clear()
      await input(field, "  demo  ")
      for (const [i, type] of [
        [1, "udp"],
        [2, "http"],
        [3, "https"],
        [4, "tcpmux"],
      ]) {
        await click(".host-edit .el-select__wrapper")
        await count(menu, 5)
        if (i === 1) await shot("proxy-types")
        await click(menu, i)
        await count(".host-edit textarea", i === 1 ? 0 : 1)
        if (i === 2) await input(".host-edit textarea", " demo.example.test\n\n api.example.test ")
        await shot("proxy-" + type)
      }
      await js("probe.status(true)")
      await click(submit)
      await count(".el-message--warning")
      await count(rows, 4)
      await shot("proxy-restart-failed")
      assert.equal(await js("probe.restarts"), 1)
      await clear()
      await js("probe.status(false)")
      await click(buttons, 7)
      await count(".el-message-box")
      await shot("proxy-delete")
      await click(confirm)
      await count(".el-message-box", 0)
      await count(rows, 4)
      await click(buttons, 7)
      await click(confirm, 1)
      await count(rows, 3)
      await clear()
      await js("probe.defer=true")
      await tab(3)
      await count(".el-loading-mask")
      await shot("profiles-loading")
      await js("probe.release()")
      await count(rows, 2)
      await shot("profiles-list")
      await input(".frpc-note", "  Local  ")
      await shot("profile-note")
      await js("document.querySelector('.frpc-note').dispatchEvent(new FocusEvent('blur'))")
      await until("probe.requests.some(r=>r.method==='setConfigNote')")
      await click(add)
      await count(".el-drawer")
      await shot("profile-add")
      await input(field, "  staging  ")
      await input(field + ".mt-3", "  QA  ")
      await shot("profile-filled")
      await click(submit)
      await count(rows, 3)
      await clear()
      await click(buttons, 8)
      await count(".el-message-box")
      await shot("profile-delete")
      await click(confirm, 1)
      await count(rows, 2)
      await clear()
      await click(buttons, 4)
      await model("# Office")
      await shot("config-office", 700)
      await tab(0)
    }
    const config = client ? 4 : 2
    await js("probe.fail=true")
    await tab(config)
    await count(".el-alert")
    await shot("config-error")
    await tab(0)
    await clear()
    await js("probe.fail=false")
    await tab(config)
    await model(client ? "serverPort = 7000" : "bindPort = 7000")
    await count(".module-config .monaco-editor")
    await shot("config-source", 700)
    const source = await js("models()[0]")
    assert.ok(!source.includes("# Office"))
    await tab(config + 1)
    await model(flag + " started")
    await shot("log-service")
    await tab(0)
    await until("probe.watchers.length===probe.closed.length")
    await js("probe.dropLog()")
    await tab(config + 1)
    await count(".tool button:disabled", 3)
    await model(lang === "en" ? "No Logs" : "当前无日志")
    await shot("log-empty")
    await tab(0)
    assert.deepEqual(await js("probe.errors"), [])
    const result = await js("JSON.parse(JSON.stringify(probe))")
    assert.deepEqual(
      result.detached,
      result.requests.map((r, i) => r.method + "-" + i),
    )
    fs.appendFileSync(
      path.join(shots, "receipts.jsonl"),
      JSON.stringify({ lang, theme, width, flag, states, source, ...result }) + "\n",
    )
  }
}
