import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { InstalledController } from "../../core/Module/ModuleInstalledItem"
import type { Operations } from "./Wire"

export type Client = Pick<ModuleClient<Installation, Operations>, "specific">
export type Owner = { bin: string; generation: number }
export type Row = Operations["listDatabases"]["result"]["rows"][number]
export type ServiceList = Pick<InstalledController<Installation>, "service" | "serviceAction" | "serviceBusy" | "refreshStatus">
export type Editor = { owner: Owner; mode: "add" | "root" | "save" | "reset" | "dir"; user: string; password: string }
export function collations(version: string, charset: string, family: "mysql" | "mariadb" = "mysql") {
  const options = {
    utf8mb4: ["utf8mb4_unicode_ci", "utf8mb4_general_ci", "utf8mb4_bin"],
    utf8: ["utf8_unicode_ci", "utf8_general_ci", "utf8_bin"],
    gbk: ["gbk_chinese_ci", "gbk_bin"],
    big5: ["big5_chinese_ci", "big5_bin"],
  }
  if (/^\d+\.\d+\.\d+$/.test(version)) {
    const [major, minor, patch] = version.split(".").map(Number)
    if (family === "mysql" && major >= 8) options.utf8mb4.unshift("utf8mb4_0900_ai_ci")
    if (family === "mariadb" && (major > 10 || major === 10 && (minor > 10 || minor === 10 && patch >= 1)))
      options.utf8mb4.unshift("utf8mb4_uca1400_ai_ci")
  }
  return options[charset as keyof typeof options] ?? []
}
