const query = new URLSearchParams(location.search)
const module = query.get("module")
const [folder, versions, executable, prefix] = {
  consul: ["Consul", ["2.1.1", "2.0.3"], "consul", "Consul"],
  etcd: ["Etcd", ["3.7.1", "3.6.14"], "etcd", "etcd"],
  rnacos: ["Rnacos", ["0.8.6", "0.7.10"], "rnacos", "R-Nacos"],
  temporal: ["Temporal", ["1.31.2", "1.30.6"], "temporal-server", "Temporal"],
  "temporal-cli": ["TemporalCli", ["1.8.1", "1.7.3"], "temporal", "Temporal-CLI"],
}[module] ?? ["Consul", [], "", ""]
export const base = "/private/tmp/flyenv-governance-preview"
const rows = query.has("empty") ? [] : versions.map(version => {
  const path = base + "/app/" + module + "/" + version
  return { path, bin: path + "/" + executable, version, typeFlag: module, enable: true, run: false, running: false }
})
const root = base + "/server/" + module + "/"
const version = versions[0]
const files = new Map([
  [root + "consul-2.json", '{\n  "server": true\n}\n'],
  [root + "etcd.yaml", 'name: "etcd-flyenv-test"\n'],
  [root + "rnacos.env", "RNACOS_HTTP_PORT=8848\n"],
  [root + "config/temporal-v" + version + ".yaml", "log:\n  level: info\n"],
  [root + "config/temporal-ui.yaml", "port: 8233\n"],
  [root + "temporal-cli-v" + version + ".conf", "ui-port=8233\n"],
])
for (const name of ["consul.log", ...["out", "error"].flatMap(channel =>
  [module + "-" + version + "-start-" + channel + ".log", "temporal-ui-start-" + channel + ".log"])])
  files.set(root + name, name + " ready\n")
// Version.ts brewInfoJson uses the formula full_name returned by Homebrew.
const formula = {consul: "hashicorp/tap/consul", rnacos: "r-nacos/r-nacos/r-nacos"}[module] ?? module
export default { module, folder, rows, files, path: [], port: [{ name: "consul", version, installed: false }],
  brew: [{ name: formula, version, installed: false }],
  static: versions.map(version => ({ name: prefix + "-" + version, version, installed: !!rows.length, url: "" })) }
