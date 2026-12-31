// Run with node --experimental-transform-types --test tests/architecture/governance-controls.mjs
import assert from "node:assert/strict"
import { registerHooks } from "node:module"
import { setImmediate as flush } from "node:timers/promises"
import { test } from "node:test"
import { confirmedDirectory, windowsReleaseLayout } from "../../src/components/VersionManager/RemovalIdentity.ts"

const inline = code => ({ url: "data:text/javascript," + encodeURIComponent(code), shortCircuit: true })
const hooks = registerHooks({
  resolve(id, context, next) {
    if (id === "../../core/Notification") return inline("export const messageError = e => globalThis.actions.error(e)")
    if (id === "../../lang") return inline("export const registerMessages = () => {}, t = x => x")
    if (id === "../UI") return inline("export const confirm = (...args) => globalThis.actions.confirm(...args)")
    return next(id, context)
  },
})
const { installedReleaseActions } = await import("../../src/components/VersionManager/InstalledReleaseActions.ts")
hooks.deregister()

const root = "\\\\?\\C:\\FlyEnv Data"
const hash = "b".repeat(64)
const version = "1.2.3"
const receipt = directory => JSON.stringify([hash, directory])
const programs = [
  ["consul", "consul"], ["etcd", "etcd"], ["rnacos", "rnacos"],
  ["temporal", "temporal-server"], ["temporal-cli", "temporal"],
]

test("Windows private package and desktop receipts are not interchangeable", () => {
  for (const [id, program] of programs) {
    const layout = windowsReleaseLayout(id, program, program + ".exe")
    const make = installDir => ({ installDir, bin: installDir + "\\" + program + ".exe", version })
    const desktop = make(root + "\\app\\" + id + "\\" + version)
    const local = make(root + "\\data\\" + id + "\\packages\\" + program + "-" + version)
    const token = receipt(desktop.installDir)
    assert.equal(confirmedDirectory(token), desktop.installDir)
    for (const item of [desktop, local]) {
      assert.equal(layout.release(item), version)
      assert.equal(layout.release({ ...item, version: undefined }), version)
      assert.equal(layout.matches(item.installDir, item.bin, version), true)
      assert.equal(layout.matches(item.installDir, item.bin + ".bak", version), false)
      assert.equal(layout.belongs(item, "1.2.4", token), false)
    }
    assert.equal(layout.belongs(desktop, version, token), true)
    assert.equal(layout.belongs(desktop, version, hash), false)
    assert.equal(layout.belongs(local, version, token), false)
    assert.equal(layout.belongs(local, version, hash), true)
    assert.equal(layout.belongs(desktop, version, receipt(desktop.installDir.replace("C:", "D:"))), false)
    assert.equal(layout.belongs({ ...desktop, bin: local.bin }, version, token), false)
  }
  for (const invalid of [undefined, "[", "null", "{}", '["not-a-receipt"]', receipt("relative"), receipt(null)]) {
    assert.equal(confirmedDirectory(invalid), undefined)
  }
})

function setup(options = {}) {
  const calls = []
  const installDir = options.dir ?? root + "\\app\\temporal-cli\\" + version
  const item = { installDir, bin: installDir + "\\temporal.exe", version }
  const token = receipt(installDir)
  const layout = windowsReleaseLayout("temporal-cli", "temporal", "temporal.exe")
  let current = true
  globalThis.actions = {
    confirm: async (title, text) => {
      calls.push(["confirm", title, text])
      return options.accept
    },
    error: e => calls.push(["error", e.message]),
  }
  const table = {
    provider: {
      directories: {
        get: () => options.dirs ?? [],
        save: async (dirs, original) => calls.push(["save", dirs, original]),
        refresh: async () => calls.push(["refresh"]),
      },
      notes: {
        get: () => "keep=safe",
        save: async (bin, text) => {
          calls.push(["note", bin, text])
          if (options.fail) throw new Error("write failed")
        },
      },
    },
    list: {
      running: () => true, service: () => item,
      serviceAction: async (...args) => calls.push(["stop", ...args]),
    },
  }
  const identity = async v => {
    calls.push(["identity", v])
    return options.stale ? receipt(installDir + ".old") : token
  }
  const source = { uninstall: async row => calls.push(["uninstall", row]) }
  const dialog = { ask: async (row, note, inspect) => calls.push(["reveal", row.bin, note, await inspect()]) }
  const menu = installedReleaseActions(table, identity, source, dialog, layout, () => current)(item)
  assert.deepEqual(menu.map(row => row.id), ["delete-version"])
  return { calls, item, token, press: menu[0].run, unload: () => { current = false } }
}

test("Desktop delete works before opening online versions, deduplicates and rejects late receipts", async () => {
  const action = setup()
  action.press()
  action.press()
  await flush()
  assert.deepEqual(action.calls, [
    ["identity", version],
    ["uninstall", { version, url: "", installed: true, managed: true, removalIdentity: action.token }],
  ])
  const late = setup()
  late.press()
  late.unload()
  await flush()
  assert.deepEqual(late.calls, [["identity", version]])
  for (const options of [{ dir: "C:\\tools" }, { stale: true }]) {
    const other = setup(options)
    other.press()
    await flush()
    assert.deepEqual(other.calls.at(-1), ["reveal", other.item.bin, "keep=safe", false])
    assert.equal(other.calls.length, options.stale ? 2 : 1)
  }
})

test("Custom directory confirmation only unbinds its entry and note, refreshes after a failed note update", async () => {
  const dir = "D:\\external dir"
  const dirs = [dir, "D:\\other"]
  const cancelled = setup({ dir, dirs, accept: false })
  cancelled.press()
  await flush()
  assert.equal(cancelled.calls.length, 1)
  assert.match(cancelled.calls[0][2], /keep=safe/)
  for (const fail of [false, true]) {
    const action = setup({ dir, dirs, accept: true, fail })
    action.press()
    await flush()
    assert.deepEqual(action.calls.slice(1), [
      ["stop", "stop", action.item.bin, true], ["save", [dirs[1]], dirs],
      ["note", action.item.bin, ""], ["refresh"], ...(fail ? [["error", "write failed"]] : []),
    ])
  }
})
