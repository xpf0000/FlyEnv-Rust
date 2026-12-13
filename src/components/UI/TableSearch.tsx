import { Image, View } from "nsh"
import { Button, Input } from "nsh/base"
import { button } from "./styles"
import { icon } from "./icons"
import { t } from "../../lang"

// An overlaid clear button cannot receive clicks over the macOS text field.
export function TableSearch(p: {
  prefix: string
  compact?: boolean
  height?: number
  disabled?: boolean
  value: string
  change(value: string): void
}) {
  return <View testID={p.prefix + "search-box"} style={p.height ? { height: p.height } : undefined}
    class={"group flex-row items-center rounded border border-input pr-1 focus-within:border-primary " +
      (p.compact ? "w-[188px] h-[26px] shrink min-w-0" : "w-[200px] h-8")}>
    <Input testID={p.prefix + "search"} value={p.value} disabled={p.disabled}
      accessibilityLabel={t("search")} placeholder={t("search")}
      class="flex-1 h-full pl-[9px] text-sm text-foreground placeholder:text-disabled"
      onChange={({ value }) => p.change(value)} autoCorrect={false} autoCapitalize="none" />
    <If when={!!p.value}>
      <Button testID={p.prefix + "clear"} disabled={p.disabled}
        class={button + " size-5 opacity-0 group-hover:opacity-100 focus-visible:opacity-100"}
        accessibilityLabel={t("clear")} onPress={() => p.change("")}>
        <Image src={icon("close")} class="size-3 tint-muted-foreground" />
      </Button>
    </If>
  </View>
}
