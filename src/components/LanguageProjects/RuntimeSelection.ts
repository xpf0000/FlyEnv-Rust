import type { Installation } from "../../bridge"
import type { LanguageProject } from "./Wire"

// A package manager can replace the selected version at the same path.
// Keep the saved label distinct until the user chooses the new executable.
export function runtimeSelection(project: LanguageProject, rows: readonly Installation[]) {
  if (!project.binBin) return "default"
  const match = rows.find(row => row.bin === project.binBin)
  return match && match.version === project.binVersion
    ? project.binBin
    : project.binVersion + " · " + project.binBin
}
