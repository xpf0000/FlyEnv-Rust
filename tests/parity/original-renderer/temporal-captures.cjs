const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const fileTabs = ".module-config .el-card__header .el-radio-button"
  const web = ".main-block .card-header .left button.button"
  const firstRowStart = ".el-table__row:first-child button.status.start"
  const click = (selector, index = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const labels = selector =>
    js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())")
  const visible = selector => until("document.querySelector(" + JSON.stringify(selector) + ")?.offsetWidth")
  const lastRequest = method => until("temporalProbe.requests.at(-1)?.method===" + JSON.stringify(method))
  const requestNames = () => js("temporalProbe.requests.map(req=>req.method)")
  const reply = (method, code) => js("temporalProbe.reply(" + JSON.stringify(method) + "," + code + ")")
  const model = value => until("visibleEditorValues().some(t=>t.includes(" + JSON.stringify(value) + "))")
  const live = (module, theme, lang, empty) => w.loadFile(path.join(root, "capture-build/index.html"), {
    query: { module, theme, lang, elementPlusLocale: "flyenv", empty: empty ? "1" : "0" },
  })

  const shot = async (name, width, lang, theme) => {
    await wait(330)
    const boxes = await js(`[...document.querySelectorAll(
      '#container,.aside,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,th,.el-table__row,.el-table__empty-text,.el-table-v2__header-cell,.el-table-v2__row,.monaco-editor,.minimap,.tool,.el-card__footer button,.el-message'
    )].filter(e=>e.offsetWidth && getComputedStyle(e).visibility!=='hidden').map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect(),s=getComputedStyle(e)
      return {name:e.className.baseVal || e.className || e.localName,text:e.innerText?.trim().slice(0,84),
        x,y,width,height,fontFamily:s.fontFamily,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,
        clientWidth:e.clientWidth,scrollWidth:e.scrollWidth,disabled:e.disabled || undefined}
    })`)
    const viewport = await js("[innerWidth,innerHeight,devicePixelRatio]")
    assert.deepEqual(viewport.slice(0,2), [width, 800])
    const png = (await w.webContents.capturePage()).toPNG()
    assert.equal(png.readUInt32BE(16), width * viewport[2])
    assert.equal(png.readUInt32BE(20), 800 * viewport[2])
    console.log("TEMPORAL_LAYOUT " + JSON.stringify({name, lang, theme, viewport, boxes}))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const logProbe = async (module, capture, lang) => {
    await click(tabs, 3)
    if (module === "temporal-cli") {
      await model("Temporal CLI visual fixture")
      assert.deepEqual(await labels(fileTabs), [])
      assert.ok(await js("temporalProbe.fileReads.some(p=>p.endsWith('/temporal-cli-1.10.4-start-out.log'))"))
      assert.ok(await js("!temporalProbe.fileReads.some(p=>p.endsWith('start-error.log'))"))
      await capture("log")
      return
    }
    const names = ["server-out", "server-error", "ui-out", "ui-error"]
    const suffixes = ["temporal-1.32.3-start-out.log", "temporal-1.32.3-start-error.log",
      "temporal-ui-start-out.log", "temporal-ui-start-error.log"]
    const contents = ["Temporal visual fixture", "", "Temporal UI visual fixture", lang === "en" ? "No Logs" : "当前无日志"]
    await model(contents[0])
    assert.deepEqual(await labels(fileTabs), names)
    for (let i = 0; i < names.length; i++) {
      if (i) await click(fileTabs, i)
      await until("temporalProbe.fileChecks.some(p=>p.endsWith(" + JSON.stringify(suffixes[i]) + "))")
      if (i === 1) await until("visibleEditorValues().length===1 && visibleEditorValues()[0]===''")
      else await model(contents[i])
      assert.deepEqual(await labels(fileTabs + ".is-active"), [names[i]])
      assert.equal(await js("temporalProbe.fileReads.some(p=>p.endsWith(" + JSON.stringify(suffixes[i]) + "))"), i !== 3)
      await capture("log-" + names[i])
    }
  }

  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    for (const module of ["temporal", "temporal-cli"]) {
      const cli = module === "temporal-cli"
      const take = state => shot(lang + "-" + module + "-" + state, width, lang, theme)
      const releases = "https://github.com/temporalio/" + (cli ? "cli" : "temporal") + "/releases"
      w.setContentSize(width, 800)
      w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
      await live(module, theme, lang, false)
      await until("document.querySelectorAll('.el-table__row').length===2")
      assert.equal(await js("document.querySelector('.aside').classList.contains('fold')"), width < 960)
      assert.deepEqual(await labels(tabs), lang === "en" ? ["Service", "Version", "Configuration", "Log"]
        : ["服务", "版本管理", "配置文件", "日志"])
      assert.equal((await labels("th")).length, 7)
      assert.equal(await js("document.querySelectorAll(" + JSON.stringify(web) + ").length"), 0)
      await take("service-stopped")
      await click(firstRowStart)
      await visible(web)
      assert.deepEqual(await js("temporalProbe.serviceActions"), [[cli ? "1.10.4" : "1.32.3", "start"]])
      assert.equal(await js("getComputedStyle(document.querySelector(" + JSON.stringify(web) + ")).color"), "rgb(1, 204, 116)")
      await take("service-running")

      if (cli) {
        await js("temporalProbe.holdCliPortCheck()")
        await click(web)
        await until("temporalProbe.fileChecks.some(p=>p.endsWith('/temporal-cli-v1.10.4.conf'))")
        assert.deepEqual(await js("temporalProbe.opens"), [])
        assert.deepEqual(await requestNames(), [])
        assert.ok(await js("!document.querySelector(" + JSON.stringify(web) + ").disabled"))
        await js("temporalProbe.releaseCliPortCheck()")
        await until("temporalProbe.opens.at(-1)==='http://127.0.0.1:8233/'")
      }

      await click(tabs, 1)
      await visible(".el-table-v2__row")
      assert.deepEqual(await labels(".version-manager .el-radio-button"), ["Static"])
      assert.equal(await js("document.querySelectorAll('.el-table-v2__row').length"), 5)
      await take("version-static")
      await click(".version-manager .card-header > button")
      await until("document.querySelectorAll('.el-table-v2__row').length===5")
      assert.deepEqual(await js("temporalProbe.catalogs"), ["static"])
      await click(".version-manager .card-header .left button")
      assert.equal(await js("temporalProbe.opens.at(-1)"), releases)

      await click(tabs, 2)
      await lastRequest("initConfig")
      const before = await js("temporalProbe.closed.length")
      await reply("initConfig", 200)
      assert.equal(await js("temporalProbe.closed.length"), before)
      await reply("initConfig", 0)
      await model(cli ? "db-filename=" : "numHistoryShards: 4")
      if (cli) {
        assert.deepEqual(await labels(fileTabs), [])
        assert.ok(await js("temporalProbe.fileReads.some(p=>p.endsWith('/temporal-cli-v1.10.4.conf'))"))
        await take("config")
        await click(tabs, 0)
        await js("temporalProbe.setUiPort(8293)")
        await click(web)
        await until("temporalProbe.opens.at(-1)==='http://127.0.0.1:8293/'")
        await js("temporalProbe.failNextOpen = true")
        await click(web)
        await until("temporalProbe.failedOpens.at(-1)==='http://127.0.0.1:8293/'")
        assert.deepEqual(await requestNames(), ["initConfig"])
        await until("temporalProbe.asyncErrors.includes('Temporal browser fixture failure')")
        assert.ok(await js("!document.querySelector('.el-message')"))
      } else {
        assert.deepEqual(await labels(fileTabs), ["Server", "UI"])
        assert.ok(await js("temporalProbe.fileReads.some(p=>p.endsWith('/config/temporal-v1.32.3.yaml'))"))
        await take("config-server")
        await click(fileTabs, 1)
        await lastRequest("initUiConfig")
        await reply("initUiConfig", 200)
        await reply("initUiConfig", 0)
        await model("temporalGrpcAddress: 127.0.0.1:7233")
        assert.ok(await js("!visibleEditorValues().some(v=>v.includes('numHistoryShards'))"))
        assert.ok(await js("temporalProbe.fileReads.some(p=>p.endsWith('/config/temporal-ui.yaml'))"))
        await take("config-ui")
      }
      await logProbe(module, take, lang)

      if (!cli) {
        await click(tabs, 0)
        await click(web)
        await lastRequest("installUiLatest")
        await reply("installUiLatest", 200)
        assert.ok(await js("document.querySelector(" + JSON.stringify(web) + ").disabled"))
        await take("ui-opening")
        const requestCount = (await requestNames()).length
        await click(web)
        assert.equal((await requestNames()).length, requestCount)
        await click(tabs, 1)
        await visible(".el-table-v2__row")
        await click(tabs, 0)
        await visible(web + " .is-loading")
        await reply("installUiLatest", 0)
        await lastRequest("startUiServer")
        await reply("startUiServer", 1)
        await visible(".el-message")
        assert.ok(await js("document.querySelector('.el-message')?.innerText.includes('Temporal UI visual fixture failed')"))
        await until("getComputedStyle(document.querySelector(" + JSON.stringify(web) + ")).color === 'rgb(245, 108, 108)'")
        assert.deepEqual(await js("temporalProbe.opens"), [releases])
        await take("ui-error")
        await click(".el-message__closeBtn")
        await until("!document.querySelector('.el-message')")
        await js("temporalProbe.setUiPort(8293)")
        await click(web)
        await lastRequest("startUiServer")
        await reply("startUiServer", 200)
        assert.ok(await js("document.querySelector(" + JSON.stringify(web) + ").disabled"))
        await reply("startUiServer", 0)
        await until("temporalProbe.opens.at(-1)==='http://127.0.0.1:8293/'")
        await until("!document.querySelector(" + JSON.stringify(web) + ").disabled")
        assert.deepEqual(await requestNames(), ["initConfig", "initUiConfig", "uiServerInfo", "fetchUiLatest",
          "installUiLatest", "startUiServer", "uiServerInfo", "startUiServer"])
      }
      assert.equal(await js("temporalProbe.closed.length"), (await requestNames()).length)
      console.log("TEMPORAL_REQUESTS " + await js("JSON.stringify(temporalProbe)"))

      await live(module, theme, lang, true)
      await until("document.querySelectorAll('.el-table-v2__row').length===5")
      assert.deepEqual(await labels(tabs + ".is-active"), [lang === "en" ? "Version" : "版本管理"])
      assert.deepEqual(await labels(".version-manager .el-radio-button"), ["Static"])
      await take("no-installation-default")
      await click(tabs, 0)
      await visible(".el-table__empty-text")
      assert.deepEqual(await labels(".el-table__empty-text"), [lang === "en" ? "No Data" : "暂无数据"])
      assert.equal((await labels("th")).length, 7)
      assert.equal(await js("document.querySelectorAll('.el-table__row').length"), 0)
      assert.equal(await js("document.querySelectorAll(" + JSON.stringify(web) + ").length"), 0)
      assert.deepEqual(await requestNames(), [])
      await take("no-installation-service")
    }
  }
}
