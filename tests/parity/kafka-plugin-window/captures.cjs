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
    ".el-select", ".el-input", ".el-input-number", ".el-empty", ".el-message", ".el-message-box", ".el-loading-mask", ".el-select-dropdown__item", ".el-table__row", ".el-table-v2__row",
    ".el-dialog", ".el-form-item", ".el-form-item__label", ".monaco-editor", ".tool", "button",
  ].join()
  const states = []
  async function shot(state, delay = 405) {
    await wait(delay)
    const name = "original-" + [lang, width, theme, "kafka-plugin", state].join("-")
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
  const model = text => until("models().some(s=>s.includes(" + JSON.stringify(text) + "))")
  const rows = ".el-table__row"
  const menu = ".el-select-dropdown__item"
  const toolbar = ".module-config .el-card__header button"
  const closeNotice = async type => {
    await count(".el-message--" + type)
    await click(".el-message__closeBtn")
    await count(".el-message", 0)
  }
  await count(tabs, 5)
  await count(rows)
  await until("probe.writes.length === 1")
  const selected = () => js("Object.values(probe.writes.at(-1))[0]?.javaMajor")
  assert.equal(await selected(), 21)
  await shot("service-stopped")
  await click(".el-select__wrapper")
  await count(menu, 2)
  assert.deepEqual(await js(visible(menu)+".map(e=>e.innerText)"), ["Java 21 · /fixture/jdk-21.0.4", "Java 17 · /fixture/jdk-17.0.9"])
  await shot("java-menu")
  await click(menu, 1)
  await until("probe.writes.length === 2")
  assert.equal(await selected(), 17)
  await shot("java-selected")
  await js("probe.status(true)")
  await count(".el-select__wrapper.is-disabled")
  await shot("service-running")
  await js("probe.status(false, true)")
  await count(".el-select__wrapper.is-disabled")
  await shot("service-busy")
  await js("probe.status(false); probe.available(false)")
  await count(".el-select", 0)
  await shot("java-missing")
  await js("probe.available(true)")
  await click(tabs, 1)
  await count(".el-table-v2__row", 2)
  await count(".version-manager .el-radio-button")
  await shot("version-static")
  await js("probe.selectVersion(false)")
  await click(tabs, 2)
  await count(".el-empty")
  await count(toolbar + ":disabled", 2)
  await shot("topics-no-version")
  await js("probe.available(false)")
  // An existing binding survives a missing Java installation. Simulate a
  // fresh Kafka row by clearing that binding via the original manager.
  await wait(100)
  await js("probe.unbind()")
  await js("probe.selectVersion(true)")
  await count(".el-empty")
  await count(toolbar + ":disabled", 2)
  await shot("topics-no-java")
  await js("probe.topics = []; probe.available(true)")
  await count(".el-table__empty-text")
  await shot("topics-empty")
  await js("probe.defer=true;probe.topics=['billing.events','events-archive','orders']")
  await click(toolbar)
  await count(".el-loading-mask")
  await shot("topics-loading")
  await js("probe.release()")
  await count(rows, 3)
  await shot("topics-list")
  await click(toolbar, 1)
  await count(".el-dialog")
  await shot("topic-create")
  await click(".el-dialog__footer button",1)
  await count(".el-message--error")
  await shot("topic-required")
  await closeNotice("error")
  await input('.el-dialog input[placeholder="my-topic"]', "  order-items  ")
  await input(".el-input-number input", "2")
  await js("document.activeElement.dispatchEvent(new Event('change',{bubbles:true}));document.activeElement.blur()")
  await shot("topic-filled")
  await click(".el-dialog__footer button", 1)
  await closeNotice("success")
  await count(rows, 4)
  assert.deepEqual(await js("probe.requests.find(r=>r.method==='createTopic').args"), ["order-items",2])
  await shot("topic-created")
  await click(rows + " button",0)
  await count(".el-message-box")
  await shot("topic-delete")
  await click(".el-message-box__btns button",0)
  await count(".el-message-box",0)
  assert.equal(await js("probe.requests.some(r=>r.method==='deleteTopic')"),false)
  await click(rows + " button",0)
  await click(".el-message-box__btns button",1)
  await count(".el-message--success")
  await shot("topic-deleted-stale")
  await closeNotice("success")
  await count(rows, 4)
  assert.equal(await js("probe.topics.length"),3)
  assert.equal(await js("probe.requests.at(-1).method"),"deleteTopic")
  await click(toolbar)
  await count(rows, 3)
  await shot("topic-deleted-refreshed")
  assert.deepEqual(await js("probe.topics"),["events-archive","orders","order-items"])
  await js("probe.unavailable=true")
  await click(toolbar)
  await count(".el-message--error")
  await count(rows, 3)
  await shot("topics-unavailable")
  await closeNotice("error")
  await js("probe.unavailable=false")
  await click(tabs,3)
  await model("node.id=1")
  await count(".module-config .monaco-editor")
  await shot("config-source", 770)
  const properties = await js("models()[0]")
  for (const [state,file,text] of [
    ["log-service","logs/server.log","Kafka Server started"],
    ["log-start-error","kafka-4.0.0-start-error.log","Address already in use"],
    ["log-start-out","kafka-4.0.0-start-out.log","KRaft controller starting"],
  ]) {
    await click(tabs,4)
    await model(text)
    await shot(state)
    await click(tabs,0)
    await until("probe.watchers.length===probe.closed.length")
    await js("probe.drop("+JSON.stringify(file)+")")
  }
  await click(tabs,4)
  await count(".tool button:disabled", 3)
  await model(lang==="en" ? "No Logs" : "当前无日志")
  await shot("log-empty")
  await click(tabs,0)
  assert.deepEqual(await js("probe.errors"), [])
  const result = await js("JSON.parse(JSON.stringify(probe))")
  fs.appendFileSync(path.join(shots,"receipts.jsonl"),JSON.stringify({lang,theme,width,states,properties,...result})+"\n")
}
