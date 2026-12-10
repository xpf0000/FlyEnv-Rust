import { VersionPreferencesStore, type VersionPreferencesStorage } from "../../core/Module/VersionPreferences"
export type { VersionPreferences as RedisPreferences } from "../../core/Module/VersionPreferences"

export class RedisSelection extends VersionPreferencesStore {
  constructor(store: VersionPreferencesStorage, current: () => boolean) {
    super("redis", store, current)
  }
}
