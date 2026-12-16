import { Image, reduceMotion, Text, View } from "nsh"
import { Button } from "nsh/base"
import { button, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { t } from "../../lang"
import { label } from "./lang"
import type { HermesState } from "./State"

export const link = "group items-center justify-center rounded active:opacity-70 focus-visible:outline disabled:opacity-40"
export const primary = button + " h-8 px-[15px] rounded border border-primary bg-primary hover:bg-primary-hover"
export const secondary = button + " h-8 px-[15px] rounded border border-form-border bg-card"
export const header = "shrink-0 flex-row items-center justify-between px-3 py-3.5 border-b border-border"
export function Refresh(p: { id: string; busy: boolean; disabled?: boolean; refresh(): void }) {
  return <Button testID={p.id} accessibilityLabel={t("refresh")} tooltip={<Tip text={t("refresh")} />}
    class={link + " size-[30px]"} disabled={p.disabled || p.busy} onPress={p.refresh}>
    <Image src={icon("icon_refresh")} class={"size-6 tint-dialog-foreground group-hover:tint-primary" +
      (p.busy && !reduceMotion() ? " animate-spin" : "")} />
  </Button>
}
export function Task(p: { state: HermesState }) {
  const task = p.state.task
  return <View class="flex-1 min-h-0">
    <View class="flex-1 min-h-0 overflow-hidden p-5">{task.terminal()}</View>
    <View class="shrink-0 flex-row py-[18px] px-5 border-t border-border">
      <If when={task.finished()} else={<Button testID="hermes-cancel" class={secondary} onPress={task.cancel}>
        <Text class="text-sm text-dialog-foreground">{label("base.cancel")}</Text>
      </Button>}>
        <Button testID="hermes-confirm" class={primary} onPress={task.confirm}>
          <Text class="text-sm text-primary-foreground">{label("base.confirm")}</Text>
        </Button>
      </If>
    </View>
  </View>
}
