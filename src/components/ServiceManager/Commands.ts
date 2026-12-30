import { platform } from "nsh"
import { windowsPrivilege } from "../FlyEnvHelper/WindowsController"
import { inWindowsPath, inWindowsBindings, keepPrevious, selectingWindowsPath } from "./WindowsPath"
import { BackendError, request, type AliasRequest, type CommandEnvironment, type CommandPathRequest, type ProfileRequest } from "../../bridge"
import { fail, messageSuccess, messageWarning, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { confirm } from "../UI"
import { CommandStore } from "./CommandEnvironment"
import type { InstalledVersion } from "./Provider"

registerMessages("commands", {
  add: ["Add To PATH", "添加到环境变量"],
  remove: ["Remove from PATH", "从环境变量中移除"],
  retryRead: ["Reload PATH", "重新读取环境变量"],
  updated: ["Updated {files}", "已更新 {files}"],
  alias: ["Set Alias", "设置别名"],
  managed: ["Environment variables set by FlyEnv", "FlyEnv 设置的环境变量"],
  inherited: ["Environment variables not set by FlyEnv", "非 FlyEnv 设置的环境变量"],
  confirm: ["Update shell profiles?", "更新终端配置？"],
  profiles: ["Update the FlyEnv commands in ~/.bashrc and ~/.zshrc for new shells.", "更新 ~/.bashrc 和 ~/.zshrc 中的 FlyEnv 命令配置，在新终端中生效。"],
  isolated: ["Saved to the isolated profile. Your shell was unchanged.", "已保存到隔离配置，未修改用户终端。"],
  saved: ["Saved. Open a new terminal to use the changes.", "已保存，请打开新终端使用。"],
  retry: ["Retry profile update", "重试更新终端配置"],
  partial: ["Selection saved. Profile update failed.", "已保存选择，终端配置更新失败。"],
  windowsRefresh: ["Environment variables were saved, but the list could not be refreshed: {error}", "环境变量已保存，但列表刷新失败：{error}"],
  refresh: ["Saved, but could not refresh PATH.", "已保存，但刷新环境变量失败。"],
  invalid: ["Use letters, numbers, _, +, - or . and avoid a leading - or .", "请使用英文字母、数字、_、+、- 或 .，不能以 - 或 . 开头。"],
})

export const commands = new CommandStore(() => request<CommandEnvironment>("application.commandEnvironment"))
const windows = platform.os==="windows"
const listeners = new Set<()=>void>()
export function onWindowsCommandChange(callback:()=>void) {
  listeners.add(callback)
  return () => { listeners.delete(callback) }
}
export function managed(bin:string,dir?:string,cli?:string) {
  const list=commands.state()?.managed ?? []
  return windows ? inWindowsBindings(list,bin,dir,cli) : list.includes(bin)
}
export function inherited(item:InstalledVersion) {
  const values=commands.state()?.inherited
  return windows && values ? inWindowsPath(values,item) : item.inEnvironment
}
export const aliasesFor = (bin: string) => commands.state()?.aliases.filter(a => a.bin === bin) ?? []
export const aliasNames = (item: InstalledVersion) =>
  [...new Set([...aliasesFor(item.bin).map(a => a.name), ...(item.aliases ?? [])])].join(",")
export const loadCommands = () => commands.load().catch(error => fail(error))
export function profileProblem() {
  const state = commands.state()
  if (!state?.failures.length) return commands.repairNeeded() ? t("commands.partial") : ""
  const done = state.completed.length ? t("commands.updated", { files: state.completed.join(", ") }) : ""
  return [t("commands.partial"), done, ...state.failures].filter(Boolean).join(" · ")
}

type Mutation =
  | { route: "setCommandPath"; data: Omit<CommandPathRequest, keyof ProfileRequest> }
  | { route: "changeAlias"; data: Omit<AliasRequest, keyof ProfileRequest> }
  | { route: "repairProfiles"; data: Record<string, never> }

async function save(bin: string, op: Mutation, allowed = () => true) {
  try {
    const receipt = await commands.change(bin, async before => {
      const { revision, isolated }=before
      if (windows && op.route!=="repairProfiles") {
        if (!allowed()) return null
        const response=await windowsPrivilege.command(
          ()=>request<CommandEnvironment>("application."+op.route,{...op.data,revision,confirmed:true}),
          choiceId=>request<CommandEnvironment>("application.resumeWindowsCommand",{choiceId}))
        return keepPrevious(before,response)
      }
      if (!allowed()) return null
      const target = op.route === "setCommandPath" ? t(op.data.enabled ? "commands.add" : "commands.remove") + " · " + bin + "\n" : ""
      if (!isolated && !(await confirm(t("commands.confirm"), target + t("commands.profiles")))) return null
      return request<CommandEnvironment>("application." + op.route, { ...op.data, revision, confirmed: !isolated })
    })
    if (!receipt) return false
    if (windows) {
      if (op.route==="setCommandPath") {
        if (receipt.refreshError) messageWarning("",t("commands.windowsRefresh",{error:receipt.refreshError}))
        else {
          for (const callback of listeners) callback()
          messageSuccess("success")
        }
      }
      return true
    }
    if (receipt.failures.length) notify("commands.partial", receipt.failures.join("\n"), true)
    else if (receipt.refreshError) notify("commands.refresh", receipt.refreshError, true)
    else notify(receipt.isolated ? "commands.isolated" : "commands.saved")
    return true
  } catch (error) {
    if (error instanceof BackendError && ["savedRefresh", "conflict"].includes(error.code)) {
      if (error.code === "savedRefresh") {
        commands.savedWithoutProfile()
        void loadCommands()
        notify("commands.partial", error.message, true)
        return true
      }
      commands.invalidate()
      void loadCommands()
    }
    if (op.route === "changeAlias") {
      if (error instanceof BackendError && error.code === "aliasName") throw new Error(t("commands.invalid"))
      throw error
    }
    fail(error)
    return false
  }
}

export async function togglePath(module: string, bin: string, dir?:string) {
  const current=commands.state()
  const enabled=windows ? !selectingWindowsPath(current?.managed??[],bin,dir) : !managed(bin)
  if (current && !commands.unavailable()) return save(bin, { route: "setCommandPath", data: { module, bin, enabled } })
  return false
}
export function enablePathIfFree(module: string, bin: string, available: () => boolean) {
  return save(bin, { route: "setCommandPath", data: { module, bin, enabled: true } }, available)
}
export const changeAlias = (module: string, bin: string, id: string | null, name: string | null, interpreter?: string | null) =>
  save(bin, { route: "changeAlias", data: { module, bin, id, name, interpreter: interpreter ?? null } })
export const repairProfiles = () => save("", { route: "repairProfiles", data: {} })
