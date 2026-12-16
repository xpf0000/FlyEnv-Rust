import { build } from "vite"
import vue from "@vitejs/plugin-vue"
import jsx from "@vitejs/plugin-vue-jsx"
import { resolve } from "node:path"

await build({
  configFile: false,
  base: "./",
  cacheDir: resolve("cache"),
  logLevel: "warn",
  plugins: [vue(), jsx()],
  resolve: {
    alias: [
      {
        find: /^(?:@lang\/index|@\/(?:core\/(?:Module|ASide)|components\/MCP\/(?:setup|clientConfig)|util\/(?:IPC|Storage|NodeFn|ForkTerminalRequest|Index)))$/,
        replacement: resolve("adapters.mjs"),
      },
      { find: "@shared", replacement: resolve("src/shared") },
      { find: "@", replacement: resolve("src/render") },
    ],
  },
  build: { outDir: "capture-build", target: "esnext", minify: false, chunkSizeWarningLimit: 12000 },
})
