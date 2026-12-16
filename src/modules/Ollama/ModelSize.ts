// FlyEnv render/util/ModelSize.ts and Ollama/models/all/setup.ts
import type { Group, Hardware } from "./Wire"

export function modelColor(size: string, hardware?: Hardware) {
  const match = size.toUpperCase().match(/(\d+(?:\.\d+)?)\s*(KB|MB|GB|TB)/)
  if (!hardware || (!hardware.ramMib && !hardware.vramMib) || !match) return
  const value = Number(match[1])
  if (!value) return
  const gb = value * (match[2] === "TB" ? 1024 : match[2] === "GB" ? 1 : match[2] === "MB" ? 1 / 1024 : 1 / 1024 ** 2)
  const ram = Math.round(hardware.ramMib * 100 / 1024) / 100
  const vram = Math.round(hardware.vramMib * 100 / 1024) / 100
  if (gb <= Math.max(vram * .7, ram * .15)) return "success"
  if (gb <= Math.max(vram, ram * .3)) return "warning"
  return "danger"
}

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
