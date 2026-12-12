import type { EditorConfig } from "../bridge"

// Monaco uses a multiplier below eight and absolute points from eight onward.
export function editorMetrics(config: Pick<EditorConfig, "fontSize" | "lineHeight">) {
  const fontSize = config.fontSize === 0 ? 12 : Math.max(6, Math.min(config.fontSize, 100))
  const height = Math.max(0, Math.min(config.lineHeight, 150))
  const points = height < 8 ? fontSize * (height || 1.5) : height
  return { fontSize, lineHeight: Math.max(8, Math.round(points)) }
}
