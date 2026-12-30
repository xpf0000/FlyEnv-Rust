import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import "../../src/components/LanguageProjects/lang"
import { ModuleClient } from "../../src/bridge/ModuleClient"
import { ProjectDocuments } from "../../src/components/LanguageProjects/ProjectDocuments"
import { ProjectFileDrawer, type ProjectFileClient } from "../../src/components/LanguageProjects/ProjectFiles"
import { locale } from "../../src/lang"

function Probe() {
  locale.set("en")
  const calls = signal("ready")
  const record = (step: string) => calls.update(value => value + " " + step)
  const file = { name: ".flyenv", key: "node:env", path: "C:\\项目\\.flyenv" }
  const files = new ProjectDocuments({
    list: async () => ({ configs: [], logs: [], environment: [file] }),
    read: async key => {
      if (key !== file.key) throw Error("Wrong environment")
      record("read")
      return { path: file.path, revision: "original", text: "old" }
    },
    save: async (text, revision) => {
      record("save-" + revision)
      return { path: file.path, revision: "saved", text }
    },
    saved: () => record("saved"),
    discard: async () => true,
  }, () => true)
  const actual = new ModuleClient("node")
  const client: ProjectFileClient = {
    readLog: actual.readLog, clearLog: actual.clearLog, revealLog: actual.revealLog,
    configToolsFor: key => ({
      ...actual.configToolsFor(key),
      importFile: async () => { record("import"); return "imported" },
      exportFile: async (name, text, filter) => {
        record(name + "/" + filter + "/" + text)
        return true
      },
    }),
  }
  return <View class="flex-1">
    <Text testID="trace">{calls()}</Text>
    <Action id="open-project-environment" label="Open project environment" onPress={() => void files.open("one", "environment")} />
    <ProjectFileDrawer files={files} client={client} />
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
