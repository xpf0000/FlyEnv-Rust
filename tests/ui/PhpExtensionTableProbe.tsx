import { computed, Image, mount, signal, Text, View, windowSize } from "nsh"
import { Button, Sheet } from "nsh/base"
import { Window } from "nsh/desktop"
import { Action, Glyph, panel } from "../../src/components/UI"
import { icon } from "../../src/components/UI/icons"
import { locale } from "../../src/lang"
import { ExtensionTable } from "../../src/modules/PHP/ExtensionTable"
import { applyAppearance } from "../../src/theme"

function Probe() {
  const open = signal(false)
  const source = signal<"brew" | "port">("brew")
  const busy = signal(false)
  const blocked = signal(false)
  const eligible = signal(true)
  const calls = signal<string[]>([])
  const show = (origin: "brew" | "port", dark: boolean) => {
    applyAppearance(dark ? "dark" : "light", "blue", undefined, "vs-dark")
    locale.set(dark ? "zh-CN" : "en")
    source.set(origin)
    open.set(true)
  }
  // Original renderer fixture. .so presence is independent of Homebrew metadata.
  const rows = computed(() => ["apcu", "imagick", "redis", "xdebug", "yaml"].map(name => ({
    name, soname: name + ".so", zend: name === "xdebug", status: name === "xdebug" || name === "redis",
    libName: source() === "brew" ? "shivammathur/extensions/" + name + "@8.4" : "php84-" + name,
  })))
  return <View class="flex-1 bg-background">
    <If when={open()} else={
      <>
        <Action id="en-brew" label="Homebrew" onPress={() => show("brew", false)} />
        <Action id="zh-brew" label="Homebrew 中文" onPress={() => show("brew", true)} />
        <Action id="en-port" label="Macports" onPress={() => show("port", false)} />
        <Action id="zh-port" label="Macports 中文" onPress={() => show("port", true)} />
        <Text>{"Calls " + calls().join("|")}</Text>
      </>
    }>
      <Sheet open side="right" closeOnBackdropPress={false} popupClass="bg-form-nav" backdropClass="bg-black/50"
        popupStyle={{ width: Math.round(windowSize().width * .8) }}>
        <View class="flex-1 min-h-0">
          <View class="h-[55px] flex-row items-center justify-between pl-3 pr-5">
            <Button testID="probe-close" class="flex-row items-center gap-3 h-8" onPress={() => open.set(false)}>
              <View class="size-6 items-center justify-center"><Glyph name="delete" size={16} /></View>
              <Text class="text-base text-foreground">{locale() === "en" ? "PHP Extensions" : "PHP 扩展"}</Text>
            </Button>
            <View class="flex-row items-center">
              <Button testID="probe-eligible" class="w-[46px] h-8 border border-border bg-dialog rounded-l justify-center items-center"
                onPress={() => eligible.set(!eligible())}><Glyph name="Memo" size={14} /></Button>
              <Button testID="probe-blocked" class="w-[46px] h-8 border border-border bg-dialog rounded-r justify-center items-center"
                onPress={() => blocked.set(!blocked())}><Glyph name="folder" size={14} /></Button>
            </View>
          </View>
          <View class="flex-1 min-h-0 p-3 bg-card dark:bg-background">
            <View class={panel + " shadow-md"}>
              <View class="h-[57px] px-3 flex-row items-center justify-between border-b border-border">
                <View class="flex-row items-center rounded border border-border overflow-hidden">
                  <Text class="text-xs px-3 text-dialog-foreground">{locale() === "en" ? "Loaded Extensions" : "已加载"}</Text>
                  <View class="h-[22px] bg-primary px-3 justify-center">
                    <Text class="text-xs text-primary-foreground">{source() === "brew" ? "Homebrew" : "Macports"}</Text>
                  </View>
                </View>
                <Button testID="probe-busy" class="size-6" onPress={() => busy.set(!busy())}>
                  <Image src={icon("icon_refresh")} class="size-6 tint-dialog-foreground" />
                </Button>
              </View>
              <ExtensionTable source={source()} rows={rows()} busy={busy()} blocked={blocked()}
                enabled={row => row.name === "redis"}
                upgrade={row => row.name === "redis" ? {
                  identity: { bin: "/brew", prefix: "/", cellar: "/Cellar", arch: "arm64" },
                  formula: row.libName, tap: "shivammathur/extensions", installedVersions: ["5", "6"],
                  availableVersion: "7", kegs: ["5", "6"], affectedRacks: [], pinned: false,
                  outdated: true, eligible: eligible(), fingerprint: "probe",
                } : undefined}
                action={(kind, row) => calls.update(list => [...list, kind + ":" + row.libName])} />
            </View>
          </View>
        </View>
      </Sheet>
    </If>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
