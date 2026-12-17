// FlyEnv render/util/ModelSize.ts. Capacity estimates apply to both model libraries.
export interface ModelMemory {
  ramMib: number
  vramMib: number
}

export function modelColor(size: string, hardware?: ModelMemory) {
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
