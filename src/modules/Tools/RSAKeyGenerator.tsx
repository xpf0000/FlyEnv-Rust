import { cleanup, Image, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Input, NumberInput, Slider } from "nsh/base"
import copy from "../../../assets/icons/element-plus/DocumentCopy.svg"
import plus from "../../../assets/icons/element-plus/Plus.svg"
import minus from "../../../assets/icons/element-plus/Minus.svg"
import icon from "../../../assets/icons/tools/rsa.svg"
import { button, font } from "../../components/UI"
import { t } from "../../lang"
import { copyValue, type ToolClient } from "./Client"
import { toolText as tr } from "./lang"
import type { RsaJob, RsaPair } from "./Wire"

const side = "h-full w-8 items-center justify-center border-input bg-muted hover:bg-accent disabled:opacity-50"

export function createRsaTool(client: ToolClient) {
  const bits = signal(2048)

  function Page() {
    const pair = signal<RsaPair | null>(null)
    const error = signal<"rsaBits" | "rsaError" | null>(null)
    let generation = 0
    let timer: ReturnType<typeof setTimeout>
    let job: RsaJob | undefined
    const cancel = (request: RsaJob) => {
      void client.specific("cancelRsa", request).catch(() => {})
    }
    const stop = () => {
      generation++
      clearTimeout(timer)
      if (job) cancel(job)
      job = undefined
      pair.set(null)
    }
    cleanup(stop)

    function refresh() {
      stop()
      error.set(null)
      const current = generation
      const size = bits()
      const run = async () => {
        if (current !== generation) return
        if (size < 512 || size > 16384 || size % 8) {
          error.set("rsaBits")
          return
        }
        try {
          if (!job) {
            const request = await client.specific("startRsa", { bits: size })
            if (current !== generation) return cancel(request)
            job = request
          }
          const result = await client.specific("pollRsa", job)
          if (current !== generation) return
          if (!result) {
            timer = setTimeout(run, 100)
            return
          }
          job = undefined
          pair.set(result)
        } catch {
          if (current !== generation) return
          stop()
          error.set("rsaError")
        }
      }
      timer = setTimeout(run, 350)
    }
    const change = (value: number) => {
      if (value === bits()) return
      bits.set(value)
      refresh()
    }
    refresh()

    function card(id: "publicKey" | "privateKey", title: string) {
      const height = signal(32)
      const value = () => pair()?.[id] ?? ""
      return <View testID={"rsa-" + id + "-card"} class={"min-w-0 shrink-0 overflow-hidden rounded border border-border bg-card " +
        (windowSize().width >= 1280 ? "flex-1" : "w-full")}>
        <View class="h-[57px] flex-row items-center justify-between border-b border-border px-5">
          <Text class={font}>{title}</Text>
          <Button testID={"rsa-copy-" + id} accessibilityLabel={t("copy") + " " + title}
            class={button + " size-6"} onPress={() => copyValue(value(), "success")}>
            <Image src={copy} class="size-4 tint-foreground" />
          </Button>
        </View>
        <View class="p-5">
          <Input testID={"rsa-" + id} accessibilityLabel={title} multiline readonly value={value()}
            class="w-full rounded border border-input bg-background px-[11px] py-[5px] text-sm leading-[21px] text-foreground focus:border-primary"
            style={{ height: value() ? height() : 32 }}
            onContentSizeChange={({ size }) => height.set(Math.max(32, Math.ceil(size.height) + 10))} />
        </View>
      </View>
    }

    return <Scroll testID="rsa-scroll" class="min-h-0 flex-1">
      <View class="mb-4 min-w-0 flex-row items-center gap-4">
        <Text class={font + " shrink-0"}>Bits :</Text>
        <Slider testID="rsa-slider" accessibilityLabel="Bits" value={bits()} min={512} max={16384} step={8}
          class="mr-3 min-w-0 flex-1" trackClass="h-8 justify-center" indicatorClass="h-1.5 rounded-full bg-border"
          rangeClass="rounded-full bg-primary" thumbClass="size-5 rounded-full border-2 border-primary bg-card hover:scale-110 focus-visible:ring-2 focus-visible:ring-ring"
          renderThumb={() => <View class="pointer-events-none absolute -top-8 self-center rounded bg-foreground px-2 py-1 opacity-0 group-hover:opacity-100 group-data-dragging:opacity-100">
            <Text class="text-xs text-background">{bits()}</Text>
          </View>}
          onChange={({ value }) => { if (typeof value === "number") change(value) }} />
        <NumberInput testID="rsa-bits" accessibilityLabel="Bits" min={512} max={16384} step={8} value={bits()}
          onChange={({ value }) => change(value ?? 0)}
          onBlur={() => { if (!bits()) change(512) }}
          class="h-8 w-[130px] shrink-0 flex-row items-center overflow-hidden rounded border border-input bg-card focus-within:border-primary"
          inputClass="h-[30px] min-w-0 flex-1 text-center text-sm text-foreground"
          incrementButtonClass={side + " border-l"} decrementButtonClass={side + " border-r"}
          incrementButton={<Image src={plus} class="size-3.5 tint-foreground" />}
          decrementButton={<Image src={minus} class="size-3.5 tint-foreground" />} />
        <Button testID="rsa-refresh" accessibilityLabel="Refresh key-pair" class={button + " h-8 shrink-0 border border-border bg-card px-4"} onPress={refresh}>
          <Text class={font}>Refresh key-pair</Text>
        </Button>
      </View>
      <If when={error()}><Text class="mb-3 text-sm text-destructive">{tr(error() ?? "rsaError")}</Text></If>
      <View class={"w-full min-w-0 items-start gap-3 " + (windowSize().width >= 1280 ? "flex-row" : "flex-col")}>
        {card("publicKey", "Public key")}
        {card("privateKey", "Private key")}
      </View>
    </Scroll>
  }
  return { id: "rsa-key-generator", category: "crypto", icon, label: () => tr("rsaTitle"), page: () => <Page /> }
}
