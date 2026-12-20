import { effect, Image, platform, Scroll, signal, Text, View, type KeyEvent, type ViewRef } from "nsh"
import { Button } from "nsh/base"
import icon from "../../../assets/icons/tools/keycode-info.svg"
import copyIcon from "../../../assets/icons/element-plus/CopyDocument.svg"
import { button } from "../../components/UI"
import { t } from "../../lang"
import { copyValue } from "./Client"
import { toolText as tr } from "./lang"

// NSH exposes DOM code and key, but not Chromium's legacy virtual-key number.
const virtualKeys = new Map(Object.entries({
  Backspace: 8, Tab: 9, Clear: 12, Enter: 13, NumpadEnter: 13,
  ShiftLeft: 16, ShiftRight: 16, ControlLeft: 17, ControlRight: 17,
  AltLeft: 18, AltRight: 18, Pause: 19, CapsLock: 20, Escape: 27, Space: 32,
  PageUp: 33, PageDown: 34, End: 35, Home: 36, ArrowLeft: 37, ArrowUp: 38,
  ArrowRight: 39, ArrowDown: 40, PrintScreen: 44, Insert: 45, Delete: 46,
  MetaLeft: 91, MetaRight: 93, ContextMenu: 93,
  NumpadMultiply: 106, NumpadAdd: 107, NumpadComma: 108, NumpadSubtract: 109,
  NumpadDecimal: 110, NumpadDivide: 111, NumLock: 144, ScrollLock: 145,
  AudioVolumeMute: 173, AudioVolumeDown: 174, AudioVolumeUp: 175,
  Semicolon: 186, Equal: 187, NumpadEqual: 187, Comma: 188, Minus: 189,
  Period: 190, Slash: 191, Backquote: 192, BracketLeft: 219, Backslash: 220,
  IntlYen: 220, BracketRight: 221, Quote: 222, IntlBackslash: 226, IntlRo: 226,
}))

function legacyCode(code: string) {
  if (/^Key[A-Z]$/.test(code)) return code.charCodeAt(3)
  if (/^Digit[0-9]$/.test(code)) return code.charCodeAt(5)
  if (/^Numpad[0-9]$/.test(code)) return 96 + Number(code.slice(6))
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return 111 + Number(code.slice(1))
  return virtualKeys.get(code) ?? 0
}

export function keyFields({ key, code, modifiers: m }: KeyEvent, mac = platform.os === "macos") {
  // AppKit names the keypad Clear position NumLock. Chromium reports Clear / 12.
  if (mac && code === "NumLock") key = "Clear"
  let number = legacyCode(code)
  if (mac && code === "NumLock") number = 12
  if (mac && code === "IntlBackslash") number = 192
  if (mac && key === "Unidentified" && ["IntlRo", "IntlYen", "NumpadComma"].includes(code)) number = 0
  const side = /^(Shift|Alt|Control|Meta)(Left|Right)$/.test(code)
  const location = side ? (code.endsWith("Left") ? 1 : 2) : code.startsWith("Numpad") ? 3 : 0
  const modifiers = [m.platform && "Meta", m.shift && "Shift", m.control && "Ctrl", m.alt && "Alt"]
    .filter(Boolean).join(" + ")
  return { key, keycode: String(number), code, location: String(location), modifiers }
}

const rows = [
  ["key", "Key :", "Key name..."], ["keycode", "Keycode :", "Keycode..."],
  ["code", "Code :", "Code..."], ["location", "Location :", "Code..."],
  ["modifiers", "Modifiers :", "None"],
] as const

export function createKeycodeInfoTool() {
  let receive: ((event: KeyEvent) => void) | undefined
  function Page() {
    const fields = signal<ReturnType<typeof keyFields> | undefined>(undefined)
    let panel!: ViewRef
    let opened = false
    effect(() => {
      receive = event => fields.set(keyFields(event))
      return () => { receive = undefined }
    })
    return <View ref={panel} testID="keycode-panel" focusable accessibilityLabel={tr("keycodeInfo")}
      onLayout={() => { if (!opened) { opened = true; panel.focus() } }}
      class="min-h-0 min-w-0 flex-1 p-3 pb-0 focus-visible:ring-1 focus-visible:ring-ring">
      <Scroll testID="keycode-scroll" class="min-h-0 flex-1">
        <View testID="keycode-card" class="mb-5 shrink-0 rounded border border-border bg-card p-5 shadow-sm"
          onPress={() => panel.focus()}>
          <View class="py-12">
            <If when={!!fields()}>
              <Text testID="keycode-heading" class="mb-2 text-center text-3xl leading-9 text-foreground">{fields()?.key}</Text>
            </If>
            <Text class="text-center text-sm leading-[21px] text-foreground">{tr("keycodeHint")}</Text>
          </View>
        </View>
        <If when={!!fields()}>
          <Each of={rows} key={row => row[0]}>
            {row => {
              const value = () => fields()?.[row()[0]] ?? ""
              const id = "keycode-" + row()[0]
              return <View class="mb-1 h-8 shrink-0 flex-row items-center rounded border border-input bg-card">
                <View class="h-full w-24 justify-center border-r border-input bg-muted pl-[19px]">
                  <Text class="text-sm text-muted-foreground">{row()[1]}</Text>
                </View>
                {/* AppKit field editors do not bubble raw keys. Keep the value selectable without an editor. */}
                <View focusable selectable accessibilityLabel={row()[1] + " " + value()}
                  class="h-full min-w-0 flex-1 justify-center px-[10px] focus-visible:ring-1 focus-visible:ring-ring">
                  <Text testID={id} class={value() ? "text-sm text-foreground" : "text-sm text-muted-foreground"}>
                    {value() || row()[2]}
                  </Text>
                </View>
                <Button testID={id + "-copy"} accessibilityLabel={t("copy") + " " + row()[1]}
                  class={button + " mr-[10px] size-5 shrink-0"} onPress={() => copyValue(value(), "success")}>
                  <Image src={copyIcon} class="size-3.5 tint-foreground" />
                </Button>
              </View>
            }}
          </Each>
        </If>
      </Scroll>
    </View>
  }
  return { id: "keycode-info", category: "web", icon, label: () => tr("keycodeInfo"),
    page: () => <Page />, onKeyDown: (event: KeyEvent) => receive?.(event) }
}
