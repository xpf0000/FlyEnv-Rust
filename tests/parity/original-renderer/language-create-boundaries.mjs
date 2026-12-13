({
  name: "language-create-capture",
  enforce: "pre",
  resolveId(id, from = "") {
    if (/\/(Nodejs|Python|GoLang)\/Index\.vue/.test(from) && id.endsWith(".vue") && id !== "./CreateProject.vue")
      return "\0unmounted-version-tab"
    if (id.endsWith("/ModuleCustomer") || (id === "./IPC" && from.endsWith("/util/XTerm.ts"))) return installedAdapters
  },
})
