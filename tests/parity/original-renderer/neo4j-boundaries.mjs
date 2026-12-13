({
  name: "neo4j-isolated",
  enforce: "pre",
  config() {
    return { resolve: { alias: [
      { find: "@/util/IPC", replacement: installedAdapters },
      { find: "@/util/Storage", replacement: installedAdapters },
      { find: "@/core/ASide", replacement: installedAdapters },
      { find: "@/router/index", replacement: resolve("neo4j-router.mjs") },
      { find: "@/components/ServiceManager/EXT/store", replacement: installedAdapters },
    ] } }
  },
  resolveId(id, from = "") {
    if (from.includes("/ServiceManager/index.vue") && id === "./setup" ||
        from.includes("/ServiceManager/EXT/index.vue") && id === "./store" ||
        id.endsWith("/ModuleCustomer")) return installedAdapters
    if (from.includes("/VersionManager/index.vue") && ["./brew/index.vue", "./port/index.vue"].includes(id) ||
        from.includes("/ServiceManager/EXT/index.vue") && id.endsWith("/Pgsql/extension.vue"))
      return "\0neo4j-unmounted-component"
    if (/VersionManager\/(brew|port)\/setup$/.test(id)) return installedAdapters
    if (id.endsWith("/neo4j-router.mjs")) return "\0neo4j-fixture-router"
  },
  load(id) {
    if (id === "\0neo4j-unmounted-component") return "export default {}"
    if (id === "\0neo4j-fixture-router")
      return "export default { push(target) { window.neo4jProbe.routes.push(target.path); return Promise.resolve() } }"
  },
})
