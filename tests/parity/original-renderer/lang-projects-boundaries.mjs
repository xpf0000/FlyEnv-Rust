({
  name: "lang-projects-capture",
  enforce: "pre",
  config(config) {
    config.resolve.alias.unshift({ find: "@/util/IPC", replacement: installedAdapters })
  },
  resolveId(id, from = "") {
    if (/\/(Nodejs|Python|GoLang)\/Index\.vue/.test(from) &&
        ["./CreateProject.vue", "../VersionManager/index.vue", "./List.vue", "./Config.vue",
         "./gvm/index.vue", "@/components/ServiceManager/base.vue"].includes(id))
      return "\0unmounted-version-tab"
    if (id.endsWith("/ModuleCustomer")) return installedAdapters
    // Keep the original package drawer mounted, with only its IPC replaced.
    if (from.includes("/Nodejs/projects/index.vue") && id === "./package.vue")
      return resolve("src/render/components/Nodejs/projects/package.vue")
  },
})
