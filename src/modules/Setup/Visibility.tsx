import { computed, Scroll, signal, Text, View, windowSize } from "nsh"
import { Action, faint, font, Glyph, panel, Tip, Toggle } from "../../components/UI/index"
import type { AppModules } from "../../core/AppModules"
import { locale, t } from "../../lang/index"
import { groups } from "../../navigation"
import { descriptions } from "./lang"

export function Visibility(p: { modules: AppModules }) {
  const store = p.modules.visibility
  if (!store) return <View />
  const width = signal(0)
  const columns = () => windowSize().width >= 1536 ? 4 : width() >= 630 ? 3 : width() >= 402 ? 2 : 1
  const cardWidth = () => Math.max(1, Math.floor((width() - 16 * (columns() - 1)) / columns()))
  const categories = computed(() => {
    const all = p.modules.all().filter(item => item.moduleType !== "settings")
    const known = groups.map(group => group.id)
    const custom = new Set(all.map(item => item.moduleType || "other").filter(id => !known.includes(id)))
    return [...known.slice(0, 2), ...custom, ...known.slice(2)].map(id => {
      const label = groups.find(group => group.id === id)
      const items = all.filter(item => (item.moduleType || "other") === id)
        .sort((a, b) => a.typeFlag.toLowerCase().localeCompare(b.typeFlag.toLowerCase(), "en"))
      return { id, label: label ? label[locale() === "zh-CN" ? "zh" : "en"] : id, items }
    }).filter(group => group.items.length)
  })
  return (
    <View class={panel}>
      <If when={!!store.error()}>
        <View class="flex-row items-center gap-2 px-4 py-2">
          <Text class={font + " flex-1"}>{store.error()}</Text>
          <If when={store.state() === "failed"}>
            <Action label={t("retry")} id="visibility-reload" onPress={() => void store.load()} />
          </If>
        </View>
      </If>
      <If when={store.state() === "loading"}><Text class={faint + " p-4"}>{t("loading")}</Text></If>
      <If when={store.state() === "ready"}>
        <Scroll class="flex-1">
          <View class="p-5 gap-7" onLayout={({ bounds }) => width.set(Math.max(0, bounds.size.width - 40))}>
            <Each of={categories()} key={group => group.id}>
              {group => (
                <View class="gap-3">
                  <View class="flex-row items-center justify-between px-1 pb-3 border-b border-border">
                    <Text class={font}>{group().label}</Text>
                    <Toggle preference id={"visibility-group-" + group().id} label={group().label}
                      checked={group().items.some(item => p.modules.isVisible(item.typeFlag))}
                      disabled={group().items.some(item => store.pending().includes(item.typeFlag))}
                      onChange={() => void store.set(group().items, !group().items.some(item => p.modules.isVisible(item.typeFlag)))} />
                  </View>
                  <View class="flex-row flex-wrap gap-4">
                    <Each of={group().items} key={item => item.typeFlag}>
                      {item => (
                        <View class="min-w-0 flex-row items-center justify-center rounded-md bg-muted px-3 py-5"
                          style={{ width: cardWidth() }}>
                          <View class="min-w-0 shrink w-[130px] flex-row items-center gap-1">
                            <Text class={font + " min-w-0 shrink"} style={{ numberOfLines: 1 }}>
                              {item().label[locale() === "zh-CN" ? "zh" : "en"]}
                            </Text>
                            <If when={descriptions.includes(item().typeFlag)}>
                              <View focusable accessibilityLabel={t("setup." + item().typeFlag)} tooltip={<Tip text={t("setup." + item().typeFlag)} />}>
                                <Glyph name="Question" size={14} />
                              </View>
                            </If>
                          </View>
                          <Toggle preference id={"visible-" + item().typeFlag}
                            label={item().label[locale() === "zh-CN" ? "zh" : "en"]}
                            checked={p.modules.isVisible(item().typeFlag)}
                            disabled={store.pending().includes(item().typeFlag)}
                            onChange={() => void store.set([item()], !p.modules.isVisible(item().typeFlag))} />
                        </View>
                      )}
                    </Each>
                  </View>
                </View>
              )}
            </Each>
          </View>
        </Scroll>
      </If>
    </View>
  )
}
