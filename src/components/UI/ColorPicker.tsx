import { Image, signal, Text, View } from "nsh"
import { Button, ColorArea, ColorField, ColorPicker as Picker, ColorSlider, Popover } from "nsh/base"
import { locale } from "../../lang"
import close from "../../../assets/icons/element-plus/Close.svg"
import arrow from "../../../assets/icons/element-plus/ArrowDown.svg"

export function ColorPicker(p: {
  value: string
  label: string
  testID?: string
  alpha?: boolean
  disabled?: boolean
  onActiveChange?(value: string): void
  onChange(value: string): void
  onClear(): void
}) {
  const open = signal(false)
  const draft = signal(p.value)
  const format = () => (p.alpha && !p.onActiveChange ? "rgb" : "hex")
  return (
    <Popover
      open={open()}
      placement="bottom"
      align="center"
      margin={8}
      offset={0}
      onOpenChange={(e) => {
        if (e.open) draft.set(p.value || "#000000")
        open.set(e.open)
      }}
      trigger={
        <Button
          testID={p.testID}
          disabled={p.disabled}
          accessibilityLabel={p.label}
          class="size-8 items-center justify-center rounded border border-input hover:border-primary disabled:opacity-50"
        >
          <View
            class="size-[22px] items-center justify-center rounded-sm border border-input"
            style={{ backgroundColor: open() ? draft() : p.value || "transparent" }}
          >
            <Image
              src={open() || p.value ? arrow : close}
              class={open() || p.value ? "size-3 tint-white" : "size-3 tint-muted-foreground"}
            />
          </View>
        </Button>
      }
    >
      <Picker
        value={draft()}
        format={format()}
        onChange={(e) => {
          const value = p.alpha ? e.formatted : e.formatted.slice(0, 7)
          draft.set(value)
          p.onActiveChange?.(value)
        }}
        class="w-[326px] rounded border border-border bg-card p-3 shadow-lg"
      >
        <View class="h-[180px] flex-row gap-2">
          <ColorArea
            testID="picker-area"
            accessibilityLabel={p.label}
            class="h-full w-[280px]"
            panelClass="h-full w-full"
            thumbClass="size-2 rounded-full border border-white shadow"
          />
          <ColorSlider
            channel="hue"
            axis="vertical"
            accessibilityLabel={locale() === "zh-CN" ? "色相" : "Hue"}
            class="h-full w-3"
            trackClass="h-full w-3"
            thumbClass="h-1 w-3 rounded-sm bg-white shadow"
          />
        </View>
        <If when={p.alpha}>
          <ColorSlider
            testID="picker-alpha"
            channel="alpha"
            checkerboardColor="#cfcaca"
            checkerboardSize={6}
            accessibilityLabel={locale() === "zh-CN" ? "透明度" : "Opacity"}
            class="mt-1.5 h-3 w-[280px]"
            trackClass="h-3 w-full"
            thumbClass="h-3 w-1 rounded-sm bg-white shadow"
          />
        </If>
        <View class="mt-3 flex-row items-center gap-3">
          <ColorField
            testID="picker-input"
            format={format()}
            accessibilityLabel={p.label}
            class="h-6 w-40 rounded border border-input px-1.5 text-xs text-foreground focus:border-primary"
          />
          <View class="flex-1" />
          <Button
            testID="picker-clear"
            class="h-6 justify-center px-2"
            onPress={() => {
              p.onClear()
              open.set(false)
            }}
          >
            <Text class="text-xs text-foreground">{locale() === "zh-CN" ? "清空" : "Clear"}</Text>
          </Button>
          <Button
            testID="picker-ok"
            class="h-6 justify-center rounded border border-input px-2 hover:bg-accent"
            onPress={() => {
              p.onChange(draft())
              open.set(false)
            }}
          >
            <Text class="text-xs text-foreground">{locale() === "zh-CN" ? "确定" : "OK"}</Text>
          </Button>
        </View>
      </Picker>
    </Popover>
  )
}
