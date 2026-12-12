import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import ServiceManager from "../../src/components/ServiceManager/Index"
import type {
  InstalledVersion,
  ServiceManagerProvider,
} from "../../src/components/ServiceManager/Provider"

function Probe() {
  const rows = signal<InstalledVersion[]>([]),
    selected = signal(""),
    folders = signal<string[]>([]),
    refreshes = signal(0),
    opened = signal("")
  let attempts = 0,
    chooserCalls = 0,
    saveCalls = 0
  const provider: ServiceManagerProvider = {
    name: "Fixture",
    installations: rows,
    selected,
    selectVersion: (bin) => selected.set(bin),
    fetching: () => false,
    scan: async () =>
      rows.set([
        { bin: "/fixture/bin/tool", installDir: "/fixture", source: "Fixture", version: "RELEASE.2026-04-17T00-00-00Z" },
      ]),
    openInstallation: async (bin) => {
      if (!attempts++) throw Error("Folder temporarily unavailable")
      opened.set(bin)
    },
    directories: {
      get: folders,
      refresh: async () => refreshes.update(n => n + 1),
      choose: async () => {
        chooserCalls++
        if (chooserCalls === 1) return null
        if (chooserCalls === 2) throw Error("Picker failed")
        return chooserCalls === 3 ? "/fixture/chosen" : "/fixture/changed"
      },
      save: async (paths) => {
        if (!saveCalls++) throw Error("Save failed")
        folders.set(paths)
      },
    },
  }
  return (
    <View class="flex-1">
      <ServiceManager provider={provider} />
      <Text>{"refreshes " + refreshes()}</Text>
      <Text>{"state " + JSON.stringify([folders(), opened()])}</Text>
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)
