import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Configuration } from "../../src/components/Conf"
import { Action } from "../../src/components/UI/index"
import { DocumentController } from "../../src/core/Module/DocumentController"
import { hideFloatingActionsWhileEditing } from "../../src/store/FloatingActions"

function ActiveEditor() {
  hideFloatingActionsWhileEditing()
  return <View />
}

function Probe() {
  const visible = signal(true),
    editing = signal(false),
    saved = signal("disk"),
    writes = signal(0),
    exported = signal("")
  let readable = true
  let finish: (value: string | null) => void = () => {}
  const document = new DocumentController({
    read: async () => {
      if (!readable) throw Error("Source is missing")
      return { path: "/fixture/main.conf", text: saved(), revision: String(writes()) }
    },
    save: async (text) => {
      if (!readable) throw Error("Source is missing")
      saved.set(text)
      writes.update((n) => n + 1)
      return { path: "/fixture/main.conf", text, revision: String(writes()) }
    },
    discard: async () => true,
    saved: () => {},
    fail: (error) => {
      throw error
    },
  })
  const tools = {
    reveal: async () => {},
    importFile: () =>
      new Promise<string | null>((resolve) => {
        finish = resolve
      }),
    exportFile: async (name: string, snapshot: string) => {
      exported.set(name + "=" + snapshot)
      return true
    },
    defaults: async () => "template",
    readMode: async () => false,
    setMode: async (mode: boolean) => mode,
  }
  return (
    <View class="flex-1">
      <If when={visible()}>
        <Configuration
          editorId="review-editor"
          document={document}
          tools={tools}
          common={(report) => (
            <View>
              <Action label="Incomplete field" onPress={() => report(false)} />
            </View>
          )}
        />
      </If>
      <Text>{"state " + [document.draft(), saved(), writes(), exported()].join(" | ")}</Text>
      <If when={editing()}><ActiveEditor /></If>
      <View class="flex-row">
        <Action label="Editing" onPress={() => editing.set(!editing())} />
        <Action label="Switch page" onPress={() => visible.set(!visible())} />
        <Action label="External edit" onPress={() => saved.set(saved() === "disk" ? "changed" : "disk")} />
        <Action label="Newer edit" onPress={() => document.draft.set("newer")} />
        <Action label="Finish import" onPress={() => finish("imported")} />
        <Action
          label="Remove source"
          onPress={() => {
            readable = false
          }}
        />
        <Action label="Cancel import" onPress={() => finish(null)} />
      </View>
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)
