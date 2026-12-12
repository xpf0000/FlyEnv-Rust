({
  name: "custom-path-fixture", enforce: "pre",
  resolveId(id, from = "") {
    // The shared fixture replaces ServiceManager.setup for passive tables. This probe needs its real close handler.
    if (from.includes("/ServiceManager/index.vue") && id === "./setup")
      return resolve("src/render/components/ServiceManager/setup.ts")
    if (from.includes("/Nginx/Index.vue") && id.endsWith(".vue") && !id.endsWith("/ServiceManager/index.vue"))
      return "\0unmounted-version-tab"
    if (from.includes("/PHP/Index.vue") && id.endsWith(".vue") && !id.endsWith("/VersionManager/all.vue"))
      return "\0unmounted-version-tab"
    if (from.includes("/VersionManager/all.vue") && id.endsWith(".vue") && !id.endsWith("/local/index.vue"))
      return "\0unmounted-version-tab"
    if (id.endsWith("/ServiceManager/Pgsql/extension.vue") || id === "./phpMyAdmin.vue")
      return "\0unmounted-version-tab"
    if (id.endsWith("ServiceManager/EXT/store") || (from.includes("/ServiceManager/EXT/index.vue") && id === "./store"))
      return resolve("service-adapters.mjs")
    if (/\/VersionManager\/(brew|port|static)\/setup$/.test(id) || id.endsWith("components/Mysql/mysql")
        || id.endsWith("/util/Element")) return installedAdapters
    if (from.endsWith("/Module/Module.ts") && (/\/Module\/Module\w+Item$/.test(id)
        || /\/(Brew|DataDirectoryStartup|IPC|fixture-adapters.mjs)$/.test(id))) return installedAdapters
  },
})
