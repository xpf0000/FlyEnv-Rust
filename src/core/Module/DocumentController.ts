import { signal } from "nsh"
import type { ConfigFile } from "../../bridge"

export interface DocumentProvider {
  read(): Promise<ConfigFile>
  save(text: string, revision: string): Promise<ConfigFile>
  saveUnchanged?: boolean
  discard(): Promise<boolean>
  saved(file: ConfigFile): void
  missingMessage?(error: unknown): string | undefined
  fail(error: unknown): void
}

function normalized(file: ConfigFile): ConfigFile {
  return { ...file, text: file.text.replace(/\r\n?/g, "\n") }
}

export class DocumentController {
  readonly file = signal<ConfigFile | null>(null)
  // A reload starts a new editing session. Saving a revision keeps that session.
  readonly editSession = signal<object>({})
  readonly draft = signal("")
  readonly missing = signal("")
  readonly loading = signal(false)
  readonly saving = signal(false)
  private confirming = false

  constructor(private readonly provider: DocumentProvider) {}

  dirty = () => !!this.file() && this.draft() !== this.file()!.text

  replaceDraft(text: string) {
    this.editSession.set({})
    this.draft.set(text.replace(/\r\n?/g, "\n"))
  }

  // A loaded template can be the editor's comparison text, while the
  // revision still belongs to the original file on disk.
  replaceBaseline(text: string) {
    const file = this.file()
    if (!file) return
    this.file.set(normalized({ ...file, text }))
    this.replaceDraft(text)
  }

  async load() {
    if (this.loading() || this.saving() || this.confirming) return
    const before = this.draft()
    this.confirming = true
    try {
      if (this.dirty() && !(await this.provider.discard())) return
      if (this.draft() !== before) return
      this.loading.set(true)
      const next = normalized(await this.provider.read())
      this.file.set(next)
      this.missing.set("")
      if (this.draft() === before) {
        this.replaceDraft(next.text)
      }
    } catch (error) {
      const message = this.provider.missingMessage?.(error)
      if (message && !this.dirty() && this.draft() === before) {
        this.file.set(null)
        this.replaceDraft("")
        this.missing.set(message)
      } else this.provider.fail(error)
    } finally {
      this.loading.set(false)
      this.confirming = false
    }
  }

  async save() {
    const original = this.file()
    if (!original || (!this.provider.saveUnchanged && !this.dirty()) || this.saving() || this.confirming || this.loading()) return
    const text = this.draft()
    this.saving.set(true)
    try {
      const next = normalized(await this.provider.save(text, original.revision))
      this.file.set(next)
      if (this.draft() === text) this.draft.set(next.text)
      this.provider.saved(next)
    } catch (error) {
      this.provider.fail(error)
    } finally {
      this.saving.set(false)
    }
  }
}
