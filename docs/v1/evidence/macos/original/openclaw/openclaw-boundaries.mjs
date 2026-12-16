({
  name: "openclaw-read-only",
  enforce: "pre",
  config() {
    return { resolve: { alias: [
      { find: "@/util/Storage", replacement: installedAdapters },
      { find: "@/router/index", replacement: installedAdapters },
      { find: "@/util/IPC", replacement: installedAdapters }
    ] } }
  },
  resolveId(id, from = "") {
    if (id === "./IPC" && from.includes("/util/XTerm.ts")) return installedAdapters
    if (id.endsWith("/ModuleCustomer")) return installedAdapters
  }
})
