import { cleanup, signal, Text, View, windowSize } from "nsh"
import { Button, Sheet } from "nsh/base"
import { IconButton } from "../../components/UI"
import { LogView } from "../../components/Log"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { MessageLayer } from "../../components/UI/MessageLayer"
import { siteText } from "./lang"
import type { SiteLogChunk, SiteLogKind, SiteLogRequest } from "./Wire"

export type SiteServer = "apache" | "nginx" | "caddy" | "frankenphp"
export interface LogTarget {
  id:string
  name:string
  revision:string
}

const kinds: {kind:SiteLogKind; engine:SiteServer; label:string}[] = [
  {kind:"caddy", engine:"caddy", label:"Caddy"},
  {kind:"frankenphp", engine:"frankenphp", label:"FrankenPHP"},
  {kind:"nginx-access", engine:"nginx", label:"Nginx-Access"},
  {kind:"nginx-error", engine:"nginx", label:"Nginx-Error"},
  {kind:"apache-access", engine:"apache", label:"Apache-Access"},
  {kind:"apache-error", engine:"apache", label:"Apache-Error"},
]

// Host/Logs.vue: all six tabs remain available for historical files. The
// install/visibility state is only used to decide the initial selection.
export function SiteLogs(p: {
  target:LogTarget; installed(engine:SiteServer):boolean
  kind():Promise<SiteLogKind>; request(args:SiteLogRequest):Promise<SiteLogChunk>
  close():void
}) {
  const selected = signal<SiteLogKind | undefined>(undefined)
  let active = true
  cleanup(() => { active = false })
  void p.kind().then(kind => {
    if (!active || selected()) return
    const available = kinds.filter(i => p.installed(i.engine))
    selected.set(available.find(i => i.kind === kind)?.kind ?? available[0]?.kind)
  }).catch(e => { if (active) fail(e) })
  function Log(q: {kind:SiteLogKind}) {
    const {id,revision} = p.target
    const kind = q.kind
    let remember = true
    return <LogView editorId="site-log-editor" label={p.target.name} monacoLayout presentation="drawer"
      read={async cursor => {
        const data = await p.request({id, revision, kind, cursor, action:"read", remember})
        remember = false
        return data
      }}
      reveal={async () => {await p.request({id,revision,kind,action:"reveal"})}}
      clear={async cursor => {
        if (!cursor) throw new Error(siteText("logChanged"))
        return p.request({id,revision,kind,action:"clear",cursor})
      }} fail={fail} />
  }
  return <Sheet open side="right" accessibilityLabel={siteText("log")} backdropClass="bg-overlay"
    popupClass="bg-form-surface" popupStyle={{width:windowSize().width * .75}}
    onOpenChange={e => {if (!e.open) p.close()}}>
    <View class="min-h-0 flex-1 gap-4 pt-4">
      <View class="flex-row items-center flex-wrap px-3">
        <IconButton id="site-log-close" name="close" label={t("close")} onPress={p.close} />
        {kinds.map(i => <Button testID={"site-log-"+i.kind}
          onPress={() => selected.set(i.kind)} accessibilityLabel={i.label}
          class={"h-8 justify-center px-[15px] border -ml-px " + (selected() === i.kind
            ? "bg-primary border-primary" : "border-form-border bg-card hover:bg-accent")}>
          <Text class={"text-sm " + (selected() === i.kind ? "text-primary-foreground" : "text-foreground")}>{i.label}</Text>
        </Button>)}
      </View>
      <Each of={selected() ? [selected()!] : []} key={kind => kind}>{kind => <Log kind={kind()} />}</Each>
      <MessageLayer modal />
    </View>
  </Sheet>
}
