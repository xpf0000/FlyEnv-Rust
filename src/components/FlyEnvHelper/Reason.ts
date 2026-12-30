/**
 * 授权原因仅供界面说明：不传文件内容、脚本、nonce、证书内容或进程命令行，
 * 也不参与动作白名单和执行授权。保持纯数据依赖，renderer 可以安全导入。
 */
const reasonKinds = [
  'writeFileByRoot',
  'writeBufferBase64ByRoot',
  'readFileByRoot',
  'rm',
  'ensureFlyEnvDataDirectory',
  'setSystemPath',
  'setSystemEnv',
  'pathAdd',
  'pathRemove',
  'pathOrder',
  'envClear',
  'shellRuntime',
  'shellProfile',
  'autoStartEnable',
  'autoStartDisable',
  'sslAddTrustedCert',
  'kill',
  'killPorts',
  'dnsRefresh',
  'getSystemPath',
  'processListWin',
  'getPortPids',
  'sslFindCertificate'
] as const

export type WindowsPrivilegeReasonKind = (typeof reasonKinds)[number]
export type WindowsPrivilegeReasonItem = {
  kind: WindowsPrivilegeReasonKind
  target: string
}
export type WindowsPrivilegeReason = {
  items: WindowsPrivilegeReasonItem[]
  omitted?: number
}
export type WindowsPrivilegeChoice = {
  id: string
  operation: string
  reason?: WindowsPrivilegeReason
}

const allowedKinds = new Set<string>(reasonKinds)
const MAX_ITEMS = 32
const MAX_TARGET_LENGTH = 4096

/**
 * main/fork/renderer 共用的显示载荷边界。忽略未知类型/非法条目，复制快照并
 * 限制项目数与长度，避免长 PATH 撑爆弹窗或后续参数修改改变正在显示的原因。
 * 截断只作用于显示数据，完整业务参数仍由现有执行层独立校验/使用。
 */
export const sanitizeWindowsPrivilegeReason = (
  value: unknown
): WindowsPrivilegeReason | undefined => {
  if (!value || typeof value !== 'object') return undefined
  const source = value as Partial<WindowsPrivilegeReason>
  if (!Array.isArray(source.items)) return undefined
  const items: WindowsPrivilegeReasonItem[] = []
  let omitted =
    Number.isSafeInteger(source.omitted) && source.omitted! > 0
      ? Math.min(source.omitted!, 100_000)
      : 0
  for (const item of source.items) {
    if (!item || !allowedKinds.has(item.kind) || typeof item.target !== 'string') continue
    if (items.length >= MAX_ITEMS) {
      omitted += 1
      continue
    }
    // 控制字符只清理显示值；路径通过 Vue 文本插值呈现，不作为 HTML 或命令执行。
    let target = item.target.replace(/[\x00-\x1f\x7f]/gu, ' ')
    if (item.kind === "setSystemEnv" && /password|token|secret|credential|api[_-]?key|private[_-]?key/iu.test(target.split("=")[0])) {
      target = target.replace(/=.*/u, "= ••••")
    }
    items.push({
      kind: item.kind,
      target: target.length > MAX_TARGET_LENGTH ? target.slice(0, MAX_TARGET_LENGTH) + '…' : target
    })
  }
  return items.length ? { items, ...(omitted > 0 ? { omitted } : {}) } : undefined
}
