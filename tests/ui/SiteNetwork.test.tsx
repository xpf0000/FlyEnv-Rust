import { expect, open, test } from "nsh/test"

test("explicit enrollment, cancel, failed publish, stale revision and retry without another prompt", async () => {
  const app = await open("./SiteNetworkProbe.tsx", {width: 840, height: 600, platform: "macos"})
  await app.waitFor("text:v50")
  let prompts = 0
  app.onDialog(() => { prompts++; return "Cancel" })
  await app.press("id:toggle")
  await app.waitFor("text:unchanged")
  expect(prompts).toBe(1)
  expect(app.texts().some(s => s.includes("enroll-"))).toBe(false)
  app.onDialog(() => { prompts++; return "Confirm" })
  await app.press("id:toggle")
  await app.waitFor("text:conflict")
  await app.waitFor("text:v51")
  await app.waitFor("text:events enroll-v50,apply-v51")
  await app.press("id:stale")
  await app.waitFor("text:stale")
  await app.press("id:toggle")
  await app.waitFor("text:enabled")
  await app.waitFor("text:saved")
  await app.waitFor("text:events enroll-v50,apply-v51,apply-v51")
  expect(prompts).toBe(2)
})

test("concurrent manual writers share the same enrollment guard", async () => {
  const app = await open("./SiteNetworkProbe.tsx", {width: 840, height: 600, platform: "macos"})
  await app.waitFor("text:v50")
  let prompts = 0
  app.onDialog(() => { prompts++; return "Confirm" })
  await app.press("id:twice")
  await app.waitFor("text:fulfilled,rejected")
  await app.waitFor("text:events enroll-v50")
  await app.waitFor("text:v51")
  expect(prompts).toBe(1)
})

test("reinstall restores previously saved network choices once", async () => {
  const app = await open("./SiteNetworkProbe.tsx", {width: 840, height: 600, platform: "macos"})
  await app.waitFor("text:v50")
  await app.press("id:repair")
  await app.waitFor("text:repaired")
  await app.waitFor("text:events enroll-v50,apply-v51")
  await app.waitFor("text:saved")
  await app.press("id:repair")
  await app.waitFor("text:events enroll-v50,apply-v51")
})
