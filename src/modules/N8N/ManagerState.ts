import { signal } from "nsh"
import type { NpmVersion } from "./Wire"

export function createVersionList(options: {
  current(): boolean
  busy(): boolean
  installed(): string[]
  ensureInstalled(): Promise<unknown>
  fetch(): Promise<NpmVersion[]>
  fail(error: unknown): void
}) {
  const versions = signal<NpmVersion[]>([])
  const fetching = signal(false)
  const installed = (version: string) => options.installed().includes(version)

  async function load(force = false) {
    if (!options.current() || options.busy() || fetching() || (!force && versions().length)) return
    fetching.set(true)
    if (force) versions.set([])
    try {
      // A local scan failure cannot prevent listing online packages.
      try { await options.ensureInstalled() }
      catch (error) { if (options.current()) options.fail(error) }
      if (!options.current()) return
      const rows = await options.fetch()
      if (options.current()) versions.set(rows)
    } catch (error) {
      if (options.current()) options.fail(error)
    } finally {
      if (options.current()) fetching.set(false)
    }
  }
  return { versions, fetching, installed, load }
}
