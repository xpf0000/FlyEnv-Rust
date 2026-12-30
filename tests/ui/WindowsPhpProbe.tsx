import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { locale } from "../../src/lang"
import { windowsPhpFiles } from "../../src/modules/PHP/Files"
import "../../src/modules/PHP/Module"
import { ModuleClient } from "../../src/bridge/ModuleClient"
import type { Installation } from "../../src/bridge"
import type { Operations } from "../../src/modules/PHP/Wire"

function Probe() {
  locale.set("en")
  const row: Installation = { inPath: false, aliases: [], bin: "C:\\App\\php\\php-cgi.exe", installDir: "C:\\App\\php", source: "PoC", version: "8.4.2" }
  const trace = signal("ready")
  const record = (operation: string) => trace.update(old => old + " " + operation)
  const client = new ModuleClient<Installation, Operations>("php")
  let logReads = 0
  let polls = 0
  let changed = false
  let cleared = false
  let listReads = 0
  const port = {
    specific: async (name: string, args: { bin?: string; kind?: string }) => {
      if (name === "documentState") {
        if (args.kind === "php:ini") record("exists")
        else if (args.kind === "php:error") {
          polls++
          if (cleared) {
            if (polls === 2) record("no-metadata")
            return { exists: true, stamp: "unknown" }
          }
          if (polls === 2 && logReads === 1) record("unchanged")
          if (polls === 2 && logReads === 2) record("denied-stable")
          if (polls === 3 && logReads === 2) {
            record("changed")
            changed = true
          }
        }
        else throw Error("Wrong observation target")
        return { exists: true, empty: false, stamp: changed ? "changed" : "first" }
      }
      if (name !== "initCaCert" && args.bin !== row.bin) throw Error("Expected the clicked CGI installation")
      record(name)
      if (name === "initCaCert") return "C:\\Data\\php\\CA\\cacert.pem"
      if (name === "documentTarget") return { kind: "php:ini", errorLogKind: "php:error" }
      if (name === "disabledFunctions") return ++listReads === 1
        ? { candidates: ["exec", "mail"], selected: ["exec", "mail", "exec"], iniAvailable: true }
        : { candidates: ["exec", "mail"], selected: [], iniAvailable: false }
      if (name === "saveDisabledFunctions") {
        record((args as { selected: string[] }).selected.join(","))
        return true
      }
      throw Error("Unexpected PHP action " + name)
    },
    readConfig: async (target: string) => {
      record(target)
      return { text: "[PHP]\nmemory_limit = 128M\n", revision: "ini", path: row.installDir + "\\php.ini" }
    },
    saveConfig: async () => {
      record("ini-write")
      throw Error("Unexpected automatic ini write")
    },
    configToolsFor: (target: string) => ({
      ...client.configToolsFor(target), readMode: async () => false, setMode: async () => {},
      exportFile: async (name: string, _text: string, filter?: string) => {
        record("export-" + name + "/" + filter)
        return true
      },
      defaults: async () => {
        record("default-read")
        return "[PHP]\nmemory_limit = 64M\n"
      },
    }),
    clearConfirmedLog: async (kind: string) => {
      record("cleared")
      cleared = true
      polls = 0
      return { text: "", path: row.installDir + "\\var\\log\\php.log", exists: true, reset: true, cursor: { kind, id: "cleared", offset: 0, anchor: "" } }
    },
    readLog: async (kind: string) => {
      record(kind)
      polls = 0
      if (++logReads === 2) throw Error("Declined protected read")
      return { text: "Private error log", path: row.installDir + "\\var\\log\\php.log", exists: true, reset: true, cursor: null }
    },
  } as unknown as ModuleClient<Installation, Operations>
  const files = windowsPhpFiles(port)
  const provider = {
    name: "PHP", moduleId: "php", installations: () => [row], selected: () => "", selectVersion: () => {},
    fetching: () => false, scan: async () => {}, versionLabelOnly: true,
  }
  return <View class="flex-1 p-5">
    <Text testID="calls">{trace()}</Text>
    {files.page(provider)}
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
