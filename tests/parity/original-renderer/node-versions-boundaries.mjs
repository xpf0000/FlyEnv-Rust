({
  name: "node-versions-capture",
  enforce: "pre",
  resolveId(id, from = "") {
    if (/\/Nodejs\/Index\.vue/.test(from) && id.endsWith(".vue") && id !== "./List.vue")
      return "\0unmounted-version-tab"
    if (id.endsWith("/ModuleCustomer") || (id === "./IPC" && from.endsWith("/util/XTerm.ts"))) return installedAdapters
  },
})
