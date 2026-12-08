import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import ModulePage from "../../src/components/ModulePage/Index"
import ServiceManager from "../../src/components/ServiceManager/Index"
import type {
  InstalledVersion,
  ProcessStatus,
  ServiceManagerProvider,
} from "../../src/components/ServiceManager/Provider"
import VersionManager from "../../src/components/VersionManager/Index"
import type {
  StaticVersion,
  VersionManagerProvider,
} from "../../src/components/VersionManager/Provider"
import { Action } from "../../src/components/UI/index"

function fixture(name: string, version: string, writable: boolean) {
  const row: InstalledVersion = {
    bin: "/fixture/" + name,
    installDir: "/fixture",
    source: "Independent",
    version,
  }
  const selected = signal("")
  const state = signal<ProcessStatus>({ state: "stopped", bin: null, pid: null, error: null })
  const catalog = signal<StaticVersion[]>([
    { version, url: "https://example.invalid/" + name, installed: false },
  ])
  const calls = signal<string[]>([])
  const service: ServiceManagerProvider = {
    name,
    installations: () => [row],
    fetching: () => false,
    selected,
    selectVersion: (value) => selected.set(value),
    scan: async () => {
      calls.update((prev) => [...prev, "scan"])
    },
    service: writable
      ? {
          status: state,
          busy: () => false,
          run: async (action, bin) => {
            calls.update((prev) => [...prev, action])
            state.set({
              state: action === "stop" ? "stopped" : "running",
              bin,
              pid: action === "stop" ? null : 17,
              error: null,
            })
          },
        }
      : undefined,
  }
  const versions: VersionManagerProvider = {
    static: {
      catalog,
      transfer: () => null,
      loading: () => false,
      busy: () => false,
      active: () => false,
      error: () => "",
      enter: () => () => {},
      refresh: async () => {},
      download: async (item) => {
        calls.update((prev) => [...prev, "download"])
        catalog.set([{ ...item, installed: true }])
      },
      uninstall: async (item) => {
        calls.update((prev) => [...prev, "uninstall"])
        catalog.set([{ ...item, installed: false }])
      },
      cancel: async () => {},
    },
  }
  return { name, service, versions, calls }
}
function Harness() {
  const first = fixture("First", "7.4", true),
    second = fixture("Second", "8.0", false)
  const current = signal(first),
    tab = signal("services")
  return (
    <View class="flex-1">
      <View class="flex-row">
        <Action label="First provider" onPress={() => current.set(first)} />
        <Action label="Second provider" onPress={() => current.set(second)} />
        <Text>{first.calls().join(",") + "|" + second.calls().join(",")}</Text>
      </View>
      <ModulePage
        id="fixture-tabs"
        selected={tab()}
        onChange={(id) => tab.set(id)}
        tabs={[
          {
            id: "services",
            title: () => "Services",
            page: () => <ServiceManager provider={current().service} />,
          },
          {
            id: "versions",
            title: () => "Packages",
            page: () => <VersionManager provider={current().versions} />,
          },
        ]}
      />
    </View>
  )
}
mount(() => (
  <Window id="main" defaultSize={{ width: 1200, height: 800 }}>
    {Harness}
  </Window>
))
