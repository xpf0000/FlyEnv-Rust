import type { LocalVersion, NodeTool } from "../Wire"

export function copyCommand(tool: NodeTool, version: string, root: string, local?: LocalVersion, windows = false) {
  if (tool !== "default") return tool + " use " + version
  if (windows) {
    const directory = root.replace(/^\\\\\?\\UNC\\/i, "\\\\").replace(/^\\\\\?\\/, "")
      .replace(/\\/g,"/").replace(/^[a-z]:/, drive => drive.toUpperCase())
    return 'export PATH="' + directory + "/" + version + '/bin:$PATH"'
  }
  const bin = local ? local.bin.slice(0, -5) : root + "/v" + version + "/bin"
  return 'export PATH="' + bin.replace(/[\\$`"]/g, c => "\\" + c) + ':$PATH"'
}
