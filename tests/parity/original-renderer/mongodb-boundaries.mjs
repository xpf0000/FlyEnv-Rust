({
  name: "mongodb-capture",
  enforce: "pre",
  config() {
    return { resolve: { alias: [
      { find: "@/util/File", replacement: installedAdapters },
      { find: "@/components/ServiceManager/EXT/store", replacement: resolve("service-adapters.mjs") },
    ] } }
  },
  resolveId(id, from = "") {
    if ((from.includes("/ServiceManager/index.vue") && id === "./setup") ||
        id.endsWith("/ModuleCustomer") || id.endsWith("Module/ModuleStaticItem")) return installedAdapters
    if (from.includes("/ServiceManager/EXT/index.vue") && id === "./store")
      return resolve("service-adapters.mjs")
  },
})
