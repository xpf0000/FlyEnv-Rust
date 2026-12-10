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
  private profile?: RedisPreferences
  private reading?: Promise<void>

  constructor(private readonly store: Store, private readonly current: () => boolean) {}

  confirmed = () => this.profile?.selected ?? ""

  load() {
    if (this.profile) return Promise.resolve()
    this.reading ??= ordered(async () => {
      if (!this.current()) return
      const profile = await this.store.read()
      if (this.current()) this.profile = profile
    }).finally(() => { this.reading = undefined })
    return this.reading
  }

  async choose(bin: string, verified: (path: string) => boolean) {
    if (!this.current() || !verified(bin)) return
    await this.load()
    await ordered(async () => {
      if (!this.current() || !this.profile || !verified(bin)) return
      const saved = await this.store.save({ ...this.profile, selected: bin })
      if (this.current()) this.profile = saved
    })
  }
}
