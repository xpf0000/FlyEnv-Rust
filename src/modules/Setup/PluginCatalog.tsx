import { Text, View } from "nsh"
import type { PluginItem } from "../../bridge"
import { faint, font, outline, row } from "../../components/UI"
import { registerMessages, t } from "../../lang"

const tr = (key: string) => t("plugins." + key)
const eligibility = {
  metadataVerified: ["Install record verified", "已核对安装记录"],
  executable: ["Native adapter enabled", "原生适配器已启用"],
  capabilitiesUnverified: ["Runtime capabilities unverified", "运行能力待验证"],
  notInstalled: ["No active install record", "无有效安装记录"],
  inactiveVersion: ["Another version is registered", "安装记录指向其他版本"],
  installIdentityUnavailable: ["Install identity unavailable", "无法读取安装身份"],
  installRecordMismatch: ["Install record does not match", "安装记录不匹配"],
  legacyLicenseMigrationRequired: ["Legacy install record requires migration", "旧版安装记录待迁移"],
  unsupportedPlatform: ["Unsupported platform", "不支持的平台"],
  unsupportedArchitecture: ["Unsupported architecture", "不支持的架构"],
  reservedModule: ["Module name reserved by FlyEnv", "模块名已被 FlyEnv 保留"],
  identityConflict: ["Conflicting plugin identity", "插件身份冲突"],
} satisfies Record<string, [string, string]>
registerMessages("plugins", {
  ...eligibility,
  local: ["Local Plugins", "本地插件"],
  noLocal: ["No local plugins found", "未发现本地插件"],
  enabledPreference: ["Enabled in saved settings", "已保存为启用"],
  disabledPreference: ["Disabled in saved settings", "已保存为停用"],
  notRunning: ["Execution unavailable", "暂不可运行"],
  unverified: ["Install status unverified", "安装状态待验证"],
  issues: ["Local Plugin Issues", "本地插件问题"],
})

export function Item(p: { item: PluginItem }) {
  return (
    <View class={outline + " gap-2 p-4"}>
      <View class={row + " flex-wrap gap-2"}>
        <Text class="max-w-full text-base font-semibold text-foreground">{p.item.name}</Text>
        <Text class="rounded bg-accent px-1.5 py-0.5 text-xs text-accent-foreground">{p.item.version}</Text>
      </View>
      <Text class={faint}>{p.item.relativePath}</Text>
      <View class={row + " flex-wrap gap-2"}>
        <Text class={font}>{tr(p.item.executable ? "executable" : Object.hasOwn(eligibility, p.item.eligibility) ? p.item.eligibility : "unverified")}</Text>
        <If when={p.item.enabledPreference !== null}>
          <Text class={faint}>{tr(p.item.enabledPreference ? "enabledPreference" : "disabledPreference")}</Text>
        </If>
        <If when={!p.item.executable}><Text class={faint}>{tr("notRunning")}</Text></If>
      </View>
    </View>
  )
}
