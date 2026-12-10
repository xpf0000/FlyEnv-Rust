import { Scroll, signal, Text, View, windowSize } from "nsh"
import {
  Button,
  Dialog,
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "nsh/base"
import { t } from "../../lang/index"
import {
  Action,
  Badge,
  Empty,
  faint,
  Field,
  font,
  Header,
  IconButton,
  panel,
  row,
  Tip,
} from "../UI/index"
import type { InstalledVersion, ServiceManagerProvider } from "./Provider"

export default function ServiceManager<Item extends InstalledVersion>(p: {
  provider: ServiceManagerProvider<Item>
  onVersions?: () => void
}) {
  const service = () => p.provider.service?.status()
  const running = () => service()?.state === "running"
  const busy = () => p.provider.service?.busy() ?? false
  const detail = signal<Item | null>(null)
  const wide = () => {
    const width = windowSize().width
    return width >= 1150 || (width < 960 && width >= 880)
  }
  const directories = signal(false),
    dirs = signal<string[]>([]),
    directory = signal(""),
    note = signal("")
  const openDetail = (v: Item) => {
    note.set(p.provider.notes?.get(v.bin) ?? "")
    detail.set(v)
  }
  const editDirs = () => {
    dirs.set([...(p.provider.directories?.get() ?? [])])
    directory.set("")
    directories.set(true)
  }
  const add = () => {
    const path = directory().trim()
    if (path && !dirs().includes(path)) dirs.set([...dirs(), path])
    directory.set("")
  }
  return (
    <View class={panel}>
      <Header
        label={p.provider.name}
        right={
          <IconButton
            id="service-refresh"
            label={t("refresh")}
            name="icon_refresh"
            disabled={p.provider.fetching()}
            onPress={() => void p.provider.scan()}
          />
        }
      >
        <If when={!!p.provider.directories}>
          <IconButton
            name="folder"
            id="service-directories"
            label={t("customDirs")}
            onPress={editDirs}
          />
        </If>
      </Header>
      <Scroll class="flex-1">
        <Table accessibilityLabel={t("installedDir")}>
          <TableHeader>
            <TableRow class="h-[58px] items-center border-b border-border">
              <TableHead class="w-[140px] pl-9">
                <Text class="text-sm text-muted-foreground">{t("version")}</Text>
              </TableHead>
              <TableHead class="flex-1 px-3">
                <Text class="text-sm text-muted-foreground">{t("path")}</Text>
              </TableHead>
              <If when={wide()}>
                <If when={!!p.provider.notes}>
                  <TableHead class="w-[140px] px-3">
                    <Text class="text-sm text-muted-foreground">{t("note")}</Text>
                  </TableHead>
                </If>
                <TableHead class="w-[100px] items-center">
                  <Text class="text-sm text-muted-foreground">{t("env")}</Text>
                </TableHead>
                <TableHead class="w-[120px] px-3">
                  <Text class="text-sm text-muted-foreground">{t("alias")}</Text>
                </TableHead>
              </If>
              <If when={!!p.provider.service}>
                <TableHead class="w-[110px] pl-3">
                  <Text class="text-sm text-muted-foreground">{t("service")}</Text>
                </TableHead>
              </If>
              <TableHead class="w-[100px] items-center">
                <Text class="text-sm text-muted-foreground">{t("action")}</Text>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <Each of={p.provider.installations()} key={(v) => v.bin}>
              {(item) => {
                const versionClass = () =>
                  p.provider.selected() === item().bin ? "text-sm text-primary" : font
                const live = () => running() && service()?.bin === item().bin
                const testSuffix = () =>
                  item().source === "PoC" ? "poc-" + item().version : encodeURIComponent(item().bin)
                const pick = () => p.provider.selectVersion(item().bin)
                const act = (action: "start" | "stop" | "restart") => {
                  pick()
                  void p.provider.service?.run(action, item().bin)
                }
                return (
                  <TableRow class="min-h-[59px] items-center border-b border-border hover:bg-accent">
                    <TableCell class="w-[140px] pl-9">
                      <Button
                        testID={"select-" + testSuffix()}
                        onPress={pick}
                        accessibilityLabel={item().version}
                        class="h-10 justify-center"
                      >
                        <Text class={versionClass()}>{item().version}</Text>
                      </Button>
                    </TableCell>
                    <TableCell class="flex-1 min-w-0 px-3">
                      <Button
                        onPress={() => openDetail(item())}
                        tooltip={<Tip text={item().bin} />}
                        class="h-10 justify-center"
                      >
                        <Text class={versionClass()} style={{ numberOfLines: 1 }}>
                          {item().installDir}
                        </Text>
                      </Button>
                    </TableCell>
                    <If when={wide()}>
                      <If when={!!p.provider.notes}>
                        <TableCell class="w-[140px] px-3">
                          <Button
                            onPress={() => openDetail(item())}
                            accessibilityLabel={t("editNote")}
                            class="h-8 justify-center"
                          >
                            <Text class={faint} style={{ numberOfLines: 1 }}>
                              {p.provider.notes?.get(item().bin) ?? ""}
                            </Text>
                          </Button>
                        </TableCell>
                      </If>
                      <TableCell class="w-[100px] items-center">
                        <Text class="text-sm text-success">{item().inPath ? "✓" : ""}</Text>
                      </TableCell>
                      <TableCell class="w-[120px] px-3">
                        <Text class={faint} style={{ numberOfLines: 1 }}>
                          {item().aliases?.join(", ")}
                        </Text>
                      </TableCell>
                    </If>
                    <If when={!!p.provider.service}>
                      <TableCell class="w-[110px] pl-2">
                        <View class={row}>
                          <IconButton
                            name={live() ? "stop2" : "play"}
                            id={"service-" + (live() ? "stop" : "start") + "-" + testSuffix()}
                            disabled={busy() || (!live() && running())}
                            label={live() ? t("stop") : t("start")}
                            onPress={() => act(live() ? "stop" : "start")}
                          />
                          <If when={live()}>
                            <IconButton
                              name="icon_refresh"
                              label={t("restart")}
                              disabled={busy()}
                              onPress={() => act("restart")}
                            />
                          </If>
                        </View>
                      </TableCell>
                    </If>
                    <TableCell class="w-[100px] items-center">
                      <IconButton
                        id={"details-" + testSuffix()}
                        name="more1"
                        label={t("details")}
                        onPress={() => openDetail(item())}
                      />
                    </TableCell>
                  </TableRow>
                )
              }}
            </Each>
          </TableBody>
        </Table>
        <If when={!p.provider.installations().length}>
          <Empty
            label={t(p.provider.fetching() ? "loading" : "noInstallations", { module: p.provider.name })}
            action={
              <If when={!p.provider.fetching() && !!p.onVersions}>
                <Action label={t("browseVersions")} onPress={() => p.onVersions?.()} />
              </If>
            }
          />
        </If>
      </Scroll>
      <If when={service()?.error}>
        <Text class="select-text px-3 py-2 text-sm text-destructive">{service()?.error}</Text>
      </If>
      <If when={!!p.provider.service}>
        <View class="h-10 flex-row items-center gap-2 border-t border-border px-3">
          <Badge label={t(service()?.state ?? "unknown")} ok={running()} />
          <If when={service()?.pid}>
            <Text class={faint}>PID {service()?.pid}</Text>
          </If>
        </View>
      </If>
      <Dialog
        open={!!detail()}
        onOpenChange={() => detail.set(null)}
        animation="fade"
        accessibilityLabel={t("details")}
        backdropClass="bg-overlay"
        class="rounded-lg border border-border bg-card p-5"
      >
        <View class="gap-3" style={{ width: Math.min(520, windowSize().width - 70) }}>
          <Text class="text-base font-semibold text-foreground">
            {p.provider.name} {detail()?.version}
          </Text>
          <Each
            of={[
              ["binary", detail()?.bin],
              ["sourceDir", detail()?.installDir],
              ["source", detail()?.source],
              ["env", detail()?.inPath ? "PATH" : "—"],
              ["alias", detail()?.aliases?.join(", ") || "—"],
              ...(detail() ? (p.provider.extraDetails?.(detail()!) ?? []) : []),
            ]}
          >
            {(v) => (
              <View class="gap-1">
                <Text class={faint}>{t(v()[0] ?? "")}</Text>
                <Text class={"select-text " + font}>{v()[1]}</Text>
              </View>
            )}
          </Each>
          <If when={!!p.provider.notes}>
            <View class="flex-row items-center gap-2">
              <Field placeholder={t("note")} value={note()} onChange={(v) => note.set(v)} />
              <Action
                label={t("save")}
                onPress={() => {
                  const bin = detail()?.bin
                  if (bin)
                    void p.provider.notes
                      ?.save(bin, note())
                      .then(() => detail.set(null))
                      .catch(() => {})
                }}
              />
            </View>
          </If>
          <View class="flex-row justify-end">
            <Action label={t("close")} onPress={() => detail.set(null)} />
          </View>
        </View>
      </Dialog>
      <Dialog
        open={directories()}
        onOpenChange={() => directories.set(false)}
        animation="fade"
        accessibilityLabel={t("customDirs")}
        backdropClass="bg-overlay"
        class="rounded-lg border border-border bg-card p-5"
      >
        <View class="gap-3" style={{ width: Math.min(560, windowSize().width - 64) }}>
          <Text class="text-base font-semibold text-foreground">{t("customDirs")}</Text>
          <Each of={dirs()} key={(v) => v}>
            {(dir) => (
              <View class={row}>
                <Text class={"select-text " + font + " flex-1"}>{dir()}</Text>
                <Action
                  label={t("remove")}
                  onPress={() => dirs.update((list) => list.filter((v) => v !== dir()))}
                />
              </View>
            )}
          </Each>
          <View class={row}>
            <Field
              placeholder={t("directory")}
              value={directory()}
              onChange={(v) => directory.set(v)}
              onSubmit={add}
            />
            <Action label={t("add")} disabled={!directory().trim()} onPress={add} />
          </View>
          <View class="flex-row justify-end gap-2">
            <Action label={t("cancel")} onPress={() => directories.set(false)} />
            <Action
              primary
              label={t("save")}
              onPress={() => {
                if (directory().trim()) add()
                void p.provider.directories
                  ?.save(dirs())
                  .then(() => directories.set(false))
                  .catch(() => {})
              }}
            />
          </View>
        </View>
      </Dialog>
    </View>
  )
}
