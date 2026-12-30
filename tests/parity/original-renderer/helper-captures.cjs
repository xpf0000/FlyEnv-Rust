const fs = require("node:fs"), path = require("node:path"), assert = require("node:assert/strict")
const transcript = require("./helper-terminal.json")
module.exports = async ({root,w,until,js,wait}) => {
  for (const [theme,width,height] of [["light",1200,800],["dark",800,640],["light",1519,934]]) {
    for (const state of ["pending","healthy","missing","installed","repaired","interrupted","sync","warning","long"]) {
      w.setContentSize(width,height)
      await w.loadFile(path.join(root,"capture-build","index.html"),{query:{theme,platform:"macos"}})
      await until('document.querySelector(".reset-pass button")')
      await js("window.message("+JSON.stringify(state)+")")
      await until('document.querySelector(".el-message")')
      await wait(480)
      console.log("message",width,state,JSON.stringify(await js("measureMessage()")))
      fs.writeFileSync(path.join(root,"original-helper-message-"+width+"-"+state+".png"),(await w.webContents.capturePage()).toPNG())
    }
    for (const platform of ["macos","windows","linux"]) {
    w.setContentSize(width,height)
    await w.loadFile(path.join(root,"capture-build","index.html"),{query:{theme,platform}})
    const capture = async state => {
      await wait(450)
      console.log(platform,width,state,JSON.stringify(await js("measure()")))
      fs.writeFileSync(path.join(root,"original-helper-"+(platform === "macos" ? "" : platform+"-")+width+"-"+state+".png"),(await w.webContents.capturePage()).toPNG())
    }
    const hover = async (selector,state) => {
      const [x,y] = await js(`(() => {
        const r = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect()
        return [Math.floor(r.x+r.width/2),Math.floor(r.y+r.height/2)]
      })()`)
      w.webContents.sendInputEvent({type:"mouseMove",x,y})
      await until('document.querySelector(".el-popper[aria-hidden=false]")')
      await capture(state)
      w.webContents.sendInputEvent({type:"mouseMove",x:2,y:2})
      await wait(650)
    }
    await until('document.querySelector(".el-switch__core")')
    assert.ok(await js('!document.querySelector(".el-switch.is-checked")'))
    if (platform === "windows") {
      await js('document.querySelector(".col:first-child .el-switch__core").click()')
      await until('document.querySelector(".col:first-child .el-switch.is-checked")')
      await capture("login-enabled")
      await js('document.querySelector(".col:first-child .el-switch__core").click()')
      await until('!document.querySelector(".el-switch.is-checked")')
      await hover(".row-2:has(.el-switch) .col:first-child .plant-title svg","login-tip")
    }
    await js('document.querySelector(".col:last-child .el-switch__core").click()')
    await until('document.querySelector(".el-switch.is-checked")')
    await capture("enabled")
    await js('document.querySelector(".col:last-child .el-switch__core").click()')
    await until('!document.querySelector(".el-switch.is-checked")')
    if (platform === "macos") await hover(".row-2:has(.el-switch) .plant-title svg","auto-tip")
    if (platform === "linux") await hover(".row-2:has(.reset-pass button) .plant-title svg","scope-tip")
    if (platform === "windows") {
      await until('document.querySelector(".method-status")')
      await capture("settings")
      await hover(".row-2:has(.windows-elevation-settings) .plant-title svg","title-tip")
      await hover(".el-radio-button:first-child","uac-tip")
      await hover(".el-radio-button:last-child","helper-tip")
      await js('method("helper")')
      await until('document.querySelector(".method-toolbar button")')
      await capture("helper")
      await js('method("uac")')
      await capture("uac")
      await hover(".method-toolbar button","disable-tip")
      await js('method(undefined); ask()')
      await until('document.querySelector(".choice-footer")')
      await capture("choice")
      continue
    }
    await until('document.querySelector(".reset-pass button")')
    await capture("settings")
    if (platform === "macos") {
      await js('need()')
      await until('document.querySelector(".el-message-box__btns")')
      await capture("confirm")
      await js('document.querySelector(".el-message-box__btns button").click()')
      await wait(400)
    }
    await js('document.querySelector(".reset-pass button").click()')
    await until('window.finish && document.querySelector(".dialog-footer button").disabled')
    await until('window.helperTerminal().content.length > 0')
    await js("window.copyTerminalSelection()")
    const loading = await js("window.helperTerminal(true)")
    assert.equal(loading.copies, 1)
    assert.equal(loading.lastCopy, transcript[platform].prompt.slice(0,4))
    assert.equal(loading.content, transcript[platform].prompt.trim())
    assert.equal(loading.writes, 1)
    assert.ok(loading.sizes.length >= 2)
    assert.deepEqual(loading.sizes.at(-1), [loading.cols,loading.rows])
    console.log("terminal",platform,width,JSON.stringify(loading))
    await capture("loading")
    if (platform === "linux") {
      const before = await js("window.selectionView()")
      const x = Math.round(before.x + 2), y = Math.round(before.y + 9)
      const mouse = async (type, dx) => {
        w.webContents.sendInputEvent({type, x:x+dx, y, button:"left", clickCount:1,
          modifiers:type === "mouseMove" ? ["leftButtonDown"] : []})
        await wait(50)
      }
      await mouse("mouseDown",0)
      for (let dx=10; dx<=60; dx+=10) await mouse("mouseMove",dx)
      await mouse("mouseUp",60)
      await wait(300)
      const after = await js("window.selectionView()")
      const image = await w.webContents.capturePage()
      fs.writeFileSync(path.join(root, `original-helper-selection-linux-${width}.png`),image.toPNG())
      const selection = await js("window.copyTerminalSelection(false)")
      const copied = await js("window.helperTerminal()")
      console.log("selection",width,JSON.stringify({before,after,selection,copied:copied.lastCopy}))
      assert.equal(after.scroll, before.scroll)
      assert.equal(after.y, before.y)
      assert.equal(selection, "[sudo] ")
      assert.equal(after.selected, selection)
      assert.equal(copied.copies, 2)
      assert.equal(copied.writes, 1)
      assert.equal(copied.lastCopy, selection)
    }
    const selectedPrompt = await js("window.selectTerminalPrompt()")
    assert.equal(selectedPrompt, transcript[platform].prompt.slice(0, 4))
    await js('window.finish()')
    await until('!document.querySelector(".dialog-footer button").disabled')
    await until('window.helperTerminal().content.includes("policy health.") || window.helperTerminal().content.includes("directory repair.")')
    const retained = await js("window.selectionView().selected")
    assert.equal(retained, selectedPrompt)
    console.log("retained selection", platform, width, JSON.stringify(retained))
    await js("window.copyTerminalSelection(false)")
    const finished = await js("window.helperTerminal(true)")
    assert.equal(finished.copies, platform === "linux" ? 3 : 2)
    assert.equal(finished.lastCopy, selectedPrompt)
    assert.equal(finished.writes, 1)
    assert.equal(finished.content, transcript[platform].prompt + "\n" + transcript[platform].result.trim())
    await capture("finished")
    assert.ok(await js('!!document.querySelector(".el-dialog__headerbtn")'))
    // The result may span two visual rows. The break before it is real.
    const result = transcript[platform].result.trim()
    let expectedCopies = finished.copies
    for (const row of [1, 0]) {
      const length = result.length + (row ? 0 : finished.cols)
      const text = await js(`window.copyTerminalRows(${row}, ${length})`)
      const copy = await js("window.helperTerminal()")
      const expected = row ? result : transcript[platform].prompt + "\n" + result
      assert.equal(text, expected)
      assert.equal(copy.copies, ++expectedCopies)
      assert.equal(copy.lastCopy, expected)
      assert.equal(copy.writes, 1)
      console.log("copied rows", platform, width, row, JSON.stringify(text))
    }
    if (platform === "linux") {
      for (const expected of ["pair.", "pa"]) for (const shift of [false, true]) {
        const text = await js(`window.copyTerminalRows(1,${expected.length},${result.length-5},${shift})`)
        const copy = await js("window.helperTerminal()")
        assert.equal(text, expected)
        assert.equal(copy.copies, ++expectedCopies)
        assert.equal(copy.lastCopy, text)
        assert.equal(copy.writes, 1)
        console.log("copied suffix", width, shift, text, copy.copies)
      }
      if (width === 1200) {
        const sample = await js("window.copyAcrossWrap()")
        assert.deepEqual(sample, { cols:96, wrapped:true, text:"pa" })
        const copy = await js("window.helperTerminal()")
        assert.equal(copy.copies, ++expectedCopies)
        assert.equal(copy.lastCopy, sample.text)
        assert.equal(copy.writes, 1)
        console.log("copied across wrap", JSON.stringify(sample), copy.copies)
      }
    } else if (width === 800) {
      // Select just the first cell (a space) following the soft wrap.
      assert.equal(finished.cols, 63)
      const text = await js("window.copyTerminalRows(1,32,32)")
      const copy = await js("window.helperTerminal()")
      assert.equal(text, result.slice(32, 64))
      assert.ok(text.endsWith("y "))
      assert.equal(copy.copies, ++expectedCopies)
      assert.equal(copy.lastCopy, text)
      assert.equal(copy.writes, 1)
      console.log("first space after wrap", JSON.stringify(text))
    }
    }
  }
  // The narrowest expanded column is at 960, not at the smallest window.
  // Capture both sides of the breakpoint and the actual elevated controls.
  for (const [width, context] of require("./helper-context.json")) {
    w.setContentSize(width, width === 800 ? 640 : 800)
    await w.loadFile(path.join(root, "capture-build", "index.html"), {
      query: {theme: width === 800 ? "dark" : "light", platform:"windows", context},
    })
    await until('document.querySelector(".method-status")')
    for (const state of ["settings", "helper", "uac"]) {
      if (state !== "settings") await js("method(" + JSON.stringify(state) + ")")
      await wait(400)
      const boxes = await js("measure()")
      const status = await js('document.querySelector(".method-status")?.textContent.trim() ?? null')
      const action = await js('document.querySelector(".method-toolbar button")?.textContent.trim() ?? null')
      assert.equal(!!status, context === "elevated" || state === "settings")
      assert.equal(!!action, state === "uac" || state === "helper" && context !== "elevated")
      console.log("context",width,context,state,JSON.stringify({boxes, status, action}))
      const image = await w.webContents.capturePage()
      fs.writeFileSync(path.join(root, `original-helper-context-${width}-${context}-${state}.png`),image.toPNG())
    }
  }
}
