import type { LocalVersion, NodeTool } from "../Wire"

export function copyCommand(tool: NodeTool, version: string, root: string, local?: LocalVersion) {
  if (tool !== "default") return tool + " use " + version
  const bin = local ? local.bin.slice(0, -5) : root + "/v" + version + "/bin"
  return 'export PATH="' + bin.replace(/[\\$`"]/g, c => "\\" + c) + ':$PATH"'
}
