import { cleanup, Scroll, signal, Text, View, type JSX } from "nsh"
import { fail } from "../../../core/Notification"
import { label } from "../lang"
import type { Container } from "../Wire"
import { Modal } from "./Controls"
import { formatTime, type ResourceModel } from "./Model"

type Detail = {
  Id: string
  Name?: string
  ImageName?: string
  RestartCount?: number
  IsInfra?: boolean
  Path?: string
  Args?: string[]
  Created?: string
  State?: {
    Status?: string
    ExitCode?: number
    Running?: boolean
    Paused?: boolean
    Restarting?: boolean
    OOMKilled?: boolean
    Dead?: boolean
    Error?: string
    StartedAt?: string
    FinishedAt?: string
  }
  Config?: {
    Image?: string
    WorkingDir?: string
    Entrypoint?: string[] | string
    Env?: string[]
    ExposedPorts?: Record<string, unknown>
  }
  HostConfig?: {
    AutoRemove?: boolean
    RestartPolicy?: { Name?: string; MaximumRetryCount?: number }
    NetworkMode?: string
    Privileged?: boolean
    ReadonlyRootfs?: boolean
  }
  NetworkSettings?: {
    Ports?: Record<string, { HostIp?: string; HostPort?: string }[] | null>
    Networks?: Record<string, { NetworkID?: string } | null>
  }
  Mounts?: { Type?: string; RW?: boolean; Source?: string; Destination?: string }[]
}
const c = (key: string) => label("podman.container." + key)
type Tone = "success" | "warning" | "danger" | "primary" | "info"
const status: Record<string, Tone> = {
  running: "success",
  exited: "info",
  created: "primary",
  paused: "warning",
  restarting: "warning",
  dead: "danger",
}
const colors = {
  success: "text-success bg-success/10 border-success/20",
  warning: "text-warning bg-warning/10 border-warning/20",
  danger: "text-error-label bg-error-label/10 border-error-label/20",
  primary: "text-primary bg-primary/10 border-primary/20",
  info: "text-muted-foreground bg-muted border-border",
}
type Cell = { title: string; value: string; tone?: Tone }
function cell(key: string, value?: string | number, tone?: Tone): Cell {
  return { title: key.startsWith("common.") ? label(key) : c(key), value: String(value ?? ""), tone }
}
function flag(key: string, value?: boolean, tone: Tone = "success") {
  return cell(key, label(value ? "common.value.yes" : "common.value.no"), value ? tone : "info")
}
function Grid(p: { items: Cell[]; single?: boolean }) {
  const rows = () =>
    p.single
      ? p.items.map((i) => [i])
      : p.items.filter((_, i) => i % 2 === 0).map((_, i) => p.items.slice(i * 2, i * 2 + 2))
  return (
    <View class="border-t border-l border-border">
      <Each of={rows()} key="index">
        {(row) => (
          <View class="flex-row">
            <Each of={row()} key="index">
              {(item) => (
                <View class="flex-1 min-w-0 border-r border-b border-border">
                  <Text class="text-sm text-dialog-foreground font-semibold leading-[23px] bg-muted px-3 py-2 border-b border-border">
                    {item().title}
                  </Text>
                  <View class="py-2 px-3 items-start justify-center min-h-10">
                    <Text
                      class={
                        item().tone
                          ? "text-xs px-2 py-1 border rounded " + colors[item().tone ?? "info"]
                          : "text-sm text-dialog-foreground leading-[23px] select-text"
                      }
                    >
                      {item().value}
                    </Text>
                  </View>
                </View>
              )}
            </Each>
          </View>
        )}
      </Each>
    </View>
  )
}
function Section(p: { id?: string; title: string; sub?: string; children: JSX.Element }) {
  return (
    <View testID={p.id} class="shrink-0 mb-5">
      <Text class="text-base font-semibold text-dialog-foreground mb-4">{p.title}</Text>
      <If when={p.sub} else={p.children}>
        <View class="border border-border">
          <Text class="text-sm text-dialog-foreground font-semibold leading-[23px] bg-muted px-3 py-2 border-b border-border">
            {p.sub}
          </Text>
          <View class="p-3 gap-3">{p.children}</View>
        </View>
      </If>
    </View>
  )
}
function Body(p: { detail: Detail }) {
  const d = p.detail
  const s = d.State ?? {},
    config = d.Config ?? {},
    host = d.HostConfig ?? {},
    net = d.NetworkSettings ?? {}
  const retry = host.RestartPolicy?.MaximumRetryCount ?? 0
  const ports = Object.entries(net.Ports ?? {}),
    exposed = Object.keys(config.ExposedPorts ?? {})
  const entry = config.Entrypoint
  return (
    <Scroll testID="podman-info-scroll" class="flex-1 min-h-0">
        <Section title={label("common.category.basicInfo")}>
          <Grid
            items={[
              cell("name", d.Name),
              cell("id", d.Id.slice(0, 12)),
              cell("common.label.image", d.ImageName || config.Image),
              cell("common.label.status", s.Status, status[s.Status?.toLowerCase() ?? ""] ?? "info"),
              cell("exitCode", s.ExitCode),
              cell("restartCount", d.RestartCount),
              flag("autoRemove", host.AutoRemove),
              flag("isInfra", d.IsInfra, "warning"),
            ]}
          />
        </Section>
        <Section title={c("runningStatus")}>
          <Grid
            items={[
              flag("common.state.running", s.Running),
              flag("paused", s.Paused, "warning"),
              flag("restarting", s.Restarting, "warning"),
              flag("oomKilled", s.OOMKilled, "danger"),
              flag("dead", s.Dead, "danger"),
              ...(s.Error ? [cell("errorMsg", s.Error)] : []),
            ]}
          />
        </Section>
        <Section title={c("timeInfo")}>
          <Grid
            items={[
              cell("common.label.createdTime", formatTime(d.Created)),
              cell("startedAt", formatTime(s.StartedAt)),
              cell("finishedAt", formatTime(s.FinishedAt)),
            ]}
          />
        </Section>
        <If when={ports.length + exposed.length > 0}>
          <Section title={c("portInfo")}>
            <Grid
              single
              items={[
                ...(ports.length
                  ? [
                      cell(
                        "portBindings",
                        ports
                          .map(
                            ([key, binds]) =>
                              key +
                              " → " +
                              (binds ?? []).map((b) => (b.HostIp ?? "") + ":" + b.HostPort).join("   "),
                          )
                          .join("\n"),
                      ),
                    ]
                  : []),
                ...(exposed.length ? [cell("exposedPorts", exposed.join("   "), "warning")] : []),
              ]}
            />
          </Section>
        </If>
        <If when={!!d.Mounts?.length}>
          <Section title={c("mountInfo")} sub={c("mountPoints")}>
            <Each of={d.Mounts} key="index">
              {(mount) => (
                <Grid
                  items={[
                    cell("mountType", mount().Type, "primary"),
                    flag("mountPermission", mount().RW),
                    cell("mountPath", mount().Source + " → " + mount().Destination),
                  ]}
                />
              )}
            </Each>
          </Section>
        </If>
        <If when={net.Networks}>
          <Section title={c("networkInfo")} sub={c("networkConfig")}>
            <Each of={Object.entries(net.Networks ?? {})} key={(n) => n[0]}>
              {(n) => <Grid single items={[cell("networkName", n()[0]), cell("networkId", n()[1]?.NetworkID)]} />}
            </Each>
          </Section>
        </If>
        <Section title={c("commandInfo")}>
          <Grid
            single
            items={[
              cell("common.label.startCommand", [d.Path, ...(d.Args ?? [])].join(" ")),
              cell("common.label.workingDirectory", config.WorkingDir),
              ...(entry?.length ? [cell("entrypoint", Array.isArray(entry) ? entry.join(" ") : entry)] : []),
            ]}
          />
        </Section>
        <If when={!!config.Env?.length}>
          <Section title={c("envVars")} sub={label("common.label.containerEnvVars")}>
            <View>
              <View class="flex-row flex-wrap gap-2">
                <Each of={config.Env} key="index">
                  {(env) => (
                    <Text class="text-xs text-muted-foreground bg-muted border border-border rounded px-2 py-1">
                      {env()}
                    </Text>
                  )}
                </Each>
              </View>
            </View>
          </Section>
        </If>
        <Section id="podman-info-last" title={c("configInfo")}>
          <Grid
            items={[
              cell(
                "restartPolicy",
                (host.RestartPolicy?.Name ?? "") + (retry > 0 ? " (" + c("maxRetry") + ": " + retry + ")" : ""),
              ),
              cell("networkMode", host.NetworkMode),
              flag("privilegedMode", host.Privileged, "warning"),
              flag("readonlyFs", host.ReadonlyRootfs, "warning"),
            ]}
          />
        </Section>
    </Scroll>
  )
}
export function Info(p: { model: ResourceModel; item: Container; close(): void }) {
  const detail = signal<Detail | null>(null)
  let closed = false
  cleanup(() => {
    closed = true
  })
  void p.model
    .info(p.item.id)
    .then((json) => {
      if (closed) return
      const value = JSON.parse(json)
      const d = Array.isArray(value) ? value[0] : value
      if (!d?.Id || typeof d.Id !== "string") throw new Error(label("base.fail"))
      detail.set(d)
    })
    .catch((error) => {
      if (!closed) {
        fail(error)
        p.close()
      }
    })
  return (
    <Modal id="podman-info" large title={p.item.names.join(", ") || p.item.id} close={p.close}>
      <If when={detail()} else={<Text class="text-sm text-muted-foreground flex-1">{c("loading")}</Text>}>
        {(item) => <Body detail={item()} />}
      </If>
    </Modal>
  )
}
