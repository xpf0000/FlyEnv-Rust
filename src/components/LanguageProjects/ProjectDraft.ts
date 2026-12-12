import type { LanguageProject, ProjectPortInputs } from "./Wire"
import { inspectPorts, projectPort } from "./ProjectPorts"

export function portInputs(row: LanguageProject, raw?: ProjectPortInputs) {
  return {
    primary: raw?.primary ?? String(row.projectPort),
    additional: raw ? raw.additional : row.additionalProjectPorts.map(String),
    warning: inspectPorts(row).invalid,
  }
}

export function startFile(row: LanguageProject, file: string, picked: boolean) {
  const split = file.lastIndexOf("/")
  return {
    runFile: file,
    ...(picked ? { path: file.slice(0, split) || "/" } : {}),
    ...(file.trim() && !row.runCommand.trim() ? { runCommand: "./" + file.slice(split + 1).trim() } : {}),
  }
}

export function prepareProject(row: LanguageProject, primary: string, additional: string[] | null) {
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
    if (port) item.projectPort = port
    item.additionalProjectPorts = extra
  }
  return { errors, item: Object.values(errors).some(Boolean) ? undefined : item }
}

function trimFile(file: LanguageProject["configPath"][number]) {
  return { ...file, name: file.name.trim(), path: file.path.trim() }
}
