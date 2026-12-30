import type { CommandEnvironment } from "../../bridge"
import type { InstalledVersion } from "./Provider"

// Match the registered CLI, installation root and command directories.
// Keep these comparisons separate from the raw strings written by the editor.
const pathKey = (s:string) => s.replace(/^\\\\\?\\UNC\\/i,"\\\\").replace(/^\\\\\?\\/,"")
  .replace(/\//g,"\\").replace(/\\+$/,"").toLowerCase()
const parent = (s:string) => pathKey(s).replace(/\\[^\\]+$/,"")
const command = (item:InstalledVersion) => (item as InstalledVersion & {phpBin?:string}).phpBin || item.bin

export function inWindowsPath(values: string[] | undefined,item:InstalledVersion) {
  const bin = parent(command(item))
  return values?.some(path=>pathKey(path)===bin) ?? false
}
export function inWindowsBindings(values:string[],bin:string,installDir?:string,cli=bin) {
  const dir = pathKey(installDir || parent(bin))
  const candidates = [pathKey(bin),dir,parent(cli),dir+"\\bin",dir+"\\sbin"]
  return values.some(value=>candidates.includes(pathKey(value)))
}
export function selectingWindowsPath(values:string[],bin:string,dir?:string) {
  return values.some(value=>pathKey(value)===pathKey(bin) || pathKey(value)===pathKey(dir || parent(bin)))
}
export function keepPrevious(snapshot:CommandEnvironment,receipt:CommandEnvironment){
  if (receipt.refreshError) return {...receipt,inherited:snapshot.inherited}
  return receipt
}
