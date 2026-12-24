import { expect, open, test } from "nsh/test"

test("only a confirmed successful hosts sync resumes Tomcat", async () => {
  const app = await open("./TomcatHostsProbe.tsx", {width:860,height:640,platform:"macos"})
  await app.waitFor("text:original plus site")
  await app.press("id:hosts-sync")
  await app.waitFor("text:cancelled")
  app.onDialog(() => "Confirm")
  for (const outcome of ["fixture denied", "fixture warning", "restarts 1"]) {
    expect(app.shows("text:restarts 0")).toBe(true)
    await app.press("id:hosts-sync")
    await app.waitFor("text:" + outcome)
  }
})
