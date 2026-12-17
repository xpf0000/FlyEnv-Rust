import { signal } from "nsh"

export interface VersionPreferences {
  dirs: string[]
  notes: Record<string, string>
  selected: string
}
export interface VersionPreferencesStorage {
  read(): Promise<VersionPreferences>
  save(profile: VersionPreferences): Promise<VersionPreferences>
}

// A new runtime must observe any save already dispatched by the preceding owner.
const pending = new Map<string, Promise<void>>()
function ordered<T>(module: string, work: () => Promise<T>) {
  const result = (pending.get(module) ?? Promise.resolve()).then(work)
  const done = result.then(() => {}, () => {})
  pending.set(module, done)
  void done.then(() => { if (pending.get(module) === done) pending.delete(module) })
  return result
}

export class VersionPreferencesStore {
  private profile = signal<VersionPreferences | null>(null)
  private reading?: Promise<void>

  constructor(
    private readonly module: string,
    private readonly store: VersionPreferencesStorage,
    private readonly current: () => boolean,
  ) {}

  confirmed = () => this.profile()?.selected ?? ""
  directories = () => this.profile()?.dirs ?? []
  note = (bin: string) => this.profile()?.notes[bin] ?? ""

  load(refresh = false) {
    if (this.profile() && !refresh) return Promise.resolve()
    this.reading ??= ordered(this.module, async () => {
      if (!this.current()) return
      const profile = await this.store.read()
      if (this.current()) this.profile.set(profile)
    }).finally(() => { this.reading = undefined })
    return this.reading
  }

  private async update(change: (profile: VersionPreferences) => VersionPreferences | undefined) {
    if (!this.current()) return
    await this.load()
    await ordered(this.module, async () => {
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

  forgetRemoved = (bin: string) => this.update(profile => {
    if (profile.selected !== bin && !Object.hasOwn(profile.notes, bin)) return
    const notes = { ...profile.notes }
    delete notes[bin]
    return { ...profile, notes, selected: profile.selected === bin ? "" : profile.selected }
  })

  saveNote = (bin: string, value: string) => this.update(profile => {
    const notes = { ...profile.notes }
    const note = value.trim().slice(0, 200)
    if (note) notes[bin] = note
    else delete notes[bin]
    return { ...profile, notes }
  })
}
