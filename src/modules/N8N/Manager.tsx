import { userText } from "./UserLang"
import { Image, openUrl, reduceMotion, Scroll, Text, untracked, View } from "nsh"
import { Button, Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "nsh/base"
import installedIcon from "../../../assets/icons/ok.svg"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { createManagedTask } from "../../components/Terminal/ManagedTask"
import { button, font, panel } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { createVersionList } from "./ManagerState"
import type { Operations } from "./Wire"

registerMessages("n8nManager", {
  loading: ["Getting available versions...", "可用版本获取中..."],
  empty: ["No available version", "无可用版本"],
  docs: ["n8n npm installation guide", "n8n npm 安装文档"],
})

const docs = "https://docs.n8n.io/hosting/installation/npm/"
const heading = "text-sm text-muted-foreground font-semibold"
const row = "flex-row items-center h-[49.2px] border-b border-border/60"
const centered = "w-[150px] shrink-0 items-center justify-center"
const link = "group items-center justify-center rounded active:opacity-70 focus-visible:outline disabled:opacity-40"

export function createManager(
  current: () => boolean,
  installed: () => string[],
  refresh: () => Promise<unknown>,
  ensureInstalled: () => Promise<unknown> = async () => {},
) {
  let disposed = false
  const alive = () => !disposed && current()
  const client = new ModuleClient<Installation, Operations>("n8n")
  const task = createManagedTask("n8n", alive, () => "n8n", "npm", "n8n-task")
  const list = createVersionList({
    current: alive, installed, busy: task.active, ensureInstalled, fail,
    fetch: () => client.specific("fetchAllOnlineVersion", {}),
  })
  const inUse = () => task.active() || list.fetching()

  function run(version: string) {
    if (!alive() || inUse() || !list.versions().some(item => item.version === version)) return
    const remove = list.installed(version)
    task.start(size => client.specific("openTerminal", {
      ...size, version, installed: remove, confirmed: !size.resumeOnly,
    }), () => { void refresh().catch(error => { if (alive()) fail(error) }) })
  }

  function Versions() {
    return <>
      <Scroll class={list.versions().length ? "flex-1 min-h-0" : "h-[49.2px] shrink-0"}>
        <Table accessibilityLabel="n8n">
          <TableHeader>
            <TableRow class={row}>
              <TableHead class="flex-1 min-w-0 px-3"><Text class={heading}>{t("version")}</Text></TableHead>
              <TableHead class={centered}><Text class={heading}>{t("isInstalled")}</Text></TableHead>
              <TableHead class={centered}><Text class={heading}>{t("action")}</Text></TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <Each of={list.versions()} key={item => item.version}>{item => {
              const version = item().version
              const present = () => list.installed(version)
              const action = () => present() ? "uninstall" : "install"
              return <TableRow class={row + " hover:bg-accent"}>
                <TableCell class="flex-1 min-w-0 px-3">
                  <Text class={font + " pl-6 truncate"}>{version}</Text>
                </TableCell>
                <TableCell class={centered}>
                  <If when={present()}>
                    <Image accessibilityLabel={t("installed")} src={installedIcon} class="size-[18px] tint-success" />
                  </If>
                </TableCell>
                <TableCell class={centered}>
                  <Button testID={"n8n-" + action() + "-" + version} class={link + " px-[3px] h-6"}
                    accessibilityLabel={t(action()) + " n8n " + version}
                    disabled={inUse()} onPress={() => run(version)}>
                    <Text class="text-sm font-medium text-primary group-hover:opacity-80">{t(action())}</Text>
                  </Button>
                </TableCell>
              </TableRow>
            }}</Each>
          </TableBody>
        </Table>
      </Scroll>
      <If when={!list.versions().length}>
        <View testID="n8n-versions-empty" class="flex-1 items-center justify-center">
          <Text class="text-sm text-muted-foreground">{t(list.fetching() ? "n8nManager.loading" : "n8nManager.empty")}</Text>
        </View>
      </If>
    </>
  }

  function page() {
    untracked(() => { void list.load() })
    return <View testID="n8n-versions" class={panel + " shadow-md"}>
      <View class="shrink-0 flex-row items-center justify-between px-3 py-3.5 border-b border-border">
        <View class="flex-row items-center">
          <Text class={font}>n8n</Text>
          <Button testID="n8n-docs" accessibilityLabel={t("n8nManager.docs")} class={link + " w-9 h-[26px] pl-2.5"}
            onPress={() => void openUrl(docs).catch(fail)}>
            <Image src={icon("http")} class="size-5 tint-dialog-foreground group-hover:tint-primary" />
          </Button>
        </View>
        <Button testID="n8n-refresh-versions" accessibilityLabel={t("refresh")} class={link + " size-[30px]"}
          disabled={inUse()} onPress={() => void list.load(true)}>
          <Image src={icon("icon_refresh")} class={"size-6 tint-dialog-foreground group-hover:tint-primary" +
            (list.fetching() && !reduceMotion() ? " animate-spin" : "")} />
        </Button>
      </View>
      <If when={task.active()} else={<Versions />}>
        <View class="flex-1 min-h-0 overflow-hidden p-2">{task.terminal()}</View>
        <View class="shrink-0 flex-row items-center h-[69px] px-5 border-t border-border">
          <If when={task.finished()} else={
            <Button testID="n8n-cancel" class={button + " h-8 px-[15px] border border-form-border bg-onboarding-card"}
              onPress={task.cancel}><Text class={font}>{t("cancel")}</Text></Button>
          }>
            <Button testID="n8n-confirm" class={button + " h-8 px-4 bg-primary hover:bg-primary-hover"}
              onPress={task.confirm}><Text class="text-sm font-medium text-primary-foreground">{userText("confirm")}</Text></Button>
          </If>
        </View>
      </If>
    </View>
  }

  return { page, inUse, active: task.active, dispose() { disposed = true; task.dispose() } }
}
