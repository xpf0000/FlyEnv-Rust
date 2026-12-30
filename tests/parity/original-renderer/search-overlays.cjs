// Run inside the same offline Electron host as search-captures.cjs.
// Only the offscreen web contents receive pointer events.
const assert = require("node:assert/strict")
const { writeFileSync } = require("node:fs")
const { join } = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const load = query => w.loadFile(join(root, "capture-build/index.html"), {
    query: { elementPlusLocale: "flyenv", ...query },
  })
  w.setContentSize(1200, 800)
  const hover = async (key, anchor, selector, delay) => {
    const move = (x, y) => w.webContents.sendInputEvent({ type: "mouseMove", x, y })
    move(795, 640)
    await wait(630)
    const visible = "document.querySelector(" + JSON.stringify(selector) + ")"
    const box = await js("document.querySelector(" + JSON.stringify(anchor) + ").getBoundingClientRect().toJSON()")
    assert.equal(await js("!!" + visible), false, key)
    move(Math.floor(box.x + Math.min(box.width / 2, 12)), Math.round(box.y + box.height / 2))
    if (delay) {
      await wait(delay - 150)
      assert.equal(await js("!!" + visible), false, key)
    }
    await until(visible)
    await wait(360)
    const data = await js("(" + function (popup) {
      const text = popup.querySelector("span,div:not(.el-popper__arrow)") || popup
      const snap = node => {
        const style = getComputedStyle(node)
        const { x, y, width, height } = node.getBoundingClientRect()
        return { x, y, width, height, fontSize: style.fontSize, lineHeight: style.lineHeight,
          color: style.color, fill: style.backgroundColor, border: style.borderTopColor, padding: style.padding }
      }
      return { popup: snap(popup), text: snap(text), content: text.innerText, raw: text.textContent,
        whitespace: getComputedStyle(text).whiteSpace, placement: popup.getAttribute("data-popper-placement") }
    }.toString() + ")(" + visible + ")")
    assert.equal(data.text.fontSize, "16px", key)
    assert.ok(data.content.trim().length, key)
    console.log(key, JSON.stringify({ box, ...data }))
    writeFileSync(join(root, "original-" + key + ".png"), (await w.webContents.capturePage()).toPNG())
    return data
  }
  const anchors = {
    switch: ".top-menu .el-switch.is-disabled", name: ".top-menu > li",
    exit: ".top-tool > li:nth-child(1)", log: ".top-tool > li:nth-child(2)",
    group: ".top-tool > li:nth-child(3)", fold: ".top-tool > li:nth-child(4)",
  }
  for (const [lang, theme] of [["en", "light"], ["zh", "dark"]]) {
    for (const [condition, tools] of [
      ["empty", ["switch", "exit", "log", "group", "fold"]], ["fold", ["name", "fold", "group"]],
      ["busy", ["switch"]], ["loading", ["switch"]], ["unselected", ["switch"]],
    ]) {
      const query = { module: "meilisearch", lang, theme, condition }
      if (condition === "empty" || condition === "fold") query.empty = "1"
      if (condition === "fold") query.fold = "1"
      await load(query)
      await until("document.querySelector('.top-menu > li .title')")
      for (const tool of tools) {
        const key = [lang, theme, condition, tool].join("-")
        const delay = tool === "name" ? 0 : tool === "switch" ? 400 : 800
        const data = await hover(key, anchors[tool], ".el-popper[aria-hidden=false]", delay)
        assert.equal(data.placement, condition === "fold" || tool === "switch" ? "right" : "bottom", key)
        if (tool === "switch" && condition === "empty") {
          assert.equal(data.popup.width, 344, key)
          assert.equal(data.popup.height, lang === "en" ? 72 : 52, key)
        }
      }
    }
  }
  const tab = ".soft-index-panel > .el-radio-group > .el-radio-button"
  for (const module of ["elasticsearch", "meilisearch", "opensearch", "typesense", "zincsearch"]) {
    await load({ module, lang: "zh", theme: "dark", diagnostics: "1" })
    await until("document.querySelector(" + JSON.stringify(tab) + ")")
    await js("document.querySelector(" + JSON.stringify(tab) + ").click()")
    await until("document.querySelectorAll('.el-table__row .path.error').length === 4")
    for (const index of [3, 4]) {
      const key = module + "-row-" + index
      const data = await hover(key, ".el-table__row:nth-child(" + index + ") .path.error",
        ".version-error-tips[aria-hidden=false]", 600)
      assert.equal(data.placement, index === 3 ? "bottom" : "top", key)
      assert.equal(data.whitespace, "normal", key)
      assert.equal(data.content, data.raw.replace(/[ \r\n\t\f]+/g, " ").trim(), key)
      assert.equal(data.raw.includes("Missing version dependency"), index === 4 && module !== "typesense", key)
    }
  }
}
