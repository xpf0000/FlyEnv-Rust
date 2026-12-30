import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { notices } from "../../src/core/Notification"
import { ProjectStore } from "../../src/components/LanguageProjects/ProjectStore"
import { Action } from "../../src/components/UI"
import { projectState, type ProjectContext } from "../../src/modules/Flutter/ProjectState"
import type { ProjectList, SaveProject } from "../../src/modules/Flutter/Wire"
import { locale } from "../../src/lang"

// Use the real drawer model and project store. The fixture never starts an
// SDK or installs a Shell profile on the test runner.
function Probe() {
  locale.set("en")
  const trace = signal("")
  const record = (event: string) => trace.update(old => old + event + " ")
  const current = () => true
  const snapshot: ProjectList = { items: [], portInputs: [], revision: "old" }
  const unexpected = async () => { throw Error("Unexpected ordinary project action") }
  const store = new ProjectStore({
    read: async () => { record("reload"); return snapshot },
    save: unexpected, move: unexpected, remove: unexpected,
  }, current)
  store.snapshot.set(snapshot)
  const failure = signal(false)
  const projectPath = "C:\\Work\\demo"
  const client = {
    async specific(operation: string, request: SaveProject) {
      if (operation === "createFlutterProject") {
        record("SDK")
        return { projectPath, logs: [], warnings: [], output: "created", outdated: [] }
      }
      const created = notices().filter(item => item.key === "flutterProject.projectCreated")
      if (operation !== "registerCreatedProject" || created.length !== 1 ||
          request.revision !== "old" || request.project.path !== projectPath ||
          request.project.isService || request.project.id) throw Error("Invalid registration")
      record("register")
      if (failure()) {
        failure.set(false)
        throw Error("Project list changed")
      }
      return { revision: "new", items: [{ ...request.project, id: "demo" }],
        portInputs: [], environmentError: "profile locked" }
    },
  } as unknown as ProjectContext["client"]
  const state = projectState({
    client, current, scan: async () => true, installations: () => [],
    pending: signal(false), dirty: signal(false), created: () => record("created"),
  }, store, "", () => record("close"))
  state.setName("demo")
  state.directory.set("C:\\Work")
  return <View class="flex-1 p-6">
    <Action id="submit" label="Submit" onPress={() => void state.submit()} />
    <Action id="retry" label="Conflict" onPress={() => { failure.set(true); void state.submit() }} />
    <Text>{trace().trim()}</Text>
    <Text>{state.error()}</Text>
    <Text>{store.snapshot()?.items[0]?.id + " " + store.snapshot()?.environmentError}</Text>
    <Text>{notices().map(item => item.key).join(" ")}</Text>
    <Text>{state.pending() ? "pending" : state.registration() ? "registration pending" : "ready"}</Text>
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
