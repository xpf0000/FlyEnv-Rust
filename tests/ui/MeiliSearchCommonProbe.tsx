import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Configuration } from "../../src/components/Conf"
import { Action } from "../../src/components/UI"
import { DocumentController } from "../../src/core/Module/DocumentController"
import { Common, commonDraft } from "../../src/modules/MeiliSearch/Common"

function Probe() {
  const source = '# private comment\nhttp_addr = "localhost:7700"\n'
  const saved = signal(source), exported = signal(""), writes = signal(0)
  const document = new DocumentController({
    read: async () => ({ path: "/fixture/meilisearch.toml", text: source, revision: "1" }),
    save: async text => {
      saved.set(text)
      writes.update(v => v + 1)
      return { path: "/fixture/meilisearch.toml", text, revision: String(1 + writes()) }
    },
    discard: async () => true,
    saved: () => {},
    fail: error => { throw error },
  })
  const fields = commonDraft(document)
  const summary = (text: string) => text.split("\n").filter(line => line.includes("=")).join("|")
  return <View class="flex-1">
    <Configuration document={document} editorId="meili-probe-editor" fileCard monacoLayout searchRefresh={false}
      tools={{
        readMode: async () => true, setMode: async common => common, reveal: async () => {},
        defaults: async () => source, compareWithImported: true,
        importFile: async () => 'http_addr = "localhost:8800"\n',
        exportFile: async (_name, text) => { exported.set(text); return true },
      }} flushCommon={fields.flush}
      common={setValid => <Common document={fields} setValid={setValid} />} />
    <Text>{"draft " + summary(document.draft())}</Text>
    <Text>{"saved " + writes() + " " + summary(saved())}</Text>
    <Text>{"export " + summary(exported())}</Text>
    <Action id="new-session" label="New session"
      onPress={() => document.replaceDraft('http_addr = "localhost:9600"\n')} />
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
