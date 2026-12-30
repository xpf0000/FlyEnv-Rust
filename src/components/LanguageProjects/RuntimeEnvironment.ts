import type { InstalledVersion } from "../ServiceManager/Provider"

// ServiceManager/EXT/store.ts::isInAppEnv matches an installation or its
// command directory. A match affects presentation, never PATH ownership.
export function inDesktopEnvironment(item: InstalledVersion, paths: readonly string[]) {
  if (!paths.length) return false
  const bin = item.bin
  const root = item.installDir.replace(/\/+$/, "")
  const parent = bin.slice(0, bin.lastIndexOf("/")) || "/"
  return paths.some(path => path === bin || path === parent || path === root ||
    path === root + "/bin" || path === root + "/sbin")
}
