import { open, test } from "nsh/test"
test("static operations survive unmount and distinguish publish, failure and partial refresh", async () => {
  const app = await open("./StaticControllerProbe.tsx", {
    platform: "macos",
    width: 720,
    height: 400,
  })
  await app.press("id:exercise")
  await app.waitFor("text:Static contracts passed")
})
