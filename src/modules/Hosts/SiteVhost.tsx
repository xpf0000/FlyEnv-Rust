import { cleanup, effect, keymap, signal, Text, View, windowSize } from "nsh"
import { Editor, Sheet } from "nsh/base"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation } from "../../bridge"
import { Configuration } from "../../components/Conf"
import { confirm, editorLook, Empty, IconButton } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import { editorFamily, editorSize } from "../../store/Editor"
import { siteText } from "./lang"
import type { Operations, VhostEngine, VhostReply, VhostTarget } from "./Wire"

export const serverLabels = {nginx:"Nginx", caddy:"Caddy", apache:"Apache", frankenphp:"FrankenPHP"}
export type VhostEditor = { target:VhostTarget; title:string }
export interface SiteConfigMenu {
  installed(engine:VhostEngine): boolean
  show(editor:VhostEditor): void
}
export const templateChoices = (show:(editor:VhostEditor) => void) =>
  (["apache","nginx","caddy"] as const).flatMap(engine => [false,true].map(ssl => {
    const key = engine + (ssl ? "SSL" : "")
    const title = siteText("template-" + key)
    return {id:"site-template-"+key, label:title, run:() => show({target:{engine,ssl},title})}
  }))

export function SiteVhost(p: {
  client:ModuleClient<Installation,Operations>
  editor:VhostEditor
  stateChanged(dirty:boolean, busy:boolean):void
  refresh():void
  close():void
}) {
  const {target,title} = p.editor
  const engine = target.engine
  const source = signal("")
  const error = signal("")
  let alive = true
  let pending:Promise<VhostReply> | undefined
  const read = () => pending ??= p.client.specific("readSiteVhost",target).finally(() => {pending = undefined})
  const reveal = async () => {await p.client.specific("revealSiteVhost",target)}
  const document = new DocumentController({
    read: async () => {
      error.set("")
      return (await read()).file
    },
    save: async (text,revision) => {
      const saved = await p.client.specific("saveSiteVhost",{target,text,revision})
      if (alive) {
        source.set(saved.applyError ?? "")
        error.set("")
        if (target.site) p.refresh()
        if (saved.applyError) notify(undefined, saved.applyError, true)
        else notify(saved.staged ? "sites.stagedServers" : "saved")
      }
      return saved.file
    },
    fail(cause) {
      if (!alive) return
      error.set(cause instanceof Error ? cause.message : String(cause))
      fail(cause)
    },
    discard: () => confirm(t("modified"), t("discard")),
    saved: () => {},
  })
  const closing = signal(false)
  const close = async () => {
    if (document.saving() || closing()) return
    closing.set(true)
    try {
      if (document.dirty() && !await confirm(t("modified"), t("discard"))) return
      if (alive && !document.saving()) p.close()
    } finally {closing.set(false)}
  }
  effect(() => p.stateChanged(document.dirty(), document.saving() || closing()))
  cleanup(() => {alive = false; p.stateChanged(false,false)})
  const tools = {...p.client.configTools, reveal, defaults:async () => (await read()).defaultText}
  function SiteFile() {
    keymap.bind("mod+s", () => void document.save())
    void document.load()
    return <View class="min-h-0 flex-1">
      <If when={!!document.file()} else={<Empty label={document.loading() ? t("loading") : error()} />}>
        <Editor testID="site-vhost-editor" value={document.draft()} onChange={e => document.draft.set(e.value)}
          lineNumbers softWrap={false} {...editorLook} language="ini" fontFamily={editorFamily()}
          fontSize={editorSize().fontSize} lineHeight={editorSize().lineHeight} />
      </If>
      <View class="flex-row gap-3 py-4 px-5">
        <IconButton fileTool id="config-reveal" name="FolderOpened" label={t("configReveal")} disabled={!document.file()}
          onPress={() => void reveal().catch(fail)} />
        <IconButton fileTool id="config-save" name="Save" label={t("save")} disabled={!document.dirty() || document.saving()}
          onPress={() => void document.save()} />
      </View>
    </View>
  }
  return <Sheet open side="right" onOpenChange={e => { if (!e.open) void close() }}
    accessibilityLabel={title} backdropClass="bg-overlay" popupStyle={{width:windowSize().width*.75}}
    popupClass="bg-form-surface">
    <View class="min-h-0 flex-1">
      <View class="flex-row items-center gap-3 pl-3 pr-5 py-3">
        <IconButton id="site-vhost-close" name="close" label={t("close")} disabled={document.saving()} onPress={() => void close()} />
        <Text class="text-base font-medium text-foreground">{title}</Text>
      </View>
      <Text class="text-sm text-muted-foreground px-5 pb-2">
        {siteText(target.site ? "managedSite" : "templateEffect") + " " + siteText("directives-"+engine)}
      </Text>
      <If when={!!(error() || source())}>
        <Text accessibilityLiveRegion="assertive" class="px-5 pb-2 select-text text-sm text-destructive">{error() || source()}</Text>
      </If>
      {target.site ? <SiteFile /> : <Configuration drawer editorId="site-vhost-editor" document={document} tools={tools} language="ini" />}
    </View>
  </Sheet>
}
