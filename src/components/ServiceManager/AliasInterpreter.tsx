import { signal, Text, View, windowSize } from "nsh"
import { Combobox } from "nsh/base"
import { registerMessages, t } from "../../lang"

registerMessages("aliasInterpreter", {
  placeholder: ["Select", "请选择"],
  empty: ["No matching data", "无匹配数据"],
})

// The saved executable and the scanned installation can have different bins.
export type AliasBinding = { bin: string; version: string }
export type AliasInterpreters = {
  title: () => string
  column?: () => string
  system: () => string
  versionLabel: (version: string) => string
  options: () => { bin: string; version: string; command: string }[]
  reveal: (aliasId: string) => Promise<void>
}

export function AliasInterpreter(p: {
  provider: AliasInterpreters
  binding: AliasBinding | null
  disabled: boolean
  change: (binding: AliasBinding | null) => void
}) {
  const open = signal(false)
  const choices = () => {
    const seen = new Set<string>()
    const items = [{ value: "system", title: p.provider.system() }]
    for (const { command, version } of p.provider.options()) {
      if (seen.has(command)) continue
      seen.add(command)
      items.push({ value: command, title: version + "-" + command })
    }
    return items
  }
  const choose = (value?: string) => {
    if (p.disabled) return
    if (value === "system") p.change(null)
    else {
      const row = p.provider.options().find(item => item.command === value)
      if (row) p.change({ bin: row.command, version: row.version })
    }
  }
  return (
    <View class="h-8 mb-5 flex-row items-center justify-between gap-3">
      <Text class="text-sm text-foreground">{p.provider.title()}</Text>
      <Combobox testID="alias-interpreter" inputTestID="alias-interpreter-filter"
        accessibilityLabel={p.provider.title()} disabled={p.disabled}
        items={choices()} value={p.binding ? [p.binding.bin] : []}
        placeholder={p.binding ? p.binding.version + "-" + p.binding.bin : t("aliasInterpreter.placeholder")}
        onChange={({ value }) => choose(value[0])} onOpenChange={event => open.set(event.open)}
        class="h-8 w-64 shrink min-w-0 flex-row items-center gap-2 rounded border border-border bg-card px-3 hover:border-primary focus-within:border-primary disabled:opacity-60"
        inputClass="flex-1 min-w-0 text-sm text-foreground placeholder:text-disabled"
        triggerButton={
          <View class="size-3.5 items-center justify-center" accessibilityLabel={p.provider.title()}>
            <View class={"size-2 rotate-45 border-disabled " +
              (open() ? "mt-1 border-t border-l" : "mb-1 border-b border-r")} />
          </View>
        }
        offset={-8} margin={8} popupClass="rounded border border-border bg-popover py-[6px] shadow-md"
        popupStyle={{ width: Math.min(windowSize().width - 32, choices().reduce((width, row) =>
          Math.max(width, 44 + row.title.length * 7.5), 256)) }}
        listClass="max-h-[274px]"
        itemClass="h-[34px] justify-center px-5 focus:bg-accent"
        renderItem={item => (
          <Text style={{ numberOfLines: 1, textOverflow: "ellipsis" }}
            class={"text-sm " + (item.value === (p.binding?.bin ?? "system")
            ? "font-semibold text-primary" : "text-foreground")}>{item.title}</Text>
        )}
        empty={<Text class="p-3 text-center text-sm text-muted-foreground">{t("aliasInterpreter.empty")}</Text>}
      />
    </View>
  )
}
