import { expect, open, test } from "nsh/test"
test("module subscription stops before delivery and can subscribe again", async () => {
  const app = await open("./SubscriptionProbe.tsx", { platform: "macos", width: 640, height: 480 })
  await app.press("id:watch")
  await app.waitFor("text:Events 1")
  await app.press("id:cancel")
  await app.press("id:immediate")
  await new Promise<void>(resolve => setTimeout(resolve, 600))
  expect(app.texts()).toContain("Events 1")
  await app.press("id:watch")
  await app.waitFor("text:Events 2")
})
