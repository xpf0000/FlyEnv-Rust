const module = new URLSearchParams(location.search).get("module")
const folders = { node: "Nodejs", golang: "GoLang", java: "Java", gradle: "Gradle", python: "Python",
  rust: "Rust", zig: "Zig", flutter: "Flutter", bun: "Bun", deno: "Deno", dotnet: "DotNet",
  erlang: "Erlang", perl: "Perl", ruby: "Ruby", roadrunner: "RoadRunner", "swoole-cli": "SwooleCli" }
const executable = { node: "node", erlang: "erl", golang: "go", rust: "rustc", roadrunner: "rr", python: "python3" }[module] ?? module
const rows = ["2.10.0", "2.9.1"].map(version => {
  const path = "/private/tmp/flyenv-language-fixture/" + module + "/" + version
  return { version, typeFlag: module, path, enable: true, bin: path + "/bin/" + executable }
})
const systemPath = []
const appPath = []
if (new URLSearchParams(location.search).has("appDir")) {
  const app = "/private/tmp/flyenv-profile-fixture/Library/PhpWebStudy/app"
  rows.length = 0
  if (module === "bun") {
    for (const version of ["1.3.14", "1.2.23", "1.1.45"]) {
      const path = app + "/bun/" + version
      rows.push({ version, typeFlag: module, path, enable: true, bin: path + "/bun" })
    }
    if (new URLSearchParams(location.search).has("desktopPaths")) {
      rows[1].note = "旧版备注"
      appPath.push(rows[0].path)
      systemPath.push(rows[0].path, rows[2].path)
    }
  } else if (module === "node") {
    systemPath.push("/opt/local/bin")
    for (const [version, path, error] of [
      ["24.14.0", app + "/nodejs/v24.14.0"],
      ["22.14.0", "/opt/local"],
      [undefined, "/opt/homebrew/Cellar/node@22/22.23.3_1", "dyld: Library not loaded"],
      [undefined, app + "/node@22", "./node -v\ndyld: Library not loaded: /fixture/libsimdjson.34.dylib\nexit status: 134"],
    ]) rows.push({ version, typeFlag: module, path, enable: !!version, bin: path + "/bin/node", error })
  }
}
// Rows from the isolated native replay. Keep renderer-owned column layout,
// version sorting, title text and installed state. No downloads or commands.
const catalogs = {
  bun: ["Bun", "1.2.2", "1.2.1"], deno: ["Deno", "2.1.7", "2.1.6"],
  dotnet: [".NET", "10.0.405", "9.0.101"], golang: ["Go", "1.26.2", "1.25.7"],
  gradle: ["Gradle", "9.0.0", "8.14.3"], java: ["openjdk", "21.0.13.1", "17.0.21.1"],
  roadrunner: ["RoadRunner", "2025.1.15", "2025.1.14"], rust: ["Rust", "1.85.0", "1.84.0"],
  "swoole-cli": ["Swoole CLI", "6.2.5", "6.1.7"], zig: ["Zig", "0.14.0", "0.13.0"],
  // Visible stable rows from Google's macOS arm64 index at replay time.
  flutter: ["Flutter", "3.50.4", "3.50.3", "3.50.2", "3.50.1", "3.50.0",
    "3.47.9", "3.47.8", "3.47.7", "3.47.6", "3.47.5", "3.47.4", "3.47.3", "3.47.2"],
}
const [title, ...versions] = catalogs[module] ?? []
const releases = versions.map(version => ({
  name: title + "-" + version, typeFlag: module, version, installed: false, url: "",
  channel: module === "flutter" ? "stable" : undefined,
  fetchCommand() { return "" },
}))
const ipc = module === "node" ? {
  off() {},
  send(channel, method) {
    const data = {
      checkInstalled: { installed: false },
      localVersion: { versions: [], current: "" },
      allVersion: { all: ["24.14.0", "22.14.0"] },
    }[method]
    if (channel !== "app-fork:node" || !data) throw Error("Unsupported Node read " + method)
    return { then: handler => queueMicrotask(() => handler(method, { code: 0, data })) }
  },
} : undefined
const available = { erlang: "27.3.4", perl: "5.42.0", ruby: "3.4.5", python: "3.14.0" }[module]
const brew = available ? [{ name: module, version: available, installed: false, flag: "brew" }] : []
// A selected version is independent of a managed PATH. Compare both states.
const managedBin = new URLSearchParams(location.search).has("emptyPath") ? "" : rows[0].bin
export default { module, ipc, folder: folders[module], rows, projects: [], path: systemPath, appPath, managedBin, brew, port: [], static: releases, sdkman: [
  { version: "21.0.6", identifier: "21.0.6-amzn", name: "21.0.6-amzn", vendor: "Corretto", installed: true },
  { version: "17.0.14", identifier: "17.0.14-ms", name: "17.0.14-ms", vendor: "Microsoft", installed: false },
] }
