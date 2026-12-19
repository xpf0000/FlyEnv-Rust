import { build } from "vite"
import vue from "@vitejs/plugin-vue"
import { resolve } from "node:path"

const pages = new Set(["HTTPStatusCodes", "MIMETypes", "GitCheatsheet", "RegexCheatsheet"])

await build({
  configFile: false,
  logLevel: "warn",
  base: "./",
  plugins: [{
    name: "reference-tools-boundaries",
    enforce: "pre",
    resolveId(id, importer = "") {
      // Retain the entire original tool registry, including labels, categories and icons.
      // Unrelated lazily loaded pages must not enter the capture's execution boundary.
      const module = importer.match(/\/components\/Tools\/([^/]+)\/Module\.ts$/)
      if (module && !pages.has(module[1]) && id.startsWith("./")) return "\0inactive-tool"
    },
    load(id) {
      if (id === "\0inactive-tool") return "export default {setup() { throw Error('Tool outside capture scope') }}"
    },
  }, vue()],
  resolve: {
    alias: [
      { find: /^@\/(?:core\/Base|util\/(?:NodeFn|Index|AsyncComponent))$/, replacement: resolve("reference-tools-adapters.mjs") },
      { find: "@lang", replacement: resolve("src/lang") },
      { find: "@shared", replacement: resolve("src/shared") },
      { find: "@", replacement: resolve("src/render") },
    ],
  },
  build: { outDir: "capture-build", target: "esnext", minify: false },
})
