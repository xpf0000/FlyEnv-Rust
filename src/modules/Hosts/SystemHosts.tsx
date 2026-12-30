import { visibleIni } from "../../components/Log/VisibleIni"
import { logDecorations } from "../../components/Log/Ini"
import { editorFamily, editorSize } from "../../store/Editor"
import { cleanup, effect, Image, keymap, platform, signal, Text, View, windowSize } from "nsh"
import { Button, Editor, Sheet, type EditorRef } from "nsh/base"
import { Action, confirm, monacoEditorLook, Empty, Glyph, IconButton } from "../../components/UI"
import { SiteRefresh, SiteSpinner } from "../../components/SiteTable"
import { hostsConfirmation, HostsConfirmationDialog } from "./HostsConfirmation"
import { FileSearchRefresh } from "../../components/UI/FileSearchRefresh"
import { EditorFindPanel } from "../../components/UI/EditorFindPanel"
import { MessageLayer } from "../../components/UI/MessageLayer"
import { messageError, messageSuccess, showHelperNotice } from "../../core/Notification"
import { BackendError } from "../../bridge"
import closeIcon from "../../../assets/icons/delete.svg"
import { t } from "../../lang"
import { siteText as text } from "./lang"
import type {
  HostsApplied, HostsConfirmation, HostsPreparation, HostsWriteAction, HostsWriterStatus, SystemHostsPreview,
} from "./Wire"

export interface HostsWriter {
  stateChanged?(dirty: boolean, busy: boolean): void
  helperBusy?(): boolean
  helperRevision?(): number
  enable?(): Promise<boolean>
  status(): Promise<HostsWriterStatus>
  prepare(args: HostsPreparation): Promise<HostsConfirmation>
  commit(id: string): Promise<HostsApplied>
  cancel(id: string): Promise<boolean>
}
type Tab = "currentFile" | "plannedEntries" | "mergedFile"
const fileControl = "rounded bg-site-control border-form-border"

function saveFailure(error: unknown) {
  const code = error instanceof BackendError ? error.code : ""
  const win = platform.os === "windows"
  const reason = win && code === "windows_choice_cancelled" ? "Windows authorization selection was cancelled"
    : error instanceof Error ? error.message : String(error)
  // Unix receives String(error) from the fork and wraps it in Error. On
  // Windows the renderer reconstructs the original IPC error directly.
  const helper = code === "helperRejected" || (!win && code === "hostsChanged") ||
    (win && /^(?:elevation_|helper|windows_choice_cancelled)/.test(code))
  const detail = (helper ? "AppHelperError: " : "") + reason
  return t("helper.hostsSaveFailed") + ": " + (win && helper ? detail : String(new Error(detail)))
}

