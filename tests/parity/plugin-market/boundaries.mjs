({
  name: "isolated-plugin-market",
  enforce: "pre",
  config() {
    return { resolve: { alias: [
      {find: "@/util/IPC", replacement: installedAdapters},
      {find: "@/core/AppModules", replacement: installedAdapters},
    ] } }
  },
  resolveId(id, from = "") {
    if (from.split("?")[0].endsWith("/components/Setup/Index.vue") &&
        ["./Common.vue", "./UIConfig/index.vue", "./Licenses/index.vue",
         "./About/index.vue", "./Module/index.vue"].includes(id)) return "\0inactive-sibling"
  },
  load(id) {
    if (id === "\0inactive-sibling") return "export default { render: () => null }"
  }
})
