// The desktop receipt binds a digest to a particular version directory.
// Compare canonical strings exactly. The host revalidates the full receipt.
export function confirmedDirectory(identity?: string) {
  if (!identity?.startsWith("[")) return
  try {
    const data = JSON.parse(identity)
    if (Array.isArray(data) && data.length === 2 && typeof data[0] === "string" &&
      /^[a-f0-9]{64}$/.test(data[0]) && typeof data[1] === "string" &&
      /^(?:\/|[A-Za-z]:\\|\\\\)/.test(data[1])) return data[1] as string
  } catch { /* A malformed identity never authorizes removal. */ }
}

export function windowsReleaseLayout(module: string, prefix: string, executable: string) {
  const normalized = (path: string) => path.replace(/\\/g, "/")
  const privateRow = (directory: string, bin: string, version: string) =>
    normalized(directory).endsWith("/" + module + "/packages/" + prefix + "-" + version) &&
    normalized(bin) === normalized(directory) + "/" + executable
  const desktopRow = (directory: string, bin: string, version: string) =>
    normalized(directory).endsWith("/app/" + module + "/" + version) &&
    normalized(bin) === normalized(directory) + "/" + executable
  return {
    matches: (directory: string, bin: string, version: string) =>
      privateRow(directory, bin, version) || desktopRow(directory, bin, version),
    release: (item: { bin: string; installDir: string; version?: string }) => {
      const name = normalized(item.installDir).split("/").pop() ?? ""
      const version = item.version || (name.startsWith(prefix + "-") ? name.slice(prefix.length + 1) : name)
      return /^\d+\.\d+\.\d+$/.test(version) ? version : ""
    },
    belongs: (item: { bin: string; installDir: string }, version: string, token: string) => {
      const directory = confirmedDirectory(token)
      return directory
        ? item.installDir === directory && desktopRow(directory, item.bin, version)
        : /^[a-f0-9]{64}$/.test(token) && privateRow(item.installDir, item.bin, version)
    },
  }
}
