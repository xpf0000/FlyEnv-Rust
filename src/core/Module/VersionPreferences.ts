import { signal } from "nsh"
import type { VersionPreferences } from "../../bridge"

export type { VersionPreferences }
export type NoteIdentity = { version?: string; installDir: string; unverified?: boolean }

// Scanners supply resolved absolute paths. Use the same slash form as
// InstalledVersionNote.ts, including for an issue with no version.
function installedNoteKey(module: string, bin: string, row: NoteIdentity, verbatim = false) {
  const normalized = (path: string) => {
    const slashes = path.replaceAll("\\", "/")
    // Win32 canonical paths use a verbatim prefix. InstalledVersionNote
    // stored ordinary drive and share roots through pathe.normalize.
    const plain = verbatim ? slashes : slashes.replace(/^\/\/\?\/UNC\//i, "//").replace(/^\/\/\?\/([a-z]:\/)/i, "$1")
    return plain.replace(/^([a-z]):/, drive => drive.toUpperCase()) || "."
  }
  return JSON.stringify([module, row.version ?? "", normalized(bin), normalized(row.installDir)])
}

// Desktop imports keep the full installed-version identity, even in a
// provider whose Native notes were keyed by executable path alone.
export function noteKey(module: string, notes: VersionPreferences["notes"], bin: string, row?: NoteIdentity, versioned = false) {
  if (!row) return bin
  const key = installedNoteKey(module, bin, row)
  if (Object.hasOwn(notes, key)) return key
  const existing = installedNoteKey(module, bin, row, true)
  if (Object.hasOwn(notes, existing)) return existing
  return versioned ? key : bin
}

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
    private readonly versioned = false,
  ) {}

  // Some original scanners omitted a component of a version. The owner
  // can supply that spelling for a verified row at the exact same location.
  originalNoteVersion?: (version: string) => string | undefined
  private originalNote(bin: string, row?: NoteIdentity) {
    if (!row?.version || row.unverified) return undefined
    const version = this.originalNoteVersion?.(row.version)
    return version ? installedNoteKey(this.module, bin, { ...row, version }) : undefined
  }

  confirmed = () => this.profile()?.selected ?? ""
  directories = () => this.profile()?.dirs ?? []
  note = (bin: string, row?: NoteIdentity) => {
    const notes = this.profile()?.notes
    if (!notes) return ""
    const key = noteKey(this.module, notes, bin, row, this.versioned)
    // A legacy path-only note has no verified association with an invalid row.
    const original = this.originalNote(bin, row)
    return notes[key] ?? (original ? notes[original] : undefined) ?? (row?.version && !row.unverified ? notes[bin] : undefined) ?? ""
  }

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

  forgetRemoved = (bin: string, row?: NoteIdentity) => this.update(profile => {
    const key = noteKey(this.module, profile.notes, bin, row, this.versioned)
    const original = this.originalNote(bin, row)
    if (profile.selected !== bin && !Object.hasOwn(profile.notes, bin) && !Object.hasOwn(profile.notes, key)
      && (!original || !Object.hasOwn(profile.notes, original))) return
    const notes = { ...profile.notes }
    if (original) delete notes[original]
    if (!this.versioned || !row || (row.version && !row.unverified)) delete notes[bin]
    delete notes[key]
    return { ...profile, notes, selected: profile.selected === bin ? "" : profile.selected }
  })

  saveNote = (bin: string, value: string, row?: NoteIdentity) => this.update(profile => {
    const notes = { ...profile.notes }
    const note = value.trim().slice(0, 200)
    const key = noteKey(this.module, profile.notes, bin, row, this.versioned)
    // Only an explicit edit consumes a path-only remark. Temporary scan
    // failures, upgrades in place and missing volumes must not purge notes.
    if (this.versioned && row?.version && !row.unverified) delete notes[bin]
    const original = this.originalNote(bin, row)
    if (original) delete notes[original]
    if (note) notes[key] = note
    else delete notes[key]
    return { ...profile, notes }
  })
}
