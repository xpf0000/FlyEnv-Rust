import { expect, test } from "nsh/test"
import catalog from "../../contracts/openclaw-commands.json"
import { locale } from "../../src/lang"
import { label } from "../../src/modules/OpenClaw/lang"
import { dashboardUrl } from "../../src/modules/OpenClaw/Service"
import { createState } from "../../src/modules/OpenClaw/State"

const gateway = { running: false, stopped: true, installed: true, dashboard: "", status: "RPC probe: failed" }
const path = { index: 0, name: "openclaw.json", path: "/profile/.openclaw/openclaw.json" }
function create(status: () => Promise<typeof gateway>, current = () => true) {
  const state = createState(current, {} as Parameters<typeof createState>[1],
    { active: () => false } as Parameters<typeof createState>[2])
  const calls: string[] = []
  state.client.specific = (async (method: string) => {
    calls.push(method)
    if (method === "checkInstalled") return "OpenClaw 2026.7.1-2"
    if (method === "getConfigPath") return [path]
    if (method === "gatewayStatus") return status()
    throw Error(method)
  }) as typeof state.client.specific
  return { state, calls }
}

test("OpenClaw preserves the backup actions, command flags and both language packs", () => {
  const groups = catalog.categories
  const commands = groups.flatMap(group => group.commands)
  expect(groups.length).toBe(14)
  expect(new Set(commands.map(item => item.label)).size).toBe(119)
  expect(commands.filter(item => item.needInput).length).toBe(43)
  expect(commands.filter(item => "needRefresh" in item && item.needRefresh).map(item => item.label)).toEqual([
    "openclaw gateway install", "openclaw gateway uninstall", "openclaw gateway start",
    "openclaw gateway stop", "openclaw gateway restart", "openclaw update",
  ])
  const backup = groups.find(group => group.nameKey === "openclaw.category.backup")
  expect(backup?.commands.map(item => item.descriptionKey)).toEqual([
    "openclaw.cmd.backupCreate", "openclaw.cmd.backupVerify", "openclaw.cmd.update",
    "openclaw.cmd.updateStatus", "openclaw.cmd.updateDryRun",
  ])
  const before = locale()
  try {
    for (const lang of ["en", "zh-CN"] as const) {
      locale.set(lang)
      for (const key of [...groups.map(g => g.nameKey), ...commands.map(item => item.descriptionKey)]) {
        expect(label(key).length > 0 && label(key) !== "openclaw." + key).toBe(true)
      }
      expect(label("openclaw.cmd.update")).toBe(lang === "en" ? "Update OpenClaw" : "更新OpenClaw")
    }
  } finally { locale.set(before) }
})

test("OpenClaw Dashboard accepts web URLs and rejects other protocols and credentials", () => {
  for (const url of ["http://127.0.0.1:18789/", "https://[::1]:18801/gui?mode=local"]) {
    expect(dashboardUrl(url)).toBe(url)
  }
  for (const url of ["", "file:///tmp/info", "ssh://localhost", "http://user:pass@local", "https://", "http://bad port"]) {
    expect(dashboardUrl(url)).toBe("")
  }
})

test("OpenClaw merges concurrent refreshes, keeps config on gateway failure, and retries", async () => {
  let failed = true
  const { state, calls } = create(async () => {
    if (failed) throw Error("status unavailable")
    return gateway
  })
  const first = state.refresh()
  expect(first === state.refresh()).toBe(true)
  expect(await first).toBe(false)
  expect(calls).toEqual(["checkInstalled", "gatewayStatus", "getConfigPath"])
  expect(state.config()?.name).toBe("openclaw.json")
  expect(state.installed()).toBe(true)
  expect(state.service.disabledReason()).toBe("serviceStatusUnavailable")
  failed = false
  expect(await state.refresh()).toBe(true)
  expect(state.service.disabled()).toBe(false)
})

test("OpenClaw suppresses repeated clicks and applies the confirmed Dashboard", async () => {
  const { state } = create(async () => gateway)
  await state.refresh()
  let count = 0
  state.client.specific = (async (method: string) => {
    if (method !== "setGateway") throw Error(method)
    count++
    return { ...gateway, running: true, stopped: false, dashboard: "http://127.0.0.1:18789/" }
  }) as typeof state.client.specific
  state.service.toggle()
  state.service.toggle()
  expect(state.service.disabled()).toBe(true)
  await Promise.resolve()
  expect(count).toBe(1)
  expect(state.running()).toBe(true)
  expect(state.gateway()?.dashboard).toBe("http://127.0.0.1:18789/")
})

test("OpenClaw ignores a refresh completed after disposal", async () => {
  let current = true
  const { state } = create(async () => gateway, () => current)
  const loading = state.refresh()
  current = false
  expect(await loading).toBe(false)
  expect(state.installed()).toBe(false)
  expect(state.config()).toBe(undefined)
})

test("OpenClaw keeps a successful gateway snapshot when a later version check fails", async () => {
  const { state } = create(async () => gateway)
  const read = state.client.specific
  let broken = false
  state.client.specific = (async (method, args) => {
    if (method === "checkInstalled") {
      if (broken) throw Error("version unavailable")
      return ""
    }
    return read(method, args)
  }) as typeof read
  await state.refresh()
  expect(state.version()).toBe("")
  broken = true
  expect(await state.refresh()).toBe(false)
  expect(state.version()).toBe(null)
  expect(state.gateway()?.installed).toBe(true)
  expect(state.service.disabledReason()).toBe("serviceStatusUnavailable")
})

test("OpenClaw never offers a second install using an old missing gateway after a failed refresh", async () => {
  let failed = false
  const { state } = create(async () => {
    if (failed) throw Error("stale")
    return { ...gateway, installed: false }
  })
  expect(await state.refresh()).toBe(true)
  expect(state.gateway()?.installed).toBe(false)
  failed = true
  expect(await state.refresh()).toBe(false)
  expect(state.gateway()).toBe(null)
  expect(state.service.disabledReason()).toBe("serviceStatusUnavailable")
  state.installGateway()
})
