import { token, type CanvasRenderingContext2D } from "nsh"

export const previewLineHeight = 2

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
