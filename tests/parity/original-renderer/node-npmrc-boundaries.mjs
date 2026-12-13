({
  name: "node-npmrc-capture",
  enforce: "pre",
  config() {
    return { resolve: { alias: [{ find: "@/util/IPC", replacement: installedAdapters }] } }
  },
  resolveId(id, from = "") {
    if (from.includes("/Nodejs/Index.vue") && id.endsWith(".vue") && id !== "./Config.vue")
      return "\0unmounted-version-tab"
    if (id.endsWith("/ModuleCustomer")) return installedAdapters
  },
})
