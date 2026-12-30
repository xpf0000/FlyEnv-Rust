import { RedisSelection } from "../../src/modules/Redis/Selection"
import { versionTabs } from "../../src/components/VersionManager/Navigation"
import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI/index"
import {
  ManagerCatalog,
  packageCommand,
  PackageSources,
  platformSources,
  type Manager,
} from "../../src/components/VersionManager/PackageSources"
import type { StaticSource } from "../../src/components/VersionManager/Provider"
import VersionManager from "../../src/components/VersionManager/Index"
import type { PackageCatalog, PackageRow } from "../../src/bridge"

const row = (name: string): PackageRow => ({
  name,
  version: "7.4",
  installed: ["7.2"],
  active: null,
  installationKnown: true,
})
const value = (name: string): PackageCatalog => ({ rows: [row(name)], warnings: [] })

async function contracts() {
  const assert = (ok: unknown, msg: string) => {
    if (!ok) throw Error(msg)
  }
  assert(
    platformSources("windows", true).join() === "static" &&
      !platformSources("windows", false).length,
    "Windows providers",
  )
  assert(
    platformSources("linux", false).join() === "brew" &&
      platformSources("macos", true).join() === "static,brew,port",
    "Unix providers",
  )
  assert(
    packageCommand("brew", row("org/tap/redis@7")) === "brew uninstall org/tap/redis@7",
    "tap command",
  )
  assert(
    !packageCommand("port", { ...row("redis"), installationKnown: false }) &&
      !packageCommand("brew", row("-unchecked")),
    "unknown or invalid command",
  )
  assert(packageCommand("port", row("redis"), {path: "/opt/local/bin/port", elevated: true}) ===
    "/usr/bin/sudo /opt/local/bin/port clean -v redis\n/usr/bin/sudo /opt/local/bin/port uninstall --follow-dependents -v redis", "system MacPorts privileges")
  let resolve!: (value: PackageCatalog) => void,
    reject!: (error: Error) => void,
    count = 0
  const catalog = new ManagerCatalog(() => {
    count++
    return new Promise((yes, no) => {
      resolve = yes
      reject = no
    })
  })
  const first = catalog.load(),
    repeat = catalog.load(),
    refresh = catalog.load(true)
  assert(first === repeat && refresh === catalog.load(true), "coalesced reads")
  await Promise.resolve()
  resolve(value("first"))
  await first
  await Promise.resolve()
  resolve(value("second"))
  await refresh
  assert(catalog.data()?.rows[0].name === "second" && count === 2, "queued explicit refresh")
  const failed = catalog.load(true)
  await Promise.resolve()
  reject(Object.assign(Error("probe unavailable"), { code: "managerFailed" }))
  await failed
  assert(
    catalog.data()?.rows[0].name === "second" && catalog.error()?.code === "managerFailed",
    "failed refresh retained rows",
  )
  const empty = catalog.load(true)
  await Promise.resolve()
  resolve({ rows: [], warnings: ["partial summary"] })
  await empty
  assert(
    !catalog.error() && !catalog.data()?.rows.length && catalog.data()?.warnings.length === 1,
    "updated empty / partial data",
  )
  const late = catalog.load(true)
  await Promise.resolve()
  catalog.dispose()
  resolve(value("late"))
  await late
  assert(!catalog.data()?.rows.length, "disposed controller ignored late read")
  let detect!: (value: { brew: boolean; port: boolean }) => void
  const provider = new PackageSources("macos", false, {
    packageManagers: () =>
      new Promise((yes) => {
        detect = yes
      }),
    packageCatalog: async () => value("x"),
  })
  provider.detectDefault()
  provider.choose("brew")
  detect({ brew: false, port: true })
  await Promise.resolve()
  assert(provider.selected() === "brew", "late manager probe overwrote user")
  let active = true
  let disk = { dirs: ["/fixture"], notes: { "/a": "first" }, selected: "/a" }
  let release!: () => void
  let started!: () => void
  const firstWrite = new Promise<void>(yes => { started = yes })
  const writes: string[] = []
  const store = {
    read: async () => ({ ...disk }),
    save: async (next: typeof disk) => {
      writes.push(next.selected)
      if (next.selected === "/failed") throw Error("Write denied")
      if (next.selected === "/b") {
        started()
        await new Promise<void>(yes => { release = yes })
      }
      disk = next
      return disk
    },
  }
  const oldSelection = new RedisSelection(store, () => active)
  await oldSelection.load()
  try { await oldSelection.choose("/failed", () => true) } catch {}
  assert(oldSelection.confirmed() === "/a", "failed save replaced confirmed selection")
  await oldSelection.choose("/unverified", () => false)
  const firstSave = oldSelection.choose("/b", () => true)
  await firstWrite
  const staleSave = oldSelection.choose("/c", () => true)
  active = false
  const newSelection = new RedisSelection(store, () => true)
  const readAfterWrite = newSelection.load()
  release()
  await Promise.all([firstSave, staleSave, readAfterWrite])
  assert(writes.join() === "/failed,/b" && oldSelection.confirmed() === "/a", "disposed owner saved or applied a late selection")
  assert(newSelection.confirmed() === "/b" && disk.dirs[0] === "/fixture" && disk.notes["/a"] === "first", "new runtime did not observe the last committed choice")
  const emptyRedis = versionTabs(true)
  emptyRedis.scanned("")
  assert(emptyRedis.tab() === "versions", "empty Redis selects Versions")
  const installedRedis = versionTabs(true)
  installedRedis.scanned("/fixture/redis")
  assert(installedRedis.tab() === "service", "installed Redis keeps Service")
  const manualRedis = versionTabs(true)
  manualRedis.choose("config")
  manualRedis.scanned("")
  assert(manualRedis.tab() === "config", "manual page survives late selection")
  const windowsRedis = versionTabs(false)
  windowsRedis.scanned("")
  assert(windowsRedis.tab() === "service", "missing Windows provider has no Versions page")
  const recovered = new PackageSources("macos", false, {
    packageManagers: async () => {
      throw Error("Managers unavailable")
    },
    packageCatalog: async () => value("recovered"),
  })
  recovered.detectDefault()
  await Promise.resolve()
  await Promise.resolve()
  assert(
    recovered.discoveryError() && recovered.selected() === "brew",
    "default after discovery failure",
  )
  await recovered.load("brew")
  assert(!recovered.discoveryError(), "successful catalog clears detection failure")
}

