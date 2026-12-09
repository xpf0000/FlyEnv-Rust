import { open, test } from "nsh/test"
test("real backend and validation frontend advertise the same capabilities", async () => {
  const app = await open("./ManifestProbe.tsx", { platform: "macos", width: 640, height: 480 })
  await app.press("id:verify")
  await app.waitFor("text:Registered manifests match")
})
