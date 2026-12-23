const { app, BrowserWindow, session, ipcMain } = require("electron")
const fs = require("node:fs"),
  path = require("node:path")
const root = __dirname
for (const key of ["appData", "userData", "sessionData", "logs", "crashDumps"]) {
  const dir = path.join(root, "sandbox-home", key)
  fs.mkdirSync(dir, { recursive: true })
  app.setPath(key, dir)
}
app.commandLine.appendSwitch("disable-background-networking")
app.commandLine.appendSwitch("disable-gpu")
app.setName("FlyEnv Component Capture")
app.on("window-all-closed", () => {})
const wait = (ms) => new Promise((r) => setTimeout(r, ms))
app
  .whenReady()
  .then(async () => {
    const s = session.fromPartition("capture")
    s.setPermissionRequestHandler((_w, _p, cb) => cb(false))
    s.webRequest.onBeforeRequest((d, cb) => {
      const allowed =
        d.url.startsWith(
          require("node:url").pathToFileURL(path.join(root, "capture-build")).href + "/",
        ) || d.url.startsWith("data:")
      cb({ cancel: !allowed })
    })
    const names = {
      "/visual-fixture/common/conf/nginx.conf": "sample.conf",
      "/visual-fixture/common/conf/nginx.conf.default": "default.conf",
      "/visual-fixture/common/logs/error.log": "error.log",
      "/visual-fixture/common/logs/access.log": "absent.log",
    }
    if (process.env.FLYENV_CAPTURE_VIEWS === "caddy") {
      names["/service-proof/caddy/Caddyfile.default"] = "Caddyfile"
      for (const name of ["Caddyfile", "caddy.log"]) names["/service-proof/caddy/" + name] = name
    }
    if (process.env.FLYENV_CAPTURE_VIEWS === "apache") {
      const { rows } = JSON.parse(fs.readFileSync(path.join(root, "apache-profiles.json"), "utf8"))
      rows.forEach((row, i) => {
        const key = require("node:crypto").createHash("md5").update(row.bin).digest("hex")
        names["/apache-proof/common/conf/" + key + ".conf"] = "apache-" + i + ".conf"
        names["/apache-proof/common/conf/" + key + ".default.conf"] = "apache-" + i + ".conf"
      })
      for (const kind of ["access", "error"])
        names["/apache-proof/common/logs/" + kind + "_log"] = "apache-" + kind + ".log"
    }
    if (process.env.FLYENV_CAPTURE_VIEWS === "frankenphp") {
      for (const version of ["1.10.1", "1.12.2"]) {
        for (const stream of ["out", "error"]) {
          const file = `frankenphp-${version}-start-${stream}.log`
          names["/service-proof/frankenphp/" + file] = file
        }
      }
    }
    if (process.env.FLYENV_CAPTURE_VIEWS === "elasticsearch") {
      const rows = JSON.parse(fs.readFileSync(path.join(root, "elasticsearch-rows.json"), "utf8"))
      if (rows.length !== 2) throw Error("Expected two Elasticsearch installations")
      rows.forEach((row, i) => {
        for (const file of ["elasticsearch.yml","jvm.options","log4j2.properties"])
          names[path.join(row.path, "config", file)] = i+"-"+file
        names[path.join(row.path, "logs", "elasticsearch.log")] = i+"-elasticsearch.log"
      })
    }
    let sqlProfiles
    if (process.env.FLYENV_CAPTURE_VIEWS === "mysql-family") {
      sqlProfiles = JSON.parse(fs.readFileSync(path.join(root, "mysql-family-profiles.json"), "utf8"))
    }
    if (process.env.FLYENV_CAPTURE_VIEWS === "app-log") names["/journal-fixture/app.log"] = "app.log"
    if (process.env.FLYENV_CAPTURE_VIEWS === "minio") {
      const current = JSON.parse(fs.readFileSync(path.join(root, "minio-rows.json")))[1]
      names["/visual-fixture/minio/minio.conf"] = "minio.conf"
      names[`/visual-fixture/minio/minio-${current.version}-start-error.log`] = "minio-error.log"
    }
    if (process.env.FLYENV_CAPTURE_VIEWS === "postgresql") {
      const { base, rows } = JSON.parse(fs.readFileSync(path.join(root, "postgresql-profiles.json"), "utf8"))
      for (const row of rows) {
        const major = row.version.split(".")[0]
        if (!["17", "18"].includes(major)) throw Error("Unexpected PostgreSQL major")
        names[path.join(base, "postgresql" + major, "postgresql.conf")] = "postgresql-" + major + ".conf"
        names[path.join(base, "postgresql" + major, "postgresql.conf.default")] = "postgresql-" + major + ".default.conf"
        names[path.join(row.directory, "pg.log")] = "postgresql-" + major + ".log"
      }
    }
    if (process.env.FLYENV_CAPTURE_VIEWS === "redis") {
      for (const major of [7, 8])
        for (const suffix of [".conf", "-default.conf", ".log"]) {
          const name = "redis-" + major + suffix
          names["/redis-fixture/" + name] = name
        }
    }
    if (process.env.FLYENV_CAPTURE_VIEWS === "qdrant") {
      const { baseDir, rows, selected } = JSON.parse(fs.readFileSync(path.join(root, "qdrant-profiles.json"), "utf8"))
      const current = rows[selected]
      for (const file of ["config.yaml", "config.default.yaml"]) {
        names[path.join(path.dirname(current.bin), "config", file)] = file
      }
      for (const stream of ["out", "error"]) {
        const file = "qdrant-" + current.version + "-start-" + stream + ".log"
        names[path.join(baseDir, "qdrant", file)] = file
      }
    }
    if (process.env.FLYENV_CAPTURE_VIEWS === "rnacos") {
      const { baseDir, rows } = JSON.parse(fs.readFileSync(path.join(root, "rnacos-profiles.json"), "utf8"))
      const prefix = "rnacos-" + rows[0].version + "-start-"
      for (const file of ["rnacos.env", "rnacos.conf", prefix + "out.log", prefix + "error.log"]) {
        names[path.join(baseDir, "rnacos", file)] = file
      }
      names["/visual-static/tmpl/rnacos.env"] = "rnacos.default"
    }
    if (process.env.FLYENV_CAPTURE_VIEWS === "consul") {
      const { baseDir } = JSON.parse(fs.readFileSync(path.join(root, "consul-profiles.json"), "utf8"))
      for (const name of fs.readdirSync(root)) {
        if (/^consul(-[0-9]+\.(json|default)|\.log)$/.test(name)) names[path.join(baseDir, "consul", name)] = name
      }
    }
    if (process.env.FLYENV_CAPTURE_VIEWS === "etcd") {
      for (const name of fs.readdirSync(root)) {
        if (["etcd.yaml","etcd.yaml.default"].includes(name) || /^etcd-[0-9.]+-start-(out|error)\.log$/.test(name))
          names["/service-proof/etcd/" + name] = name
      }
    }
    ipcMain.handle("proof-file", (evt, method, name, value) => {
      let target = Object.hasOwn(names, name) ? names[name] : undefined
      if (process.env.FLYENV_CAPTURE_VIEWS === "frankenphp" &&
          ["/service-proof/frankenphp/Caddyfile", "/service-proof/frankenphp/Caddyfile.default"].includes(name)) {
        const selected = new URL(evt.senderFrame.url).searchParams.get("selected")
        if (selected === "0" || selected === "1") {
          const profiles = JSON.parse(fs.readFileSync(path.join(root, "frankenphp-profiles.json"), "utf8"))
          const version = profiles.rows[Number(selected)].version
          if (["1.10.1", "1.12.2"].includes(version)) target = version + ".Caddyfile"
        }
      }
      if (sqlProfiles) {
        const query = new URL(evt.senderFrame.url).searchParams
        const family = query.get("family")
        const series = query.get("selected")
        if (["mysql", "mariadb"].includes(family) && /^[0-9]+\.[0-9]+$/.test(series) &&
            sqlProfiles[family].rows.some(row => row.series === series)) {
          const files = new Map([["my-" + series + ".cnf", "config"], ["error.log", "error-log"], ["slow.log", "slow-log"]])
          for (const [relative, suffix] of files) {
            if (name === path.join(sqlProfiles[family].base, relative)) target = family + "-" + series + "-" + suffix + ".txt"
          }
        }
      }
      if (process.env.FLYENV_CAPTURE_VIEWS === "qdrant" && ["config.yaml", "config.default.yaml"].includes(target)
          && new URL(evt.senderFrame.url).searchParams.get("missing") === "1") {
        // AppNodeFn.fs_readFile returns an empty string on a missing file in non-strict mode.
        if (method === "exists") return false
        if (method === "read") return ""
        throw Error("Read only")
      }
      if (!target) throw Error("File outside fixture")
      const f = path.join(root, target)
      if (method === "exists") return fs.existsSync(f)
      if (method === "read") return fs.readFileSync(f, "utf8")
      if (process.env.FLYENV_CAPTURE_VIEWS === "app-log" && name === "/journal-fixture/app.log") {
        if (method === "write") return fs.writeFileSync(f, value)
        if (method === "reveal") return name
      }
      throw Error("Read only")
    })
    const w = new BrowserWindow({
      show: false,
      width: 1519,
      height: 934,
      useContentSize: true,
      frame: false,
      webPreferences: {
        offscreen: true,
        backgroundThrottling: false,
        partition: "capture",
        nodeIntegration: false,
        contextIsolation: true,
        sandbox: true,
        preload: path.join(root, "preload.cjs"),
      },
    })
    const watcher = fs.watch(path.join(root, "error.log"), () =>
      w.webContents.send("proof-change", "/visual-fixture/common/logs/error.log"),
    )
    w.webContents.on("console-message", (d) => {
      if (d.level === "error") console.error("renderer", d.message)
    })
    w.webContents.setWindowOpenHandler(() => ({ action: "deny" }))
    w.webContents.on("will-navigate", (e) => e.preventDefault())
    const js = (t) => w.webContents.executeJavaScript(t)
    const until = async (test) => {
      for (let n = 0; n < 100; n++) {
        if (await js(test).catch(() => false)) return
        await wait(100)
      }
      throw Error("UI timed out " + test + " " + (await js("document.body.innerText.slice(0,200)")))
    }
    const view = process.env.FLYENV_CAPTURE_VIEWS
    if (["bun-deno", "qdrant", "rnacos", "consul", "consul-sources", "etcd", "etcd-sources", "settings", "redis", "node-projects", "startup-group", "app-log", "postgresql", "memcached", "elasticsearch", "mailpit", "minio", "mysql-family", "nginx-window", "caddy", "apache", "apache-hosts", "frankenphp", "tools", "about", "settings-ui"].includes(view)) {
      const capture = require("./" + view + "-captures.cjs")
      await capture({ root, w, until, js, wait })
      watcher.close()
      w.destroy()
      app.exit(0)
      return
    }
    for (const [which, mode, width, height, theme] of [
      ["common-wide", "config", 1519, 934, "light"],
      ["common-narrow", "config", 860, 640, "light"],
      ["common-dark", "config", 1519, 934, "dark"],
      ["log-content", "error", 1200, 800, "light"],
      ["log-missing", "missing", 1200, 800, "light"],
      ["log-empty", "empty", 1200, 800, "light"],
      ["static-wide", "static", 1200, 800, "light"],
      ["static-reference", "static", 1024, 630, "light"],
      ["static-narrow", "static", 860, 640, "light"],
    ]) {
      if (mode === "missing") fs.rmSync(path.join(root, "absent.log"), { force: true })
      if (mode === "empty") fs.writeFileSync(path.join(root, "absent.log"), "")
      w.setContentSize(width, height)
      await w.loadFile(path.join(root, "capture-build", "index.html"), { query: { mode, theme } })
      if (mode === "config") {
        await until("document.querySelectorAll('.module-config .el-radio-button').length === 2")
        await js("document.querySelectorAll('.module-config .el-radio-button')[1].click()")
        await until("document.querySelector('.grid .el-input input')?.value==='600'")
      } else if (mode === "static") {
        await until(
          "document.querySelectorAll('.installed').length===2 && document.body.innerText.includes('1.27.4')",
        )
      } else if (mode === "empty") {
        await until(
          "window.readModel()?.length===1 && window.readModel()[0]==='' && !document.querySelector('.el-card__footer button').disabled",
        )
      } else {
        await until(
          "document.querySelector('.monaco-editor .view-lines')?.textContent.includes(" +
            JSON.stringify(mode === "error" ? "fixture-log" : "Logs") +
            ")",
        )
      }
      await wait(450)
      const state = await js("window.inspectPane()")
      console.log(which, JSON.stringify(state))
      if (
        mode === "error" &&
        (await js("readModel()[0]")) !== fs.readFileSync(path.join(root, "error.log"), "utf8")
      )
        throw Error("Wrong original log")
      if (
        mode === "missing" &&
        ((await js("readModel()[0]")) !== "No Logs" || !state.disabled.every(Boolean))
      )
        throw Error("Missing-file mismatch")
      if (mode === "empty" && ((await js("readModel()[0]")) !== "" || state.disabled.some(Boolean)))
        throw Error("Empty-file mismatch")
      if (["error", "missing", "empty"].includes(mode) && (!state.readOnly || !state.minimap))
        throw Error("Read-only Monaco or minimap missing")
      if (mode === "static" && state.installed !== 2)
        throw Error("Two real validated installations required")
      if (
        state.viewport[0] !== width ||
        state.box.height < 150 ||
        (mode === "config" &&
          (state.checked.filter(Boolean).length !== 5 || !state.values.includes("500m")))
      )
        throw Error("Unexpected render")
      fs.writeFileSync(
        path.join(root, "original-" + which + ".png"),
        (await w.webContents.capturePage(state.box)).toPNG(),
      )
      if (mode === "config" && which === "common-wide") {
        await js("document.querySelector('.el-checkbox__original').click()")
        await wait(750)
        await js("document.querySelectorAll('.module-config .el-radio-button')[0].click()")
        await until(
          "window.readModel()?.[0]?.includes('client_max_body_size 500m;') && !window.readModel()[0].includes('keepalive_timeout 600;')",
        )
        if (
          !fs
            .readFileSync(path.join(root, "sample.conf"), "utf8")
            .includes("keepalive_timeout 600;")
        )
          throw Error("Visual edit touched the fixture")
      }
    }
    watcher.close()
    w.destroy()
    app.exit(0)
  })
  .catch((e) => {
    console.error(e)
    app.exit(1)
  })
