({
  name: "upgrade-capture",
  enforce: "pre",
  resolveId(id, from = "") {
    if (from.includes("/PHP/Index.vue") && id.endsWith(".vue") && !id.includes("/VersionManager/"))
      return "\0unmounted-version-tab"
    if (from.includes("/VersionManager/brew/index.vue") && id === "./PackageTerminal.vue")
      return resolve("src/render/components/VersionManager/brew/PackageTerminal.vue")
    if (from.endsWith("/util/XTerm.ts") && id === "./IPC") return installedAdapters
    if (id.endsWith("/VersionManager/sdkman/index.vue")) return "\0unmounted-version-tab"
    if (id.endsWith("ServiceManager/EXT/store")) return resolve("service-adapters.mjs")
    if (id.endsWith("Module/ModuleStaticItem")) return installedAdapters
  },
})
