const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, until, js, wait }) => {
  const capture = async name => {
    await wait(400)
    const result = await js("window.inspectUI()")
    console.log(name, JSON.stringify(result))
    const image = await w.webContents.capturePage(result.panel)
    fs.writeFileSync(path.join(root, "original-settings-ui-" + name + ".png"), image.toPNG())
    return result
  }
  const select = async (index, label, popup = false) => {
    await js("document.querySelectorAll('.brew-src .el-select__wrapper')[" + index + "].click()")
    await until("inspectUI().options.length === 4")
    if (popup) {
      const { options, preview } = await capture("options")
      assert.equal(preview.tokenFont, "Arial")
      assert.match(preview.font, /^Menlo,/)
      assert.deepEqual(options.map(row => row[0]), ["Default", "Arial", "Menlo", "Monaco"])
      assert.ok(options.every(row => row[1] === "AaBbCc" && row[2] === "名称"))
    }
    await js(`[...document.querySelectorAll("[role=option]")].find(el =>
      el.offsetHeight && el.querySelector("span").innerText === ${JSON.stringify(label)}).click()`)
    await until("inspectUI().options.length === 0")
  }
  for (const [theme, width, height] of [["light", 1200, 800], ["dark", 860, 640]]) {
    w.setContentSize(width, height)
    await w.loadFile(path.join(root, "capture-build", "index.html"), { query: { theme } })
    await until("window.inspectUI().preview.sample")
    const first = theme === "light" ? await capture("light") : await js("inspectUI()")
    assert.deepEqual(first.viewport, [width, height])
    assert.deepEqual(first.families, ["Arial", "Menlo", "Monaco"])
    assert.equal(first.tabs[2], "UI")
    assert.equal(first.writes, 0)
    assert.equal(first.fonts.length, 2)
    assert.deepEqual(first.themes, ["vs-dark", "vs-light", "hc-black", "hc-light", theme === "light" ? "Auto" : "自动"])
    assert.equal(first.selected, "vs-dark")
    assert.deepEqual(first.fields.map(field => field.value), ["16", "2"])
    assert.equal(first.preview.box.height, 240)
    assert.match(first.preview.font, /^Menlo,/)
    assert.equal(first.preview.size, "16px")
    assert.equal(first.preview.line, "32px")
    if (theme === "light") continue
    await select(0, "Arial")
    await select(1, "Monaco", true)
    await js("document.querySelectorAll('.el-radio-button')[3].click()")
    for (const [index, value] of [[0, "18"], [1, "1.5"]]) {
      await js(`(() => {
        const input = document.querySelectorAll(".editor-config input[type=number]")[${index}]
        input.value = "${value}"
        input.dispatchEvent(new Event("input", { bubbles: true }))
      })()`)
    }
    await until("inspectUI().preview.line === '27px'")
    const changed = await capture("dark")
    assert.equal(changed.uiFamily, "Arial")
    assert.equal(changed.writes, 5)
    assert.equal(changed.preview.tokenFont, "Monaco")
    assert.equal(changed.selected, "hc-light")
    assert.equal(changed.saved.appFont, "Arial")
    assert.equal(changed.saved.codeFont, "Monaco")
    assert.deepEqual(changed.saved.editorConfig, { theme: "hc-light", fontSize: 18, lineHeight: 1.5 })
    assert.equal(changed.preview.size, "18px")
    assert.match(changed.preview.font, /^Monaco,/)
    assert.match(changed.preview.theme, /hc-light/)
    await js("document.querySelector('.monaco-editor').scrollIntoView({block:'end'})")
    const scrolled = await capture("preview")
    assert.ok(scrolled.preview.box.y + scrolled.preview.box.height <= height)
    assert.equal(scrolled.writes, changed.writes)
    await js("document.querySelector('.setup-common').scrollIntoView({block:'start'})")
    await select(1, "Default")
    const reset = await js("inspectUI()")
    assert.equal(reset.saved.codeFont, "")
    assert.equal(reset.saved.appFont, "Arial")
    assert.equal(reset.preview.tokenFont, "Arial")
    assert.match(reset.preview.font, /^Menlo,/)
    console.log("reset", JSON.stringify({ saved: reset.saved, preview: reset.preview }))
  }
}
