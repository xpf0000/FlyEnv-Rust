// Native pickers may return drive or UNC paths. A backslash in a POSIX filename is literal.
const windowsRoot = (path: string) => /^(?:[A-Za-z]:[\\/]|\\\\)/.test(path)
const portable = (path: string) => path.replace(/\\/g, "/")

export function splitProjectFile(file: string, nativePaths = true) {
  const windows = nativePaths && windowsRoot(file)
  const split = (windows ? portable(file) : file).lastIndexOf("/")
  const root = windows && split === 2 && file[1] === ":"
  return { directory: file.slice(0, root ? 3 : split) || "/", name: file.slice(split + 1) }
}

export function projectRelativePath(project: string, file: string) {
  if (!project || !file) return file
  const windows = windowsRoot(project)
  const prefix = (windows ? portable(project) : project).replace(/\/+$/, "") + "/"
  const path = windows ? portable(file) : file
  return path.startsWith(prefix) ? path.slice(prefix.length) : file
}

export function projectFile(project: string, file: string) {
  if (!project || file.startsWith("/") || windowsRoot(file)) return file
  if (windowsRoot(project) && project.includes("\\")) {
    return project.replace(/[\\/]+$/, "") + "\\" + file.replace(/\//g, "\\")
  }
  return project.replace(/\/+$/, "") + "/" + file
}
