import { Image, Scroll, signal, Text, View } from "nsh"
import { Button, Input } from "nsh/base"
import ai from "../../assets/icons/ai.svg"
import arrow from "../../assets/icons/element-plus/ArrowRight.svg"
import { IconButton } from "./UI"
import { locale, t } from "../lang"

// The built-in FlyEnv conversation stays in memory across drawer closes.
interface Line { content: string; user?: boolean; codes?: boolean }
const lines = signal<Line[]>([])
const message = (key: string) => t("general.ai." + key)
const siteHelp = () => locale() === "zh-CN" ? "站点访问异常" : "Site Access Exceptions"
export function greet() {
  if (!lines().length) lines.set([{ content: message("imPipi") }])
}

export function Assistant(p: { close(): void }) {
  const draft = signal("")
  const suggesting = signal(false)
  function submit(value: string) {
    const input = value.trim()
    if (!input) return
    const codes = input === siteHelp()
    lines.update(previous => [...previous, { user: true, content: input },
      { content: message(codes ? "siteErrorCodes" : "taskCannotExecute"), codes }])
    draft.set("")
    suggesting.set(false)
  }
  return <View class="flex-1 min-h-0">
    <View class="flex-row items-center justify-between h-14 pl-3 pr-5 border-b border-border">
      <IconButton id="float-ai-close" label={t("close")} name="close" onPress={p.close} />
      <Button testID="float-ai-clear" onPress={() => lines.set([])}
        class="h-8 justify-center px-[15px] rounded border border-form-border bg-onboarding-card hover:bg-helper-button-hover focus-visible:ring-2 focus-visible:ring-ring">
        <Text class="text-sm text-dialog-foreground">{t("general.common.action.clear")}</Text>
      </Button>
    </View>
    <View class="flex-1 min-h-0 flex-row">
      <View class="w-64 bg-card px-2 pt-4">
        <View class="h-8 items-center justify-center rounded-full bg-primary">
          <Text class="text-sm font-medium text-primary-foreground">FlyEnv</Text>
        </View>
      </View>
      <View class="flex-1 min-w-0 p-5 gap-3">
        <Scroll testID="float-ai-chat" class="flex-1 min-h-0">
          <Each of={lines()} key={line => line}>
            {line => <View class={"gap-3 pb-5 flex-row " + (line().user ? "justify-end" : "items-start")}>
              <If when={!line().user}><Image src={ai} class="size-7 tint-primary" /></If>
              <View class="bg-card shrink min-w-0 p-3 rounded-lg gap-3">
                <Text class="text-sm text-foreground">{line().content}</Text>
                <If when={!!line().codes}>
                  <Text class="text-sm text-foreground">{message("errorType")}</Text>
                  <View class="flex-row gap-2">
                    <Each of={["403","404","502"]} key={code => code}>
                      {code => <Button testID={"float-ai-" + code()} class="px-4 py-2 bg-primary rounded hover:bg-primary-hover focus-visible:ring-2 focus-visible:ring-ring"
                        onPress={() => lines.update(previous => [...previous, { content: message("type" + code()) }])}>
                        <Text class="text-sm text-primary-foreground">{code()}</Text>
                      </Button>}
                    </Each>
                  </View>
                </If>
              </View>
            </View>}
          </Each>
        </Scroll>
        <If when={suggesting() && siteHelp().toLowerCase().includes(draft().toLowerCase())}>
          <Button testID="float-ai-site-help" class="p-3 bg-popover hover:bg-dropdown-focus rounded border border-border"
            onPress={() => submit(siteHelp())}>
            <Text class="text-sm text-dialog-foreground">{siteHelp()}</Text>
          </Button>
        </If>
        <View class="flex-row gap-3">
          <Input testID="float-ai-input" accessibilityLabel={message("imPipi")} value={draft()}
            onFocus={() => suggesting.set(true)} onChange={({value}) => { draft.set(value); suggesting.set(true) }}
            onSubmit={() => submit(draft())}
            class="h-10 flex-1 text-sm rounded border border-form-border px-3 bg-onboarding-card text-dialog-foreground focus:border-primary" />
          <Button testID="float-ai-send" class="size-10 rounded-full items-center justify-center border border-form-border bg-onboarding-card hover:bg-helper-button-hover"
            accessibilityLabel={t("general.base.confirm")} onPress={() => submit(draft())}>
            <Image src={arrow} class="size-4 tint-foreground" />
          </Button>
        </View>
      </View>
    </View>
  </View>
}
