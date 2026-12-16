({
  name: "mcp-read-only",
  enforce: "pre",
  config() {
    return { resolve: { alias: [
      { find: "@/util/Storage", replacement: installedAdapters },
      { find: "@/router/index", replacement: installedAdapters },
      { find: "@/util/IPC", replacement: installedAdapters }
    ] } }
  },
  resolveId(id) {
    if (id.endsWith("/ModuleCustomer")) return installedAdapters
  }
})