export function SystemHosts(p: { reveal?():Promise<boolean>; read(): Promise<SystemHostsPreview>; writer?: HostsWriter; close(): void; onSynced?(): void }) {
  const tab = signal<Tab>(p.onSynced ? "mergedFile" : "currentFile")
  const data = signal<SystemHostsPreview | undefined>(undefined)
  const status = signal<HostsWriterStatus | undefined>(undefined)
  const draft = signal("")
  const loading = signal(false)
  const busy = signal(false)
  const saving = signal(false)
  const invalid = signal(false)
  const missingHelper = signal<number | undefined>(undefined)
  const helperBusy = () => !!p.writer?.helperBusy?.()
  const helperRevision = () => p.writer?.helperRevision?.() ?? 0
  const restored = () => missingHelper() !== undefined && missingHelper() !== helperRevision()
  const filePath = () => data()?.path ?? status()?.path ??
    (platform.os === "macos" ? "/private/etc/hosts" : platform.os === "linux" ? "/etc/hosts" : "")
  // An undo while saving can equal the old document but differ from the
  // submitted text. The old digest remains a guard, not a clean baseline.
  const unverifiedDraft = signal(false)
  const error = signal("")
  const message = signal("")
  let active = true
  let pending: string | undefined
  const dialogs = hostsConfirmation()
  const dirty = () => !!data() && (unverifiedDraft() || draft() !== data()?.content)
  effect(() => p.writer?.stateChanged?.(dirty(), busy()))
  const cancel = async (id: string) => {
    try { await p.writer?.cancel(id) }
    catch (cause) { if (active) error.set(String(cause)) }
  }
  cleanup(() => {
    active = false
    p.writer?.stateChanged?.(false, false)
    if (pending) {
      void cancel(pending)
      pending = undefined
    }
  })
  const close = async () => {
    if (busy() || dialogs().length || (dirty() && !await confirm(t("modified"), t("discard")))) return
    if (active) p.close()
  }
  // Read errors have their own user-facing message, including when an
  // already successful write cannot be read back. A newer draft stays
  // available for copying, but cannot authorize another write.
  const readFailed = (cause: unknown, revision: number, submitted?: string) => {
    if (!active) return
    const path = filePath()
    invalid.set(true)
    const keep = submitted === undefined ? dirty() : submitted !== draft()
    unverifiedDraft.set(keep)
    if (!keep) data.set(undefined)
    // The bridge has already notified the global installer. An unrelated
    // read failure still needs its own diagnostic, even if status is offline.
    if (platform.os !== "windows" && cause instanceof BackendError && cause.code === "helperUnavailable") {
      missingHelper.set(revision)
    } else {
      missingHelper.set(undefined)
      showHelperNotice(() => messageError(t("helper.hostsReadFailed", { path }), ""))
    }
  }
  const load = async () => {
    const revision = helperRevision()
    const access = p.writer?.status().catch(() => undefined)
    let source: SystemHostsPreview
    try { source = await p.read() }
    catch (cause) {
      const writer = await access
      if (active) status.set(writer)
      readFailed(cause, revision)
      return
    }
    const writer = await access
    if (!active) return
    status.set(writer)
    missingHelper.set(undefined)
    invalid.set(false)
    unverifiedDraft.set(false)
    data.set(source)
    draft.set(source.content)
    return writer
  }
  const refresh = async () => {
    if (loading() || busy() || (missingHelper() !== undefined && helperBusy()) || dialogs().length || (dirty() && !await confirm(t("modified"), t("discard")))) return
    if (!active) return
    loading.set(true)
    error.set("")
    message.set("")
    try {
      await load()
    } finally {
      if (active) loading.set(false)
    }
  }
  const enable = async () => {
    if (busy() || loading() || helperBusy() || !p.writer?.enable) return
    busy.set(true)
    error.set("")
    try {
      if (!await p.writer.enable() || !active) return
      const access = await load()
      if (active && access && !access.available) error.set(access.reason ?? text("helperUnavailable"))
    } catch (cause) {
      if (active) error.set(cause instanceof Error ? cause.message : String(cause))
    } finally {
      if (active) busy.set(false)
    }
  }
  const write = async (action: HostsWriteAction) => {
    const source = data()
    const writer = p.writer
    if (!source || !writer || !status()?.available || invalid() || busy() || loading() || dialogs().length) return
    const submitted = draft()
    busy.set(true)
    saving.set(action === "replace" && platform.os !== "windows")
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
      if (action === "replace") {
        saving.set(false)
        showHelperNotice(() => messageSuccess("success"))
      }
      if (!active) return
      if (action !== "replace") message.set(applied.warning || text(applied.changed ? "hostsSaved" : "hostsUnchanged"))
      else if (applied.warning) message.set(applied.warning)
      if (action === "sync" && !applied.warning && p.onSynced) {
        p.onSynced()
        return
      }
      let updated: SystemHostsPreview
      const revision = helperRevision()
      try {
        // Windows returns the acknowledged snapshot. A second protected
        // read would ask for authorization again after a completed save.
        updated = applied.saved ?? await p.read()
      } catch (cause) {
        readFailed(cause, revision, submitted)
        return
      }
      if (!active) return
      if (draft() === submitted) {
        unverifiedDraft.set(false)
        data.set(updated)
        draft.set(updated.content)
      } else if (action === "replace" && updated.content === submitted) {
        unverifiedDraft.set(false)
        data.set(updated)
      } else {
        unverifiedDraft.set(true)
      }
    } catch (cause) {
      if (action === "replace") showHelperNotice(() => messageError(saveFailure(cause), ""))
      else if (active) error.set(cause instanceof Error ? cause.message : String(cause))
    } finally {
      const unused = pending
      pending = undefined
      if (unused) await cancel(unused)
      if (active) { saving.set(false); busy.set(false) }
    }
  }
  const writable = () => !!status()?.available && !invalid()
  const canSave = () => !!data() && !busy() && !loading() && tab() === "currentFile" && writable()
  keymap.bind("mod+s", () => { if (canSave()) void write("replace") })
  const value = () => {
    const result = data()
    if (!result) return ""
    if (tab() === "currentFile") return draft()
    return (tab() === "plannedEntries" ? result.entries : result.merged) ?? ""
  }
  let editor!: EditorRef
  const ini = visibleIni(value, () => editor, (lines, range) => logDecorations(lines, range, "document"))
  const previewTabs = () => <View class="flex-row flex-wrap gap-2">
    {(["currentFile","plannedEntries","mergedFile"] as const).map(key =>
      <Action id={"hosts-" + key} label={text(key)} disabled={tab() === key || busy()}
        onPress={() => { find.set(false); tab.set(key) }} />)}
  </View>
  const compact = () => windowSize().width < 800
  const available = () => {
    const result = data()
    if (!result) return false
    if (tab() === "currentFile") return true
    return (tab() === "plannedEntries" ? result.entries : result.merged) != null
  }
  const find = signal(false)
  const query = signal("")
  const matches = signal(0)
  const editorWidth = signal(0)
  const hasEditor = () => available() && (value().length > 0 || (tab() === "currentFile" && !!status()?.available))
  const refreshDisabled = () => busy() || (missingHelper() !== undefined && helperBusy())
  const showFind = () => {
    if (hasEditor() && !loading()) find.set(true)
  }
  keymap.bind("mod+f", showFind)
  // An immediate missing-Helper response can open the global question.
  // Start once the sheet is in the overlay stack, so the question stays on top.
  let started = false
  const firstLayout = () => {
    if (started || !active) return
    started = true
    void refresh()
  }
  return <><Sheet open side="right" accessibilityLabel={text("openHosts")} backdropClass="bg-black/50"
    popupClass="bg-form-surface shadow-lg" popupStyle={{width: Math.min(windowSize().width, Math.max(320, windowSize().width * .75))}}
    onOpenChange={event => { if (!event.open) void close() }}>
    <View class="min-h-0 flex-1" onLayout={firstLayout}>
      <View testID="hosts-nav" class="h-[55px] shrink-0 flex-row items-center gap-3 bg-form-nav pl-3 pr-5">
        <Button testID="hosts-close" accessibilityLabel={t("close")} disabled={busy()} onPress={() => void close()}
          class="flex-row items-center gap-3 py-[6px] active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring">
          <View class="group size-6 items-center justify-center">
            <Image src={closeIcon} class="size-[18px] tint-black dark:tint-foreground group-hover:tint-[#fdab1f]" />
          </View>
          <Text class="text-base text-black dark:text-foreground">{text("hostsTitle")}</Text>
        </Button>
        <View class="flex-1" />
        <If when={!!data() && !compact()}>{previewTabs()}</If>
        <If when={!data()}>
          <SiteRefresh id="hosts-refresh" loading={loading()} disabled={refreshDisabled()} refresh={() => void refresh()} />
        </If>
      </View>
      <If when={!loading() && !!data() && !status()?.available}>
        <View class="flex-row items-center gap-3 px-4 py-2">
          <Text class="min-w-0 flex-1 text-sm text-muted-foreground">{text(p.writer ? "writerUnavailable" : "hostsReadOnly")}</Text>
          <If when={!!p.writer?.enable && !helperBusy() && !dirty()}>
            <Action id="hosts-install" label={text("helperInstall")} disabled={busy()} onPress={() => void enable()} />
          </If>
        </View>
      </If>
      <If when={!!data() && compact()}>
        <View class="px-3 py-2">{previewTabs()}</View>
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
      <View testID="hosts-main" class="flex-1 min-h-0 overflow-hidden">
        <If when={!loading() && !data() && missingHelper() !== undefined}>
          <View testID="hosts-helper-state" class="flex-1 items-center justify-center gap-3 px-5">
            <View class="size-12 items-center justify-center rounded-full bg-muted" importantForAccessibility="no-hide-descendants">
              <If when={helperBusy() || busy()} else={<Glyph name={restored() ? "Memo" : "lock"} size={24} active />}>
                <SiteSpinner size={22} />
              </If>
            </View>
            <Text class="text-base font-semibold text-foreground">{text("hostsHelperTitle")}</Text>
            <If when={!helperBusy() && !busy()}>
              <Text class="text-sm text-muted-foreground">{text(restored() ? "hostsRefreshReady" : "hostsNeedsHelper")}</Text>
              <If when={!!p.writer?.enable && !restored()}>
                <Action id="hosts-install" label={text("helperInstall")} primary onPress={() => void enable()} />
              </If>
            </If>
          </View>
        </If>
        <If when={loading()} else={<If when={available()}>
          <If when={tab() === "mergedFile"}>
            <Text class="px-3 py-1 text-sm text-muted-foreground">{text(data()?.merged === data()?.content ? "hostsSame" : "hostsChanged")}</Text>
          </If>
          <If when={hasEditor()} else={<Empty label={text(tab() === "plannedEntries" ? "noHostEntries" : "emptyHostsFile")} />}>
            <View class="min-h-0 flex-1" onLayout={({bounds}) => editorWidth.set(bounds.size.width)}>
              <Editor testID="hosts-content" value={value()} readOnly={tab() !== "currentFile" || !writable()}
                onChange={({value}) => { if (tab() === "currentFile" && writable()) draft.set(value) }}
                lineNumbers activeLine softWrap={false} scrollBeyondLastLine={false} tabSize={4} {...monacoEditorLook} language="ini" ref={editor}
                highlighting={false} decorations={ini.colors()}
                search={find() ? {query: query()} : null}
                onSearchChange={({result}) => matches.set(result.count)}
                onFindWithSelection={({query: selection}) => { query.set(selection); showFind() }}
                onLayout={() => void ini.update()} onScroll={() => void ini.update()}
                fontFamily={editorFamily()} fontSize={editorSize().fontSize} lineHeight={editorSize().lineHeight}/>
              <If when={find()}>
                <EditorFindPanel kind="config" width={editorWidth()} query={query()} matches={matches()}
                  change={v => query.set(v)} previous={() => editor?.run("findPrevious")}
                  next={() => editor?.run("findNext")} close={() => find.set(false)} />
              </If>
            </View>
          </If>
        </If>}>
          <Empty label={t("loading")} />
        </If>
      </View>
      <View testID="hosts-tools" class="min-h-[60px] shrink-0 flex-row flex-wrap items-center bg-form-nav dark:bg-form-surface px-5 py-[14px]">
        <If when={!!p.reveal}>
          <IconButton id="hosts-reveal" fileTool toolWidth={52} size={16} class={fileControl}
            joined={p.writer && (!data() || !!status()?.available) ? "first" : undefined}
            name="FolderOpened" label={text("vhostOpen")} disabled={busy()}
            onPress={() => void p.reveal?.().catch(reason => { if (active) error.set(String(reason)) })} />
        </If>
        <If when={!!p.writer && (!data() || !!status()?.available)}>
          <IconButton id="hosts-save" fileTool toolWidth={52} size={16} class={fileControl} joined={p.reveal ? "last" : undefined}
            name="Save" label={text("vhostSave")} loading={saving()} disabled={!canSave()} onPress={() => void write("replace")} />
        </If>
        <Text class="min-w-0 flex-1 select-text truncate px-3 text-sm text-muted-foreground">{filePath()}</Text>
        <If when={!!data() && writable()}>
          <View class="flex-row flex-wrap items-center gap-2">
            <Action id="hosts-sync" label={text("syncHosts")} disabled={dirty() || busy() || loading() || data()?.merged == null} onPress={() => void write("sync")} />
            <Action id="hosts-clear" label={text("clearHosts")} disabled={dirty() || busy() || loading()} onPress={() => void write("clear")} />
          </View>
        </If>
        <If when={!!data()}>
          <View class="ml-auto pl-3 shrink-0">
            <FileSearchRefresh kind="config" refreshId="hosts-refresh" search={showFind}
              searchDisabled={!hasEditor() || loading()} refreshDisabled={refreshDisabled() || loading()}
              refresh={() => void refresh()} loading={loading()} />
          </View>
        </If>
      </View>
      <MessageLayer modal topInset={55} />
    </View>
  </Sheet>
  <Each of={dialogs()} key={item => item.id}>{item => <HostsConfirmationDialog question={item()} />}</Each>
  </>
}
