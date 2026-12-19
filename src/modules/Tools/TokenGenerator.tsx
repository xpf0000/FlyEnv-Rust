import { effect, Scroll, signal, Text, View } from "nsh"
import { Input, Slider } from "nsh/base"
import icon from "../../../assets/icons/tools/token-generator.svg"
import { Action, font, Toggle } from "../../components/UI"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { copyValue } from "./Client"
import { toolText as tr } from "./lang"

const alphabets = {
  uppercase: "ABCDEFGHIJKLMOPQRSTUVWXYZ",
  lowercase: "abcdefghijklmopqrstuvwxyz",
  numbers: "0123456789",
  symbols: ".,;:!?./-\"'#{([-|\\@)]=}*+",
}
type CharacterGroup = keyof typeof alphabets
type TokenOptions = Record<CharacterGroup, boolean>
type Option = { id: CharacterGroup; label: string }
const columns: readonly (readonly Option[])[] = [
  [{ id: "uppercase", label: "tokenUppercase" }, { id: "lowercase", label: "tokenLowercase" }],
  [{ id: "numbers", label: "tokenNumbers" }, { id: "symbols", label: "tokenSymbols" }],
]

export function generateToken(length: number, options: TokenOptions) {
  const alphabet = (Object.keys(alphabets) as CharacterGroup[])
    .filter(group => options[group]).map(group => alphabets[group]).join("")
  if (!alphabet) return ""

  // The original shuffles a repeated alphabet without replacement, then takes its first length characters.
  // Taking each position from the remaining pool gives the same distribution with length draws.
  const pool = alphabet.repeat(length).split("")
  for (let index = 0; index < length; index++) {
    const selected = index + crypto.randomInt(pool.length - index)
    ;[pool[index], pool[selected]] = [pool[selected], pool[index]]
  }
  return pool.slice(0, length).join("")
}

export function createTokenGeneratorTool() {
  const options = signal<TokenOptions>({ uppercase: true, lowercase: true, numbers: true, symbols: false })
  const length = signal(64)

  function Page() {
    const token = signal("")
    const contentHeight = signal(31)
    const refresh = () => {
      const size = length()
      const groups = options()
      try {
        token.set(generateToken(size, groups))
      } catch (error) {
        token.set("")
        fail(error)
      }
    }
    effect(refresh)

    return <Scroll testID="token-generator-scroll" class="min-h-0 flex-1">
      <View class="min-w-0 rounded border border-border bg-card p-5">
        <View class="flex-row justify-center">
          <Each of={columns} key={column => column[0].id}>
            {column => <View>
              <Each of={column()} key={option => option.id}>
                {option => <View class="mb-[18px] h-8 flex-row items-center">
                  <Text class={font + " w-[140px] shrink-0 pr-3 text-right"}>{tr(option().label)}</Text>
                  <Toggle id={"token-" + option().id} checked={options()[option().id]} label={tr(option().label)}
                    onChange={() => {
                      const id = option().id
                      const current = options()
                      options.set({ ...current, [id]: !current[id] })
                    }} preference />
                </View>}
              </Each>
            </View>}
          </Each>
        </View>
        <View class="mb-[18px] h-8 min-w-0 flex-row items-center gap-3">
          <Text class={font + " shrink-0"}>{`${tr("tokenLength")} (${length()})`}</Text>
          <Slider testID="token-length" accessibilityLabel={tr("tokenLength")} value={length()}
            min={1} max={512} step={1} class="min-w-0 flex-1"
            trackClass="h-8 justify-center" indicatorClass="h-1.5 rounded-full bg-border"
            rangeClass="rounded-full bg-primary"
            thumbClass="size-5 rounded-full border-2 border-primary bg-card hover:scale-110 focus-visible:ring-2 focus-visible:ring-ring"
            renderThumb={() => <View class="pointer-events-none absolute -top-8 self-center rounded bg-foreground px-2 py-1 opacity-0 group-hover:opacity-100 group-data-dragging:opacity-100 group-focus-visible:opacity-100">
              <Text class="text-xs text-background">{length()}</Text>
            </View>}
            onChange={({ value }) => { if (typeof value === "number") length.set(value) }} />
        </View>
        <Input testID="token-result" accessibilityLabel={tr("tokenPlaceholder")} value={token()}
          placeholder={tr("tokenPlaceholder")} multiline readonly
          class="w-full rounded border border-input bg-background px-[11px] py-[5px] text-sm leading-[21px] text-foreground focus:border-primary"
          style={{ height: contentHeight() }}
          onContentSizeChange={({ size }) => contentHeight.set(Math.max(31, Math.ceil(size.height) + 10))} />
        <View class="mt-5 flex-row justify-center gap-6">
          <Action id="token-copy" label={t("copy")} onPress={() => copyValue(token(), "success")} />
          <Action id="token-refresh" label={t("refresh")} onPress={refresh} />
        </View>
      </View>
    </Scroll>
  }

  return { id: "TokenGenerator", category: "crypto", icon, label: () => tr("tokenTitle"), page: () => <Page /> }
}