function Probe() {
  const result = signal(""),
    show = signal(true),
    calls = signal({ brew: 0, port: 0 })
  const provider = new PackageSources("macos", false, {
    packageManagers: async () => ({ brew: false, port: true }),
    packageCatalog: async (source: Manager) => {
      calls.update((value) => ({ ...value, [source]: value[source] + 1 }))
      if (source === "port") return {
        rows: [row("redis"), { ...row("redis7"), installed: [], installationKnown: false }],
        warnings: ["Fixture summary"],
        ...(calls().port > 1 ? {program: {path: "/private/Test Prefix/bin/port", elevated: false}} : {}),
      }
      if (calls().brew === 1)
        throw Object.assign(Error("No fixture manager"), { code: "managerMissing" })
      return { rows: [row("core/redis"), row("team/tap/redis")],
        warnings: ["catalogFormat: Unrequested Homebrew formula", "catalogFormat: Missing Homebrew metadata for team/tap/redis"] }
    },
  })
  const legacy = signal(false),
    windows = signal(false)
  const oldStatic: StaticSource = {
    catalog: () => [],
    transfer: () => null,
    loading: () => false,
    busy: () => false,
    active: () => false,
    error: () => "",
    enter: () => () => {},
    refresh: async () => {},
    download: async () => {},
    uninstall: async () => {},
    cancel: async () => {},
  }
  return (
    <View class="flex-1">
      <If when={show()}>
        <VersionManager
          provider={
            windows()
              ? {
                  title: "Windows fixture",
                  static: oldStatic,
                  catalogs: new PackageSources("windows", true, {
                    packageManagers: async () => ({ brew: false, port: false }),
                    packageCatalog: async () => value("x"),
                  }),
                }
              : legacy()
                ? {
                    static: oldStatic,
                    brew: { formula: "legacy", run: (action) => result.set("legacy-" + action) },
                  }
                : { catalogs: provider }
          }
        />
      </If>
      <Text>{"reads " + calls().brew + "/" + calls().port}</Text>
      <Text>{result()}</Text>
      <View class="flex-row">
        <Action label="Windows provider" onPress={() => windows.set(true)} />
        <Action label="Legacy provider" onPress={() => legacy.set(true)} />
        <Action label="Toggle page" onPress={() => show.set(!show())} />
        <Action
          label="Contracts"
          onPress={() =>
            void contracts().then(
              () => result.set("Catalog contracts passed"),
              (err) => result.set(String(err)),
            )
          }
        />
      </View>
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)
