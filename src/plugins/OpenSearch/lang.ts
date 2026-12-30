// FlyEnv c39c72d plugins/opensearch/lang/{en,zh}.ts
import { registerMessages, t } from "../../lang"

const messages = {
  log: ["Log", "日志"],
  noData: ["No Data", "暂无数据"],
  tlsTitle: ["Local TLS certificates", "本地 TLS 证书"],
  tlsDescription: ["Reuse the FlyEnv root CA, a CA from the SSL certificate tool, or mkcert rootCA.pem and rootCA-key.pem. Generates separate node/admin certificates for localhost, this computer name, 127.0.0.1 and ::1; enables HTTPS. The CA private key stays in its original location.", "复用 FlyEnv 根 CA、SSL 证书工具生成的 CA，或 mkcert 的 rootCA.pem 和 rootCA-key.pem。为 localhost、本机名称、127.0.0.1 和 ::1 生成独立的节点及管理证书，并启用 HTTPS；CA 私钥保留在原位置。"],
  tlsCACert: ["CA certificate", "CA 证书"],
  tlsCAKey: ["CA private key", "CA 私钥"],
  tlsConfigure: ["Generate and configure TLS", "生成并配置 TLS"],
  tlsStopFirst: ["Select a stopped OpenSearch version and its CA certificate/private key first.", "请先选择已停止的 OpenSearch 版本及配对的 CA 证书和私钥。"],
  tlsConfigured: ["Local TLS configured. Start OpenSearch to apply it.", "本地 TLS 已配置，启动 OpenSearch 后生效。"],
  tlsInitialization: ["Existing users and roles are preserved. For a new security index, initialize it separately using the bundled securityadmin tool with admin.pem, admin-key.pem and root-ca.pem from this directory. TLS configuration does not create a login password.", "已有用户和角色保持不变。新建安全索引需另外使用安装包中的 securityadmin 工具，配合本目录的 admin.pem、admin-key.pem 和 root-ca.pem 初始化；配置 TLS 不会创建登录密码。"],
  tlsBackup: ["Configuration backup", "配置备份"],
  tlsOpenDirectory: ["Open certificate directory", "打开证书目录"],
  tlsFlatConfigRequired: ["Use flat plugins.security.* settings before configuring local TLS.", "请先将 plugins.security.* 配置改为平铺的完整键名，再配置本地 TLS。"],
  tlsIdentityInvalid: ["Expected a list of certificate distinguished names.", "证书身份必须配置为 DN 列表。"],
  tlsCustomConfig: ["Custom TLS settings are present. Configure those certificates manually.", "检测到自定义 TLS 配置，请手动配置对应证书。"],
  tlsCAMissing: ["CA certificate or private key file not found.", "找不到 CA 证书或私钥文件。"],
  tlsCAInvalid: ["The CA certificate/private key do not match, are expired, or are not a signing CA.", "CA 证书与私钥不匹配、证书已过期或没有 CA 签发权限。"],
  tlsConfigChanged: ["The configuration changed during certificate generation. Original settings were preserved; try again.", "生成证书期间配置被修改，已保留原配置，请重试。"],
  tlsBusy: ["Local TLS configuration is still in progress.", "正在配置本地 TLS，请稍候。"],
  tlsTimeout: ["Certificate configuration result is unknown. Check opensearch.yml before retrying.", "暂时无法确定证书配置结果，请检查 opensearch.yml 后再重试。"],
  tlsFailed: ["Could not configure local TLS certificates.", "本地 TLS 证书配置失败。"],
  devMode: ["Local Development Mode", "本地开发模式"],
  devModeDesc: ["Disables the OpenSearch security plugin for local development: plain HTTP on port 9200, no authentication. The bundled demo TLS settings are commented out (kept for rollback). Never expose a dev-mode node to an untrusted network.", "为本地开发关闭 OpenSearch 安全插件：9200 端口走纯 HTTP、无认证。压缩包自带的 demo TLS 配置会被注释保留以便回滚。请勿将开发模式的节点暴露到不可信网络。"],
  devModeNoVersion: ["Select an OpenSearch version in the Service tab first", "请先在服务页面选择 OpenSearch 版本"],
  devModeRestartTip: ["Restart the OpenSearch service for the change to take effect.", "重启 OpenSearch 服务后生效。"],
  devModeRestartNow: ["Restart now", "立即重启"],
  devModeDisableAdminTip: ["Security plugin re-enabled. Configure TLS; a new cluster also needs its security index and administrator credentials initialized.", "安全插件已重新启用。请配置 TLS；新建集群还需初始化安全索引和管理员凭据。"],
  dashboards: ["Open Dashboards", "打开 Dashboards"],
  dashboardsOpening: ["Opening OpenSearch Dashboards…", "正在打开 OpenSearch Dashboards…"],
  dashboardsNoRunningVersion: ["Start a valid OpenSearch version before opening Dashboards.", "请先启动一个有效的 OpenSearch 版本，再打开 Dashboards。"],
  dashboardsOpenFailed: ["OpenSearch Dashboards could not be opened.", "无法打开 OpenSearch Dashboards。"],
  dashboardsBrowserOpenFailed: ["OpenSearch Dashboards is ready, but the browser could not be opened.", "OpenSearch Dashboards 已就绪，但无法打开浏览器。"],
  dashboardsDevModeOnly: ["Dashboards currently supports OpenSearch local development mode only.", "Dashboards 目前仅支持 OpenSearch 本地开发模式。"],
  dashboardsVersionMismatch: ["Dashboards version {actual} does not match OpenSearch version {expected}.", "Dashboards 版本 {actual} 与 OpenSearch 版本 {expected} 不匹配。"],
  dashboardsUnsupportedPlatform: ["OpenSearch Dashboards is not supported on this platform.", "此平台暂不支持 OpenSearch Dashboards。"],
  dashboardsInstalling: ["Installing OpenSearch Dashboards…", "正在安装 OpenSearch Dashboards…"],
  dashboardsStarting: ["Starting OpenSearch Dashboards…", "正在启动 OpenSearch Dashboards…"],
  dashboardsReadyTimeout: ["Timed out while waiting for OpenSearch Dashboards to become ready.", "等待 OpenSearch Dashboards 就绪超时。"],
  dashboardsStopFailed: ["Could not stop OpenSearch Dashboards process {pid}: {error}", "无法停止 OpenSearch Dashboards 进程 {pid}：{error}"],
  dashboardsPartialStop: ["Shutdown was partial; confirmed stopped process IDs: {pids}. Errors: {error}", "停止部分失败；已确认停止的进程 ID：{pids}。错误：{error}"],
  dashboardsVersionInvalid: ["The running OpenSearch version could not be verified.", "无法验证正在运行的 OpenSearch 版本。"],
  dashboardsBackendPortInvalid: ["The OpenSearch backend port is invalid.", "OpenSearch 后端端口无效。"],
  dashboardsAuthUnsupported: ["Authenticated OpenSearch clusters are not supported by Dashboards yet.", "Dashboards 暂不支持需要身份验证的 OpenSearch 集群。"],
  dashboardsBackendUnavailable: ["The running OpenSearch backend could not be reached (HTTP {status}).", "无法连接正在运行的 OpenSearch 后端（HTTP {status}）。"],
  dashboardsBackendConnectFailed: ["OpenSearch did not become reachable at {url} within 60 seconds: {error}", "等待 OpenSearch 后端 {url} 就绪超过 60 秒：{error}"],
  dashboardsTlsUnsupported: ["TLS secured OpenSearch clusters are not supported by Dashboards yet.", "Dashboards 暂不支持启用 TLS 的 OpenSearch 集群。"],
  dashboardsArchiveInvalid: ["The downloaded OpenSearch Dashboards archive is invalid.", "下载的 OpenSearch Dashboards 压缩包无效。"],
  dashboardsHomebrewVersionUnavailable: ["Could not find the matching Homebrew Dashboards version {version}.", "找不到匹配的 Homebrew Dashboards 版本 {version}。"],
  dashboardsNodeVersionFailed: ["Node.js version check failed", "Node.js 版本检查失败"],
  dashboardsNodeMissing: ["Node.js is required to install OpenSearch Dashboards on this platform.", "此平台安装 OpenSearch Dashboards 需要 Node.js。"],
  dashboardsStartPidMissing: ["OpenSearch Dashboards started without a verifiable process ID.", "OpenSearch Dashboards 已启动，但无法验证其进程 ID。"],
  dashboardsOpenCancelled: ["OpenSearch Dashboards startup was cancelled.", "OpenSearch Dashboards 启动已取消。"],
  dashboardsStartTimeout: ["OpenSearch Dashboards did not become ready in time (PID {pid}): {detail}. Logs: {logs}", "OpenSearch Dashboards 未能及时就绪（PID {pid}）：{detail}。日志：{logs}"],
  dashboardsCleanupFailed: ["Could not clean up OpenSearch Dashboards process {pid}: {error}", "无法清理 OpenSearch Dashboards 进程 {pid}：{error}"],
  dashboardsInstanceInvalid: ["The OpenSearch Dashboards instance could not be verified.", "无法验证 OpenSearch Dashboards 实例。"],
  dashboardsStopPartial: ["Shutdown was partial; confirmed stopped process IDs: {pids}. Errors: {errors}", "停止部分失败；已确认停止的进程 ID：{pids}。错误：{errors}"],
  tlsKeyFormat: ["Select an RSA CA certificate and its matching unencrypted private key.", "请选择 RSA CA 证书及配对的未加密私钥。"],
  tlsHostname: ["The host name cannot be used in a DNS certificate.", "当前主机名不能用于 DNS 证书。"],
  dashboardsRuntime: ["Use the bundled Node.js or Homebrew Node.js 22.", "请使用自带的 Node.js 或 Homebrew 的 Node.js 22。"],
  dashboardsConfig: ["Invalid Dashboards configuration.", "Dashboards 配置无效。"],
  dashboardsPortUnavailable: ["All Dashboards loopback ports from 5601 to 5680 are in use.", "Dashboards 回环端口 5601 至 5680 均已被占用。"],
} as const
registerMessages("opensearch", messages)
export const tr = (key: keyof typeof messages) => t("opensearch." + key)

