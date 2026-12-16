import { Image, reduceMotion, signal, Text, View } from "nsh"
import { Button, Link } from "nsh/base"
import catalog from "../../../contracts/openclaw-commands.json"
import { GatewayActions, gatewayLabel } from "../../components/AiGateway/Actions"
import { header, link, primary, Refresh, Task } from "../../components/AiGateway/Controls"
import { font, panel, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { t } from "../../lang"
import { label } from "./lang"
import type { OpenClawState } from "./State"

const update = catalog.categories.flatMap(group => group.commands).find(item => item.label === "openclaw update")!

export function dashboardUrl(url: string) {
  if (!/^https?:\/\//i.test(url) || /[\s\\]/.test(url)) return ""
  const target = URL.parse(url)
  return target?.hostname && !target.username && !target.password ? url : ""
}

export function Service(p: { state: OpenClawState }) {
  const state = p.state
  const active = signal<string[]>(["common.category.basicInfo"])
  const dashboard = () => state.running() ? dashboardUrl(state.gateway()?.dashboard ?? "") : ""
  const cliMissing = () => state.version() === ""
  const missing = () => cliMissing() || (state.installed() && state.gateway()?.installed === false)
  return <View testID="openclaw-service" class={panel + " shadow-md"}>
    <View class={header}>
      <View class="flex-row items-center">
        <Text class={font}>OpenClaw</Text>
        <Link testID="openclaw-home" href="https://docs.openclaw.ai/" class={link + " h-[26px] w-9 pl-2.5"}
          accessibilityLabel={label("openclaw.OpenClawOfficialWebsite")}
          tooltip={<Tip fileTool text={label("openclaw.OpenClawOfficialWebsite")} />}>
          <Image src={icon("http")} class="size-5 tint-foreground group-hover:tint-primary" />
        </Link>
        <If when={!!dashboard()}>
          <Link testID="openclaw-dashboard" href={dashboard()} class={link + " h-[26px] w-9 ml-3 pl-2.5"}
            accessibilityLabel={label("openclaw.OpenClawLocalDashboard")}
            tooltip={<Tip fileTool text={label("openclaw.OpenClawLocalDashboard")} />}>
            <Image src={icon("http")} class="size-5 tint-success" />
          </Link>
        </If>
      </View>
      <Refresh id="openclaw-refresh" busy={state.loading()} disabled={state.task.active()} refresh={() => void state.refresh()} />
    </View>
    <If when={state.task.active()}><Task id="openclaw" task={state.task} label={label} /></If>
    <If when={!state.busy() && missing()}>
      <View testID={cliMissing() ? "openclaw-missing" : "openclaw-gateway-missing"} class="p-5">
        <Text class="font-mono text-sm leading-[24.5px] text-foreground">
          {label(cliMissing() ? "openclaw.notInstalled" : "openclaw.gatewayNotInstalled")}
        </Text>
        <Button testID={cliMissing() ? "openclaw-install" : "openclaw-install-gateway"} class={primary + " mt-5 self-start"}
          onPress={() => cliMissing() ? state.install() : state.installGateway()}>
          <Text class="text-sm text-primary-foreground">{label("base.install")}</Text>
        </Button>
      </View>
    </If>
    <If when={!state.task.active() && state.ready()}>
      <View class="flex-1 min-h-0 min-w-0 p-5 overflow-hidden">
        <View class="shrink-0 mb-[18px]">
          <Text class={gatewayLabel}>{"OpenClaw " + label("base.version")}</Text>
          <View class="min-h-8 flex-row items-center">
            <Text testID="openclaw-version" class="shrink text-sm leading-8 text-foreground select-text">{state.version()}</Text>
            <Button testID="openclaw-update" class={link + " h-5 shrink-0 ml-3 px-[3px]"} disabled={state.busy()}
              onPress={() => state.command(update)}>
              <Text class="text-sm font-medium text-foreground group-hover:text-primary">{label("openclaw.cmd.update")}</Text>
            </Button>
          </View>
        </View>
        <GatewayActions id="openclaw" active={active} categories={catalog.categories} label={label}
          loading={state.loading} running={state.running} toggle={state.service.toggle} command={state.command} />
      </View>
    </If>
    <If when={!state.task.active() && !state.ready() && state.loading()}>
      <View testID="openclaw-loading" class="flex-1 items-center justify-center" accessibilityState={{ busy: true }}>
        <Image src={icon("Loading")} class={"size-10 tint-primary" + (reduceMotion() ? "" : " animate-spin")} />
      </View>
    </If>
    <If when={!state.busy() && !state.ready() && !missing()}>
      <Text class="p-5 text-sm text-muted-foreground">{t("serviceStatusUnavailable")}</Text>
    </If>
  </View>
}
