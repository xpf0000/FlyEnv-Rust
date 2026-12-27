import { cleanup, platform, reduceMotion, signal, Text, View, windowSize, type ViewRef } from "nsh"
import { Button, HoverCard } from "nsh/base"
import { button, Glyph } from "../../components/UI"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { siteText as text } from "./lang"
import type { CertificateActions } from "./SiteCertificates"
import type { SiteCertificateStatus } from "./Wire"

// Host/SSLTips: hovering shows the original two actions. Activating the
// question mark pins it and exposes the existing local diagnostic actions.
export function SiteSslTips(p: { actions: CertificateActions; disabled: boolean }) {
  const open = signal(false)
  const pinned = signal(false)
  const pending = signal("")
  const result = signal<SiteCertificateStatus | undefined>(undefined)
  const below = signal(false)
  let trigger: ViewRef | undefined
  let first: ViewRef | undefined
  let generation = 0
  cleanup(() => { generation++ })
  const close = () => {
    generation++
    open.set(false)
    pinned.set(false)
    result.set(undefined)
    pending.set("")
  }
  const activate = () => {
    if (pinned()) { close(); return }
    pinned.set(true)
    if (open()) first?.focus()
    else open.set(true)
  }
  const run = async (key: string, action: () => Promise<void | SiteCertificateStatus>) => {
    if (p.disabled || pending()) return
    const current = ++generation
    pending.set(key)
    result.set(undefined)
    try {
      const answer = await action()
      if (current === generation && answer) result.set(answer)
    } catch (error) {
      if (current === generation) fail(error)
    } finally {
      if (current === generation) pending.set("")
    }
  }
  function Command(q: { id: string; label: string; initial?: boolean; action(): Promise<void | SiteCertificateStatus> }) {
    return <Button testID={q.id} ref={ref => { if (q.initial) first = ref }}
      accessibilityLabel={text(q.label)} disabled={p.disabled || !!pending()} busy={pending() === q.id}
      class={button + " h-6 rounded border border-form-border bg-site-help px-[11px]"}
      onPress={() => void run(q.id, q.action)}>
      <Text class="text-xs text-dialog-foreground">{pending() === q.id ? t("loading") : text(q.label)}</Text>
    </Button>
  }
  const mac = platform.os === "macos"
  const onOpen = () => { if (pinned()) first?.focus() }
  return <HoverCard placement="top" align="center" offset={6} margin={4}
    open={open()} openDelay={200} closeDelay={250}
    onOpenChange={event => {
      if (event.reason === "triggerPress" || (pinned() && event.reason === "hover")) return
      if (event.open) open.set(true)
      else {
        if (pinned() && event.reason === "cancel") trigger?.focus()
        close()
      }
    }}
    onOpen={onOpen} onPosition={({placement}) => below.set(placement === "bottom")}
    popupClass={"rounded border border-form-border bg-site-help p-3 shadow-md" +
      (reduceMotion() ? "" : " transition-opacity duration-150 ease-out")}
    popupStyle={{ width: Math.min(480, windowSize().width - 16) }}
    popupStartingClass={reduceMotion() ? undefined : "opacity-0"}
    popupEndingClass={reduceMotion() ? undefined : "opacity-0"}
    trigger={<Button testID="site-ssl-tips" ref={ref => { trigger = ref }}
      accessibilityLabel={text("sslHelp")} accessibilityHint={text("sslHelpHint")}
      class="size-6 -mx-0.5 items-center justify-center rounded-full active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring"
      onPress={activate}>
      <Glyph name="Question" size={12} active={pinned()} />
    </Button>}>
    <View testID="site-ssl-help" class="relative">
      <View class={"pointer-events-none absolute self-center size-2.5 rotate-45 bg-site-help border-form-border " +
        (below() ? "-top-[17px] border-l border-t" : "-bottom-[17px] border-b border-r")} />
      <Text role="header" class="text-base leading-4 text-dialog-foreground">{text("sslAttention")}</Text>
      <Text class="mt-3 select-text text-base leading-[22.4px] text-dialog-foreground">{text(mac ? "formSslTips" : "sslLocalTips")}</Text>
      <If when={mac}>
        <View class="mt-4 flex-row flex-wrap items-center gap-3">
          <Command initial id="site-copy-trust-command" label="copyTrustCommand" action={() => p.actions.copy("command")} />
          <Command id="site-reveal-authority" label="showAuthority" action={p.actions.reveal} />
        </View>
      </If>
      <If when={pinned() || !mac}>
        <View class="mt-3 flex-row flex-wrap items-center gap-3">
          <Command initial={!mac} id="site-copy-local-authority" label="copyAuthority" action={() => p.actions.copy("path")} />
          <If when={mac}>
            <Command id="site-check-trust" label="checkTrust" action={p.actions.status} />
          </If>
        </View>
      </If>
      <If when={!!result()}>
        <View class="mt-3 gap-1">
          <Text testID="site-trust-result" class={result()?.trust ? "text-sm text-foreground" : "text-sm text-destructive"} accessibilityLiveRegion="polite">
            {text("trust." + (result()?.trust ?? "failed"))}
          </Text>
          <If when={result()?.trust !== "missing"}>
            <Text testID="site-keychain-result" class={result()?.keychain ? "text-sm text-foreground" : "text-sm text-destructive"} accessibilityLiveRegion="polite">
              {text("keychain." + (result()?.keychain ?? "failed"))}
            </Text>
          </If>
        </View>
      </If>
    </View>
  </HoverCard>
}
