import { mount, signal, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import VersionManager, { versionQueryMessages } from "../../src/components/VersionManager/Index"
import type { StaticSource, StaticVersion, Transfer } from "../../src/components/VersionManager/Provider"

// Deterministic transport ticks for the exact production table. Publication,
// actual bytes and process ownership are checked separately against real packages.
function Probe() {
  const rows = signal<StaticVersion[]>([
    ["Elasticsearch", "8.19.27"], ["MeiliSearch", "1.24.0"],
    ["Typesense", "30.2"], ["ZincSearch", "0.4.10"],
    ["Consul", "2.1.1"], ["Etcd", "3.7.5"], ["R-Nacos", "0.8.10"],
    ["Temporal", "1.33.0"], ["Temporal CLI", "1.11.0"],
  ].map(([name, v]) => ({ name: name + "-" + v, version: v!, url: "fixture:" + v, installed: false })))
  const transfers = signal(new Map<string, Transfer>())
  const progress = (version: string, bytes: number, total: number | null, state: Transfer["state"] = "downloading") => {
    transfers.set(new Map(transfers()).set(version, {
      version, state, bytes, total, percent: total ? bytes * 100 / total : null, speed: 0,
      sha256: null, error: null, warning: null, metadataSource: null,
    }))
  }
  const loading = signal(false)
  const source: StaticSource = {
    catalog: rows, loading, error: () => "", enter: () => () => {},
    transfer: () => null, active: () => transfers().size > 0, busy: () => false,
    forRow: row => ({
      active: () => transfers().get(row.version)?.state === "downloading",
      busy: () => false, transfer: () => transfers().get(row.version) ?? null,
      cancel: async () => { throw Error("No cancellation action in the original table") },
    }),
    refresh: async () => { rows.update(items => [...items]) },
    download: async row => progress(row.version, 0, null),
    cancel: async () => { throw Error("Unexpected global cancellation") },
    uninstall: async () => { throw Error("Unexpected removal") },
  }
  const tick = (bytes: number, total: number | null, state?: Transfer["state"]) => {
    for (const version of transfers().keys()) progress(version, bytes, total, state)
    if (state === "installed") rows.update(items => items.map(item =>
      transfers().has(item.version) ? { ...item, installed: true } : item))
  }
  return <View class="flex-1 p-4 bg-background">
    <VersionManager provider={{ static: source, inlineProgress: true, insetLibrary: true, queryMessages: versionQueryMessages }} />
    <View class="flex-row gap-2 py-2">
      <Action id="unknown-bytes" label="Received" onPress={() => tick(1024, null)} />
      <Action id="known-total" label="Partial" onPress={() => tick(1024, 4096)} />
      <Action id="loading" label="Query" onPress={() => { rows.set([]); loading.set(true) }} />
      <Action id="empty" label="Empty" onPress={() => loading.set(false)} />
      <Action id="rejected" label="Failed" onPress={() => tick(0, null, "error")} />
      <Action id="published" label="Published" onPress={() => tick(4096, 4096, "installed")} />
    </View>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
