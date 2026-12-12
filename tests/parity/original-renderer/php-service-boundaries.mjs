({
  name: "php-service-capture",
  enforce: "pre",
  config() {
    return { resolve: { alias: [{ find: "@/util/IPC", replacement: installedAdapters }] } }
  },
  resolveId(id, from = "") {
    if (
      (from.includes("/PHP/Index.vue") &&
        ["./CreateProject.vue", "../VersionManager/all.vue"].includes(id)) ||
      id.endsWith("LanguageProjects/index.vue") ||
      (from.includes("/PHP/") && ["./Extends.vue", "./DisableFunction.vue"].includes(id)) ||
      id === "./FastCgiWorkers.vue" ||
      id === "./phpMyAdmin.vue"
    )
      return "\0unmounted-version-tab"
    if (
      id.endsWith("/Module/ModuleStaticItem") ||
      id.endsWith("/ModuleCustomer") ||
      id.endsWith("/Mysql/mysql")
    )
      return installedAdapters
  },
})
