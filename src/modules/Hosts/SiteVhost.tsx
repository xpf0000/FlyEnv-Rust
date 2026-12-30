import { cleanup, effect, Image, signal, Text, View, windowSize, type JSX } from "nsh"
import { Button, Sheet } from "nsh/base"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation } from "../../bridge"
import { Configuration } from "../../components/Conf"
import { confirm, IconButton } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, message, messageError, notices, notify } from "../../core/Notification"
import { t } from "../../lang"
import { MessageLayer } from "../../components/UI/MessageLayer"
import closeIcon from "../../../assets/icons/delete.svg"
import { siteText } from "./lang"
import type { Operations, VhostEngine, VhostTarget } from "./Wire"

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
  const source = signal("")
  const error = signal("")
  // The drawer already presents this error. Keep it in history without
  // replacing an unrelated operation's active notification.
  const inlineError = (detail: string, key?: string) => {
    const event = { key, detail, bad: true, time: new Date().toLocaleTimeString() }
    notices.update(items => [event, ...items].slice(0, 60))
    return message(event)
  }
  let alive = true
  // One reply provides both the file and reset text. Only the file load reports
  // errors, and a successful retry enables Reset in the same drawer.
  let setDefault!: (text: string | null) => void
  const defaults = new Promise<string | null>(resolve => { setDefault = resolve })
  const reveal = async () => {await p.client.specific("revealSiteVhost",target)}
  const document = new DocumentController({
    saveUnchanged: true,
    read: async () => {
      error.set("")
      const reply = await p.client.specific("readSiteVhost",target)
      setDefault(reply.defaultText)
      return reply.file
    },
    save: async (text,revision) => {
      const saved = await p.client.specific("saveSiteVhost",{target,text,revision})
      if (alive) {
        source.set(saved.applyError ?? "")
        error.set("")
        if (target.site) p.refresh()
        if (saved.applyError) inlineError(saved.applyError)
        else notify("saved")
      }
      return saved.file
    },
    fail(cause) {
      if (!alive) return
      if (document.file()) {
        messageError(cause)
        return
      }
      const detail = cause instanceof Error ? cause.message : String(cause)
      error.set(inlineError(detail, "operationFailed"))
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
  cleanup(() => {alive = false; setDefault(null); p.stateChanged(false,false)})
  const tools = {...p.client.configTools, reveal, defaults:() => defaults}
  const unavailable = () => !document.file() || document.loading() || document.saving() || closing()
  function siteTools(fileTools: JSX.Element) {
    const buttonClass = "rounded bg-dialog border-form-border"
    return <View testID="site-vhost-tools" class="h-[60px] shrink-0 flex-row items-center bg-background px-5">
      <IconButton fileTool class={buttonClass} joined="first" toolWidth={52} size={16} id="config-reveal"
        name="FolderOpened" label={siteText("vhostOpen")} disabled={unavailable()}
        onPress={() => void reveal().catch(fail)} />
      <IconButton fileTool class={buttonClass} joined="last" toolWidth={52} size={16} id="config-save"
        name="Save" label={siteText("vhostSave")} disabled={unavailable()}
        onPress={() => void document.save()} />
      <View class="flex-1" />
      {fileTools}
    </View>
  }
  return <Sheet open side="right" onOpenChange={e => { if (!e.open) void close() }}
    closeOnBackdropPress={!target.site} closeOnEscape={!document.saving()} closeOnSwipe={false}
    accessibilityLabel={title} backdropClass="bg-black/50" popupStyle={{width:windowSize().width*.75}}
    popupClass="bg-form-surface shadow-lg">
    <View class="min-h-0 flex-1" testID="site-vhost-drawer">
      <View testID="site-vhost-nav" class="h-[55px] shrink-0 flex-row items-center bg-form-nav pl-3 pr-5">
        <Button testID="site-vhost-close" accessibilityLabel={t("close")} disabled={document.saving()}
          onPress={() => void close()}
          class="flex-row items-center gap-3 py-[6px] active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring">
          <View class="group size-6 items-center justify-center">
            <Image src={closeIcon} class="size-[18px] tint-black dark:tint-foreground group-hover:tint-[#fdab1f]" />
          </View>
          <Text class="text-base text-black dark:text-foreground">{title}</Text>
        </Button>
      </View>
      <If when={!!(error() || source())}>
        <Text testID="site-vhost-error" accessibilityLiveRegion="assertive" class="px-5 pb-2 select-text text-sm text-destructive">{error() || source()}</Text>
      </If>
      <Configuration drawer monacoLayout fileOnly={!!target.site} editorId="site-vhost-editor" document={document}
        tools={tools} language="ini" toolbar={target.site ? siteTools : undefined} />
      <MessageLayer modal />
    </View>
  </Sheet>
}
