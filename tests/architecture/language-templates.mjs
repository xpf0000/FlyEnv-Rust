// Node 24. Import only the original data modules. Never invoke a template.
import assert from "node:assert/strict"
import { readFileSync, writeFileSync } from "node:fs"

for (const [module, source, count] of [
  ["node", "version_nodejs", 13], ["python", "python/version", 13], ["golang", "go/version", 10],
]) {
  const path = "../../../FlyEnv/src/render/components/Host/CreateProject/" + source + ".ts"
  const {default: original} = await import(path)
  const catalog = {}
  for (const [name, {url, list}] of Object.entries(original)) {
    assert.equal(list.length, 1)
    const [{command, version, name: label}] = list
    assert.equal(version, "*")
    assert.equal(label, "latest")
    const steps = command.split(";").flatMap(part => {
      const step = part.trim()
      const write = /^(echo|printf) "(.*)" > (main\.go|app\.py)$/s.exec(step)
      if (write) return {file:write[3], contents:write[2] + (write[1] === "echo" ? "\n" : "")}
      if (step === "cd my-flask-app") return ["[[ ! -L ./my-flask-app ]] || exit 1", "cd -P -- ./my-flask-app"]
      if (step === "curl -LsSf https://astral.sh/uv/install.sh | sh")
        return ["installer=$(curl -LsSf https://astral.sh/uv/install.sh)", '[[ -n "$installer" ]] || exit 1', 'sh <<< "$installer"']
      if (step.startsWith("$(go env GOPATH)/bin/")) {
        const tool = step.slice("$(go env GOPATH)/bin/".length)
        const [exe, ...args] = tool.split(" ")
        return ["gopath=$(go env GOPATH)", '[[ "$gopath" == /* ]] || exit 1', '"$gopath/bin/' + exe + '" ' + args.join(" ")]
      }
      return step
    })
    catalog[name] = {url, steps}
    if (name === "uv (Modern Manager)") catalog[name].confirmInstall = "uv"
  }
  assert.equal(Object.keys(catalog).length, count)
  const target = new URL("../../contracts/" + module + "-templates.json", import.meta.url)
  if (process.argv.includes("--write")) writeFileSync(target, JSON.stringify(catalog, null, 2) + "\n")
  const actual = JSON.parse(readFileSync(target, "utf8"))
  assert.deepEqual(Object.keys(actual), Object.keys(original))
  assert.deepEqual(actual, catalog)
  if (module === "golang") {
    const programs = Object.values(actual).flatMap(entry => entry.steps.filter(step => step.file))
    assert.equal(programs.length, 6)
    assert.match(actual.Gin.steps.at(-1).contents, /r\.GET\("\/ping"/)
  }
  console.log("Matched", count, module, "templates with original declaration order and arguments")
}
