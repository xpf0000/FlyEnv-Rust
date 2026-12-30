import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import type { BrewFormulaSnapshot, BrewUpgradeCatalog, PackageRow } from "../../src/bridge"
import { Action } from "../../src/components/UI"
import VersionManager from "../../src/components/VersionManager/Index"
import { PackageSources } from "../../src/components/VersionManager/PackageSources"
import { locale } from "../../src/lang"

const bin = "/opt/homebrew/bin/brew"
const cellar = "/opt/homebrew/Cellar"
const tap = "shivammathur/php/php@8.4"
const formula = "homebrew/core/php"
const php: PackageRow = {
  name: "php", version: "8.5.12", installed: ["8.4.1", "8.4.2"], active: null, installationKnown: true,
}
const sibling = { ...php, name: tap, version: "8.4.23", installed: ["8.4.22"] }
const other: PackageRow = { ...php, name: "php@8.3", version: "8.3.32", installed: [] }
const composer = { ...php, name: "composer", version: "2.9.0", installed: ["2.8.7"] }

function snapshot(row: PackageRow, reason?: string): BrewFormulaSnapshot {
  const rack = cellar + "/" + row.name.split("/").at(-1)
  return {
    identity: { bin, cellar, arch: "arm64", prefix: "/opt/homebrew" },
    formula: row.name.includes("/") ? row.name : "homebrew/core/" + row.name,
    tap: row.name.includes("/") ? row.name.split("/").slice(0, 2).join("/") : "homebrew/core",
    installedVersions: row.installed, availableVersion: row.version + "_1", reason,
    kegs: row.installed.map(version => rack + "/" + version), affectedRacks: [rack],
    pinned: reason === "pinned", eligible: !reason, outdated: reason !== "latest",
    fingerprint: "receipt-" + row.name,
  }
}

function sources(read: () => PackageRow[], updates: (path: string, names: string[]) => Promise<BrewUpgradeCatalog>) {
  return new PackageSources("macos", false, {
    packageManagers: async () => ({ brew: true, port: true }),
    packageCatalog: async () => ({
      program: { path: bin, elevated: false }, rows: read(), warnings: [],
    }),
    brewUpdates: updates,
  })
}

async function contracts() {
  const assert = (condition: unknown, detail: string) => { if (!condition) throw Error(detail) }
  const failed = { rows: [], failures: [{ formula, error: "metadata unavailable" }] }
  const good = { rows: [snapshot(php), snapshot(sibling)], failures: [] }
  let installed = [other]
  const requested: string[][] = []
  let response = async (): Promise<BrewUpgradeCatalog> => good
  const source = sources(() => installed, async (path, names) => {
    assert(path === bin, "wrong brew prefix")
    requested.push(names)
    return response()
  })
  const updates = source.brew.updates!
  assert(await source.load("brew"), "empty directory")
  assert(!requested.length, "queried uninstalled formula")
  installed = [php, sibling, other, { ...php, installationKnown: false, name: "unverified" },
    ...["-v", "a/b", "a//b", "../bad", "bad@x@y", "x/y/z/w"].map(name => ({ ...php, name }))]
  assert(await source.load("brew", true), "initial metadata")
  assert(requested[0].join() === "php," + tap, "invalid or missing query targets")
  assert(updates.get("php")?.formula === formula && updates.get(tap)?.formula === tap, "wrong tap")
  assert(await source.load("port") && requested.length === 1, "MacPorts queried brew")
  response = async () => ({ rows: [snapshot(sibling)], failures: failed.failures })
  assert(!await source.load("brew", true), "partial read reported success")
  assert(!updates.get("php") && !!updates.get(tap) && updates.error().includes(formula), "partial metadata")
  response = async () => failed
  assert(!await source.load("brew") && !updates.get(tap) && !!updates.error(), "total failure kept stale data")
  response = async () => { throw Error("metadata worker exited") }
  assert(!await source.load("brew") && updates.error().includes("worker exited"), "transport failure")
  assert(!source.brew.error() && source.brew.data()?.rows[0].name === "php", "base hidden by metadata")
  let release!: (value: BrewUpgradeCatalog) => void
  response = () => new Promise(resolve => { release = resolve })
  const stale = source.load("brew")
  assert(source.brew.fetching() && !source.brew.loading(), "cached metadata read missing busy state")
  response = async () => good
  const parallel = sources(() => [composer], async () => ({ rows: [snapshot(composer)], failures: [] }))
  assert(await parallel.load("brew"), "independent catalog")
  assert(await source.load("brew", true), "forced refresh after failure")
  release(failed)
  assert(!await stale && !!updates.get("php") && !updates.error(), "stale failure replaced current rows")
  assert(parallel.brew.updates?.get("composer")?.installedVersions[0] === "2.8.7", "shared module state")
  response = () => new Promise(resolve => { release = resolve })
  const old = source.load("brew")
  let finish!: (value: BrewUpgradeCatalog) => void
  response = () => new Promise(resolve => { finish = resolve })
  const newest = source.load("brew")
  release(good)
  assert(await old, "older success lost its own result")
  assert(source.brew.fetching(), "older response stopped the active refresh")
  finish(failed)
  assert(!await newest && !source.brew.fetching(), "new failure kept refresh active")
  assert(!updates.get("php") && !!updates.error(), "older success replaced current failure")
  installed = [other]
  const queried = requested.length
  assert(await source.load("brew", true) && !updates.error() && requested.length === queried, "empty refresh")
  installed = [php]
  response = async () => good
  assert(await source.load("brew", true) && !updates.get(tap), "unrequested snapshot leaked")
  response = () => new Promise(resolve => { release = resolve })
  const detached = source.load("brew")
  source.dispose()
  release(good)
  assert(!await detached && !updates.get("php"), "disposed catalog updated")
  parallel.dispose()
}

