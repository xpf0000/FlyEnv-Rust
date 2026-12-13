import type { ModuleDefinition } from "../../core/AppModules"

// Labels spelled differently in the original preset descriptions and module sidebar.
export const presetModuleLabels: Readonly<Record<string, string>> = { node: "Node.js" }

const services = ["nginx", "mysql", "postgresql", "redis"]
export const presets = [
  {
    id: "php",
    label: "PHP",
    modules: ["php", "php-fpm", "apache", "nginx", "node", "mysql", "mariadb", "redis"],
  },
  { id: "node", label: "Node.js", modules: ["node", "nginx", "mysql", "postgresql", "mongodb", "redis"] },
  { id: "java", label: "Java", modules: ["java", "gradle", "tomcat", ...services] },
  { id: "python", label: "Python", modules: ["python", ...services] },
  { id: "go", label: "Go", modules: ["golang", ...services] },
  { id: "dotnet", label: ".NET", modules: ["dotnet", ...services] },
  { id: "ruby", label: "Ruby", modules: ["ruby", "node", ...services] },
  { id: "rust", monochrome: true, label: "Rust", modules: ["rust", ...services] },
] as const

export type Preset = (typeof presets)[number]["id"]

export function presetVisibility(supported: ModuleDefinition[], selected: readonly Preset[] | "all") {
  const visible = new Set(["startup-group", "hosts", "tools"])
  for (const preset of presets) {
    if (selected !== "all" && selected.includes(preset.id)) {
      for (const id of preset.modules) visible.add(id)
    }
  }
  return supported.map((item) => ({
    module: item.typeFlag,
    visible: selected === "all" || visible.has(item.typeFlag),
  }))
}
