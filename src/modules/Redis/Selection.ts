import { signal } from "nsh"

export interface RedisPreferences {
  dirs: string[]
  notes: Record<string, string>
  selected: string
}
interface Store {
  read(): Promise<RedisPreferences>
  save(profile: RedisPreferences): Promise<RedisPreferences>
}

// A new runtime must observe any save already dispatched by the preceding owner.
let pending = Promise.resolve()
function ordered<T>(work: () => Promise<T>) {
  const result = pending.then(work)
  pending = result.then(() => {}, () => {})
  return result
}

export class RedisSelection {
  private profile = signal<RedisPreferences | null>(null)
  private reading?: Promise<void>

  constructor(private readonly store: Store, private readonly current: () => boolean) {}

  confirmed = () => this.profile()?.selected ?? ""
  directories = () => this.profile()?.dirs ?? []
  note = (bin: string) => this.profile()?.notes[bin] ?? ""

  load() {
    if (this.profile()) return Promise.resolve()
    this.reading ??= ordered(async () => {
      if (!this.current()) return
      const profile = await this.store.read()
      if (this.current()) this.profile.set(profile)
    }).finally(() => { this.reading = undefined })
    return this.reading
  }

  private async update(change: (profile: RedisPreferences) => RedisPreferences | undefined) {
    if (!this.current()) return
    await this.load()
    await ordered(async () => {
      const profile = this.profile()
      if (!this.current() || !profile) return
      const next = change(profile)
      if (!next) return
      const saved = await this.store.save(next)
      if (this.current()) this.profile.set(saved)
    })
  }

  async choose(bin: string, verified: (path: string) => boolean) {
    if (!verified(bin)) return
    await this.update(profile => verified(bin) ? { ...profile, selected: bin } : undefined)
  }

  saveDirectories = (dirs: string[]) => this.update(profile => ({ ...profile, dirs }))

  saveNote = (bin: string, value: string) => this.update(profile => {
    const notes = { ...profile.notes }
    const note = value.trim().slice(0, 200)
    if (note) notes[bin] = note
    else delete notes[bin]
    return { ...profile, notes }
  })
}
