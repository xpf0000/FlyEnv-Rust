import { Image, reduceMotion, Text, View } from "nsh"
import { Button, Link } from "nsh/base"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { header, primary, Refresh, Task } from "../../components/AiGateway/Controls"
import ModulePage from "../../components/ModulePage/Index"
import { createManagedTask } from "../../components/Terminal/ManagedTask"
import { Action, font, panel } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { lazyModule } from "../../core/Module/LazyService"
import { t } from "../../lang"
import { label } from "./lang"
import { Machines } from "./Machines"
import { createState, type State } from "./State"
import type { Operations } from "./Wire"

function Loading() {
  return <View testID="podman-loading" class="flex-1 items-center justify-center" accessibilityState={{ busy: true }}>
    <Image src={icon("Loading")} class={"size-10 tint-primary" + (reduceMotion() ? "" : " animate-spin")} />
  </View>
}

function Missing(p: { state: State }) {
  const state = p.state
  const lines = () => label("podman.noPodmanFound").split("\n")
  const pre = "font-mono text-sm leading-[24.5px] text-foreground"
  return <View testID="podman-missing" class={panel + " shadow-md"}>
    <View class={header + " gap-7 overflow-hidden"}>
      <Text class={font + " shrink"} style={{ numberOfLines: 1 }}>
        {label(state.task.active() ? "podman.installPodmanByHomebrew" : "podman.podmanInstall")}
      </Text>
      <Refresh id="podman-refresh" busy={state.loading()} disabled={state.task.active()} refresh={() => void state.refresh()} />
    </View>
    <If when={state.loading()} else={<If when={state.task.active()} else={
      <View class="p-10 gap-7 items-start">
        <View>
          <View class="flex-row items-center">
            <Text class={pre}>{lines()[0].split("Podman")[0]}</Text>
            <Link class="ml-2" testID="podman-home" href="https://podman.io/" accessibilityLabel="Podman">
              <Text class="text-sm leading-[24.5px] text-primary">Podman</Text>
            </Link>
            <Text class={pre}>{lines()[0].split("Podman")[1]}</Text>
          </View>
          <Text class={pre}>{lines().slice(1, 3).join("\n")}</Text>
          <Link testID="podman-docs" href="https://podman.io/docs/installation" accessibilityLabel={lines()[3]} class="self-start">
            <Text class="text-sm leading-[24.5px] text-primary">{lines()[3]}</Text>
          </Link>
          <Text class={pre}>{lines()[4]}</Text>
        </View>
        <If when={state.data()?.brew}>
          <Button testID="podman-install" class={primary} onPress={state.install}>
            <Text class="text-sm text-primary-foreground">{label("podman.installPodmanByHomebrew")}</Text>
          </Button>
        </If>
      </View>
    }>
      <View class="flex-1 min-h-0 px-5 pt-5"><Task id="podman-install" task={state.task} label={label} /></View>
    </If>}>
      <Loading />
    </If>
  </View>
}

function Index(p: { state: State }) {
  const state = p.state
  return <If when={state.loading() && (!state.data() || !!state.data()?.version)} else={
    <If when={!!state.data()} else={
      <View class="flex-1 items-center justify-center">
        <Action label={t("retry")} onPress={() => void state.refresh()} />
      </View>
    }>
      <If when={!!state.data()?.version} else={<Missing state={state} />}>
        <Machines state={state} />
      </If>
    </If>
  }>
    <Loading />
  </If>
}

export function createPodmanModule() {
  return lazyModule({
    typeFlag: "podman", moduleType: "containerRuntime", label: { en: "Podman", zh: "Podman" },
    icon: "podman", asideIcon: { size: 17, contain: true }, asideIndex: 19,
    isService: false, isTray: false, platforms: ["macOS"], capabilities: ["terminal", "config"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("podman")
    const task = createManagedTask("podman", current, () => "Podman", "podman-install", "podman-terminal")
    const state = createState(current, client, task)
    const tabs = [{ id: "podman", title: () => "Podman", page: () => <Index state={state} /> }]
    return {
      page: () => <ModulePage id="podman-tabs" tabs={tabs} selected="podman" onChange={() => {}} />,
      initialize: () => state.refresh(false), dirty: state.panels.dirty, inUse: state.inUse, dispose: state.dispose,
    }
  })
}
