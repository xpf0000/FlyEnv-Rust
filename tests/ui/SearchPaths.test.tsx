import { expect, open, test } from "nsh/test"

test("only clipped paths show the immediate label, separately from delayed version errors", async () => {
  const app = await open("./SearchPathsProbe.tsx", { platform: "macos", width: 884, height: 640 })
  const good = "id:open-installation-poc-9.4.4"
  await app.waitFor(good)
  await app.hover(good)
  await app.wait(160)
  const full = "id:installation-overflow-poc-9.4.4"
  expect(app.shows(full)).toBe(true)
  expect(app.layout(full)!.y < app.layout(good)!.y).toBe(true)
  for (const n of [0, 1, 2]) {
    const id = "id:open-invalid-%2Fbad" + n
    const path = "id:installation-overflow-%2Fbad" + n
    const hint = "text:Missing dependency " + n
    await app.hover("id:away")
    await app.wait(400)
    await app.hover(id)
    await app.wait(160)
    expect(app.shows(path)).toBe(n !== 1)
    expect(app.shows(hint)).toBe(false)
    await app.waitFor(hint)
    const ref = app.layout(id)!
    const shown = app.layout(hint)!
    expect(n < 2 ? shown.y > ref.y + ref.height : shown.y + shown.height < ref.y).toBe(true)
    // app.layout excludes transforms. The horizontal position of the drawn
    // version popover is measured from the PNG in check-search-layouts.py.
    expect(shown.width <= 884 / 2).toBe(true)
    expect(app.shows(path)).toBe(n !== 1)
    await app.press(id)
    await app.waitFor("text:Opened /bad" + n)
  }
})

test("the path button follows the service row identifier when a managed version becomes ambiguous", async () => {
  const app = await open("./SearchPathsProbe.tsx", { platform: "macos", width: 884, height: 640 })
  const good = "id:open-installation-poc-9.4.4"
  await app.waitFor("id:service-version-poc-9.4.4")
  expect(app.count(good)).toBe(1)
  await app.press("id:duplicate")
  await app.waitFor("id:open-installation-%2Fb")
  expect(app.count(good)).toBe(0)
  for (const name of ["a", "b"]) {
    await app.press("id:open-installation-%2F" + name)
    await app.waitFor("text:Opened /" + name)
  }
  await app.press("id:duplicate")
  await app.waitFor(good)
  expect(app.count("id:open-installation-%2Fa")).toBe(0)
})
