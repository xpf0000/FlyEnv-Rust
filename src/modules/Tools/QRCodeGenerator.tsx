import { Image, Scroll, signal, Text, untracked, View, type JSX } from "nsh"
import { Button, Input, Select } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import icon from "../../../assets/icons/tools/qr-code-generator.svg"
import { backendError } from "../../bridge"
import { button, ColorPicker, font } from "../../components/UI"
import { fail } from "../../core/Notification"
import { queryTool, type ToolClient } from "./Client"
import { toolText as tr } from "./lang"
import type { QrInput, QrLevel } from "./Wire"

const levels: QrLevel[] = ["low", "medium", "quartile", "high"]
const items = levels.map(value => ({ value, title: value }))
const black = "#000000ff"
const white = "#ffffffff"

function Field(p: { label: string; children: JSX.Element }) {
  return <View class="mb-[18px] h-8 flex-row items-center">
    <Text class={font + " w-[140px] shrink-0 pr-3 text-right"}>{p.label}</Text>
    {p.children}
  </View>
}

export function createQrControls(client: ToolClient, text: () => string, level: () => QrLevel,
  title: () => string, save: (input: QrInput) => Promise<void> = input => FlyEnv.saveToolQr(JSON.stringify(input))) {
  const foreground = signal(black)
  const background = signal(white)
  const requested = signal<QrInput | undefined>(undefined)
  const preview = signal<{ input: QrInput; src: string } | undefined>(undefined)
  const invalid = signal(false)
  const saving = signal(false)

  queryTool(() => {
    const input = { text: text(), foreground: foreground() || black,
      background: background() || white, level: level() }
    // Keep the last image during palette changes, never across credentials or levels.
    const previous = untracked(() => preview()?.input)
    if (previous?.text !== input.text || previous.level !== input.level) preview.set(undefined)
    requested.set(input)
    invalid.set(false)
    return async () => input.text ? { input, src: await client.specific("generateQr", input) } : undefined
  }, (result, error) => {
    preview.set(result)
    invalid.set(!!error)
  })

  const current = () => preview()?.input === requested() ? preview() : undefined

  async function download() {
    const snapshot = current()
    if (!snapshot || saving()) return
    saving.set(true)
    try {
      await save(snapshot.input)
    } catch (error) {
      fail(backendError(error))
    } finally {
      saving.set(false)
    }
  }

  function Colors() {
    return <View class="shrink-0">
      <Field label="Foreground Color:">
        <ColorPicker testID="qr-foreground" label="Foreground Color:" value={foreground()} alpha
          onActiveChange={value => foreground.set(value)} onChange={value => foreground.set(value)}
          onClear={() => foreground.set("")} />
      </Field>
      <Field label="Background Color:">
        <ColorPicker testID="qr-background" label="Background Color:" value={background()} alpha
          onActiveChange={value => background.set(value)} onChange={value => background.set(value)}
          onClear={() => background.set("")} />
      </Field>
    </View>
  }

  function Result() {
    return (
      <View class="items-center gap-3">
        <View class="size-48 items-center justify-center">
          <If when={!!preview()}>
            <Image testID="qr-preview" accessibilityLabel={title()} src={preview()?.src ?? ""}
              class="size-48" fadeDuration={0} />
          </If>
          <If when={invalid()}><Text testID="qr-error" class="text-center text-sm text-destructive">{tr("qrInvalid")}</Text></If>
        </View>
        <Button testID="qr-save" disabled={!current() || saving()} onPress={() => void download()}
          class={button + " h-8 w-40 rounded border border-input bg-card"}>
          <Text class={font}>Download QR Code</Text>
        </Button>
      </View>
    )
  }

  return { Colors, Result, visible: () => !!requested()?.text }
}

export function createQrTool(client: ToolClient, save?: (input: QrInput) => Promise<void>) {
  function Page() {
    const text = signal("https://flyenv.com")
    const level = signal<QrLevel>("medium")
    const { Colors, Result } = createQrControls(client, () => text().trim(), level, () => tr("qrTitle"), save)
    return <Scroll testID="qr-scroll" class="min-h-0 flex-1">
      <View testID="qr-card" class="shrink-0 rounded border border-border bg-card p-5 shadow-sm">
        <Field label="Data / Text:">
          <Input testID="qr-text" accessibilityLabel="Data / Text:" placeholder="Your link or text..."
            class="h-8 min-w-0 flex-1 rounded border border-input bg-card px-3 text-sm text-foreground focus:border-primary"
            autoCapitalize="none" autoCorrect={false} value={text()} onChange={({ value }) => text.set(value)} />
        </Field>
        <Colors />
        <Field label="Error Resistance:">
          <Select testID="qr-level" accessibilityLabel="Error Resistance:" items={items} value={level()}
            onChange={({ value }) => {
              const selected = levels.find(item => item === value)
              if (selected) level.set(selected)
            }}
            class="min-w-0 flex-1 focus-visible:outline"
            popupClass="rounded border border-input bg-dialog py-1 shadow-md"
            itemClass="h-[34px] justify-center px-3 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
            trigger={<View class="h-8 flex-row items-center justify-between rounded border border-input bg-card px-3">
              <Text class={font}>{level()}</Text>
              <View class="mb-1 size-[7px] rotate-45 border-b border-r border-muted-foreground" />
            </View>} />
        </Field>
        <Result />
      </View>
    </Scroll>
  }

  return { id: "qr-code-generator", category: "images", icon, label: () => tr("qrTitle"), page: () => <Page /> }
}
