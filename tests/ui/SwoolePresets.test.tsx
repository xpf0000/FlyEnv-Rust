import { expect, test } from "nsh/test"
import { newProject } from "../../src/components/LanguageProjects/ProjectStore"
import { generate, launchPresets, projectRelativePath, swooleCliPresetCommand } from "../../src/modules/SwooleCli/Project"

test("Swoole CLI generates the six original launch presets", () => {
  const root = "/tmp/项目 root"
  expect(swooleCliPresetCommand("native", root, 38400)).toBe("swoole-cli server.php 38400")
  expect(swooleCliPresetCommand("native", root, 0)).toBe("swoole-cli server.php 3000")
  expect(swooleCliPresetCommand("hyperf", root, 38400)).toBe("swoole-cli bin/hyperf.php start")
  expect(swooleCliPresetCommand("easyswoole", root, 38400)).toBe("swoole-cli easyswoole server start")
  expect(swooleCliPresetCommand("laravel-octane", root, 38400))
    .toBe("swoole-cli artisan octane:start --server=swoole --host=127.0.0.1 --port=38400")
  expect(swooleCliPresetCommand("custom", root, 38400)).toBe("")
  expect(swooleCliPresetCommand("php-script", root, 38400, root + "/入口 $x.php"))
    .toBe('swoole-cli "入口 \\$x.php"')
  expect(projectRelativePath(root, root + "2/a.php")).toBe(root + "2/a.php")
})

test("old project commands infer a preset while explicit Custom survives port edits", () => {
  const project = { ...newProject(), path: "/tmp/api", runCommand: "swoole-cli bin/hyperf.php start" }
  expect(generate(project).launchPreset).toBe("hyperf")
  const custom = generate({ ...project, launchPreset: "custom", projectPort: 4000 })
  expect(custom.launchPreset).toBe("custom")
  expect(custom.runCommand).toBe(project.runCommand)
  const native = generate({ ...project, launchPreset: "native", launchScript: "/tmp/api/api.php" })
  expect(generate({ ...native, projectPort: 4100 }).runCommand).toBe("swoole-cli api.php 4100")
})

test("Loading a saved Swoole preset appends discovered files without replacing the user's bindings", async () => {
  const path = "D:\\work\\sample"
  const configPath = [{ name: "Routes", path: path + "\\config\\routes.php" }]
  const row = { ...newProject(), id: "existing", path, launchPreset: "hyperf", configPath }
  const presets = launchPresets(async () => ({ preset: "laravel-octane", files: ["config/routes.php", "config/autoload/server.php"] }))
  const loaded = await presets.inspect(row, false)
  expect(loaded.launchPreset).toBe("hyperf")
  expect(loaded.configPath.length).toBe(2)
  expect(loaded.configPath[0]).toEqual(configPath[0])
  expect(loaded.configPath[1].name).toBe("Hyperf Server")
  expect((await presets.inspect(loaded, false)).configPath).toEqual(loaded.configPath)
  expect(configPath.length).toBe(1)
  expect(projectRelativePath(path, path + "\\lib\\test.php")).toBe("lib/test.php")
  expect(projectRelativePath("/tmp/site", "/tmp/site/with\\slash")).toBe("with\\slash")
})
