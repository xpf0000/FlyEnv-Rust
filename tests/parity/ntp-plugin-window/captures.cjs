const fs = require("node:fs")
const path = require("node:path")
const assert = require("node:assert/strict")

module.exports = async ({ w, js, until, wait, shots, width, lang, theme }) => {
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
    "#container", ".aside", ".aside li", ".main-right-panel", ".main-block", ".module-config", ".el-radio-button",
    ".card-header", ".el-card", ".el-card__header", ".el-card__body", ".el-card__footer", ".el-alert",
    ".el-select", ".el-input", ".el-input-number", ".el-picker-panel", ".el-table__row", ".el-table-v2__row",
    ".el-dialog", ".el-dialog dl", ".el-dialog dd", ".el-dialog p", ".monaco-editor", ".tool", "button",
  ].join()
  const states = []
  async function shot(state, delay = 405) {
    await wait(delay)
    const name = "original-" + [lang, width, theme, "ntp-plugin", state].join("-")
    const boxes = await js(
      visible(boxSelector) +
        ".map(e=>{const {x,y,width,height}=e.getBoundingClientRect(),s=getComputedStyle(e);return {name:(e.id.startsWith('el-id-')?'':e.id)||e.className||e.localName,text:e.matches('button,dd,p,.el-radio-button,.el-card__header,.el-alert,.el-select,.el-table__row,.el-table-v2__row')?e.innerText.trim().slice(0,80):undefined,x,y,width,height,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,disabled:e.disabled||undefined,selected:e.getAttribute('aria-pressed')??undefined}})",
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
  const usage = 'button[aria-label="' + (lang === "en" ? "How to use NTP Server" : "NTP 服务使用方法") + '"]'
  const configTabs = ".module-config .tool .el-radio-button"
  const settings = ".module-config .grid > .el-card"
  const model = text => until("models().some(s=>s.includes(" + JSON.stringify(text) + "))")
  const choose = async (which, option) => {
    await click(settings + " .el-select__wrapper", which)
    await wait(330)
    await click(".el-select-dropdown__item", option)
    await wait(330)
  }
  await count(tabs, 4)
  await count(".el-table__row")
  await count(usage, 0)
  await shot("service-stopped")
  await js("probe.status(true)")
  await count(usage)
  await shot("service-running")
  for (const [state, host, address] of [
    ["usage-ipv4", "0.0.0.0", "127.0.0.1"],
    ["usage-ipv6", "::", "::1"],
    ["usage-unavailable", "", ""],
  ]) {
    await js("probe.host=" + JSON.stringify(host) + ";probe.failUsage=!probe.host")
    await click(usage)
    await count(".el-dialog")
    if (address) {
      await count(".el-dialog dd", 2)
      assert.deepEqual(await js("Array.from(document.querySelectorAll('.el-dialog dd'),e=>e.innerText)"), [address, "12300"])
    } else await count(".el-dialog dd", 0)
    await shot(state)
    if (address) await click(".el-dialog__headerbtn")
    else await js("probe.status(false)")
    await wait(420)
    await count(".el-dialog", 0)
  }
  await count(usage, 0)
  await click(tabs, 1)
  await count(".el-table-v2__row", 2)
  await count(".version-manager .el-radio-button")
  await shot("version-static")
  await js("probe.failInit=true")
  await click(tabs, 2)
  await count(".module-config .el-alert")
  await shot("config-unavailable")
  await js("probe.failInit=false")
  await click(".module-config > button")
  await model("0.0.0.0:12300")
  await count(configTabs, 2)
  // Conf persists its last tab in the isolated Electron partition.
  // A model alone may exist while the common form hides Monaco.
  await click(configTabs, 0)
  await count(".module-config .monaco-editor")
  await shot("config-source", 750)
  await click(configTabs, 1)
  await count(settings, 6)
  await shot("config-real")
  await click(settings + " .el-select__wrapper")
  await count(".el-select-dropdown__item", 3)
  await shot("config-modes")
  await click(".el-select-dropdown__item")
  await wait(420)
  await choose(2, 1)
  await count(settings, 5)
  await shot("config-upstream-off")
  await choose(2, 0)
  await count(settings, 6)
  const port = ".module-config .grid > .el-card:nth-child(3) input"
  await input(port, "0")
  await count(".module-config .el-alert")
  await model("0.0.0.0:12300")
  await shot("config-invalid-port")
  await input(port, "12300")
  await count(".module-config .el-alert", 0)
  await choose(0, 1)
  await count(settings, 5)
  await count(".el-input-number")
  for (const [index, seconds] of [[0, 604800], [2, 31536000], [1, -7200]]) {
    await click(".module-config .grid .el-button-group button", index)
    await model('"offsetSeconds": ' + seconds)
  }
  await shot("config-offset")
  await click(configTabs)
  await shot("config-offset-source")
  const offset = await js("JSON.parse(models()[0])")
  assert.deepEqual(offset.clock, { mode: "offset", offsetSeconds: -7200 })
  const frozen = { ...offset, clock: { mode: "frozen", frozenTime: "2030-02-01T04:00:00.000Z" } }
  await js("draft(" + JSON.stringify(JSON.stringify(frozen, null, 2) + "\n") + ")")
  await click(configTabs, 1)
  await count(".el-date-editor")
  await shot("config-frozen")
  await click(".module-config .grid .el-card__footer button")
  await count(settings, 6)
  assert.deepEqual(await js("JSON.parse(models()[0]).clock"), { mode: "real" })
  await click(configTabs)
  await js("draft('{')")
  await click(configTabs, 1)
  await count(".module-config .el-alert")
  await count(settings, 0)
  await shot("config-invalid-json")
  await click(tabs, 3)
  await model("Client 127.0.0.1")
  await shot("log-service")
  await click(".module-config .el-radio-button", 1)
  await model("address already in use")
  await shot("log-start-error")
  await js("probe.status(false, true)")
  await wait(75)
  await js("probe.status(false)")
  await until("probe.reads.filter(p=>p.endsWith('ntp-start-error.log')).length===2")
  await model("address already in use")
  await wait(680)
  await click(tabs, 0)
  await until("probe.watchers.length===probe.closed.length")
  assert.deepEqual(await js("probe.errors"), [])
  const result = await js("JSON.parse(JSON.stringify(probe))")
  fs.appendFileSync(path.join(shots,"receipts.jsonl"),JSON.stringify({lang,theme,width,states,offset,frozen,...result})+"\n")
}
