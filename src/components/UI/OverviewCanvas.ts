import { token, type CanvasRenderingContext2D } from "nsh"

export const previewLineHeight = 2
export const previewGutter = 8
export const previewMaxColumns = 120

// Measure the whole editor row, before allocating the overview. Using the
// remaining text width here would feed each resize back into the calculation.
export function overviewWidth(editorWidth: number, fontSize: number) {
  const contentWidth = Math.max(0, editorWidth - 96)
  const columns = Math.floor(contentWidth / (fontSize * 0.56 + 1))
  return previewGutter + Math.max(40, Math.min(previewMaxColumns, columns))
}

export function drawOverviewRows(
  ctx: CanvasRenderingContext2D,
  count: number,
  textAt: (row: number) => string,
  left = 0,
) {
  ctx.save()
  ctx.font = "2px monospace"
  ctx.textBaseline = "top"
  ctx.fillStyle = token("log-text")
  ctx.globalAlpha = 0.55
  for (let row = 0; row < count; row++) {
    ctx.fillText(textAt(row), left, row * previewLineHeight)
  }
  ctx.restore()
}
