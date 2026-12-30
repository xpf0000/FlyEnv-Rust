import { expect, open, test } from "nsh/test"

test("source contracts coalesce queries and preserve verified snapshots", async () => {
  const app = await open("./PackageCatalogProbe.tsx", {
    platform: "macos",
    width: 980,
    height: 650,
  })
  await app.press("text:Contracts")
  await app.waitFor("text:Catalog contracts passed")
})

test("source tab owns catalog, errors, retry and confirmed clipboard commands", async () => {
  const app = await open("./PackageCatalogProbe.tsx", {
    platform: "macos",
    width: 980,
    height: 650,
  })
  await app.waitFor("text:Inactive")
  await app.waitFor("text:Fixture summary")
  await app.waitFor("id:catalog-warning-port-redis7")
  expect(app.accessibility("id:catalog-warning-port-redis7")?.label)
    .toBe("Could not determine whether this package is installed.")
  expect(app.count("id:repair-trust-redis7")).toBe(0)
  await app.press("id:copy-catalog-port-redis-7.4")
  await app.waitUntil(
    () =>
      app.clipboard() ===
      "sudo port clean -v redis\nsudo port uninstall --follow-dependents -v redis",
  )
  await app.press("id:tab-brew")
  await app.waitFor("id:brew-missing")
  expect(app.accessibility("id:brew-site")?.label).toBe("Homebrew")
  expect(app.texts().includes("is not found")).toBe(true)
  expect(app.count("id:brew-install-help")).toBe(1)
  expect(app.count("id:brew-install")).toBe(1)
  await app.press("id:catalog-refresh")
  await app.waitFor("text:team/tap/redis")
  expect(app.texts().some(text => text.includes("catalogFormat:"))).toBe(false)
  expect(app.count("id:brew-missing")).toBe(0)
  await app.press("id:copy-catalog-brew-team%2Ftap%2Fredis-7.4")
  await app.waitUntil(() => app.clipboard() === "brew uninstall team/tap/redis")
  await app.press("text:Toggle page")
  await app.press("text:Toggle page")
  expect(app.accessibility("id:tab-brew")?.selected).toBe(true)
  await app.waitFor("text:reads 2/1")
})

test("a custom MacPorts prefix copies its own unprivileged install commands", async () => {
  const app = await open("./PackageCatalogProbe.tsx", { platform: "macos", width: 980, height: 650 })
  await app.waitFor("text:Inactive")
  await app.press("id:catalog-refresh")
  await app.waitFor("text:reads 0/2")
  await app.press("id:copy-catalog-port-redis-7.4")
  await app.waitUntil(() => app.clipboard() ===
    "'/private/Test Prefix/bin/port' clean -v redis\n'/private/Test Prefix/bin/port' uninstall --follow-dependents -v redis")
})

test("older providers keep their Static and Homebrew tabs and package controls", async () => {
  const app = await open("./PackageCatalogProbe.tsx", {
    platform: "macos",
    width: 980,
    height: 650,
  })
  await app.press("text:Legacy provider")
  await app.press("id:tab-static")
  await app.press("id:tab-brew")
  await app.press("id:brew-version")
  await app.waitFor("text:legacy-version")
  await app.press("id:tab-static")
  expect(app.accessibility("id:tab-static")?.selected).toBe(true)
})

test("Windows static provider shows its title above the static content", async () => {
  const app = await open("./PackageCatalogProbe.tsx", {
    platform: "macos",
    width: 980,
    height: 650,
  })
  await app.press("text:Windows provider")
  await app.waitFor("text:Windows fixture")
  expect(app.count("id:tab-static")).toBe(0)
  expect(app.count("id:tab-port")).toBe(0)
})
