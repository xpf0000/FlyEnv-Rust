import { signal } from "nsh"
import { DocumentController, type DocumentProvider } from "../../core/Module/DocumentController"
import type { Operations, ProjectDocument } from "./Wire"

type FileList = Operations["projectFiles"]["result"]
export type FileGroup = keyof FileList
type Target = { id: string; group: FileGroup }
interface Provider extends Omit<DocumentProvider, "read" | "fail"> {
  list(id: string): Promise<FileList>
  read(key: string): ReturnType<DocumentProvider["read"]>
}

export class ProjectDocuments {
  readonly active = signal<Target | null>(null)
  readonly files = signal<ProjectDocument[]>([])
  readonly selected = signal<ProjectDocument | null>(null)
  readonly document = signal<DocumentController | null>(null)
  readonly loading = signal(false)
  readonly error = signal("")
  readonly fileError = signal("")
  private generation = 0

  constructor(
    private readonly provider: Provider,
    private readonly current: () => boolean,
  ) {}

  dirty = () => this.document()?.dirty() ?? false
  saving = () => this.document()?.saving() ?? false

  report(key: string, cause?: unknown) {
    if (this.current() && this.selected()?.key === key)
      this.fileError.set(cause == null ? "" : cause instanceof Error ? cause.message : String(cause))
  }

  private bind(file: ProjectDocument | null) {
    this.fileError.set("")
    const controller: DocumentController | null =
      file && this.active()?.group !== "logs"
        ? new DocumentController({
            read: () => {
              this.report(file.key)
              return this.provider.read(file.key)
            },
            save: (text, revision) => {
              this.report(file.key)
              return this.provider.save(text, revision)
            },
            discard: this.provider.discard,
            missingMessage: this.active()?.group === "environment" ? this.provider.missingMessage : undefined,
            saved: (value) => {
              if (this.current() && this.document() === controller) this.provider.saved(value)
            },
            fail: (error) => {
              if (this.document() === controller) this.report(file.key, error)
            },
          })
        : null
    this.document.set(controller)
    this.selected.set(file)
  }

  private async discard() {
    const controller = this.document()
    const before = controller?.draft()
    const key = this.selected()?.key
    try {
      return (
        (await this.provider.discard()) && this.document() === controller && controller?.draft() === before
      )
    } catch (error) {
      if (key) this.report(key, error)
      return false
    }
  }

  async open(id: string, group: FileGroup) {
    if (this.saving()) return
    const turn = ++this.generation
    if (this.dirty() && !(await this.discard())) return
    if (!this.current() || turn !== this.generation) return
    this.active.set({ id, group })
    this.files.set([])
    this.bind(null)
    this.error.set("")
    this.loading.set(true)
    try {
      const result = await this.provider.list(id)
      if (!this.current() || turn !== this.generation) return
      this.files.set(result[group])
      this.bind(result[group][0] ?? null)
    } catch (cause) {
      if (this.current() && turn === this.generation)
        this.error.set(cause instanceof Error ? cause.message : String(cause))
    } finally {
      if (this.current() && turn === this.generation) this.loading.set(false)
    }
  }

  async select(key: string) {
    const file = this.files().find((item) => item.key === key)
    if (!file || key === this.selected()?.key || this.saving()) return
    const turn = ++this.generation
    if (this.dirty() && !(await this.discard())) return
    if (this.current() && turn === this.generation) this.bind(file)
  }

  // A transient success notice may outlive the file or even the drawer.
  // Never forward its Escape to another project, tab or replacement editor.
  closeCurrentFile = () => {
    const target = this.active()
    const file = this.selected()
    return () => {
      if (target && this.current() && this.active() === target && this.selected() === file) void this.close()
    }
  }

  async close() {
    if (this.saving()) return
    const turn = ++this.generation
    if (this.dirty() && !(await this.discard())) return
    if (!this.current() || turn !== this.generation) return
    this.active.set(null)
    this.files.set([])
    this.bind(null)
    this.loading.set(false)
    this.error.set("")
  }
}
