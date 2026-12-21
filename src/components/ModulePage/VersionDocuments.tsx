import { cleanup, signal, View, type JSX } from "nsh"
import { Configuration } from "../Conf"
import { LogView } from "../Log"
import { Action, Empty, panel } from "../UI/index"
import type { ConfigFile, Installation, LogChunk, LogCursor } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang/index"

interface Target { kind: string; cacheKey?: string; bin?: string; logs?: Record<string, string> }
interface LogDisplay { id: string; label(): string; name?: string }
export interface FileOwner {
  refreshOnOpen?: boolean
  current(): Installation | undefined
  target(bin: string): Promise<Target>
  read(target: string): Promise<ConfigFile>
  missingMessage?(error: unknown): string | undefined
  save(text: string, revision: string, target: Target): Promise<ConfigFile>
  tools(target: string): ModuleClient["configTools"]
  log(kind: string, cursor?: LogCursor): Promise<LogChunk>
  clear(kind: string): Promise<LogChunk>
  clearConfirmed?(kind: string, cursor?: LogCursor): Promise<LogChunk>
  reveal(kind: string): Promise<void>
  discard(): Promise<boolean>
  check?: { disabled(): boolean; run(): void }
}

// Leaving the page must preserve a draft. A change of major mounts a new page
// with its own bound callbacks, so an earlier confirmation cannot follow selection.
export class VersionDocuments {
  private documents = new Map<string, DocumentController>()
  constructor(private owner: FileOwner, readonly display: {
    drawer?: boolean
    configId: string
    fileCard?: boolean
    monacoLogLayout?: boolean
    logId: string
    logLabel(): string
    logName?: string
    sharedLog?: string
    language?: string
    documentation?: string
    common?(document: DocumentController, setValid: (valid: boolean) => void): JSX.Element
  }) {}

  dirty = () => Array.from(this.documents.values()).some(document => document.dirty())
  busy = () => Array.from(this.documents.values()).some(document => document.saving())

  document(target: Target) {
    const key = target.cacheKey ?? target.kind
    let document = this.documents.get(key)
    if (!document) {
      document = new DocumentController({
        read: () => this.owner.read(target.kind),
        missingMessage: this.owner.missingMessage,
        save: (text, revision) => this.owner.save(text, revision, target),
        discard: this.owner.discard,
        saved: file => notify("saved", file.path),
        fail,
      })
      this.documents.set(key, document)
    }
    return document
  }

  private page(log?: LogDisplay) {
    const files = this, owner = this.owner
    return <FilePage files={files} owner={owner} log={log} />
  }
  config = () => this.page()
  log = () => {
    const { logId, logLabel, logName, sharedLog } = this.display
    if (!sharedLog) return this.logPage(logId, logLabel, logName)
    const owner = this.owner
    return <LogView monacoLayout={this.display.monacoLogLayout} editorId={logId} label={logLabel()}
      read={cursor => owner.log(sharedLog, cursor)}
      reveal={() => owner.reveal(sharedLog)}
      clear={cursor => owner.clearConfirmed ? owner.clearConfirmed(sharedLog, cursor) : owner.clear(sharedLog)} fail={fail} />
  }
  logPage = (id: string, label: () => string, name?: string) => this.page({ id, label, name })
}

interface PageProps {
  files: VersionDocuments
  owner: FileOwner
  log?: LogDisplay
}

function FilePage(p: PageProps) {
  const rows = () => {
    const current = p.owner.current()
    return current ? [current] : []
  }
  return <If when={rows().length} else={<View class={panel}><Empty label={t("notSelected")} /></View>}>
    <Each of={rows()} key={item => JSON.stringify([item.bin, item.version])}>
      {row => <TargetView files={p.files} owner={p.owner} log={p.log} bin={row().bin} />}
    </Each>
  </If>
}

function TargetView(p: PageProps & { bin: string }) {
  const target = signal<Target | null>(null)
  const error = signal("")
  let active = true
  const load = async () => {
    error.set("")
    try {
      const value = await p.owner.target(p.bin)
      if (active) target.set(value)
    } catch (cause) {
      if (active) error.set(cause instanceof Error ? cause.message : String(cause))
    }
  }
  cleanup(() => { active = false })
  void load()
  return <If when={!!target()} else={
    <View class={panel}>
      <Empty label={error() || t("loading")} action={
        <If when={!!error()}><Action label={t("retry")} onPress={() => void load()} /></If>
      } />
    </View>
  }>
    <BoundFile files={p.files} owner={p.owner} log={p.log} target={target()!} />
  </If>
}

function BoundFile(p: PageProps & {target: Target}) {
  const target = p.target
  if (p.log) {
    const kind = p.log.name ? target.logs?.[p.log.name] : target.kind
    if (!kind) return <View class={panel}><Empty label={t("unavailable")} /></View>
    return <LogView monacoLayout={p.files.display.monacoLogLayout} presentation={p.files.display.drawer ? "drawer" : undefined} editorId={p.log.id} label={p.log.label()}
      read={cursor => p.owner.log(kind, cursor)}
      reveal={() => p.owner.reveal(kind)}
      clear={cursor => p.owner.clearConfirmed ? p.owner.clearConfirmed(kind, cursor) : p.owner.clear(kind)} fail={fail} />
  }
  const document = p.files.document(target)
  if (p.owner.refreshOnOpen && document.file() && !document.dirty()) void document.load()
  const common = p.files.display.common
  return <Configuration drawer={p.files.display.drawer} fileCard={p.files.display.fileCard}
    reloadNeeded={p.files.display.fileCard ? document.dirty : undefined} tools={p.owner.tools(target.kind)} editorId={p.files.display.configId}
    document={document} check={p.owner.check} language={p.files.display.language} documentation={p.files.display.documentation}
    common={common ? setValid => common(document, setValid) : undefined} />
}
