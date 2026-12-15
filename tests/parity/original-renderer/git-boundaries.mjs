({
  name: "git-capture",
  enforce: "pre",
  config(config) {
    config.resolve.alias.unshift(
      { find: "@/util/XTerm", replacement: resolve("src/render/util/XTerm.ts") },
      { find: /^(?:@\/router\/index|@\/util\/Element|@\/util\/IPC)$/, replacement: installedAdapters },
    )
  },
  resolveId(id, from = "") {
    if (from.endsWith("/util/XTerm.ts") && id === "./IPC") return installedAdapters
    if (id.endsWith("/ModuleCustomer")) return installedAdapters
  },
})
