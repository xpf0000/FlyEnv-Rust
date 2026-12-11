import type { Bounds } from "nsh"
import type { Display } from "nsh/desktop"

export function trayPlacement(icon: Bounds, screens: readonly Display[]) {
  const x = icon.origin.x + icon.size.width / 2
  const y = icon.origin.y + icon.size.height / 2
  const distance = ({ bounds }: Display) => {
    const dx = Math.max(bounds.origin.x - x, x - bounds.origin.x - bounds.size.width, 0)
    const dy = Math.max(bounds.origin.y - y, y - bounds.origin.y - bounds.size.height, 0)
    return dx * dx + dy * dy
  }
  const display = [...screens].sort((a, b) => distance(a) - distance(b))[0]
  if (!display) return
  const area = display.visibleBounds
  const width = Math.min(270, area.size.width)
  const height = Math.min(435, area.size.height)
  const left = area.origin.x
  const top = area.origin.y
  const right = left + area.size.width
  const bottom = top + area.size.height
  let arrow: "top" | "bottom" | "left" | "right"
  let popupX = x - width / 2
  let popupY = y - height / 2
  if (y < top || (y <= bottom && x >= left && x <= right && y - top < bottom - y)) {
    arrow = "top"
    popupY = icon.origin.y + icon.size.height
  } else if (y > bottom || (x >= left && x <= right)) {
    arrow = "bottom"
    popupY = icon.origin.y - height
  } else if (x < left) {
    arrow = "left"
    popupX = left
  } else {
    arrow = "right"
    popupX = right - width
  }
  const position = {
    x: Math.min(Math.max(popupX, left), right - width),
    y: Math.min(Math.max(popupY, top), bottom - height),
  }
  const horizontal = arrow === "top" || arrow === "bottom"
  const offset = Math.min(Math.max(horizontal ? x - position.x : y - position.y, 14), (horizontal ? width : height) - 14)
  return {
    display: display.id,
    size: { width, height },
    position,
    arrow,
    offset,
  }
}

