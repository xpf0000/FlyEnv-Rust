({
  name: "dns-probe-boundaries",
  enforce: "pre",
  config(config) {
    config.resolve.alias.unshift({
      find: /^@\/(?:util\/(?:IPC|Index|Element)|core\/ASide)$/,
      replacement: installedAdapters,
    })
  },
})
