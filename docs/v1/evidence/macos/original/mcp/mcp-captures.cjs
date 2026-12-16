const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const height = 800
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const live = (theme, lang, flag, empty, rows) =>
    w.loadFile(path.join(root, "capture-build/index.html"), {
      query: {
        module: flag,
        rows: rows ? "1" : "0",
        theme,
        lang,
        elementPlusLocale: "flyenv",
        empty: empty ? "1" : "0",
      },
    })

  const shot = async (name, width, lang, theme) => {
    await wait(355)
    const boxes = await js(`[...document.querySelectorAll(
      '#container,.aside,.aside .icon-block,.aside .icon-block svg,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,.monaco-editor,.minimap,.tool,.el-card__footer button,.el-message,.el-form-item,.el-switch,.el-message-box,.el-message-box__message,.el-input-tag,.el-tag,.el-form-item__label,.el-button,.el-checkbox,pre,.mcp-tool-group-label,.mcp-tool-section h3,.mcp-tool-section .font-mono,.mcp-tool-section p'
    )].filter(e=>e.getBoundingClientRect().width && getComputedStyle(e).visibility!=='hidden').map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect(),s=getComputedStyle(e)
      return {name:e.className.baseVal || e.className || e.localName,text:e.innerText?.trim().slice(0,84),
        x,y,width,height,fontFamily:s.fontFamily,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,
        clientWidth:e.clientWidth,scrollWidth:e.scrollWidth,disabled:e.disabled || undefined}
    })`)
    const viewport = await js("[innerWidth,innerHeight,devicePixelRatio]")
    assert.deepEqual(viewport.slice(0, 2), [width, height])
    const png = (await w.webContents.capturePage()).toPNG()
    assert.equal(png.readUInt32BE(16), width * viewport[2])
    assert.equal(png.readUInt32BE(20), height * viewport[2])
    console.log("MCP_LAYOUT " + JSON.stringify({ name, lang, theme, viewport, boxes }))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const windows = [
    [1200, "en", "light"],
    [900, "zh", "dark"],
  ]
  for (const [width, lang, theme] of windows) {
    w.setContentSize(width, height)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    const flag = "mcp",
      label = [lang, width, theme, flag].join("-")
    const take = (s) => shot(label + "-" + s, width, lang, theme)
    const shown = (s) =>
      "[...document.querySelectorAll(" +
      JSON.stringify(s) +
      ")].filter(e=>e.getBoundingClientRect().width && getComputedStyle(e).visibility!=='hidden')"
    const hit = (s, i = 0) => js(shown(s) + "[" + i + "].click()")
    const count = (s, n) => until(shown(s) + ".length===" + n)
    const consoleErrors = []
    const trace = e => { if (e.level === "error") consoleErrors.push(e.message) }
    w.webContents.on("console-message", trace)
    const close = async () => {
      await js('document.querySelectorAll(".el-message__closeBtn").forEach(el=>el.click())')
      await count(".el-message", 0)
    }
    const toast = async (state, kind) => {
      await count(".el-message--"+kind,1)
      await take(state)
      await close()
    }
    const tab = async n => { await hit(tabs,n); await wait(80) }
    const field = (selector, value) => js(`(() => {
      const el = document.querySelector(${JSON.stringify(selector)})
      el.focus()
      el.value = ${JSON.stringify(value)}
      el.dispatchEvent(new Event('input', {bubbles:true}))
    })()`)
    const origin = async value => {
      await field(".el-input-tag input",value)
      await js('document.querySelector(".el-input-tag input").dispatchEvent(new KeyboardEvent("keydown",{key:"Enter",code:"Enter",bubbles:true}))')
      await wait(60)
    }
    const button = ".card-header button"
    const pending = async (method,state) => {
      await js("mcpProbe.hold='mcp:"+method+"'")
      await hit(button)
      await until("typeof mcpProbe.resume==='function'")
      await count(".card-header button.is-loading",1)
      await take(state)
      await js("mcpProbe.resume()")
      await count(".el-message--success",1)
      await close()
    }
    const scroll = async (selector, pixels) => {
      await js("document.querySelector("+JSON.stringify(selector)+").scrollTop="+pixels)
      await wait(100)
    }
    await live(theme,lang,flag,true,false)
    await count(tabs,4)
    await until("setupMCP.config.token && !setupMCP.loading && setupMCP.bridgePath")
    await take("service")
    await hit(".el-form .el-switch",0)
    await hit(".el-form .el-switch",1)
    await until("setupMCP.config.autoStart && setupMCP.config.independentService")
    await origin("http://127.0.0.1:9931")
    await until("setupMCP.config.allowedOrigins.length===1")
    await js('document.activeElement.blur()')
    await take("preferences")
    await origin("https://example.invalid/invalid")
    await toast("invalid-origin","error")
    const remote = async ok => {
      await hit(".el-checkbox__label")
      await count(".el-message-box",1)
      if (!ok) await take("remote-warning")
      await hit(".el-message-box__btns button",ok ? 1 : 0)
      await count(".el-message-box",0)
      assert.equal(await js("setupMCP.config.allowRemote"),ok)
    }
    await remote(false)
    assert.equal(await js("mcpProbe.writes.some(row=>row.allowRemote)"),false)
    // Re-enter to reset Element Plus's native input after declining a controlled checkbox.
    await tab(1)
    await tab(0)
    await remote(true)
    await take("remote-enabled")
    await hit(".el-checkbox__label")
    await until("!setupMCP.config.allowRemote")
    await scroll(".el-card__body",0)
    await js("mcpProbe.startError=true")
    await hit(button)
    await toast("start-error","error")
    await js("mcpProbe.startError=false")
    await pending("start","starting")
    await until("setupMCP.running")
    await take("running")
    await js("mcpProbe.stopError=true")
    await hit(button)
    await toast("stop-error","error")
    await js("mcpProbe.stopError=false")
    await pending("stop","stopping")
    await tab(1)
    const copy = ".relative button"
    const client = ".el-card__body .el-radio-button"
    const register = ".el-card__body .flex-wrap button"
    await count(client,6)
    await count(register,6)
    for (const [i,name] of ["claude","antigravity","codex","copilot","opencode","kimi"].entries()) {
      await hit(client,i)
      await until("document.querySelector('pre').innerText===setupMCP.httpConfigSnippet("+JSON.stringify(["claudeCode","antigravity","codex","copilotCli","openCode","kimi"][i])+")")
      await take("http-"+name)
      if (!i) {
        await hit(copy)
        await toast("copied","success")
      }
      await hit(register,i)
      await count(".el-message--success",1)
      if (!i) await take("add-success")
      await close()
    }
    await js("mcpProbe.clientError=true")
    await hit(register,2)
    await toast("add-error","error")
    await hit(".card-header .el-radio-button",1)
    await until("document.querySelector('pre').innerText.includes('flyenv-mcp-stdio.mjs')")
    await take("stdio")
    await hit(copy)
    await count(".el-message--success",1)
    await close()
    await tab(2)
    const toggles = ".mcp-tool-content .el-switch"
    const groups = ".mcp-tool-groups .el-radio-button"
    const approval = ".mcp-tool-content .el-radio-button"
    const wrap = ".mcp-tools-card .el-scrollbar__wrap"
    await count(toggles,18)
    await count(groups,1)
    await count(approval,14)
    await take("tools")
    await hit(toggles,0)
    await until("!setupMCP.config.enabledTools.includes('list_services')")
    await take("disabled")
    await js("mcpProbe.toolError=true")
    await hit(toggles,0)
    await toast("tool-error","error")
    await js("mcpProbe.toolError=false")
    await hit(toggles,0)
    await until("setupMCP.config.enabledTools.includes('list_services')")
    await scroll(wrap,570)
    await take("tools-middle")
    await scroll(wrap,950)
    await take("tools-risky")
    await scroll(wrap,10000)
    await take("approval")
    await hit(approval,0)
    await until("setupMCP.config.approval.start_service==='auto'")
    await take("automatic")
    await hit(approval,1)
    await until("setupMCP.config.approval.start_service==='confirm'")
    await js("setupMCP.applyApprovalPolicy('start_service','auto');mcpProbe.showPlugins=true;setupMCP.fetchTools()")
    await count(groups,2)
    await scroll(wrap,0)
    await take("tools-groups")
    await hit(groups,1)
    await count(toggles,2)
    await count(approval,2)
    await take("plugin")
    await hit(toggles,1)
    await hit(approval,0)
    await until("setupMCP.config.approval.example_notes_add==='auto' && setupMCP.config.enabledTools.includes('example_notes_add')")
    await take("plugin-auto")
    await js("mcpProbe.showPlugins=false;setupMCP.fetchTools()")
    await count(toggles,18)
    await count(groups,1)
    const log = ".el-card__footer button"
    const editor = value => until("visibleEditorValues().some(t=>t.includes("+JSON.stringify(value)+"))")
    await js("mcpProbe.pathError=true")
    await tab(3)
    await count(log+":disabled",3)
    await count(".monaco-editor",1)
    await take("audit-no-path")
    await tab(0)
    await js("mcpProbe.pathError=false;mcpProbe.logExists=false")
    await tab(3)
    await count(log+":disabled",3)
    await count(".monaco-editor",1)
    await take("audit-missing")
    await tab(0)
    await js("mcpProbe.logExists=true")
    await tab(3)
    await editor("list_services")
    await count(log+":enabled",3)
    await take("audit")
    await hit(log,0)
    await js("mcpProbe.append()")
    await editor("list_sites")
    await take("audit-appended")
    await js("mcpProbe.readFailure=true")
    await hit(log,1)
    await editor("list_config_files")
    await take("audit-fallback")
    await js("mcpProbe.rootError=true")
    await hit(log,1)
    await until("visibleEditorValues().includes('')")
    await take("audit-read-error")
    await js("mcpProbe.readFailure=false;mcpProbe.writeFailure=true")
    await hit(log,1)
    await editor("list_sites")
    await hit(log,2)
    await toast("audit-clear-error","error")
    await js("mcpProbe.writeFailure=false")
    await hit(log,2)
    await until("visibleEditorValues().includes('')")
    await toast("audit-cleared","success")
    await tab(0)
    await hit(".el-input-group__append button")
    await until("setupMCP.config.token.length===32")
    const record = await js("JSON.parse(JSON.stringify(mcpProbe))")
    assert.equal(record.watcherCount,0)
    assert.deepEqual(consoleErrors,[])
    assert.deepEqual(record.errors,[])
    console.log("MCP_PASS "+label+" "+JSON.stringify(record))
    w.webContents.off("console-message",trace)
  }
}
