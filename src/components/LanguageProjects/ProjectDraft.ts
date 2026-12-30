import type { LanguageProject, ProjectPortInputs } from "./Wire"
import { splitProjectFile } from "./ProjectPaths"
import { inspectPorts, projectPort } from "./ProjectPorts"

export function portInputs(row: LanguageProject, raw?: ProjectPortInputs) {
  return {
    primary: raw?.primary ?? String(row.projectPort),
    additional: raw ? raw.additional : row.additionalProjectPorts.map(String),
    warning: inspectPorts(row).invalid,
  }
}

export function startFile(row: LanguageProject, file: string, picked: boolean, nativePaths = true) {
  const { directory, name } = splitProjectFile(file, nativePaths)
  return {
    runFile: file,
    ...(picked ? { path: directory } : {}),
    ...(file.trim() && !row.runCommand.trim() ? { runCommand: "./" + name.trim() } : {}),
  }
}

export function prepareProject(row: LanguageProject, primary: string, additional: string[] | null, primaryOnly = false) {
  const item = {
    ...row, comment: row.comment.trim(), path: row.path.trim(), runCommand: row.runCommand.trim(),
    runFile: row.runFile.trim(), pidPath: row.pidPath.trim(), envVar: row.envVar.trim(), envFile: row.envFile.trim(),
    configPath: row.configPath.map(trimFile), logPath: row.logPath.map(trimFile),
  }
  const errors = { path: !item.path, launch: false, primary: false, additional: false }
  if (row.isService) {
    errors.launch = !(item.commandType === "command" ? item.runCommand : item.runFile)
    const port = projectPort(primary)
    errors.primary = !port
    // The two preset editors do not expose additional ports. Preserve any
    // imported data and let the backend merge its unchanged raw field.
    if (!primaryOnly) {
      errors.additional = !additional
      const seen = new Set([port])
      const extra: number[] = []
      for (const value of additional ?? []) {
        const number = projectPort(value)
        if (!number || seen.has(number)) errors.additional = true
        else {
          seen.add(number)
          extra.push(number)
        }
      }
      item.additionalProjectPorts = extra
    }
    if (port) item.projectPort = port
  }
  return { errors, item: Object.values(errors).some(Boolean) ? undefined : item }
}

function trimFile(file: LanguageProject["configPath"][number]) {
  return { ...file, name: file.name.trim(), path: file.path.trim() }
}
