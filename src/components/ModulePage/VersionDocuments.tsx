import { cleanup, signal, View, type JSX } from "nsh"
import { Configuration } from "../Conf"
import { LogView } from "../Log"
import { CardAppearance } from "../UI/ModuleCard"
import { Action, Empty } from "../UI/index"
import type { ConfigFile, Installation, LogChunk, LogCursor } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, messageError, messageSuccess, notify } from "../../core/Notification"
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
  tools(target: string): ModuleClient["configTools"] & {
    defaultAvailable?(): Promise<boolean>
    compareWithImported?: boolean
  }
  logState?(kind: string): Promise<{stamp: string; empty?: boolean}>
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
    sourceOnly?: boolean
    showLoadDefault?: boolean
    missingFile?(): string
    monacoLogLayout?: boolean
    logOpenHint?(): string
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
        saved: file => this.display.sourceOnly ? messageSuccess("success") : notify("saved", file.path),
        fail: this.display.sourceOnly ? messageError : fail,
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
    const display = this.display
    const { logId, logLabel, logName, sharedLog } = display
    if (!sharedLog) return this.logPage(logId, logLabel, logName)
    const owner = this.owner
    return <LogView presentation={display.sourceOnly ? "file" : undefined} fileCard={display.fileCard}
      monacoLayout={display.monacoLogLayout} revealHint={display.logOpenHint} editorId={logId} label={logLabel()}
      read={cursor => owner.log(sharedLog, cursor)}
      reveal={() => owner.reveal(sharedLog)}
      clear={cursor => owner.clearConfirmed ? owner.clearConfirmed(sharedLog, cursor) : owner.clear(sharedLog)}
      fail={display.sourceOnly ? messageError : fail} />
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
  const NoSelection = () => {
    const message = p.files.display.missingFile?.()
    if (!message) return <View class={CardAppearance().panel}><Empty label={t("notSelected")} /></View>
    if (p.log) return <LogView revealHint={p.files.display.logOpenHint} editorId={p.log.id} label={p.log.label()} presentation="file" fileCard missingFile
      read={cursor => p.owner.log("", cursor)} reveal={() => p.owner.reveal("")}
      clear={() => p.owner.clear("")} fail={fail} />
    const { configId, language, fileCard, sourceOnly } = p.files.display
    return <Configuration editorId={configId} language={language} fileCard={fileCard} monacoLayout={sourceOnly}
      onError={sourceOnly ? messageError : undefined}
      userFile={sourceOnly && !p.files.display.showLoadDefault ? {reloadNeeded: () => false} : undefined}
      missingFile={message} document={p.files.document({ kind: "" })} tools={p.owner.tools("")} />
  }
  return <If when={rows().length} else={<NoSelection />}>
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
    <View class={CardAppearance().panel}>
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
    if (!kind) return <View class={CardAppearance().panel}><Empty label={t("unavailable")} /></View>
    return <LogView monacoLayout={p.files.display.monacoLogLayout} revealHint={p.files.display.logOpenHint}
      presentation={p.files.display.drawer ? "drawer" : p.files.display.sourceOnly ? "file" : undefined}
      editorId={p.log.id} label={p.log.label()}
      read={cursor => p.owner.log(kind, cursor)}
      observe={p.owner.logState ? () => p.owner.logState!(kind) : undefined}
      reveal={() => p.owner.reveal(kind)}
      clear={cursor => p.owner.clearConfirmed ? p.owner.clearConfirmed(kind, cursor) : p.owner.clear(kind)}
      fail={p.files.display.sourceOnly ? messageError : fail} />
  }
  const document = p.files.document(target)
  if (p.owner.refreshOnOpen && document.file() && !document.dirty()) void document.load()
  const common = p.files.display.common
  const sourceOnly = p.files.display.sourceOnly
  return <Configuration drawer={p.files.display.drawer} fileCard={p.files.display.fileCard}
    onError={sourceOnly ? messageError : undefined}
    onExported={sourceOnly ? () => messageSuccess("success") : undefined}
    userFile={sourceOnly && !p.files.display.showLoadDefault ? {reloadNeeded: document.dirty} : undefined} monacoLayout={sourceOnly}
    reloadNeeded={p.files.display.fileCard ? document.dirty : undefined} tools={p.owner.tools(target.kind)} editorId={p.files.display.configId}
    document={document} check={p.owner.check} language={p.files.display.language} documentation={p.files.display.documentation}
    common={common ? setValid => common(document, setValid) : undefined} />
}
