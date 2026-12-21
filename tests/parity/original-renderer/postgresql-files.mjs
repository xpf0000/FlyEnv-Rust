import { fs as files } from "./fixture-adapters.mjs"
import profiles from "./postgresql-profiles.json"
export * from "./fixture-adapters.mjs"
export { default } from "./fixture-adapters.mjs"

// The drawer fixture represents an uninstalled extension for the selected 17 row.
const root = profiles.rows.find((item) => item.version.startsWith("17.")).path
const probes = new Set([
  "share/postgresql/extension/vector.control",
  "share/postgresql@17/extension/vector.control",
  "vector.dylib",
  "vector.so",
].map((relative) => root + relative))
export const fs = {
  ...files,
  existsSync(file) {
    return probes.has(file) ? false : files.existsSync(file)
  },
}
