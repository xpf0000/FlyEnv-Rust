import { Text, View } from "nsh"
import { t } from "../../../lang"

// Element Plus el-card and FlyEnv's el-table .cell (14px × 2.3, 8px vertical padding).
export const card = "rounded border border-border/60 bg-card shadow-md"
export const header = "h-[61px] flex-row items-center gap-4 border-b border-border/60 px-5"
export const headText = "px-3 text-sm font-semibold text-muted-foreground"
export const rowClass = "h-[49.2px] flex-row items-center border-b border-border/60"
export const bodyText = "text-sm text-dialog-foreground"
export const linkText = bodyText + " group-hover:text-[#fdab1f]"
export function NoData() {
  return <View class="h-[60px] items-center justify-center border-b border-border/60">
    <Text class="text-sm text-muted-foreground">{t("empty")}</Text>
  </View>
}
