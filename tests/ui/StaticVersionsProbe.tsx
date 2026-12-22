import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import VersionManager from "../../src/components/VersionManager/Index"
import type {
  StaticVersion,
  StaticSource,
  Transfer,
} from "../../src/components/VersionManager/Provider"
import { Action, confirm } from "../../src/components/UI/index"

function Probe() {
  const catalog = signal<StaticVersion[]>([
    { version: "7.0", url: "https://example.invalid/old", installed: true, name: "Fixture-7.0" },
    {
      version: "8.0.1.2.3",
      url: "https://example.invalid/new",
      installed: false,
      name: "Fixture-8.0.1.2.3",
    },
    { version: "9", url: "https://example.invalid/mirror-a", installed: false, name: "Mirror-A" },
    { version: "9", url: "https://example.invalid/mirror-b", installed: false, name: "Mirror-B" },
    { version: "10", url: "existing", installed: true, managed: false, name: "External" },
  ])
  const transfer = signal<Transfer | null>(null),
    message = signal("")
  const catalogError = signal("")
  const source: StaticSource = {
    catalog,
    transfer,
    active: () => transfer()?.state === "verifying" || transfer()?.state === "downloading",
    busy: () => false,
    loading: () => false,
    error: catalogError,
    enter: () => () => {},
    refresh: async () => {
      catalogError.set("")
      catalog.set([])
    },
    async download(item) {
      message.set("started " + item.url)
      transfer.set({
        version: item.version,
        url: item.url,
        state: "verifying",
        bytes: 500,
        total: 500,
        percent: 100,
        speed: 0,
        warning: null,
        error: null,
        sha256: null,
        metadataSource: null,
      })
    },
    async cancel() {
      transfer.set({ ...transfer()!, state: "cancelled" })
    },
    async uninstall(item) {
      if (!(await confirm("Uninstall", item.url))) return
      catalog.update((rows) =>
        rows.map((row) => (row.url === item.url ? { ...row, installed: false } : row)),
      )
      message.set("removed " + item.url)
    },
  }
  const publish = () => {
    catalog.update((rows) =>
      rows.map((row) => (row.url === transfer()?.url ? { ...row, installed: true } : row)),
    )
    transfer.set({ ...transfer()!, state: "installed" })
  }
  return (
    <View class="flex-1">
      <VersionManager provider={{ static: source }} />
      <Action
        id="catalog-error"
        label="Simulate failed catalog"
        onPress={() => {
          catalogError.set("Catalog offline")
          catalog.set([])
        }}
      />
      <Action id="unknown" label="Unknown" onPress={() =>
        transfer.set({ ...transfer()!, state: "downloading", bytes: 0, total: null, percent: null })} />
      <Action id="received" label="Received" onPress={() =>
        transfer.set({ ...transfer()!, bytes: 1024 })} />
      <Action id="known" label="Known" onPress={() =>
        transfer.set({ ...transfer()!, bytes: 1024, total: 4096, percent: 25 })} />
      <Action id="publish" label="Publish" onPress={publish} />
      <Text>{message()}</Text>
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)
