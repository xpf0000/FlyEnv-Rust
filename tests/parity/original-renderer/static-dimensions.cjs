const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const dimensions = [[800, 600, "en", "light"], [860, 640, "en", "light"],
    [960, 600, "en", "light"], [960, 600, "zh", "dark"]]
  for (const [width, height, lang, theme] of dimensions) {
    const name = [width, height, lang].join("-")
    w.setContentSize(width, height)
    await w.loadFile(path.join(root, "capture-build/index.html"), {
      query: { module: "neo4j", lang, theme, empty: "1", elementPlusLocale: "flyenv" }
    })
    await until("document.querySelectorAll('.el-table-v2__row').length === 4")
    await wait(150)
    const sampled = await js(`(() => {
      const rect = node => {
        const d = node.getBoundingClientRect()
        return [d.x, d.y, d.width, d.height]
      }
      const list = selector => [...document.querySelectorAll(selector)].map(node => ({
        text: node.innerText.trim().slice(0, 33), rect: rect(node), class: node.className
      }))
      const firstButton = document.querySelector(".el-table-v2__row button")
      const button = firstButton.getBoundingClientRect()
      const hit = document.elementFromPoint(button.x + button.width / 2, button.y + button.height / 2)
      return {viewport: [innerWidth, innerHeight, devicePixelRatio], aside: list(".aside"),
        card: list(".version-manager"), head: list(".card-header"),
        cols: list(".el-table-v2__header-cell"), action: rect(firstButton),
        canHitAction: firstButton.contains(hit), scrolls: [...document.querySelectorAll(".el-table-v2__main,.el-virtual-scrollbar")]
          .map(node => [node.clientWidth, node.scrollWidth, getComputedStyle(node).display]) }
    })()`)
    assert.deepEqual(sampled.viewport.slice(0, 2), [width, height])
    assert.equal(sampled.aside[0].rect[2], width < 960 ? 45 : 280)
    assert.deepEqual(sampled.cols.slice(2).map(column => column.rect[2]), [200, 120, 120])
    assert.ok(sampled.canHitAction)
    console.log("STATIC_DIM " + JSON.stringify({ name, ...sampled }))
    fs.writeFileSync(path.join(root, "original-static-" + name + ".png"),
      (await w.webContents.capturePage()).toPNG())
  }
}
