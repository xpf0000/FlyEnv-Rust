const query = new URLSearchParams(location.search)
const module = query.get("module")
const [folder, versions, executable] = {
  elasticsearch: ["Elasticsearch", ["9.4.4", "8.19.27"], "bin/elasticsearch"],
  opensearch: ["OpenSearch", ["2.19.0", "2.18.0"], "bin/opensearch"],
  meilisearch: ["MeiliSearch", ["1.51.0", "1.24.0"], "meilisearch"],
  typesense: ["Typesense", ["30.2", "29.1"], "typesense-server"],
  zincsearch: ["ZincSearch", ["0.4.10", "0.4.5"], "zincsearch"],
}[module] ?? ["Elasticsearch", [], ""]
export const base = "/private/tmp/flyenv-search-preview"
const rows = query.has("empty") ? [] : versions.map(version => {
  const dir = module === "elasticsearch" ? module + "/v" + version :
    module === "meilisearch" ? module + "-" + version : module + "/" + version
  const path = base + "/app/" + dir
  return { path, bin: path + "/" + executable, version, typeFlag: module, enable: true, run: false, running: false }
})
// Version.ts keeps an unmatched banner in the installed list, with no
// exception text. Only ZincSearch initializes that row with enable=false.
if (query.has("unmatched")) {
  rows[1].version = module === "zincsearch" ? null : undefined
  rows[1].enable = module !== "zincsearch"
}
// Mirror the failing banner in verify-search-issues.py. The first three
// installations have no usable version, the last exits with stderr.
if (query.has("diagnostics")) {
  rows.length = 0
  for (const letter of ["d", "c", "b", "a"]) {
    const path = "/private/tmp/flyenv-search-issues-" + issueId + "/" + letter + "/" +
      (module === "opensearch" ? "legacy/app/opensearch/2.19.0" : module)
    const bin = path + "/" + executable
    const command = '"' + bin + '" ' + (module === "zincsearch" ? "version" : "--version")
    const stderr = "Missing version dependency\n"
    const error = letter === "a" && module !== "typesense"
      ? command + "\n" + stderr + "\nError: Command failed: " + command + "\n" + stderr : undefined
    rows.push({ path, bin, typeFlag: module, version: module === "zincsearch" ? null : undefined,
      enable: module !== "zincsearch", run: false, running: false, error })
  }
}
const source = module === "typesense" ? "typesense/tap/typesense-server" : module
export default { module, folder, rows, path: [], port: [], brew: [{name: source, version: versions[0], installed: false}],
  static: versions.map(version => ({ name: folder + "-" + version, version, installed: !!rows.length, url: "" })) }
