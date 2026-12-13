import type { RustupTarget, RustupToolchain } from "./Wire"

export interface RustupVersion {
  key: string
  version: string
  toolchain?: RustupToolchain
  isDefault: boolean
}

export function versionRows(releases: readonly { version: string }[], toolchains: readonly RustupToolchain[],
  query: string): RustupVersion[] {
  const matches = new Map<string, RustupToolchain>()
  for (const chain of toolchains) {
    if (!matches.has(chain.version)) matches.set(chain.version, chain)
  }
  const defaultVersion = toolchains.find(chain => chain.isDefault)?.version
  const occurrences = new Map<string, number>()
  const rows = releases.map(({ version }) => {
    const count = occurrences.get(version) ?? 0
    occurrences.set(version, count + 1)
    return { key: count ? version + "-" + count : version, version, toolchain: matches.get(version),
      isDefault: defaultVersion === version }
  })
  const search = query.trim()
  // Searching versions keeps the upstream order. The unfiltered view puts installed versions first.
  if (search) return rows.filter(row => row.version.includes(search))
  return rows.sort((a, b) => Number(!!b.toolchain) - Number(!!a.toolchain))
}

export function targetRows(rows: readonly RustupTarget[], query: string): RustupTarget[] {
  const search = query.trim()
  return rows.filter(row => !search || row.name.includes(search))
    .sort((a, b) => Number(b.installed) - Number(a.installed))
}
