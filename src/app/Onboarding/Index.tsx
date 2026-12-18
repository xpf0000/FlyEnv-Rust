import { computed, Image, platform, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Dialog, Toggle } from "nsh/base"
import type { AppModules } from "../../core/AppModules"
import { Action } from "../../components/UI/index"
import { locale, registerMessages, t } from "../../lang/index"
import { presetModuleLabels, presets, presetVisibility, type Preset } from "./Presets"
import { LegacyPreferences } from "../../components/Settings/LegacyPreferences"
import php from "../../../assets/icons/onboarding/php.svg"
import node from "../../../assets/icons/onboarding/nodejs.svg"
import java from "../../../assets/icons/onboarding/java.svg"
import python from "../../../assets/icons/onboarding/python.svg"
import go from "../../../assets/icons/onboarding/golang.svg"
import dotnet from "../../../assets/icons/onboarding/dotnet.svg"
import ruby from "../../../assets/icons/onboarding/ruby.svg"
import rust from "../../../assets/icons/rust.svg"

const icons = { php, node, java, python, go, dotnet, ruby, rust }
registerMessages("onboarding", {
  title: ["Choose your technology stacks", "选择你常用的技术栈"],
  description: [
    "FlyEnv will show only the related modules. You can change this later in Settings → Modules.",
    "FlyEnv 将只显示相关模块，之后可随时在“设置 → 模块”中调整。",
  ],
  count: ["{count} modules will be shown", "将显示 {count} 个模块"],
  apply: ["Apply and start", "应用并开始使用"],
  all: ["Show all modules", "显示全部模块"],
  customize: ["Customize modules", "自定义模块"],
  failed: ["Could not save your module selection. Please try again.", "无法保存模块选择，请重试。"],
})

export function Onboarding(p: { modules: AppModules }) {
  const store = p.modules.visibility!
  const selected = signal<Preset[]>(["php"])
  const supported = computed(() => p.modules.all().filter((item) => item.moduleType !== "settings"))
  const labels = computed(
    () => new Map(supported().map((item) => [item.typeFlag, item.label[locale() === "zh-CN" ? "zh" : "en"]])),
  )
  const moduleNames = (ids: readonly string[]) =>
    ids
      .filter((id) => labels().has(id))
      .map((id) => presetModuleLabels[id] ?? labels().get(id))
      .join(", ")
  const choices = computed(() => presetVisibility(supported(), selected()))
  const width = () => Math.max(1, Math.min(780, windowSize().width - 32))
  const narrow = () => windowSize().width < 640
  const cardWidth = () => Math.floor(narrow() ? width() - 32 : (width() - 44) / 2)
  const toggle = (id: Preset) => {
    if (store.saving()) return
    selected.update((items) => (items.includes(id) ? items.filter((value) => value !== id) : [...items, id]))
  }

  return (
    <View class="flex-1 bg-background">
      <Dialog
        open
        testID="onboarding"
        backdropTestID="onboarding-backdrop"
        accessibilityLabel={t("onboarding.title")}
        accessibilityDescription={t("onboarding.description")}
        closeOnEscape={false}
        closeOnBackdropPress={false}
        closeOnSwipe={false}
        animation="fade"
        backdropClass="bg-overlay"
        class="mx-auto mb-auto rounded-lg bg-onboarding-panel p-4"
        style={{ marginTop: Math.floor(windowSize().height * 0.15), width: width(), height: Math.min(600, Math.floor(windowSize().height * 0.75)) }}
      >
        <View class="flex-1 min-h-0 gap-3">
          <View class="gap-2">
            <Text class="text-xl font-semibold text-foreground">{t("onboarding.title")}</Text>
            <Text class="text-sm text-muted-foreground">{t("onboarding.description")}</Text>
          </View>
          <Scroll testID="onboarding-presets" class="flex-1 min-h-0">
            <View class="gap-3">
              <View class="flex-row flex-wrap gap-3">
                <Each of={presets}>
                  {(preset) => (
                    <Toggle
                      testID={"preset-" + preset().id}
                      accessibilityLabel={preset().label}
                      accessibilityDescription={moduleNames(preset().modules)}
                      pressed={selected().includes(preset().id)}
                      disabled={store.saving()}
                      onChange={() => toggle(preset().id)}
                      style={{ width: cardWidth(), minHeight: 91 }}
                      class={
                        "min-w-0 flex-row items-center gap-3 rounded-lg border px-4 py-3 focus-visible:outline disabled:opacity-70 " +
                        (selected().includes(preset().id)
                          ? "border-primary bg-onboarding-selected"
                          : "border-border bg-onboarding-card hover:bg-muted")
                      }
                    >
                      <Image
                        src={icons[preset().id]}
                        style={{ objectFit: "contain" }}
                        class={"monochrome" in preset() ? "size-9 tint-foreground" : "size-9"}
                      />
                      <View class="min-w-0 flex-1 gap-1">
                        <Text class="text-base font-semibold text-foreground">{preset().label}</Text>
                        <Text class="text-xs text-muted-foreground">{moduleNames(preset().modules)}</Text>
                      </View>
                    </Toggle>
                  )}
                </Each>
              </View>
              <Text
                testID="onboarding-count"
                accessibilityLiveRegion="polite"
                class="text-sm text-muted-foreground"
              >
                {t("onboarding.count", { count: choices().filter((item) => item.visible).length })}
              </Text>
            </View>
          </Scroll>
          <If when={!!store.error()}>
            <Text accessibilityLiveRegion="assertive" class="text-sm text-destructive">
              {t("onboarding.failed") + " " + store.error()}
            </Text>
          </If>
          <View class={narrow() ? "gap-2" : "flex-row items-center justify-between gap-3"}>
            <Button
              testID="onboarding-all"
              disabled={store.saving()}
              onPress={() => void store.complete(presetVisibility(supported(), "all"))}
              class="h-8 justify-center rounded px-2 focus-visible:outline"
            >
              <Text class="text-sm text-foreground">{t("onboarding.all")}</Text>
            </Button>
            <View class="flex-row flex-wrap justify-end gap-2">
              <If when={platform.os === "macos"}>
                <LegacyPreferences modules={p.modules} id="onboarding-legacy-preferences" disabled={store.saving()} />
              </If>
              <Action
                id="onboarding-customize"
                label={t("onboarding.customize")}
                disabled={store.saving()}
                onPress={() => void store.complete(undefined, () => p.modules.openSettings("module"))}
              />
              <Action
                id="onboarding-apply"
                label={t("onboarding.apply")}
                primary
                disabled={store.saving()}
                onPress={() => void store.complete(choices())}
              />
            </View>
          </View>
        </View>
      </Dialog>
    </View>
  )
}
