import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import ServiceManager from "../../src/components/ServiceManager/Index"
import type { ServiceManagerProvider } from "../../src/components/ServiceManager/Provider"
import { Action } from "../../src/components/UI/index"

function Probe() {
  const opened = signal("")
  const duplicate = signal(false)
  const base = "/private/tmp/flyenv-search-preview/app/elasticsearch/"
  const provider: ServiceManagerProvider = {
    name: "Elasticsearch",
    keepColumns: true,
    issueDetails: { neutralPath: false },
    pathOverflow: true,
    installations: () => (duplicate() ? ["/a", "/b"] : ["/a"]).map(bin => ({
      bin, installDir: base + "v9.4.4" + bin, source: "PoC", version: "9.4.4",
    })),
    issues: () => [base + "v8.19.27", "/opt/e", base + "long/fourth"].map((installDir, i) => ({
      bin: "/bad" + i,
      source: "Custom",
      installDir,
      error: { code: "version", message: "Missing dependency " + i },
    })),
    selected: () => "/a",
    selectVersion: () => {},
    fetching: () => false,
    scan: async () => {},
    openInstallation: async bin => { opened.set(bin) },
    notes: { get: () => "", save: async () => {} },
    environment: true,
    aliases: true,
    service: { status: () => null, busy: () => false, run: async () => {} },
  }
  return <View class="flex-1">
    <ServiceManager provider={provider} />
    <Text testID="away">{"Opened " + opened()}</Text>
    <Action id="duplicate" label="Duplicate" onPress={() => duplicate.set(!duplicate())} />
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
