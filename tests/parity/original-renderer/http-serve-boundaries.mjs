({
  name:"http-serve-isolation",enforce:"pre",
  config() {
    return { resolve: { alias: [
      { find: /^@\/(?:util\/(?:IPC|NodeFn|Element)|core\/ASide|global)$/, replacement: installedAdapters },
    ] } }
  },
  resolveId(id,from="") {
    if (from.includes("/render/core/Base.ts") && id === "../components/YbBaseDialog/dialog") return "\0http-unneeded-dialog";
  },
  load(id) {
    if(id === "\0http-unneeded-dialog") return "export default {}"
  },
})
