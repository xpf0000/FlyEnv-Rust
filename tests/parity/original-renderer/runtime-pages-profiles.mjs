// In-memory installed tools and catalog responses. No project file or binary is created.
const query = new URLSearchParams(location.search)
const module = query.get("module")
const [label, executable, command, first, second] = {
  erlang: ["Erlang", "bin/erl", "erl -noshell -s server start", "15.2.7", "14.2.5"],
  zig: ["Zig", "zig", "./server", "0.15.2", "0.14.1"],
  dotnet: [".NET", "dotnet", "dotnet server.dll", "9.0.303", "8.0.409"],
  gradle: ["Gradle", "bin/gradle", "", "9.0.0", "8.14.3"],
  rust: ["Rust", "bin/rustc", "./server", "1.85.0", "1.84.0"],
}[module]
const root = "/private/tmp/flyenv-projects/" + module + "/"
const rows = [first, second].map((version, i) => ({
  version, typeFlag: module, enable: true, path: root + version,
  bin: root + version + "/" + executable, note: i ? "" : "Local",
}))
const catalog = module === "rust" ? [...rows, { version: "1.83.0", path: root + "1.83.0" }] : rows
const projects = module === "gradle" ? [] : rows.map((row, i) => ({
  id: module + "-" + i, typeFlag: module, path: root + (i ? "worker" : "api"),
  isService: !i, comment: i ? "CLI worker" : "Local API",
  binVersion: row.version, binPath: row.path, binBin: row.bin,
  runCommand: i ? "" : command, runFile: "", commandType: "command",
  projectPort: 3000, additionalProjectPorts: i ? [] : [4000, 5000],
  configPath: [], logPath: [], pidPath: "", isSudo: false,
  envVarType: "none", envVar: "", envFile: "", runInTerminal: false,
}))
const packages = (source, versions) => versions.map((version, i) => ({
  name: module + (i ? "@" + version.split(".")[0] : ""),
  version, flag: source, installed: !i,
}))
export default {
  sdkmanMissing: module === "gradle" && query.has("sdkmanMissing"),
  module, rows, projects, path: [rows[1].bin.slice(0,rows[1].bin.lastIndexOf("/"))],
  brew: packages("brew", module === "erlang" ? ["27.3.4","26.2.5"] : [first]),
  port: packages("port", module === "dotnet" ? [] : [module === "erlang" ? "27.3.4" : first]),
  static: module === "erlang" ? [] : catalog.map(({version, bin, path}, i) => ({
    version, name: label + "-" + version, installed: !i, appDir: path,
    bin: module === "rust" ? path + "/bin/cargo" : bin,
    url: "https://fixture.invalid/" + module + "/" + version, downing: false, fetchCommand() { return this.url },
  })),
  sdkman: module !== "gradle" ? [] : [first, second].map((version, i) => ({
    version, name: "gradle-" + version, installed: !i, identifier: version, flag: "sdkman",
  })),
}
