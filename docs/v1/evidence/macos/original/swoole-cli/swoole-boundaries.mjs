({
  name: "swoole-probe-boundaries",
  enforce: "pre",
  config(config) {
    config.resolve.alias.unshift({
      find: /^@\/(?:util\/IPC|router\/index|components\/LanguageProjects\/setup)$/,
      replacement: installedAdapters,
    })
  },
  resolveId(id, source) {
    if (source?.includes("/VersionManager/index.vue") &&
        ["./brew/index.vue", "./port/index.vue"].includes(id)) return "\0swoole-disabled-source"
    if (id.endsWith("ServiceManager/EXT/store")) return resolve("service-adapters.mjs")
  },
  load(id) {
    if (id === "\0swoole-disabled-source") return "export default {}"
  },
})
