import { cleanup, signal, View, type JSX } from "nsh"
import { Configuration } from "../Conf"
import { LogView } from "../Log"
import { Action, Empty, panel } from "../UI/index"
import type { ConfigFile, Installation, LogChunk, LogCursor } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang/index"

interface Target { kind: string; bin?: string }
export interface FileOwner {
  current(): Installation | undefined
  target(bin: string): Promise<Target>
  read(target: string): Promise<ConfigFile>
  save(text: string, revision: string, target: Target): Promise<ConfigFile>
  tools(target: string): ModuleClient["configTools"]
  log(kind: string, cursor?: LogCursor): Promise<LogChunk>
  clear(kind: string): Promise<LogChunk>
  reveal(kind: string): Promise<void>
  discard(): Promise<boolean>
  check?: { disabled(): boolean; run(): void }
}

// Leaving the page must preserve a draft. A change of major mounts a new page
// with its own bound callbacks, so an earlier confirmation cannot follow selection.
export class VersionDocuments {
  private documents = new Map<string, DocumentController>()
  constructor(private owner: FileOwner, readonly display: {
    configId: string
    logId: string
    logLabel(): string
    language?: string
    common?(document: DocumentController, setValid: (valid: boolean) => void): JSX.Element
  }) {}

  dirty = () => Array.from(this.documents.values()).some(document => document.dirty())
  busy = () => Array.from(this.documents.values()).some(document => document.saving())

  document(target: Target) {
    let document = this.documents.get(target.kind)
    if (!document) {
      document = new DocumentController({
        read: () => this.owner.read(target.kind),
        save: (text, revision) => this.owner.save(text, revision, target),
        discard: this.owner.discard,
        saved: file => notify("saved", file.path),
        fail,
      })
      this.documents.set(target.kind, document)
    }
    return document
  }

  private page(page: "config" | "log") {
    const files = this, owner = this.owner
    return <FilePage files={files} owner={owner} page={page} />
  }
  config = () => this.page("config")
  log = () => this.page("log")
}

interface PageProps {
  files: VersionDocuments
  owner: FileOwner
  page: "config" | "log"
}

function FilePage(p: PageProps) {
  const rows = () => {
    const current = p.owner.current()
    return current ? [current] : []
  }
  return <If when={rows().length} else={<View class={panel}><Empty label={t("notSelected")} /></View>}>
    <Each of={rows()} key={item => JSON.stringify([item.bin, item.version])}>
      {row => <TargetView files={p.files} owner={p.owner} page={p.page} bin={row().bin} />}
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
    <BoundFile files={p.files} owner={p.owner} page={p.page} target={target()!} />
  </If>
}

function BoundFile(p: PageProps & {target: Target}) {
  const target = p.target
  if (p.page === "log")
    return <LogView editorId={p.files.display.logId} label={p.files.display.logLabel()}
      read={cursor => p.owner.log(target.kind, cursor)}
      reveal={() => p.owner.reveal(target.kind)}
      clear={() => p.owner.clear(target.kind)} fail={fail} />
  const document = p.files.document(target)
  const common = p.files.display.common
  return <Configuration tools={p.owner.tools(target.kind)} editorId={p.files.display.configId}
    document={document} check={p.owner.check} language={p.files.display.language}
    common={common ? setValid => common(document, setValid) : undefined} />
}
