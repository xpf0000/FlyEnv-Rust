({
  name: "php-create-capture",
  enforce: "pre",
  resolveId(id, from = "") {
    if (
      from.includes("/PHP/Index.vue") &&
      ["@/components/LanguageProjects/index.vue", "../VersionManager/all.vue", "../VersionManager/index.vue",
        "@/components/ServiceManager/base.vue", "./VersionActions.vue"].includes(id)
    ) return "\0unmounted-version-tab"
    if (from.includes("/Host/CreateProject/new.vue") && id.endsWith(".vue") && id !== "./php.vue")
      return "\0unmounted-version-tab"
    if (id.endsWith("/ModuleCustomer") || (id === "./IPC" && from.endsWith("/util/XTerm.ts"))) return installedAdapters
    if (id.endsWith("/Host/Edit.vue")) return "\0host-draft"
  },
  load(id) {
    if (id === "\0host-draft") return 'export default {props:["edit"],setup(props){window.draft=props.edit;return ()=>null}}'
  },
})
