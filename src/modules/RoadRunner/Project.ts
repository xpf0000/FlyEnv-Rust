import type { LaunchPresets } from "../../components/LanguageProjects/ProjectEditor"
import type { Installation } from "../../bridge"
import type { ConfigState, ConfigChange, InspectProject, LanguageProject } from "./Wire"

export type RoadRunnerProjectPreset =
  'existing' | 'php-worker' | 'laravel-octane' | 'fileserver' | 'custom'

export const roadRunnerConfigName = 'RoadRunner'
export const roadRunnerConfigFile = '.rr.yaml'

export const roadRunnerConfigCandidates = ['.rr.yaml', '.rr.yml', 'rr.yaml', 'rr.yml', 'rr.json']

export const shellQuote = (value: string) => {
  if (!value) {
    return value
  }
  if (/^[A-Za-z0-9_./:@%+=,-]+$/.test(value)) {
    return value
  }
  return `"${value.replace(/(["\\$`])/g, '\\$1')}"`
}

export const defaultRoadRunnerConfigPath = (projectPath: string) => {
  return projectPath ? projectPath.replace(/\/+$/, '') + '/' + roadRunnerConfigFile : ''
}

export const projectRelativePath = (projectPath: string, filePath: string) => {
  if (!projectPath || !filePath) {
    return filePath
  }
  const prefix = `${projectPath.replace(/\/+$/, '')}/`
  return filePath.startsWith(prefix) ? filePath.slice(prefix.length) : filePath
}

export const roadRunnerServeCommand = (projectPath: string, configPath: string) => {
  const config = projectRelativePath(
    projectPath,
    configPath || defaultRoadRunnerConfigPath(projectPath)
  )
  return `rr serve -c ${shellQuote(config || roadRunnerConfigFile)} -w .`
}

export const roadRunnerPHPCommand = (phpBin?: string) => {
  return phpBin ? shellQuote(phpBin) : 'php'
}

export const roadRunnerLaravelOctaneCommand = (port: number, phpBin?: string) => {
  return `${roadRunnerPHPCommand(
    phpBin
  )} artisan octane:start --server=roadrunner --host=127.0.0.1 --port=${port}`
}

const items = [
  { title: "PHP Worker", value: "php-worker" },
  { title: "Existing Config", value: "existing" },
  { title: "Laravel Octane", value: "laravel-octane" },
  { title: "Fileserver", value: "fileserver" },
  { title: "Custom", value: "custom" },
] as const

const managed = (preset?: string) => preset === "php-worker" || preset === "fileserver"
const usesConfig = (row: LanguageProject) => managed(row.launchPreset) || row.launchPreset === "existing"
const presetOf = (row: LanguageProject) => row.launchPreset ||
  (row.runCommand.includes("octane:start") ? "laravel-octane" :
    row.runCommand.includes("rr serve") ? "existing" : "php-worker")

export function generate(row: LanguageProject): LanguageProject {
  const launchPreset = presetOf(row)
  const next = { ...row, launchPreset, launchManaged: row.launchManaged ?? managed(launchPreset),
    commandType: "command" as const, isService: true, runFile: "" }
  if (launchPreset === "custom") return next
  if (launchPreset === "laravel-octane") {
    next.runCommand = roadRunnerLaravelOctaneCommand(row.projectPort || 3000, row.launchPhpBin)
    return next
  }
  const script = row.launchScript ?? row.configPath.find(file => file.name === roadRunnerConfigName)?.path
    ?? row.configPath.find(file => roadRunnerConfigCandidates.some(name => file.path.endsWith(name)))?.path
  next.launchScript = script ?? defaultRoadRunnerConfigPath(row.path)
  next.runCommand = roadRunnerServeCommand(row.path, next.launchScript)
  return next
}

export function selectPreset(row: LanguageProject, launchPreset: string): LanguageProject {
  const next = { ...row, launchPreset, launchManaged: managed(launchPreset) }
  if (!usesConfig(next)) {
    next.launchScript = ""
    next.launchRevision = undefined
    next.configPath = row.configPath.filter(file => file.name !== roadRunnerConfigName && file.path !== row.launchScript)
  }
  return generate(next)
}

export function forSave(row: LanguageProject, fullEdit = true): LanguageProject {
  if (!fullEdit && row.runCommand) return row
  const next = generate(row)
  const path = next.launchScript
  if (path && usesConfig(next) && !next.configPath.some(c => c.path === path))
    next.configPath = [{ name: roadRunnerConfigName, path }, ...next.configPath.filter(c => c.name !== roadRunnerConfigName)]
  return next
}

export function launchPresets(
  inspect: (query: InspectProject) => Promise<ConfigState>,
  create: (query: ConfigChange) => Promise<ConfigState>,
  versions: () => Promise<Installation[]>,
  labels: { title(): string; placeholder(): string; config(): string },
): LaunchPresets {
  return {
    items: [...items], generate, forSave, selectPreset,
    scriptTitle: "", scriptPlaceholder: ".rr.yaml", needsScript: usesConfig,
    editable: row => row.launchPreset === "custom",
    secondary: { ...labels, versions, show: row => row.launchPreset === "php-worker" || row.launchPreset === "laravel-octane" },
    config: {
      title: labels.config,
      managed: row => managed(row.launchPreset),
      async create(row) {
        const state = await create({ path: row.path, script: row.launchScript || defaultRoadRunnerConfigPath(row.path),
          preset: row.launchPreset!, managed: !!row.launchManaged, phpBin: row.launchPhpBin || "",
          port: row.projectPort, revision: row.launchRevision ?? "" })
        return generate({ ...row, launchScript: state.path, launchRevision: state.revision })
      },
    },
    async inspect(row, directory, explicitPreset) {
      if (!directory && !usesConfig(row)) return row
      const path = row.path.trim()
      const state = await inspect({ path, script: directory ? "" : row.launchScript?.trim() || defaultRoadRunnerConfigPath(path) })
      const existing = directory && !explicitPreset && !row.id && state.revision !== "missing"
      const next = existing ? selectPreset(row, "existing") : row
      if (!usesConfig(next)) return next
      return generate({ ...next, path, launchScript: state.path, launchRevision: state.revision,
        projectPort: state.port || row.projectPort })
    },
  }
}
