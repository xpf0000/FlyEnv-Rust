({
  name: "runtime-pages-capture",
  enforce: "pre",
  config(config) {
    config.resolve.alias.unshift(
      { find: "@/components/VersionManager/sdkman/setup", replacement: resolve("src/render/components/VersionManager/sdkman/setup.ts") },
      { find: "@/util/IPC", replacement: installedAdapters },
    )
  },
  resolveId(id, from = "") {
    if (from.includes("/VersionManager/index.vue") && id === "./sdkman/index.vue")
      return resolve("src/render/components/VersionManager/sdkman/index.vue")
    if (id.endsWith("ServiceManager/EXT/store")) return resolve("service-adapters.mjs")
    if (id.endsWith("/ModuleCustomer") || id.endsWith("Module/ModuleStaticItem")) return installedAdapters
  },
})
