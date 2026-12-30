import { cleanup, computed, Image, Scroll, signal, Text, View } from "nsh"
import { Button, Input } from "nsh/base"
import { Glyph } from "../../../components/UI"
import Clear from "../../../../assets/icons/element-plus/CircleCloseFilled.svg"
import { t } from "../../../lang"
import { portSuggestions, type PortController } from "./Controller"

const placeholder = "Please Input Port"

export function Search(p: { owner: PortController; editing(value: boolean): void }) {
  const state = p.owner
  const draft = signal(state.last())
  const open = signal(false)
  const hover = signal(false)
  const highlighted = signal(-1)
  const matches = computed(() => portSuggestions(state.history(), draft()))
  let blurred: ReturnType<typeof setTimeout> | undefined
  let changed = false
  state.init()
  cleanup(() => clearTimeout(blurred))
  function search(value: string) {
    clearTimeout(blurred)
    open.set(false)
    highlighted.set(-1)
    changed = false
    p.editing(false)
    draft.set(value)
    void state.search(value)
  }
  function change(value: string) {
    changed = true
    p.editing(value !== state.last())
    highlighted.set(-1)
    draft.set(value)
    open.set(true)
  }
  function blur() {
    // Let the suggestion or clear button handle the same click first.
    clearTimeout(blurred)
    blurred = setTimeout(() => {
      open.set(false)
      if (changed) search(draft())
    }, 150)
  }
  const move = (step: number) => {
    if (!matches().length) return
    open.set(true)
    highlighted.set(Math.max(-1, Math.min(matches().length - 1, highlighted() + step)))
  }
  return <View testID="port-autocomplete" class="relative z-20 h-8 shrink-0 flex-row">
    <View class="relative min-w-0 flex-1" onMouseEnter={() => hover.set(true)} onMouseLeave={() => hover.set(false)}>
      <Input testID="port-input" accessibilityLabel={placeholder} placeholder={placeholder}
        value={draft()} autoCorrect={false} submitBehavior="submit"
        class="h-8 pl-[11px] pr-8 border border-form-border rounded-l bg-card text-sm text-dialog-foreground focus:border-primary"
        onChange={({ value }) => change(value)} onBlur={blur}
        onFocus={() => { clearTimeout(blurred); open.set(true) }}
        captureKeys={["Escape", "ArrowUp", "ArrowDown"]}
        onKeyDown={({ key }) => {
          if (key === "Escape") { open.set(false); highlighted.set(-1) }
          else if (key === "ArrowDown") move(1)
          else if (key === "ArrowUp") move(-1)
        }}
        onSubmit={() => search((open() ? matches()[highlighted()] : undefined) ?? draft())} />
      <If when={!!draft() && (open() || hover())}>
        <Button testID="port-clear" accessibilityLabel={t("clear")} class="absolute top-0 right-0 size-8 items-center justify-center"
          onPress={() => search("")}>
          <Image src={Clear} class="size-3.5 tint-disabled" />
        </Button>
      </If>
    </View>
    <Button testID="port-search" accessibilityLabel={t("search")} busy={state.querying()}
      disabled={!draft() || state.querying()} onPress={() => search(draft())}
      class="-ml-px w-[46px] h-8 items-center justify-center rounded-r border border-form-border bg-muted dark:bg-[#262727] disabled:opacity-60">
      <Glyph size={14} name={state.querying() ? "Loading" : "Search"} spinning={state.querying()} />
    </Button>
    <If when={open() && matches().length > 0}>
      <View testID="port-history" class="absolute top-[44px] left-0 -right-0.5 bg-helper-popover border border-helper-popover-border rounded shadow-lg py-2.5">
        <View class="absolute -top-[5px] left-1/2 size-2.5 rotate-45 bg-helper-popover border-l border-t border-helper-popover-border" />
        <Scroll style={{ maxHeight: 280 }}>
          <Each of={matches()} key={value => value}>
            {(entry, index) => <Button testID={"port-history-" + index()} accessibilityLabel={entry()}
              class={"h-[34px] justify-center px-5 hover:bg-muted " + (highlighted() === index() ? "bg-muted" : "")}
              onPress={() => search(entry())}>
              <Text class="text-sm text-dialog-foreground">{entry()}</Text>
            </Button>}
          </Each>
        </Scroll>
      </View>
    </If>
  </View>
}
