import { strict as assert } from "node:assert"
import { trayPlacement } from "../../src/app/trayPlacement.ts"

{
  const panel = {
    id: "external", primary: false, name: "", scaleFactor: 1.5, cutouts: [],
    bounds: { origin: { x: -1200, y: 260 }, size: { width: 1200, height: 820 } },
    visibleBounds: { origin: { x: -1170, y: 290 }, size: { width: 1140, height: 760 } },
  }
  const primary = { ...panel, id: "primary", primary: true,
    bounds: { origin: { x: 0, y: 0 }, size: { width: 1800, height: 1100 } } }
  for (const [x, y, nextX, nextY] of [
    [-45, 262, -300, 290],
    [-45, 1052, -300, 615],
    [-1197, 650, -1170, 438.5],
    [-24, 1030, -300, 615],
  ]) {
    const placement = trayPlacement({ origin: { x, y }, size: { width: 12, height: 12 } }, [primary, panel])
    assert.equal(placement?.display, "external")
    assert.deepEqual(placement?.position, { x: nextX, y: nextY })
    assert.deepEqual(placement?.size, { width: 270, height: 435 })
  }
  const small = { ...panel, visibleBounds: { origin: { x: -1100, y: 280 }, size: { width: 210, height: 335 } } }
  const placement = trayPlacement({ origin: { x: -1000, y: 265 }, size: { width: 18, height: 12 } }, [small])
  assert.deepEqual(placement?.position, small.visibleBounds.origin)
  assert.deepEqual(placement?.size, small.visibleBounds.size)
}

console.log("PASS tray placement for four edges, a secondary display and constrained work areas")
