import { cleanup, openUrl, platform, Scroll, signal, Text, View } from "nsh"
import { Progress, Table, TableHeader, TableHead, TableBody, TableRow, TableCell } from "nsh/base"
import { nginx, watchDownload, type Download, type Version } from "./bridge"
import { t } from "./i18n"
import { fail, scan } from "./store"
import {
  Action,
  confirm,
  Empty,
  faint,
  Field,
  font,
  footer,
  Header,
  IconButton,
  panel,
  Segments,
} from "./ui"

export type TerminalAction = "shell" | "install" | "uninstall" | "version"
const catalog = signal<Version[]>([])
const transfer = signal<Download | null>(null)
const loading = signal(false)
const catalogError = signal("")
let loaded = false
export async function loadCatalog() {
  if (loading()) return
  loading.set(true)
  catalogError.set("")
  try {
    catalog.set(await nginx<Version[]>("catalog"))
    loaded = true
  } catch (err) {
    catalogError.set(err instanceof Error ? err.message : String(err))
  } finally {
    loading.set(false)
  }
}
const active = () => ["downloading", "verifying", "installing"].includes(transfer()?.state ?? "")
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
export default function Versions(p: { onTerminal: (action: TerminalAction) => void }) {
  const source = signal("static"),
    search = signal(""),
    mutating = signal(false)
  if (!loaded) void loadCatalog()
  const stopWatching = watchDownload((next) => {
    const before = transfer()
    transfer.set(next)
    if (next.state === "installed" && before?.state !== "installed") {
      void scan()
      void loadCatalog()
    }
  })
  cleanup(stopWatching)
  const download = async (v: Version) => {
    if (mutating() || active()) return
    mutating.set(true)
    try {
      transfer.set(await nginx<Download>("download", { version: v.version }))
    } catch (err) {
      fail(err)
    } finally {
      mutating.set(false)
    }
  }
  const remove = async (v: Version) => {
    if (mutating() || !(await confirm(t("uninstall"), t("confirmRemove", { version: v.version }))))
      return
    mutating.set(true)
    try {
      await nginx("uninstall", { version: v.version, confirmed: true })
      await Promise.all([scan(), loadCatalog()])
    } catch (err) {
      fail(err)
    } finally {
      mutating.set(false)
    }
  }
  const brew = async (action: "install" | "uninstall" | "version") => {
    if (
      action === "version" ||
      (await confirm("Homebrew", t("confirmBrew", { command: "brew " + action + " nginx" })))
    )
      p.onTerminal(action)
  }
  const filtered = () => catalog().filter((v) => v.version.includes(search().trim()))
  return (
    <View class={panel}>
      <Header
        right={
          <IconButton
            id="catalog-refresh"
            name="icon_refresh"
            label={t("refresh")}
            disabled={loading()}
            onPress={() => void loadCatalog()}
          />
        }
      >
        <Segments
          value={source()}
          onChange={(v) => source.set(v)}
          items={
            platform.os === "windows"
              ? [{ value: "static", title: "Static" }]
              : [
                  { value: "static", title: "Static" },
                  { value: "brew", title: "Homebrew" },
                ]
          }
        />
        <IconButton
          name="http"
          label="nginx.org"
          onPress={() => {
            void openUrl("https://nginx.org/en/download.html").catch(fail)
          }}
        />
      </Header>
      <If
        when={source() === "static"}
        else={
          <View class="gap-4 p-4">
            <Text class={font}>Homebrew · nginx</Text>
            <View class="flex-row flex-wrap gap-2">
              <Action
                id="brew-version"
                label={t("brewVersion")}
                onPress={() => void brew("version")}
              />
              <Action id="brew-install" label={t("install")} onPress={() => void brew("install")} />
              <Action
                id="brew-uninstall"
                label={t("uninstall")}
                onPress={() => void brew("uninstall")}
              />
              <Action id="brew-shell" label={t("terminal")} onPress={() => p.onTerminal("shell")} />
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
                        disabled={mutating() || active()}
                        onPress={() => void (v().installed ? remove(v()) : download(v()))}
                      />
                    </TableCell>
                  </TableRow>
                )}
              </Each>
            </TableBody>
          </Table>
          <If when={!!catalogError()}>
            <View class="items-start gap-2 p-4">
              <Text class="select-text text-sm text-destructive">{catalogError()}</Text>
              <Action label={t("retry")} onPress={() => void loadCatalog()} />
            </View>
          </If>
          <If when={!filtered().length && !catalogError()}>
            <Empty label={t(loading() ? "loading" : search() ? "noResults" : "empty")} />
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
            <If when={active()}>
              <Action
                label={t("cancel")}
                onPress={() =>
                  void nginx<Download>("cancel")
                    .then((v) => transfer.set(v))
                    .catch(fail)
                }
              />
            </If>
            <If when={["error", "cancelled"].includes(transfer()?.state ?? "")}>
              <Action
                label={t("retry")}
                onPress={() => {
                  const v = catalog().find((v) => v.version === transfer()?.version)
                  if (v) void download(v)
                }}
              />
            </If>
          </View>
        </If>
      </If>
    </View>
  )
}