function Catalog(p: { mode: string }) {
  const mode = p.mode
  const dark = mode === "dark"
  locale.set(dark ? "zh-CN" : "en")
  const event = signal("idle")
  const busy = signal(false)
  const compact = mode === "composer" || mode === "kept" || mode === "revision"
  let revision = 0
  const catalogs = sources(
    () => compact ? [composer] : [php, other, sibling],
    async () => {
      if (mode === "composer") return { rows: [snapshot(composer)], failures: [] }
      if (mode === "revision") return { rows: [snapshot({ ...composer, installed: ["2.9.0"] })], failures: [] }
      if (mode === "kept") return { rows: [snapshot({ ...composer, installed: ["2.8.7", "2.9.0"] }, "latest")], failures: [] }
      if (mode === "partial") return { rows: [snapshot(php, "identity")], failures: [{ formula: tap, error: "metadata query timed out" }] }
      if (mode === "offline") throw Error("catalog worker exited")
      if (mode === "refresh") {
        const receipt = { ...snapshot(php), fingerprint: "generation-" + (++revision) }
        event.set("loaded " + revision)
        return { rows: [receipt, snapshot(sibling)], failures: [] }
      }
      return { rows: [snapshot(php, mode === "disabled" ? "disabled" : undefined), snapshot(sibling, "pinned")], failures: [] }
    },
  )
  catalogs.choose("brew")
  const operations = {
    brewBusy: busy,
    prepare: () => {},
    run: (_: string, row: PackageRow) => event.set("run " + row.name),
    upgrade: mode === "ordinary" ? undefined : (row: PackageRow, info: BrewFormulaSnapshot) =>
      event.set("update " + row.name + " " + info.availableVersion),
    cleanup: mode === "ordinary" ? undefined : (row: PackageRow, info: BrewFormulaSnapshot) =>
      event.set("cleanup " + row.name + " " + info.fingerprint),
  }
  return (
    <View class="flex-1 bg-background pt-[78px] pr-[22px] pb-5" style={{ paddingLeft: dark ? 59 : 294 }}>
      <VersionManager provider={{ catalogs, operations }} />
      <View class="flex-row items-center gap-3">
        <Action id="toggle-busy" label="Toggle busy" onPress={() => busy.set(!busy())} />
        <If when={mode === "refresh"}>
          <Action id="queue-refresh" label="Queue refresh"
            onPress={() => { setTimeout(() => void catalogs.load("brew", true), 900) }} />
        </If>
        <Text>{event()}</Text>
      </View>
    </View>
  )
}

function Probe() {
  const mode = signal("")
  const result = signal("")
  return (
    <If when={!!mode()} else={
      <View class="flex-1">
        <Each of={["php", "composer", "kept", "partial", "disabled", "offline", "ordinary", "refresh", "dark", "revision"]}>
          {item => <Action id={item()} label={item()} onPress={() => mode.set(item())} />}
        </Each>
        <Action id="contracts" label="Contracts"
          onPress={() => void contracts().then(() => result.set("passed"), error => result.set(String(error)))} />
        <Text>{result()}</Text>
      </View>
    }>
      <Catalog mode={mode()} />
    </If>
  )
}

mount(() => <Window id="main">{Probe}</Window>)
