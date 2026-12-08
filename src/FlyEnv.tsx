import {
  cleanup,
  colorScheme,
  Image,
  List,
  platform,
  Scroll,
  signal,
  Text,
  View,
  windowSize,
} from "nsh"
import { Button, Dialog, Toast } from "nsh/base"
import { Application } from "nsh/desktop"
import { request } from "./bridge"
import { Configuration, dirty, Logs } from "./Files"
import { t, locale, localeOptions } from "./i18n"
import { groups, modules } from "./navigation"
import NginxService from "./NginxService"
import { accents, applySettings, saveSettings, settings, type Preferences } from "./preferences"
import {
  fail,
  loadProfile,
  message,
  notice,
  notices,
  notify,
  refreshStatus,
  running,
  scan,
  selected,
  service,
  serviceAction,
  serviceBusy,
  toggleService,
} from "./store"
import TerminalPanel from "./Terminal"
import Versions, { loadCatalog, type TerminalAction } from "./Versions"
import {
  Action,
  ChoiceField,
  confirm,
  Empty,
  faint,
  font,
  Glyph,
  Header,
  IconButton,
  panel,
  Segments,
  Tip,
  Toggle,
} from "./ui"
import { images } from "./icons"

type NavRow = {
  id: string
  en: string
  zh: string
  icon?: string
  service?: boolean
  header?: boolean
}
const osName = platform.os === "macos" ? "macOS" : platform.os === "windows" ? "Windows" : "Linux"
const navRows: NavRow[] = []
for (const g of groups) {
  const list = modules.filter(
    (v) => v.group === g.id && (!v.platforms || v.platforms.includes(osName)),
  )
  if (list.length) navRows.push({ ...g, id: "group-" + g.id, header: true }, ...list)
}
const activePage = signal("nginx"),
  tab = signal("service")
