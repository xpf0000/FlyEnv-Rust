({
  name: "runtime-pages-capture",
  enforce: "pre",
  config(config) {
    if (["rust", "sdkman-missing"].includes(process.env.FLYENV_CAPTURE_MODULE))
      config.resolve.alias.unshift({ find: "@/util/XTerm", replacement: resolve("src/render/util/XTerm.ts") })
    config.resolve.alias.unshift(
      { find: "@/components/VersionManager/sdkman/setup", replacement: resolve("src/render/components/VersionManager/sdkman/setup.ts") },
      { find: "@/util/IPC", replacement: installedAdapters },
    )
  },
  resolveId(id, from = "") {
    if (from.endsWith("/util/XTerm.ts") && id === "./IPC") return installedAdapters
    if (from.includes("/VersionManager/index.vue") && id === "./sdkman/index.vue")
      return resolve("src/render/components/VersionManager/sdkman/index.vue")
    if (id.endsWith("ServiceManager/EXT/store")) return resolve("service-adapters.mjs")
    if (id.endsWith("/ModuleCustomer") || id.endsWith("Module/ModuleStaticItem")) return installedAdapters
  },
})
