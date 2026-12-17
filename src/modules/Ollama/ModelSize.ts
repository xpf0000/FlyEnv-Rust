import type { Group } from "./Wire"

export function filterModels(groups: Group[], value: string) {
  const search = value.trim().toLowerCase()
  const expanded = new Set<string>()
  if (!search) return { groups, expanded }
  const result: Group[] = []
  for (const group of groups) {
    const matching = group.children.filter(row => row.name.toLowerCase().includes(search))
    const root = group.name.toLowerCase().includes(search)
    if (matching.length) expanded.add(group.name)
    if (root || matching.length) result.push(root ? group : { name: group.name, children: matching })
  }
  return { groups: result, expanded }
}
