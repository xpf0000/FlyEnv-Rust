import { signal } from "nsh"
import type { VersionPreferences } from "../../bridge"

export type { VersionPreferences }
export interface VersionPreferencesStorage {
  read(): Promise<VersionPreferences>
  save(profile: VersionPreferences, expected: VersionPreferences): Promise<VersionPreferences>
}

const generations = new Map<string, number>()
const generation = (module: string) => generations.get(module) ?? 0
export function invalidateVersionPreferences(module: string) {
  generations.set(module, generation(module) + 1)
}

export class ScanDirectoriesChanged extends Error {
  constructor() { super("Scan directories changed. Reload them before saving.") }
}
export function sameScanDirectories(current: readonly string[], expected: readonly string[]) {
  return current.length === expected.length && current.every((path, index) => path === expected[index])
}
export function checkScanDirectories(current: readonly string[], expected?: readonly string[]) {
  if (expected && !sameScanDirectories(current, expected)) throw new ScanDirectoriesChanged()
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
  private observed = -1

  constructor(
    private readonly module: string,
    private readonly store: VersionPreferencesStorage,
    private readonly current: () => boolean,
  ) {}

  confirmed = () => this.profile()?.selected ?? ""
  directories = () => this.profile()?.dirs ?? []
  note = (bin: string) => this.profile()?.notes[bin] ?? ""

  async load(refresh = false): Promise<void> {
    if (this.profile() && this.observed === generation(this.module) && !refresh) return
    this.reading ??= ordered(this.module, async () => {
      if (!this.current()) return
      const observed = generation(this.module)
      const profile = await this.store.read()
      if (this.current() && observed === generation(this.module)) {
        this.profile.set(profile)
        this.observed = observed
      }
    }).finally(() => { this.reading = undefined })
    await this.reading
    if (this.current() && this.observed !== generation(this.module)) await this.load()
  }

  private async update(change: (profile: VersionPreferences) => VersionPreferences | undefined) {
    if (!this.current()) return
    await ordered(this.module, async () => {
      if (!this.current()) return
      const observed = generation(this.module)
      const profile = await this.store.read()
      if (!this.current()) return
      const next = change(profile)
      const saved = next ? await this.store.save(next, profile) : profile
      if (this.current() && observed === generation(this.module)) {
        this.profile.set(saved)
        this.observed = observed
      }
    })
  }

  async choose(bin: string, verified: (path: string, profile: VersionPreferences) => boolean) {
    await this.update(profile => verified(bin, profile) ? { ...profile, selected: bin } : undefined)
  }

  saveDirectories = (dirs: string[], expected?: readonly string[]) => this.update(profile => {
    checkScanDirectories(profile.dirs, expected)
    return { ...profile, dirs }
  })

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
