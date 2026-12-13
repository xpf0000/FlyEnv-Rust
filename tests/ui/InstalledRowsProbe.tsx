import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import ServiceManager from "../../src/components/ServiceManager/Index"
import type { ProcessStatus, ServiceManagerProvider } from "../../src/components/ServiceManager/Provider"
import { Action } from "../../src/components/UI/index"

function Probe() {
  const selected = signal("/a")
  const state = signal<ProcessStatus>({ state: "stopped", bin: null, pid: null, error: null })
  const notes = signal<Record<string, string>>({})
  const pending = signal(false)
  let release: (() => void) | undefined
  const provider: ServiceManagerProvider = {
    name: "Fixture",
    installations: () =>
      ["/a", "/b"].map((bin) => ({
        bin,
        installDir: bin + "/install",
        source: "fixture",
        version: "1.2.3",
      })),
    issues: () => [
      {
        source: "Custom",
        bin: "/bad",
        installDir: "/bad/install",
        error: { code: "version", message: "Version unavailable" },
      },
    ],
    openInstallation: async () => {},
    selected,
    selectVersion: (bin) => selected.set(bin),
    fetching: () => false,
    scan: async () => {},
    environment: true,
    aliases: true,
    notes: {
      get: (bin) => notes()[bin] ?? "",
      save: async (bin, text) => notes.set({ ...notes(), [bin]: text }),
    },
    service: {
      status: state,
      busy: pending,
      run: async (action, bin) => {
        pending.set(true)
        await new Promise<void>((resolve) => {
          release = resolve
        })
        state.set({ state: action === "stop" ? "stopped" : "running", pid: 42, bin, error: null })
        pending.set(false)
      },
    },
  }
  return (
    <View class="flex-1">
      <ServiceManager provider={provider} />
      <Text>{"saved " + JSON.stringify(notes())}</Text>
      <Action id="finish" label="Finish" onPress={() => release?.()} />
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)
