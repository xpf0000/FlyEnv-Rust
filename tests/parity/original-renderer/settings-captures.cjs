const fs = require("node:fs")
const path = require("node:path")
const assert = require("node:assert/strict")
module.exports = async ({ root, w, until, js, wait }) => {
  for (const [size, theme] of [["wide", "light"], ["narrow", "dark"]]) {
    for (const mode of ["onboarding", "settings-module"]) {
      const [width, height] = size === "narrow" ? [860, 640] : mode === "onboarding" ? [1200, 800] : [1519, 934]
      w.setContentSize(width, height)
      const load = () => w.loadFile(path.join(root, "capture-build", "index.html"), { query: { mode, theme } })
      await load()
      const onboarding = mode === "onboarding"
      await until(onboarding ? "document.querySelectorAll('button[aria-pressed]').length === 8" : "document.querySelectorAll('.module-type').length >= 3")
      await wait(450)
      const state = await js("inspectSettings()")
      assert.deepEqual(state.viewport, [width, height])
      assert.ok(state.cards > 6 && state.firstCard.width > 30 && state.firstCard.height > 25)
      if (onboarding) {
        assert.deepEqual(state.selectedPresets, ["PHP"])
        assert.ok(state.body.height > 240 && state.footerBox.y > state.firstCard.y + 240)
      }
      console.log(mode + "-" + size, JSON.stringify(state))
      const image = await w.webContents.capturePage(state.box)
      fs.writeFileSync(path.join(root, "original-" + mode + "-" + size + ".png"), image.toPNG())
      if (onboarding) {
        await js("document.querySelectorAll('button[aria-pressed]')[1].click()")
        await until("inspectSettings().selectedPresets.length === 2")
        await js("document.querySelectorAll('.el-dialog__footer button')[2].click()")
        await until("window.captureDestination === 'main' && window.capturedRequest?.showItem?.nginx === true")
        console.log("preset action", JSON.stringify(await js("({selection:inspectSettings().selectedPresets,enabled:Object.values(capturedRequest.showItem).filter(Boolean).length,version:capturedRequest.moduleOnboardingVersion})")))
        await load()
        await until("document.querySelectorAll('.el-dialog__footer button').length === 3")
        const action = size === "wide" ? 1 : 0
        await js("document.querySelectorAll('.el-dialog__footer button')[" + action + "].click()")
        await until(size === "wide" ? "window.captureDestination === 'module-settings' && !('showItem' in capturedRequest)" : "window.captureDestination === 'main' && Object.values(capturedRequest.showItem).every(v => v === true)")
        console.log("footer action", size, await js("captureDestination"))
      } else {
        const initial = await js("Boolean(inspectSettings().checked.hosts !== false)")
        await js("document.querySelectorAll('.grid')[1].querySelector('.el-switch').click()")
        await until("Boolean(inspectSettings().checked.hosts !== false) !== " + initial)
        await js("document.querySelectorAll('.module-type')[1].querySelector('.el-switch').click()")
        await until("inspectSettings().checked.hosts === false && inspectSettings().checked.mkcert === false")
        console.log("settings action", size, await js("JSON.stringify(inspectSettings().checked)"))
      }
    }
  }
}
