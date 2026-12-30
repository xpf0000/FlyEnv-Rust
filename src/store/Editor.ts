import { computed } from "nsh"
import { editorConfig, settings } from "./Preferences"
import { editorMetrics } from "../theme/EditorMetrics"

export const editorSize = computed(() => editorMetrics(editorConfig()))
export const editorFamily = () => settings().codeFont || settings().appFont || "system-ui"
export const terminalFamily = (fallback = "monospace") => settings().codeFont || fallback
