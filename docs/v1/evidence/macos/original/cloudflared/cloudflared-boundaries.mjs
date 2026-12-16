({
  name: "cloudflared-read-only",
  enforce: "pre",
  config() {
    return { resolve: { alias: [
      { find: "@/util/Storage", replacement: installedAdapters },
      { find: "@/router/index", replacement: installedAdapters },
      { find: "@/core/ASide", replacement: installedAdapters },
      { find: "@/util/IPC", replacement: installedAdapters },
      { find: "@/components/ServiceManager/EXT/store", replacement: installedAdapters },
    ] } }
  },
  resolveId(id, from = "") {
    if (from.includes("/ServiceManager/index.vue") && id === "./setup" ||
        from.includes("/ServiceManager/EXT/index.vue") && id === "./store" ||
        id.endsWith("/ModuleCustomer")) return installedAdapters
    if (from.includes("/VersionManager/index.vue") && id === "./port/index.vue" ||
        from.includes("/ServiceManager/EXT/index.vue") && id.endsWith("/Pgsql/extension.vue"))
      return "\0cloudflared-unmounted-component"
    if (/VersionManager\/(brew|port)\/setup$/.test(id)) return installedAdapters
  },
  load(id) {
    if (id === "\0cloudflared-unmounted-component") return "export default {}"
  },
})
