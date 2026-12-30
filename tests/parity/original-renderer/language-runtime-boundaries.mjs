({
  name: "language-runtime-capture",
  enforce: "pre",
  config(config) {
    config.resolve.alias.unshift(
      { find: "@/components/LanguageProjects/setup", replacement: installedAdapters },
      { find: "@/core/ASide", replacement: resolve("service-adapters.mjs") },
      { find: "@/util/IPC", replacement: installedAdapters },
    )
  },
  resolveId(id, from = "") {
    if (/\/VersionManager\/(index|all)\.vue/.test(from) && id === "./sdkman/index.vue")
      return resolve("src/render/components/VersionManager/sdkman/index.vue")
    if (id.endsWith("ServiceManager/EXT/store")) return resolve("service-adapters.mjs")
    if (id === "./IPC" && from.endsWith("/util/XTerm.ts")) return installedAdapters
    if (id.endsWith("/ModuleCustomer") || id.endsWith("Module/ModuleStaticItem")) return installedAdapters
    // These tabs and dialogs are not exercised here. The project and service
    // tabs, VersionManager/index.vue, the aside and ProjectIndex remain real.
    if (/\/(GoLang|Python|Nodejs|Flutter|Rust|Java)\/Index\.vue/.test(from) &&
        ["./CreateProject.vue", "./EditProject.vue", "./General.vue", "./AndroidToolchain.vue",
         "./Config.vue", "./rustup.vue"].includes(id))
      return "\0unmounted-version-tab"
    if (from.includes("/GoLang/gvm/index.vue") && id === "./setup") return "\0gvm-data"
  },
  load(id) {
    if (id === "\0unmounted-version-tab") return "export default {render(){return null}}"
    if (id === "\0gvm-data") return `import {reactive} from "vue"
      export const GvmSetup=reactive({installed: !location.search.includes("missingGvm"),
        searchKey:"", installing:false, fetching:false,
        versions:["1.9.9","1.26.5","1.10.1"].map((version,i)=>({
          version,name:"go"+version,installed:i!==1,isDefault:i===0
        }))})`
  }
})
