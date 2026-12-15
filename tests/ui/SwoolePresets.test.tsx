import { expect, test } from "nsh/test"
import { newProject } from "../../src/components/LanguageProjects/ProjectStore"
import { generate, projectRelativePath, swooleCliPresetCommand } from "../../src/modules/SwooleCli/Project"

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
