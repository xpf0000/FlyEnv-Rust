({
  name: "composer-capture",
  enforce: "pre",
  resolveId(id, from = "") {
    if ((/\/(PHP|Java)\/Index.vue/.test(from) && id.endsWith(".vue") && !id.endsWith("/VersionManager/all.vue"))
        || id.endsWith("/VersionManager/sdkman/index.vue"))
      return "\0unmounted-version-tab"
    if (id.endsWith("ServiceManager/EXT/store")) return resolve("service-adapters.mjs")
    if (id.endsWith("Module/ModuleStaticItem")) return installedAdapters
  },
})
