import tokens from "../theme/tokens.json"
import { colorScheme, Image, signal, View, windowSize } from "nsh"
import { Button, Sheet } from "nsh/base"
import assistant from "../../assets/icons/ai.svg"
import tool from "../../assets/icons/tool.svg"
import { IconButton } from "../components/UI"
import type { ModuleDefinition } from "../core/AppModules"
import { fail } from "../core/Notification"
import { t } from "../lang"
import { settings } from "../store/Preferences"
import { Assistant, greet } from "../components/Assistant"

export function FloatingActions(p: { tools: ModuleDefinition }) {
  const active = signal<"tool" | "ai" | undefined>(undefined)
  const close = () => active.set(undefined)
  const label = (key: "tool" | "ai") => t("general.util." + (key === "tool" ? "showToolBtn" : "showAIRobot"))
  const Tools = p.tools.page!
  function open(key: "tool" | "ai") {
    if (active()) return
    if (key === "tool") void Promise.resolve(p.tools.initialize?.()).catch(fail)
    else greet()
    active.set(key)
  }
  function FloatingButton(b: { kind: "tool" | "ai" }) {
    return <View class="rounded-full bg-floating-surface"
      style={{ boxShadow: [{ x: 0, y: 1, blur: 6, color: tokens.cssVars[colorScheme()]["floating-icon"] }] }}>
      <Button testID={"float-" + b.kind} accessibilityLabel={label(b.kind)}
        onPress={() => open(b.kind)}
        class="group size-10 rounded-full items-center justify-center active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring">
        <Image src={b.kind === "tool" ? tool : assistant} class="size-[26px] tint-floating-icon group-hover:tint-floating-hover" />
      </Button>
    </View>
  }
  return <>
    <View class={"absolute right-5 items-center gap-[15px] " + (active() === "ai" ? "bottom-[75px]" : "bottom-5")}>
      <If when={settings().showTool !== false && active() !== "tool"}><FloatingButton kind="tool" /></If>
      <If when={settings().showAIRobot !== false && active() !== "ai"}><FloatingButton kind="ai" /></If>
    </View>
    <If when={!!active()}>
      <Sheet open testID="floating-drawer" side="right" onOpenChange={({ open }) => { if (!open) close() }}
        accessibilityLabel={label(active() ?? "tool")} popupClass="bg-background" backdropClass="bg-overlay"
        popupStyle={{ width: Math.round(windowSize().width * .9) }}>
        <If when={active() === "tool"} else={<Assistant close={close} />}>
          <View class="min-h-0 flex-1 px-5 pb-5">
            <View class="h-12 flex-row items-center">
              <IconButton id="float-tool-close" label={t("close")} name="close" onPress={close} />
            </View>
            <Tools />
          </View>
        </If>
      </Sheet>
    </If>
  </>
}
