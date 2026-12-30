import { mount, signal, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import VersionManager, { versionQueryMessages } from "../../src/components/VersionManager/Index"
import { PackageSources } from "../../src/components/VersionManager/PackageSources"

function catalog(name: string, pending?: Promise<void>) {
  return new PackageSources("macos", false, {
    packageManagers: async () => ({ brew: true, port: false }),
    packageCatalog: async () => {
      await pending
      return {
        warnings: [],
        rows: [name, name + "@8"].map(formula => ({
          name: formula, version: "8.1", installed: [], installationKnown: true, active: null,
        })),
      }
    },
  }, ["brew"])
}

function Probe() {
  const search = signal(false)
  const operations = { inlineBrew: true, run: () => {} }
  // Language runtimes already use insetLibrary for Static. Verify that it
  // remains independent of the search modules' Homebrew layout.
  const runtime = { catalogs: catalog("gradle"), operations, insetLibrary: true }
  let release!: () => void
  const pending = new Promise<void>(resolve => { release = resolve })
  const service = { catalogs: catalog("typesense-server", pending), operations, insetLibrary: true,
    insetBrewLibrary: true, queryMessages: versionQueryMessages }
  return <View class="flex-1 p-4">
    <If when={!search()}><VersionManager provider={runtime} /></If>
    <If when={search()}><VersionManager provider={service} headerHeight={59} /></If>
    <Action id="switch-source" label="Search provider" onPress={() => search.set(true)} />
    <Action id="finish" label="Load rows" onPress={() => release()} />
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
