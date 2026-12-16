import { expect, open, test } from "nsh/test"
import { categories, recipes, type ModuleName } from "../../src/modules/Podman/Builder/Catalog"
import { createForms, generate, validate } from "../../src/modules/Podman/Builder/Model"

const base = { name: "dev", flag: "site-1", dir: "/site/docker-compose.yml", mirror: "", comment: "" }

test("Podman checked forms keep all 26 distinct services including Bun, Deno and Node", () => {
  const selected = Object.values(categories).flat()
  const forms = createForms()
  expect(selected.length).toBe(26)
  const request = generate(
    { ...base, mirror: " https://registry.test:5000/path " },
    selected,
    forms,
    "Etc/UTC",
    true,
  )
  const { services, networks } = JSON.parse(request.json)
  expect(Object.keys(services).length).toBe(26)
  for (const name of selected) {
    const recipe = recipes[name]
    expect(services[recipe.service].image).toBe(
      "registry.test:5000/" + recipe.image + ":latest" + (name === "PHP" ? "-fpm" : ""),
    )
  }
  expect([services.bun, services.deno, services.node].every((service) => !!service)).toBe(true)
  expect(services.Java.image).toBe("registry.test:5000/openjdk:latest")
  expect(services.elasticsearch.image).toBe("registry.test:5000/elasticsearch:latest")
  expect(services.meilisearch.image).toBe("registry.test:5000/getmeili/meilisearch:latest")
  expect(services.consul.ports[1]).toBe("8600:8600/udp")
  expect(services.mailpit.environment.MP_MAX_MESSAGES).toBe(500)
  expect(services.go.environment.GOPROXY).toBe("https://goproxy.cn,direct")
  expect(networks["flyenv-network"].driver).toBe("bridge")
})

test("Podman PHP resolves web roots by original priority, never writes while previewing", () => {
  const forms = createForms()
  const selected: ModuleName[] = ["Caddy", "Nginx", "Apache HTTP Server", "PHP"]
  for (const name of selected) {
    forms[name].wwwRoot = "/site/" + recipes[name].service
    forms[name].docRoot = "public"
  }
  forms.PHP.localPorts = ["9900"]
  forms.PHP.version = "8.4"
  const preview = generate(base, selected, forms, "UTC", false, "PHP")
  expect(preview.files.length).toBe(0)
  const php = JSON.parse(preview.json).services.php
  expect(php.volumes[0].source).toBe("/site/apache")
  expect(php.volumes[1].target).toBe("/var/www/html")
  expect(php.image).toBe("php:8.4-fpm")
  expect(php.ports[0]).toBe("9900:9000")
  for (const name of selected) {
    const one = generate(base, selected, forms, "UTC", false, name)
    expect(one.files.length).toBe(0)
    expect(Object.keys(JSON.parse(one.json).services).join(",")).toBe(recipes[name].service)
  }
  const output = generate(base, selected, forms, "UTC", false)
  const configs = output.files.filter((file) => file.kind === "write")
  expect(configs.length).toBe(3)
  expect(
    configs.every((file) => file.content.includes("/public") && file.content.includes("php:9000")),
  ).toBe(true)
  const noPHP = generate(base, ["Caddy", "Nginx", "Apache HTTP Server"], forms, "UTC", false)
  expect(
    noPHP.files.some((file) => file.path.endsWith("vhost.conf") || file.content.includes("php:")),
  ).toBe(false)
})

test("Podman order of validation, optional data mounts and regional cache defaults", () => {
  const forms = createForms()
  const selected: ModuleName[] = ["Apache Tomcat", "MySQL", "Rust", "Go (Golang)"]
  forms.MySQL.environment.MYSQL_ROOT_PASSWORD = ""
  const check = (flag: string) => validate({ ...base, flag }, selected, forms, (key) => key)
  expect(check("BAD")).toBe("podman.ComposeNameErrorTips")
  expect(check("dev_1")).toBe("host.placeholderRootPathpodman.require")
  forms["Apache Tomcat"].wwwRoot = "/site"
  expect(check("dev_1")).toBe("mysql.rootPasswordpodman.require")
  forms.MySQL.environment.MYSQL_ROOT_PASSWORD = "fixture"
  expect(check("dev_1")).toBe("")
  expect(generate(base, selected, forms, "UTC", false).files.length).toBe(2)
  forms.MySQL.persistence = true
  const output = generate(base, selected, forms, "UTC", false)
  expect(output.files[0].path).toBe("mysql/data")
  const { services } = JSON.parse(output.json)
  expect(services.go.environment.GOPROXY).toBe("")
  expect(services.rust.environment.RUSTUP_DIST_SERVER).toBe("")
  expect(services.rust.volumes[0].source).toBe("/site/flyenv-docker-compose/rust/cargo_home")
})

const launch = () =>
  open("./PodmanBuilderProbe.tsx", { platform: "macos", width: 1200, height: 960, reducedMotion: true })
test("Podman opens an empty picker, shows validation and cancels", async () => {
  const app = await launch()
  await app.waitFor("text:Please select a module")
  await app.press("id:compose-group-language")
  await app.press("label:Bun")
  await app.press("id:compose-builder-confirm")
  await app.waitUntil(() => app.texts().some((value) => value.includes("is required")))
  await app.press("id:compose-builder-cancel")
  await app.waitFor("text:cancelled")
})

test("Podman preview, folder selection, collapsed selection, overwrite rejection and retry", async () => {
  const app = await launch()
  await app.press("id:compose-group-webServer")
  await app.press("label:Nginx")
  await app.type("id:compose-name", "demo")
  await app.press("id:compose-dir-choose")
  await app.type("id:compose-flag", "demo-1")
  await app.scroll("id:compose-forms", 3000)
  await app.press("id:compose-nginx-root-choose")
  await app.wait(250)
  await app.press("id:compose-nginx-doc-root")
  await app.press("text:public")
  await app.press("id:compose-nginx-preview")
  await app.waitFor("text:nginx:latest")
  await app.press("id:compose-preview-dismiss")
  await app.press("id:compose-form-nginx")
  await app.press("id:compose-builder-confirm")
  await app.waitFor("id:compose-builder-confirm")
  await app.press("id:compose-builder-confirm")
  await app.waitFor("text:demo|demo-1|nginx:latest|/sample/www|2")
})
