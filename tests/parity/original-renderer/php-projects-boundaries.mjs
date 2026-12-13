({
  name: "php-projects-capture",
  enforce: "pre",
  resolveId(id, from = "") {
    if (
      from.includes("/PHP/Index.vue") &&
      ["./CreateProject.vue", "../VersionManager/all.vue", "../VersionManager/index.vue",
        "@/components/ServiceManager/base.vue", "./VersionActions.vue"].includes(id)
    ) return "\0unmounted-version-tab"
    if (id.endsWith("/ModuleCustomer")) return installedAdapters
  },
})
