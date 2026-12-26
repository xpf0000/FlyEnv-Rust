import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Editor, type Draft } from "../../src/modules/Hosts/Page"

function Probe() {
  const receipt = signal("")
  const draft = signal<Draft>({
    site: { name: "", alias: "", root: "", httpPort: 80, httpsPort: 443, useSsl: false, cert: "", key: "", phpBin: null },
    httpPort: "80", httpsPort: "443", apachePort: "", apacheHttpsPort: "", caddyPort: "", caddyHttpsPort: "",
    frankenphpPort: "", frankenphpHttpsPort: "", frankenphpTouched: false, frankenphpHttpsTouched: false,
  })
  return <View class="flex-1">
    <Text>{receipt()}</Text>
    <Editor state={draft()} busy={false} error="" versions={[]} versionError=""
      change={patch => draft.update(row => ({ ...row, ...patch }))}
      save={row => receipt.set([row.name, row.httpPort, row.alias, row.details?.mark].join("|"))}
      close={() => {}} lookup={() => {}} copyCertificateAuthority={() => {}}
      siteCertificateTrust={async () => "missing"} />
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
