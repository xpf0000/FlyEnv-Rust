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
import { t } from "./i18n"
import { Action, Badge, Empty, faint, Field, font, Header, IconButton, panel, row, Tip } from "./ui"
import {
  fetching,
  installations,
  running,
  scan,
  selected,
  selectVersion,
  profile,
  saveNote,
  saveDirs,
  service,
  serviceAction,
  serviceBusy,
} from "./store"
import type { Installation } from "./bridge"

export default function NginxService(p: { onVersions: () => void }) {
  const detail = signal<Installation | null>(null)
  const wide = () => {
    const width = windowSize().width
    return width >= 1150 || (width < 960 && width >= 880)
  }
  const directories = signal(false),
    dirs = signal<string[]>([]),
    directory = signal(""),
    note = signal("")
  const openDetail = (v: Installation) => {
    note.set(profile().notes[v.bin] || "")
    detail.set(v)
  }
  const editDirs = () => {
    dirs.set([...profile().dirs])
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
        label="Nginx"
        right={
          <IconButton
            id="service-refresh"
            label={t("refresh")}
            name="icon_refresh"
            disabled={fetching()}
            onPress={() => void scan()}
          />
        }
      >
        <IconButton
          name="folder"
          id="service-directories"
          label={t("customDirs")}
          onPress={editDirs}
        />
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
                <TableHead class="w-[140px] px-3">
                  <Text class="text-sm text-muted-foreground">{t("note")}</Text>
                </TableHead>
                <TableHead class="w-[100px] items-center">
                  <Text class="text-sm text-muted-foreground">{t("env")}</Text>
                </TableHead>
                <TableHead class="w-[120px] px-3">
                  <Text class="text-sm text-muted-foreground">{t("alias")}</Text>
                </TableHead>
              </If>
              <TableHead class="w-[110px] pl-3">
                <Text class="text-sm text-muted-foreground">{t("service")}</Text>
              </TableHead>
              <TableHead class="w-[100px] items-center">
                <Text class="text-sm text-muted-foreground">{t("action")}</Text>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <Each of={installations()} key={(v) => v.bin}>
              {(item) => {
                const versionClass = () => selected() === item().bin ? "text-sm text-primary" : font
                const live = () => running() && service()?.bin === item().bin
                const testSuffix = () =>
                  item().source === "PoC" ? "poc-" + item().version : encodeURIComponent(item().bin)
                const pick = () => selectVersion(item().bin)
                const act = (action: "start" | "stop" | "restart") => {
                  pick()
                  void serviceAction(action, item().bin)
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
                        <Text
                          class={versionClass()}
                        >
                          {item().version}
                        </Text>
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
                      <TableCell class="w-[140px] px-3">
                        <Button
                          onPress={() => openDetail(item())}
                          accessibilityLabel={t("editNote")}
                          class="h-8 justify-center"
                        >
                          <Text class={faint} style={{ numberOfLines: 1 }}>
                            {profile().notes[item().bin] || ""}
                          </Text>
                        </Button>
                      </TableCell>
                      <TableCell class="w-[100px] items-center">
                        <Text class="text-sm text-success">{item().inPath ? "✓" : ""}</Text>
                      </TableCell>
                      <TableCell class="w-[120px] px-3">
                        <Text class={faint} style={{ numberOfLines: 1 }}>
                          {item().aliases?.join(", ")}
                        </Text>
                      </TableCell>
                    </If>
                    <TableCell class="w-[110px] pl-2">
                      <View class={row}>
                        <IconButton
                          name={live() ? "stop2" : "play"}
                          id={"service-" + (live() ? "stop" : "start") + "-" + testSuffix()}
                          disabled={serviceBusy() || (!live() && running())}
                          label={live() ? t("stop") : t("start")}
                          onPress={() => act(live() ? "stop" : "start")}
                        />
                        <If when={live()}>
                          <IconButton
                            name="icon_refresh"
                            label={t("restart")}
                            disabled={serviceBusy()}
                            onPress={() => act("restart")}
                          />
                        </If>
                      </View>
                    </TableCell>
                    <TableCell class="w-[100px] items-center">
                      <IconButton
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
        <If when={!installations().length}>
          <Empty
            label={t(fetching() ? "loading" : "noVersion")}
            action={
              <If when={!fetching()}>
                <Action label={t("browseVersions")} onPress={p.onVersions} />
              </If>
            }
          />
        </If>
      </Scroll>
      <If when={service()?.error}>
        <Text class="select-text px-3 py-2 text-sm text-destructive">{service()?.error}</Text>
      </If>
      <View class="h-10 flex-row items-center gap-2 border-t border-border px-3">
        <Badge label={t(service()?.state ?? "unknown")} ok={running()} />
        <If when={service()?.pid}>
          <Text class={faint}>PID {service()?.pid}</Text>
        </If>
      </View>
      <Dialog
        open={!!detail()}
        onOpenChange={() => detail.set(null)}
        animation="fade"
        accessibilityLabel={t("details")}
        backdropClass="bg-overlay"
        class="rounded-lg border border-border bg-card p-5"
      >
        <View class="gap-3" style={{ width: Math.min(520, windowSize().width - 70) }}>
          <Text class="text-base font-semibold text-foreground">Nginx {detail()?.version}</Text>
          <Each
            of={[
              ["binary", detail()?.bin],
              ["sourceDir", detail()?.installDir],
              ["source", detail()?.source],
              ["env", detail()?.inPath ? "PATH" : "—"],
              ["alias", detail()?.aliases?.join(", ") || "—"],
              ["config", detail()?.configPath],
              ["accessPath", detail()?.accessLog],
              ["errorPath", detail()?.errorLog],
            ]}
          >
            {(v) => (
              <View class="gap-1">
                <Text class={faint}>{t(v()[0] ?? "")}</Text>
                <Text class={"select-text " + font}>{v()[1]}</Text>
              </View>
            )}
          </Each>
          <View class="flex-row items-center gap-2">
            <Field placeholder={t("note")} value={note()} onChange={(v) => note.set(v)} />
            <Action
              label={t("save")}
              onPress={() => {
                const bin = detail()?.bin
                if (bin)
                  void saveNote(bin, note())
                    .then(() => detail.set(null))
                    .catch(() => {})
              }}
            />
          </View>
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
                void saveDirs(dirs())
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