// Keep unrecognized diagnostic details intact. Only substitute fields from
// the corresponding backend error when its format matches the operation.
export function operationError(error: unknown, fallback: "dashboardsOpenFailed" | "tlsFailed", version?: string) {
  if (!(error instanceof Error)) return tr(fallback)
  const detail = error.message || tr(fallback)
  if (!("code" in error)) return detail
  switch (error.code) {
    case "dashboardsBackendUnavailable": {
      const status = /^OpenSearch returned HTTP (\d{3})\b/.exec(detail)?.[1]
      return status ? t("opensearch.dashboardsBackendUnavailable", { status }) : detail
    }
    case "dashboardsVersionMismatch": {
      const fields = /^Dashboards version (.*) does not match OpenSearch version (.+)\.$/.exec(detail)
      return fields ? t("opensearch.dashboardsVersionMismatch", { actual: fields[1]!, expected: fields[2]! }) : detail
    }
    case "dashboardsAuthUnsupported":
    case "dashboardsTlsUnsupported":
    case "dashboardsBackendPortInvalid":
    case "dashboardsDevModeOnly":
    case "dashboardsConfig":
    case "dashboardsPortUnavailable":
    case "dashboardsVersionInvalid":
    case "dashboardsInstanceInvalid":
    case "dashboardsNodeVersionFailed":
    case "dashboardsOpenCancelled":
    case "dashboardsReadyTimeout":
    case "tlsFlatConfigRequired":
    case "tlsCAMissing":
    case "tlsHostname":
      return tr(error.code)
    case "dashboardsNodeMissing": return tr(error.code) + " " + tr("dashboardsRuntime")
    case "dashboardsHomebrewVersionUnavailable":
      return version ? t("opensearch.dashboardsHomebrewVersionUnavailable", { version }) : detail
    case "tlsCAInvalid": return tr(error.code) + " " + tr("tlsKeyFormat")
    case "tlsCustomConfig":
    case "tlsIdentityInvalid":
      return tr(error.code) + " " + detail
    default: return detail
  }
}
