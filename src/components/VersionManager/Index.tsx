import { effect, untracked, openUrl, Scroll, signal, Text, View } from "nsh"
import { Progress, Table, TableHeader, TableHead, TableBody, TableRow, TableCell } from "nsh/base"
import { t } from "../../lang/index"
import { fail } from "../../core/Notification"
import {
  Action,
  Empty,
  faint,
  Field,
  font,
  footer,
  Header,
  IconButton,
  panel,
  Segments,
} from "../UI/index"
import type { VersionManagerProvider } from "./Provider"

function bytes(n: number) {
  const units = ["B", "KiB", "MiB", "GiB"]
  let size = n,
    unit = 0
  while (size >= 1024 && unit < units.length - 1) {
    size /= 1024
    unit++
  }
  return size.toFixed(unit ? 1 : 0) + " " + units[unit]
}
export default function VersionManager(p: { provider: VersionManagerProvider }) {
  const source = signal(p.provider.static ? "static" : "brew")
  const search = signal("")
  const transfer = () => p.provider.static?.transfer()
  effect(() => {
    const data = p.provider.static
    const brew = p.provider.brew
    return untracked(() => {
      if ((source() === "static" && !data) || (source() === "brew" && !brew))
        source.set(data ? "static" : "brew")
      return data?.enter()
    })
  })
  const filtered = () =>
    (p.provider.static?.catalog() ?? []).filter((v) => v.version.includes(search().trim()))
  return (
    <View class={panel}>
      <Header
        right={
          <If when={!!p.provider.static}>
            <IconButton
              id="catalog-refresh"
              name="icon_refresh"
              label={t("refresh")}
              disabled={p.provider.static?.loading() ?? true}
              onPress={() => void p.provider.static?.refresh()}
            />
          </If>
        }
      >
        <Segments
          value={source()}
          onChange={(v) => source.set(v)}
          items={[
            ...(p.provider.static ? [{ value: "static", title: "Static" }] : []),
            ...(p.provider.brew ? [{ value: "brew", title: "Homebrew" }] : []),
          ]}
        />
        <If when={p.provider.homepage}>
          <IconButton
            name="http"
            label={p.provider.homepage!.label}
            onPress={() => {
              void openUrl(p.provider.homepage!.url).catch(fail)
            }}
          />
        </If>
      </Header>
      <If
        when={source() === "static"}
        else={
          <View class="gap-4 p-4">
            <Text class={font}>Homebrew · {p.provider.brew?.formula}</Text>
            <View class="flex-row flex-wrap gap-2">
              <Action
                id="brew-version"
                label={t("brewVersion")}
                onPress={() => p.provider.brew?.run("version")}
              />
              <Action
                id="brew-install"
                label={t("install")}
                onPress={() => p.provider.brew?.run("install")}
              />
              <Action
                id="brew-uninstall"
                label={t("uninstall")}
                onPress={() => p.provider.brew?.run("uninstall")}
              />
              <Action
                id="brew-shell"
                label={t("terminal")}
                onPress={() => p.provider.brew?.run("shell")}
              />
            </View>
          </View>
        }
      >
        <View class="flex-row p-2">
          <Field
            id="catalog-search"
            value={search()}
            onChange={(v) => search.set(v)}
            placeholder={t("search")}
          />
        </View>
        <Scroll class="flex-1">
          <Table accessibilityLabel={t("versions")}>
            <TableHeader>
              <TableRow class="h-10 items-center border-b border-border px-4">
                <TableHead class="w-24">
                  <Text class={faint}>{t("version")}</Text>
                </TableHead>
                <TableHead class="flex-1">
                  <Text class={faint}>{t("sourceUrl")}</Text>
                </TableHead>
                <TableHead class="w-24">
                  <Text class={faint}>{t("status")}</Text>
                </TableHead>
                <TableHead class="w-24">
                  <Text class={faint}>{t("action")}</Text>
                </TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              <Each of={filtered()} key={(v) => v.version}>
                {(v) => (
                  <TableRow class="h-12 items-center border-b border-border px-4 hover:bg-accent">
                    <TableCell class="w-24">
                      <Text class={font}>{v().version}</Text>
                    </TableCell>
                    <TableCell class="flex-1 min-w-0 pr-3">
                      <Text class={"select-text " + faint} style={{ numberOfLines: 1 }}>
                        {v().url}
                      </Text>
                    </TableCell>
                    <TableCell class="w-24">
                      <Text class={faint}>{t(v().installed ? "installed" : "available")}</Text>
                    </TableCell>
                    <TableCell class="w-24">
                      <Action
                        id={"package-" + v().version}
                        label={t(v().installed ? "uninstall" : "download")}
                        disabled={!!p.provider.static?.busy() || !!p.provider.static?.active()}
                        onPress={() =>
                          void (v().installed
                            ? p.provider.static?.uninstall(v())
                            : p.provider.static?.download(v()))
                        }
                      />
                    </TableCell>
                  </TableRow>
                )}
              </Each>
            </TableBody>
          </Table>
          <If when={!!p.provider.static?.error()}>
            <View class="items-start gap-2 p-4">
              <Text class="select-text text-sm text-destructive">{p.provider.static?.error()}</Text>
              <Action label={t("retry")} onPress={() => void p.provider.static?.refresh()} />
            </View>
          </If>
          <If when={!filtered().length && !p.provider.static?.error()}>
            <Empty
              label={t(p.provider.static?.loading() ? "loading" : search() ? "noResults" : "empty")}
            />
          </If>
        </Scroll>
        <If when={transfer() && transfer()?.state !== "idle"}>
          <View class={footer}>
            <View class="min-w-0 flex-1 gap-1">
              <Text class={font}>
                {transfer()?.version} · {t(transfer()?.state ?? "idle")}{" "}
                {transfer()?.percent == null ? "" : Math.round(transfer()!.percent!) + "%"}
              </Text>
              <Progress
                value={transfer()?.percent ?? undefined}
                accessibilityLabel={t("download")}
                trackClass="h-1.5 rounded-full bg-muted"
                indicatorClass="h-full rounded-full bg-primary"
              />
              <Text class={faint}>
                {t("downloadSize", {
                  bytes: bytes(transfer()?.bytes ?? 0),
                  speed: bytes(transfer()?.speed ?? 0),
                })}
                {transfer()?.total ? " / " + bytes(transfer()!.total!) : ""}
              </Text>
              <If when={!!transfer()?.error}>
                <Text class="select-text text-xs text-destructive">{transfer()?.error}</Text>
              </If>
            </View>
            <If when={p.provider.static?.active()}>
              <Action label={t("cancel")} onPress={() => void p.provider.static?.cancel()} />
            </If>
            <If when={["error", "cancelled"].includes(transfer()?.state ?? "")}>
              <Action
                label={t("retry")}
                onPress={() => {
                  const v = p.provider.static
                    ?.catalog()
                    .find((v) => v.version === transfer()?.version)
                  if (v) void p.provider.static?.download(v)
                }}
              />
            </If>
          </View>
        </If>
      </If>
    </View>
  )
}
