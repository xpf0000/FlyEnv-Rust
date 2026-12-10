import { build } from "vite"
import vue from "@vitejs/plugin-vue"
import jsx from "@vitejs/plugin-vue-jsx"
import { resolve } from "node:path"
await build({
  configFile: false,
  base: "./",
  plugins: [vue(), jsx()],
  resolve: {
    alias: [
      {
        find: /^(?:@\/util\/(?:NodeFn|IPC|Version)|@\/store\/(?:app|brew)|@lang\/index)$/,
        replacement: resolve("fixture-adapters.mjs"),
      },
      { find: "@shared", replacement: resolve("src/shared") },
      { find: "@", replacement: resolve("src/render") },
    ],
  },
  build: { outDir: "capture-build", target: "esnext", minify: false },
})
