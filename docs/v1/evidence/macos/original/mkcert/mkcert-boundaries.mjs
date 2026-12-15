({
  name: "mkcert-probe-boundaries",
  enforce: "pre",
  config(config) {
    config.resolve.alias.unshift({
      find: /^@\/(?:util\/IPC|router\/index|components\/MkCert\/MkCertStore)$/,
      replacement: installedAdapters,
    })
  },
  resolveId(id, source) {
    if (source?.includes("/VersionManager/index.vue") &&
        ["./port/index.vue"].includes(id)) return "\0mkcert-disabled-source"
    if (id.endsWith("ServiceManager/EXT/store")) return resolve("service-adapters.mjs")
  },
  load(id) {
    if (id === "\0mkcert-disabled-source") return "export default {}"
  },
})
