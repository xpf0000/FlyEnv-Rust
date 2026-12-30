import { expect, test } from "nsh/test"
import { newProject } from "../../src/components/LanguageProjects/ProjectStore"
import { forSave, generate, launchPresets, roadRunnerServeCommand, selectPreset } from "../../src/modules/RoadRunner/Project"

test("RoadRunner retains nonempty legacy commands during quick edits and quotes generated commands", () => {
  const path = "/tmp/演示 app"
  const row = { ...newProject(), path, runCommand: "rr serve -c alt.yaml -d", launchScript: path + "/alt.yaml" }
  expect(forSave(row, false).runCommand).toBe("rr serve -c alt.yaml -d")
  expect(forSave(row).runCommand).toBe("rr serve -c alt.yaml -w .")
  expect(forSave(row).configPath[0].path).toBe(row.launchScript)
  expect(roadRunnerServeCommand(path, path + "/config $test.yml")).toBe('rr serve -c "config \\$test.yml" -w .')
  const worker = generate({ ...newProject(), path, launchPhpBin: "/runtime PHP/bin/php" })
  expect(worker.launchPreset).toBe("php-worker")
  expect(worker.launchManaged).toBe(true)
  const octane = selectPreset(forSave(worker), "laravel-octane")
  expect(octane.runCommand).toBe('"/runtime PHP/bin/php" artisan octane:start --server=roadrunner --host=127.0.0.1 --port=3000')
  expect(octane.configPath.length).toBe(0)
  expect(selectPreset({ ...octane, runCommand: "my custom" }, "custom").runCommand).toBe("my custom")
})

test("RoadRunner discovers the new directory while retaining an explicit preset", async () => {
  const r = launchPresets(async q => ({ path: q.path + "/rr.yml", port: 4100, revision: "new" }),
    async () => { throw new Error("discovery must not create files") }, async () => [],
    { title: () => "", placeholder: () => "", config: () => "" })
  const row = generate({ ...newProject(), path: "/tmp/two", launchScript: "/tmp/one/.rr.yaml" })
  const auto = await r.inspect(row, true)
  expect(auto.launchPreset).toBe("existing")
  expect(auto.launchManaged).toBe(false)
  expect(auto.projectPort).toBe(4100)
  const explicit = await r.inspect(selectPreset(row, "fileserver"), true, true)
  expect(explicit.launchPreset).toBe("fileserver")
  expect(explicit.launchScript).toBe("/tmp/two/rr.yml")
  expect(explicit.launchRevision).toBe("new")
  expect(explicit.runCommand).toBe("rr serve -c rr.yml -w .")
})

test("Changing a RoadRunner config prepends the new binding and keeps previous project files", () => {
  const path = "/tmp/演示"
  const originals = [{ name: "RoadRunner", path: path + "/old.yaml" }, { name: "My app", path: path + "/app.yml" }]
  const script = path + "/new.yaml"
  const next = forSave({ ...newProject(), path, launchPreset: "existing", launchScript: script, configPath: originals })
  expect(next.configPath).toEqual([{ name: "RoadRunner", path: script }, ...originals])
  expect(forSave(next).configPath).toEqual(next.configPath)
  expect(selectPreset(next, "custom").configPath).toEqual([originals[1]])
  expect(roadRunnerServeCommand("D:\\work\\one", "D:\\work\\one\\etc\\rr.yaml")).toBe("rr serve -c etc/rr.yaml -w .")
})