const translation = (r: { en: string; zh: string }) => (locale() === "zh-CN" ? r.zh : r.en)
const ngTabs = ["service", "versions", "config", "errorLog", "accessLog"]
function Settings() {
  const update = (changes: Partial<Preferences>) =>
    void saveSettings({ ...settings(), ...changes }).catch(fail)
  return (
    <View class={panel}>
      <Header label={t("general")} />
      <Scroll class="flex-1">
        <View class="gap-6 p-5">
          <View class="flex-row items-center gap-3">
            <Image src={images.logo} class="size-10" />
            <Text class="text-lg font-semibold text-foreground">FlyEnv</Text>
          </View>
          <View class="gap-2">
            <Text class={font}>{t("language")}</Text>
            <ChoiceField
              id="settings-language"
              label={t("language")}
              items={localeOptions}
              value={locale()}
              onChange={(v) => update({ locale: v as Preferences["locale"] })}
            />
          </View>
          <View class="gap-2">
            <Text class={font}>{t("theme")}</Text>
            <ChoiceField
              id="settings-theme"
              label={t("theme")}
              items={["system", "light", "dark"].map((value) => ({ value, title: t(value) }))}
              value={settings().theme}
              onChange={(v) => update({ theme: v as Preferences["theme"] })}
            />
          </View>
          <View class="gap-2">
            <Text class={font}>{t("accent")}</Text>
            <View class="flex-row gap-2">
              <Each of={Object.entries(accents)} key={(v) => v[0]}>
                {(v) => (
                  <Button
                    testID={"accent-" + v()[0]}
                    accessibilityLabel={t(v()[0])}
                    tooltip={<Tip text={t(v()[0])} />}
                    selected={v()[1] === settings().accent}
                    class="size-8 items-center justify-center rounded-full border border-border active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring"
                    style={{ backgroundColor: v()[1] }}
                    onPress={() => update({ accent: v()[1] })}
                  >
                    <Text class="text-sm text-primary-foreground">
                      {settings().accent === v()[1] ? "✓" : ""}
                    </Text>
                  </Button>
                )}
              </Each>
            </View>
          </View>
        </View>
      </Scroll>
    </View>
  )
}
let exitRequest: Promise<void> | undefined
async function confirmExit() {
  if (
    !(await confirm(
      t("exit"),
      dirty() ? t("modified") + " · " + t("exitConfirm") : t("exitConfirm"),
    ))
  )
    return
  if (serviceBusy()) {
    notify("busy")
    return
  }
  if (running() && !(await serviceAction("stop", service()?.bin ?? selected()))) return
  await request("terminal.closeAll", {})
  Application.quit()
}
export function requestExit(): Promise<void> {
  if (!exitRequest)
    exitRequest = confirmExit()
      .catch(fail)
      .finally(() => {
        exitRequest = undefined
      })
  return exitRequest
}
export default function FlyEnv() {
  const manualFold = signal(false),
    folded = () => manualFold() || windowSize().width < 960
  const activity = signal(false)
  const terminal = signal<TerminalAction | null>(null)
  const knownSessions = signal<TerminalAction[]>([])
  const chooseSession = signal(false),
    resumeOnly = signal(false)
  let alive = true
  const packages = new Map<TerminalAction, { id: number; reading: boolean; done: boolean }>()
  const packageFinished = (action: TerminalAction, id: number, code: number) => {
    const session = packages.get(action)
    if (!session || session.id !== id || session.done || !alive) return
    session.done = true
    notify("packageChanged", undefined, code !== 0, { code })
    void loadCatalog()
    void scan()
  }
  const checkHiddenPackages = () => {
    for (const [action, session] of packages) {
      if (action === terminal() || session.done || session.reading) continue
      session.reading = true
      // A cursor past the last frame reads only the exit status, preserving all PTY output.
      void request<{ code: number | null }>("terminal.read", {
        id: session.id,
        after: Number.MAX_SAFE_INTEGER,
      })
        .then(({ code }) => {
          if (code !== null) packageFinished(action, session.id, code)
        })
        .catch((err) => {
          if (
            alive &&
            err instanceof Error &&
            err.message === "terminal.session_missing" &&
            packages.get(action) === session
          ) {
            packages.delete(action)
            knownSessions.update((items) => items.filter((item) => item !== action))
          }
        })
        .finally(() => {
          session.reading = false
        })
    }
  }
  const showTerminal = (action: TerminalAction, resume = false) => {
    chooseSession.set(false)
    resumeOnly.set(resume)
    terminal.set(action)
  }
  const openTerminal = () => {
    const sessions = knownSessions()
    if (!sessions.length) showTerminal("shell")
    else chooseSession.set(true)
  }
  const navigate = (id: string) => {
    activePage.set(id)
    terminal.set(null)
  }
  void request<Preferences>("settings.get")
    .then((p) => {
      if (alive) applySettings(p)
    })
    .catch(fail)
  void refreshStatus()
  void loadProfile()
  const clock = setInterval(() => {
    void refreshStatus()
    checkHiddenPackages()
  }, 1500)
  cleanup(() => {
    alive = false
    clearInterval(clock)
  })
  const menuButton = (v: () => NavRow) => (
    <View
      class={
        "h-[45px] flex-row items-center rounded-md hover:bg-accent " +
        (activePage() === v().id ? "bg-selected" : "")
      }
      style={{ paddingHorizontal: folded() ? 0 : 12 }}
    >
      <Button
        testID={"nav-" + v().id}
        onPress={() => navigate(v().id)}
        selected={activePage() === v().id}
        accessibilityLabel={translation(v())}
        tooltip={folded() ? <Tip text={translation(v())} /> : undefined}
        class="h-full flex-1 min-w-0 flex-row items-center rounded-md focus-visible:ring-2 focus-visible:ring-ring"
      >
        <View class="justify-center items-center" style={{ width: folded() ? 45 : 36 }}>
          <Glyph
            name={v().icon ?? "module"}
            size={20}
            active={activePage() === v().id && colorScheme() !== "dark"}
          />
        </View>
        <If when={!folded()}>
          <Text
            class={
              (activePage() === v().id && colorScheme() !== "dark"
                ? "text-primary"
                : "text-foreground") + " text-sm flex-1 min-w-0"
            }
            style={{ numberOfLines: 1 }}
          >
            {translation(v())}
          </Text>
        </If>
      </Button>
      <If when={!!v().service && !folded()}>
        <Toggle
          id={"switch-" + v().id}
          checked={v().id === "nginx" && running()}
          disabled={v().id !== "nginx" || !selected() || serviceBusy() || !service()}
          label={v().id === "nginx" ? t("group") : t("unmigrated", { module: translation(v()) })}
          onChange={toggleService}
        />
      </If>
    </View>
  )
  const selectedModule = () => modules.find((v) => v.id === activePage())
  return (
    <View class="flex-1 min-w-0 flex-row bg-background">
      <View class="bg-sidebar" style={{ width: folded() ? 45 : 280 }}>
        <View
          class={
            (folded() ? "items-center gap-1" : "flex-row items-center justify-between") +
            " px-3 pb-2"
          }
          style={{ paddingTop: 32 }}
        >
          <IconButton name="exit" label={t("exit")} onPress={() => void requestExit()} />
          <IconButton name="log" label={t("lastAction")} onPress={() => activity.set(true)} />
          <IconButton
            name="switch"
            label={t("group")}
            disabled={!selected() || serviceBusy() || !service()}
            onPress={toggleService}
          />
          <IconButton
            name={folded() ? "expand" : "fold"}
            label={t(folded() ? "expand" : "collapse")}
            disabled={windowSize().width < 960}
            onPress={() => manualFold.update((v) => !v)}
          />
        </View>
        <List
          each={folded() ? navRows.filter((v) => !v.header) : navRows}
          keyExtractor={(v) => v.id}
          estimatedItemSize={45}
          initialScrollIndex={Math.max(0, navRows.findIndex((v) => v.id === "nginx") - 7)}
          class="flex-1 min-h-0"
          contentStyle={{ paddingHorizontal: folded() ? 0 : 12 }}
        >
          {(v) => (
            <If when={v().header} else={menuButton(v)}>
              <View class="h-[45px] flex-row items-center gap-3 px-1">
                <Text class={faint}>{translation(v())}</Text>
                <View class="h-px flex-1 bg-border" />
              </View>
            </If>
          )}
        </List>
        <View class="border-t border-border pb-2" style={{ paddingHorizontal: folded() ? 0 : 12 }}>
          {menuButton(() => ({
            id: "settings",
            en: t("settings"),
            zh: t("settings"),
            icon: "setup",
          }))}
        </View>
      </View>
      <View
        class="min-w-0 flex-1 bg-background"
        style={{ paddingLeft: 14, paddingRight: 22, paddingTop: 20, paddingBottom: 20, gap: 20 }}
      >
        <If
          when={terminal()}
          else={
            <If
              when={activePage() === "nginx"}
              else={
                <If
                  when={activePage() === "settings"}
                  else={
                    <View class={panel}>
                      <Header
                        label={selectedModule() ? translation(selectedModule()!) : activePage()}
                      />
                      <Empty
                        label={t("unmigrated", {
                          module: selectedModule() ? translation(selectedModule()!) : activePage(),
                        })}
                      />
                    </View>
                  }
                >
                  <Settings />
                </If>
              }
            >
              <Segments
                id="nginx-tabs"
                value={tab()}
                items={ngTabs.map((value) => ({ value, title: t(value) }))}
                onChange={(v) => tab.set(v)}
              />
              <If when={tab() === "service"}>
                <NginxService onVersions={() => tab.set("versions")} />
              </If>
              <If when={tab() === "versions"}>
                <Versions onTerminal={showTerminal} />
              </If>
              <If when={tab() === "config"}>
                <Configuration />
              </If>
              <If when={tab() === "errorLog"}>
                <Logs kind="error" />
              </If>
              <If when={tab() === "accessLog"}>
                <Logs kind="access" />
              </If>
            </If>
          }
        >
          {(action) => {
            const sessionAction = action()
            let sessionId: number | undefined
            const isPackage = sessionAction === "install" || sessionAction === "uninstall"
            return (
              <TerminalPanel
                action={sessionAction}
                theme={() => (colorScheme() === "dark" ? "dark" : "light")}
                locale={locale}
                invoke={request}
                resumeOnly={resumeOnly()}
                confirmed={
                  !resumeOnly() && (sessionAction === "install" || sessionAction === "uninstall")
                }
                onOpened={(id) => {
                  const key = sessionAction
                  sessionId = id
                  if (isPackage && packages.get(key)?.id !== id)
                    packages.set(key, { id, reading: false, done: false })
                  knownSessions.update((s) => (s.includes(key) ? s : [...s, key]))
                }}
                onEnd={() => {
                  const key = sessionAction
                  if (packages.get(key)?.id === sessionId) packages.delete(key)
                  knownSessions.update((s) => s.filter((v) => v !== key))
                }}
                onClose={() => terminal.set(null)}
                onExit={(code) => {
                  if (isPackage && sessionId !== undefined) {
                    packageFinished(sessionAction, sessionId, code)
                    return
                  }
                  if (sessionAction !== "shell") {
                    notify("packageChanged", undefined, code !== 0, { code })
                    void loadCatalog()
                  }
                  void scan()
                }}
              />
            )
          }}
        </If>
        <If when={!terminal()}>
          <View class="absolute bottom-1 right-1">
            <IconButton
              name="terminal"
              id="terminal-open"
              label={t("terminal")}
              onPress={openTerminal}
            />
          </View>
        </If>
        <If when={notice()}>
          {(n) => (
            <Toast
              accessibilityLabel={message(n())}
              class="absolute bottom-24 right-6 flex-row items-center gap-2 rounded-lg border border-border bg-popover px-3 py-2 shadow-md"
              style={{ width: Math.min(540, windowSize().width - (folded() ? 45 : 280) - 48) }}
            >
              <Text
                class={
                  "select-text " +
                  (n().bad ? "text-destructive" : "text-popover-foreground") +
                  " text-sm flex-1 min-w-0"
                }
                style={{ numberOfLines: 4 }}
              >
                {message(n())}
              </Text>
              <IconButton id="notice-close" name="close" label={t("close")} onPress={() => notice.set(null)} />
            </Toast>
          )}
        </If>
      </View>
      <Dialog
        open={chooseSession()}
        onOpenChange={() => chooseSession.set(false)}
        animation="fade"
        accessibilityLabel={t("terminal")}
        class="rounded-lg border border-border bg-card p-4"
        backdropClass="bg-overlay"
      >
        <View class="gap-3" style={{ width: 360 }}>
          <Header
            label={t("terminal")}
            right={
              <IconButton
                name="close"
                label={t("close")}
                onPress={() => chooseSession.set(false)}
              />
            }
          />
          <Each of={knownSessions()}>
            {(key) => (
              <Action
                label={
                  key() === "shell"
                    ? t("terminal")
                    : key() === "version"
                      ? "brew --version"
                      : "brew " + key() + " nginx"
                }
                onPress={() => showTerminal(key(), true)}
              />
            )}
          </Each>
          <If when={!knownSessions().includes("shell")}>
            <Action label={t("newTerminal")} onPress={() => showTerminal("shell")} />
          </If>
        </View>
      </Dialog>
      <Dialog
        open={activity()}
        onOpenChange={() => activity.set(false)}
        animation="fade"
        accessibilityLabel={t("lastAction")}
        class="rounded-lg border border-border bg-card p-4"
        backdropClass="bg-overlay"
      >
        <View
          style={{
            width: Math.min(640, windowSize().width - 64),
            height: Math.min(420, windowSize().height - 90),
          }}
          class="gap-3"
        >
          <Header
            label={t("lastAction")}
            right={
              <IconButton name="close" label={t("close")} onPress={() => activity.set(false)} />
            }
          />
          <Scroll class="flex-1">
            <Each of={notices()}>
              {(n) => (
                <View class="gap-1 border-b border-border py-2">
                  <Text class={faint}>{n().time}</Text>
                  <Text class={"select-text " + (n().bad ? "text-sm text-destructive" : font)}>
                    {message(n())}
                  </Text>
                </View>
              )}
            </Each>
            <If when={!notices().length}>
              <Empty label={t("empty")} />
            </If>
          </Scroll>
        </View>
      </Dialog>
      <View
        testID="window-drag-region"
        desktop={{ windowDrag: true }}
        class="absolute top-0 left-0 right-0 h-[18px]"
      />
    </View>
  )
}
