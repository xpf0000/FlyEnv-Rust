import { visibleIni } from "../../components/Log/VisibleIni"
import { editorFamily, editorSize } from "../../store/Editor"
import { cleanup, effect, keymap, signal, Text, View, windowSize } from "nsh"
import { Editor, Sheet, type EditorRef } from "nsh/base"
import { Action, confirm, editorLook, Empty, IconButton } from "../../components/UI"
import { t } from "../../lang"
import { siteText as text } from "./lang"
import type {
  HostsApplied, HostsConfirmation, HostsPreparation, HostsWriteAction, HostsWriterStatus, SystemHostsPreview,
} from "./Wire"

export interface HostsWriter {
  stateChanged?(dirty: boolean, busy: boolean): void
  enable?(): Promise<boolean>
  status(): Promise<HostsWriterStatus>
  prepare(args: HostsPreparation): Promise<HostsConfirmation>
  commit(id: string): Promise<HostsApplied>
  cancel(id: string): Promise<boolean>
}
type Tab = "currentFile" | "plannedEntries" | "mergedFile"

export function SystemHosts(p: { reveal?():Promise<boolean>; read(): Promise<SystemHostsPreview>; writer?: HostsWriter; close(): void; onSynced?(): void }) {
  const tab = signal<Tab>(p.onSynced ? "mergedFile" : "currentFile")
  const data = signal<SystemHostsPreview | undefined>(undefined)
  const status = signal<HostsWriterStatus | undefined>(undefined)
  const draft = signal("")
  const loading = signal(false)
  const busy = signal(false)
  const error = signal("")
  const message = signal("")
  let active = true
  let pending: string | undefined
  const dirty = () => !!data() && draft() !== data()?.content
  effect(() => p.writer?.stateChanged?.(dirty(), busy()))
  const cancel = async (id: string) => {
    try { await p.writer?.cancel(id) }
    catch (cause) { if (active) error.set(String(cause)) }
  }
  cleanup(() => {
    active = false
    p.writer?.stateChanged?.(false, false)
    if (pending) void cancel(pending)
  })
  const close = async () => {
    if (busy() || (dirty() && !await confirm(t("modified"), t("discard")))) return
    if (active) p.close()
  }
  const refresh = async () => {
    if (loading() || busy() || (dirty() && !await confirm(t("modified"), t("discard")))) return
    if (!active) return
    loading.set(true)
    error.set("")
    message.set("")
    try {
      const [result, access] = await Promise.all([p.read(), p.writer?.status().catch(() => undefined)])
      if (active) {
        data.set(result)
        draft.set(result.content)
        status.set(access)
      }
    } catch (cause) {
      if (active) {
        if (!dirty()) data.set(undefined)
        error.set(cause instanceof Error ? cause.message : String(cause))
      }
    } finally {
      if (active) loading.set(false)
    }
  }
  const enable = async () => {
    if (busy() || loading() || !p.writer?.enable) return
    busy.set(true)
    error.set("")
    try {
      if (!await p.writer.enable() || !active) return
      const [access, source] = await Promise.all([p.writer.status(), p.read()])
      if (active) {
        status.set(access)
        data.set(source)
        draft.set(source.content)
        if (!access.available) error.set(access.reason ?? text("helperUnavailable"))
      }
    } catch (cause) {
      if (active) error.set(cause instanceof Error ? cause.message : String(cause))
    } finally {
      if (active) busy.set(false)
    }
  }
  const write = async (action: HostsWriteAction) => {
    const source = data()
    const writer = p.writer
    if (!source || !writer || !status()?.available || busy() || loading()) return
    const submitted = draft()
    busy.set(true)
    error.set("")
    message.set("")
    try {
      const plan = await writer.prepare({action, digest: source.digest, ...(action === "replace" ? {content: submitted} : {})})
      if (!active) { await cancel(plan.id); return }
      pending = plan.id
      const accepted = await confirm(text(action + "Confirm"), plan.path)
      if (!active || !accepted || submitted !== draft()) return
      pending = undefined
      const applied = await writer.commit(plan.id)
      if (!active) return
      message.set(applied.warning || text(applied.changed ? "hostsSaved" : "hostsUnchanged"))
      if (action === "sync" && !applied.warning && p.onSynced) {
        p.onSynced()
        return
      }
      const updated = await p.read()
      if (!active) return
      if (draft() === submitted) {
        data.set(updated)
        draft.set(updated.content)
      } else if (action === "replace" && updated.content === submitted) {
        data.set(updated)
      }
    } catch (cause) {
      if (active) error.set(cause instanceof Error ? cause.message : String(cause))
    } finally {
      if (pending) await cancel(pending)
      pending = undefined
      if (active) busy.set(false)
    }
  }
  const canSave = () => dirty() && !busy() && !loading() && tab() === "currentFile" && !!status()?.available
  keymap.bind("mod+s", () => { if (canSave()) void write("replace") })
  const value = () => {
    const result = data()
    if (!result) return ""
    if (tab() === "currentFile") return draft()
    return (tab() === "plannedEntries" ? result.entries : result.merged) ?? ""
  }
  let editor!: EditorRef
  const ini = visibleIni(value, () => editor)
  const available = () => {
    const result = data()
    if (!result) return false
    if (tab() === "currentFile") return true
    return (tab() === "plannedEntries" ? result.entries : result.merged) != null
  }
  void refresh()
  return <Sheet open side="right" accessibilityLabel={text("openHosts")} backdropClass="bg-overlay"
    popupClass="bg-form-surface" popupStyle={{width: Math.min(windowSize().width, Math.max(320, windowSize().width * .75))}}
    onOpenChange={event => { if (!event.open) void close() }}>
    <View class="min-h-0 flex-1">
      <View class="h-[55px] shrink-0 flex-row items-center gap-3 bg-form-nav pl-3 pr-5">
        <IconButton name="close" id="hosts-close" label={t("close")} disabled={busy()} onPress={() => void close()} />
        <Text class="flex-1 text-base text-foreground">{text("hostsTitle")}</Text>
        <If when={!!p.reveal}>
          <IconButton id="hosts-reveal" name="folder" label={text("open")} disabled={busy()}
            onPress={() => void p.reveal?.().catch(reason => { if (active) error.set(String(reason)) })} />
        </If>
        <Action id="hosts-refresh" label={t("refresh")} disabled={loading() || busy()} onPress={() => void refresh()} />
      </View>
      <If when={!loading() && !status()?.available}>
        <If when={!!p.writer?.enable}>
          <View class="flex-row px-3 pt-3"><Action id="hosts-install" label={text("helperInstall")} disabled={busy()}
            onPress={() => void enable()} /></View>
        </If>
        <Text class="px-3 pt-2 text-sm text-muted-foreground">{text(p.writer ? "writerUnavailable" : "hostsReadOnly")}</Text>
      </If>
      <If when={!!data()}>
        <Text class="select-text px-3 pt-1 text-sm text-muted-foreground">{data()?.path}</Text>
        <View class="flex-row flex-wrap gap-2 border-b border-border p-3">
          {(["currentFile","plannedEntries","mergedFile"] as const).map(key =>
            <Action id={"hosts-" + key} label={text(key)} disabled={tab() === key || busy()}
              onPress={() => tab.set(key)} />)}
        </View>
      </If>
      <If when={!!error()}>
        <Text accessibilityLiveRegion="assertive" class="select-text p-3 text-sm text-destructive">{error()}</Text>
      </If>
      <If when={!!message()}>
        <Text accessibilityLiveRegion="polite" class="select-text p-3 text-sm text-foreground">{message()}</Text>
      </If>
      <If when={!!data()?.error}>
        <Text accessibilityLiveRegion="polite" class="select-text p-3 text-sm text-destructive">{data()?.error}</Text>
      </If>
      <If when={loading()} else={<If when={available()}>
        <If when={tab() === "mergedFile"}>
          <Text class="px-3 py-1 text-sm text-muted-foreground">{text(data()?.merged === data()?.content ? "hostsSame" : "hostsChanged")}</Text>
        </If>
        <If when={value().length > 0 || (tab() === "currentFile" && status()?.available)} else={<Empty label={text(tab() === "plannedEntries" ? "noHostEntries" : "emptyHostsFile")} />}>
          <Editor testID="hosts-content" value={value()} readOnly={tab() !== "currentFile" || !status()?.available}
            onChange={({value}) => { if (tab() === "currentFile" && status()?.available) draft.set(value) }}
            lineNumbers softWrap {...editorLook} language="ini" ref={editor}
            highlighting={false} decorations={ini.colors()}
            onLayout={() => void ini.update()} onScroll={() => void ini.update()}
            fontFamily={editorFamily()} fontSize={editorSize().fontSize} lineHeight={editorSize().lineHeight}/>
        </If>
      </If>}>
        <Empty label={t("loading")} />
      </If>
      <If when={!!data() && status()?.available}>
        <View class="flex-row flex-wrap gap-2 border-t border-border p-3">
          <Action id="hosts-save" label={text("replaceHosts")} disabled={!canSave()} onPress={() => void write("replace")} />
          <Action id="hosts-sync" label={text("syncHosts")} disabled={dirty() || busy() || loading() || data()?.merged == null} onPress={() => void write("sync")} />
          <Action id="hosts-clear" label={text("clearHosts")} disabled={dirty() || busy() || loading()} onPress={() => void write("clear")} />
        </View>
      </If>
    </View>
  </Sheet>
}
