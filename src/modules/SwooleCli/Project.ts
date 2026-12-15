import type { LaunchPresets } from "../../components/LanguageProjects/ProjectEditor"
import type { LanguageProject, InspectProject, ProjectMarkers } from "./Wire"

export type SwooleCliProjectPreset =
  'native' | 'hyperf' | 'easyswoole' | 'laravel-octane' | 'php-script' | 'custom'

export const shellQuote = (value: string) => {
  if (!value) {
    return value
  }
  if (/^[A-Za-z0-9_./:@%+=,-]+$/.test(value)) {
    return value
  }
  return `"${value.replace(/(["\\$`])/g, '\\$1')}"`
}

export const projectRelativePath = (projectPath: string, filePath: string) => {
  if (!projectPath || !filePath) {
    return filePath
  }
  const prefix = `${projectPath.replace(/\/+$/, '')}/`
  return filePath.startsWith(prefix) ? filePath.slice(prefix.length) : filePath
}

export const defaultSwooleCliScriptPath = (projectPath: string) => {
  return projectPath ? projectPath.replace(/\/+$/, '') + '/server.php' : ''
}

export const swooleCliScriptCommand = (projectPath: string, scriptPath: string) => {
  const script = projectRelativePath(
    projectPath,
    scriptPath || defaultSwooleCliScriptPath(projectPath)
  )
  return `swoole-cli ${shellQuote(script || 'server.php')}`
}

export const swooleCliLaravelOctaneCommand = (port: number) => {
  return `swoole-cli artisan octane:start --server=swoole --host=127.0.0.1 --port=${port}`
}

export const swooleCliPresetCommand = (
  preset: SwooleCliProjectPreset,
  projectPath: string,
  port: number,
  scriptPath?: string
) => {
  switch (preset) {
    case 'hyperf':
      return 'swoole-cli bin/hyperf.php start'
    case 'easyswoole':
      return 'swoole-cli easyswoole server start'
    case 'laravel-octane':
      return swooleCliLaravelOctaneCommand(port || 3000)
    case 'native':
      return `${swooleCliScriptCommand(
        projectPath,
        scriptPath || defaultSwooleCliScriptPath(projectPath)
      )} ${port || 3000}`
    case 'php-script':
      return swooleCliScriptCommand(
        projectPath,
        scriptPath || defaultSwooleCliScriptPath(projectPath)
      )
    case 'custom':
      return ''
  }
}

export const inferSwooleCliPreset = (
  item: LanguageProject
): SwooleCliProjectPreset => {
  if (item.launchPreset) {
    return items.find(option => option.value === item.launchPreset)?.value ?? "custom"
  }
  const command = item.runCommand || ''
  if (command.includes('bin/hyperf.php')) {
    return 'hyperf'
  }
  if (command.includes('easyswoole')) {
    return 'easyswoole'
  }
  if (command.includes('octane:start')) {
    return 'laravel-octane'
  }
  if (command.includes('swoole-cli')) {
    return 'php-script'
  }
  return 'native'
}

const items: {value: SwooleCliProjectPreset; title: string}[] = [
  { value: "native", title: "Native Swoole" },
  { value: "hyperf", title: "Hyperf" },
  { value: "easyswoole", title: "EasySwoole" },
  { value: "laravel-octane", title: "Laravel Octane" },
  { value: "php-script", title: "PHP Script" },
  { value: "custom", title: "Custom" },
]

export function generate(row: LanguageProject): LanguageProject {
  const preset = inferSwooleCliPreset(row)
  const script = row.launchScript ?? defaultSwooleCliScriptPath(row.path)
  return {
    ...row, isService: true, commandType: "command", runFile: "",
    launchPreset: preset, launchScript: script,
    runCommand: preset === "custom" ? row.runCommand :
      swooleCliPresetCommand(preset, row.path, row.projectPort, script),
  }
}

function configs(preset: string, script: string): [string, string][] {
  switch (preset) {
    case "hyperf": return [["Hyperf Server", "config/autoload/server.php"], ["Hyperf Routes", "config/routes.php"]]
    case "easyswoole": return [["EasySwoole Dev", "dev.php"], ["EasySwoole Produce", "produce.php"]]
    case "laravel-octane": return [["Laravel Octane", "config/octane.php"]]
    case "native":
    case "php-script": return [["Swoole CLI", script]]
    default: return []
  }
}

export function launchPresets(inspect: (query: InspectProject) => Promise<ProjectMarkers>): LaunchPresets {
  return {
    items,
    generate,
    scriptTitle: "PHP Script",
    scriptPlaceholder: "server.php",
    needsScript: row => row.launchPreset === "native" || row.launchPreset === "php-script",
    editable: row => row.launchPreset === "custom",
    async inspect(row, directory) {
      const path = row.path.trim().replace(/\/+$/, "") || "/"
      const detect = directory && !row.id
      const launchScript = (!detect && row.launchScript?.trim()) || defaultSwooleCliScriptPath(path)
      const script = projectRelativePath(path, launchScript)
      const result = await inspect({ path, script })
      const launchPreset = (detect && result.preset) || inferSwooleCliPreset(row)
      const configPath = [...row.configPath]
      for (const [name, file] of configs(launchPreset, script)) {
        if (result.files.includes(file) && !configPath.some(entry => projectRelativePath(path, entry.path) === file))
          configPath.push({ name, path: path.replace(/\/+$/, "") + "/" + file })
      }
      return generate({ ...row, path, launchScript, launchPreset, configPath })
    },
  }
}
