import { signal } from "nsh"

// Loading the CLI and resolving php-config fail independently. A missing
// development tool must never replace, or delay, a valid Loaded list.
class Snapshot<T> {
  readonly value = signal<T | undefined>(undefined)
  readonly busy = signal(false)
  readonly error = signal("")
  private pending?: Promise<void>
  private again = false
  private disposed = false

  constructor(private read: () => Promise<T>, private retainOnFailure = true) {}

  load(force: boolean): Promise<void> {
    if (this.disposed) return Promise.resolve()
    if (this.pending) {
      if (force) this.again = true
      return this.pending
    }
    if (!force && this.value() !== undefined) return Promise.resolve()
    this.busy.set(true)
    this.error.set("")
    this.pending = Promise.resolve().then(async () => {
      try {
        while (!this.disposed) {
          try {
            const value = await this.read()
            if (!this.disposed && !this.again) this.value.set(value)
          } catch (cause) {
            if (!this.disposed && !this.again) {
              if (!this.retainOnFailure) this.value.set(undefined)
              this.error.set(cause instanceof Error ? cause.message : String(cause))
            }
          }
          if (!this.again) break
          this.again = false
        }
      } finally {
        this.pending = undefined
        this.busy.set(false)
      }
    })
    return this.pending
  }

  dispose() {
    this.disposed = true
  }
}

class Extensions {
  readonly names: Snapshot<string[]>
  readonly folder: Snapshot<string>
  constructor(read: () => Promise<string[]>, folder: () => Promise<string>) {
    this.names = new Snapshot(read)
    this.folder = new Snapshot(folder, false)
  }
  load(force = false) {
    void this.folder.load(force)
    return this.names.load(force)
  }
  dispose() {
    this.names.dispose()
    this.folder.dispose()
  }
}

export class ExtensionLists {
  private rows = new Map<string, Extensions>()
  constructor(private read: (bin: string) => Promise<string[]>, private directory: (bin: string) => Promise<string>) {}

  row(bin: string) {
    let item = this.rows.get(bin)
    if (!item) {
      item = new Extensions(() => this.read(bin), () => this.directory(bin))
      this.rows.set(bin, item)
    }
    return item
  }
  dispose() {
    for (const item of this.rows.values()) item.dispose()
    this.rows.clear()
  }
}
