import { open, test } from "nsh/test"

test("missing MacPorts shows setup documentation instead of catalog rows", async () => {
  const app = await open("./PortMissingProbe.tsx")
  await app.waitFor("id:macports-missing")
  await app.waitFor("id:macports-site")
  await app.waitFor("id:macports-install-help")
  await app.waitFor("Follow the documentation to install.")
})
