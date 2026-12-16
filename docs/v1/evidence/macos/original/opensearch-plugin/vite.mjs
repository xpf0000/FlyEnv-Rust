import { build } from "vite"
import vue from "@vitejs/plugin-vue"
import jsx from "@vitejs/plugin-vue-jsx"
import { resolve } from "node:path"

const fixture = resolve("adapters.mjs")
await build({
  configFile: false,
  base: "./",
  cacheDir: resolve("cache"),
  logLevel: "warn",
  plugins: [
    {
      name: "opensearch-local-fixture",
      enforce: "pre",
      resolveId(id, from = "") {
        if (from.includes("/VersionManager/brew/") && id === "./setup") return resolve("brew.mjs")
        if (
          (from.includes("/VersionManager/brew/") && id === "./Controller") ||
          (from.includes("/ServiceManager/index.vue") && id === "./setup") ||
          (from.includes("/ServiceManager/EXT/index.vue") && id === "./store") ||
          (from.includes("/VersionManager/setup.ts") && id === "./brew/Controller") ||
          (from.includes("/ServiceManager/delDialog.vue") && id === "./VersionDeleteController") ||
          id.endsWith("/ModuleCustomer")
        )
          return fixture
        if (
          (from.includes("/VersionManager/index.vue") &&
            /^\.\/(port|sdkman)\/index.vue$/.test(id)) ||
          (from.includes("/ServiceManager/EXT/index.vue") && id.endsWith("/Pgsql/extension.vue"))
        )
          return "\0unused-component"
      },
      load(id) {
        if (id === "\0unused-component") return "export default {}"
      },
    },
    vue(),
    jsx(),
  ],
  resolve: {
    alias: [
      {
        find: /^(?:@lang\/index|@\/(?:store\/(?:app|brew)|core\/(?:ASide|VueExtend)|util\/(?:Storage|InstalledVersionNote|IPC|NodeFn|XTerm|Index)|components\/(?:VersionManager\/(?:brew|port|sdkman)\/setup|ServiceManager\/(?:EXT\/store|setup)|Setup\/store)))$/,
        replacement: fixture,
      },
      { find: "@/router/index", replacement: fixture },
      { find: "@shared", replacement: resolve("src/shared") },
      { find: "@", replacement: resolve("src/render") },
    ],
  },
  build: { outDir: "capture-build", target: "esnext", minify: false, chunkSizeWarningLimit: 15000 },
})
