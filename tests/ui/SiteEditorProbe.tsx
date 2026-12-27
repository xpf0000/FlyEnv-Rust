import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Editor, type Draft } from "../../src/modules/Hosts/Page"

function Probe() {
  const receipt = signal("")
  const showing = signal(true)
  const reads = signal(0)
  const draft = signal<Draft>({
    id: "linked",
    site: { frankenphpPort: 18080, name: "", alias: "", root: "", httpPort: 18080, httpsPort: 0, useSsl: false, cert: "", key: "", phpBin: null },
    httpPort: "18080", httpsPort: "", apachePort: "18080", apacheHttpsPort: "", caddyPort: "18080", caddyHttpsPort: "",
    frankenphpPort: "18080", frankenphpHttpsPort: "", frankenphpTouched: false, frankenphpHttpsTouched: false,
  })
  return <View class="flex-1">
    <Text>{receipt()}</Text>
    <Text>{showing() ? (reads() >= 2 ? "watching" : "waiting") : reads() + " reads"}</Text>
    <If when={showing()}>
    <Editor state={draft()} busy={false} error="" versions={[]} versionError=""
      change={patch => draft.update(row => ({ ...row, ...patch }))}
      save={row => receipt.set([row.name, row.httpPort, row.alias, row.details?.mark, row.frankenphpPort].join("|"))}
      close={() => showing.set(false)} lookup={() => {}}
      rewrites={{
        watch: async () => {
          reads.update(n => n + 1)
          return {catalog:"empty", stamp:"", content:null, templates:[]}
        },
        read: async () => "",
      }}
      certificates={{
        copy: async target => { receipt.set("copy " + target) },
        reveal: async () => { receipt.set("reveal public root") },
        status: async () => ({trust: "untrusted", keychain: "other"}),
      }} />
    </If>
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
