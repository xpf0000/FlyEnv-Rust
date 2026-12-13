import { computed, Image, openUrl, signal, Text, View } from "nsh"
import { Button, Popover } from "nsh/base"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { font, Tip } from "../UI"
import linkIcon from "../VersionManager/link.svg"
import type { LanguageProject } from "./Wire"

import { inspectPorts, projectUrl } from "./ProjectPorts"

export function ProjectLinks(p: { project: LanguageProject; running: boolean }) {
  const ports = computed(() => inspectPorts(p.project))
  const expanded = signal(false)
  const open = (port: number, additional: boolean) => {
    expanded.set(false)
    const current = projectUrl(p.project, port, additional)
    if (current) void openUrl(current).catch(fail)
  }
  const link = (port: number) => {
    const url = "http://127.0.0.1:" + port
    return (
      <Button
        testID={"project-link-" + p.project.id + "-" + port}
        accessibilityLabel={url}
        onPress={() => open(port, false)}
        class="group h-7 min-w-0 flex-row items-center gap-2 rounded focus-visible:outline"
      >
        <Image
          src={linkIcon}
          class={p.running ? "size-[18px] tint-success" : "size-[18px] tint-foreground group-hover:tint-[#fdab1f]"}
        />
        <Text class={p.running ? "text-sm text-success" : font + " group-hover:text-[#fdab1f]"} style={{ numberOfLines: 1 }}>
          {url}
        </Text>
      </Button>
    )
  }
  return (
    <View class="flex-row items-center gap-2 min-w-0">
      <Each of={ports().primary ? [ports().primary!] : []}>{(port) => link(port())}</Each>
      <If when={!ports().primary}>
        <Text class="text-xs text-foreground opacity-70">{t("languageProjects.invalidPort")}</Text>
      </If>
      <If when={ports().extra.length > 0}>
        <Popover
          open={expanded()}
          onOpenChange={({ open }) => expanded.set(open)}
          placement="bottom"
          offset={12}
          popupClass="rounded border border-border bg-popover dark:bg-editor py-[5px] shadow-md"
          trigger={
            <Button
              testID={"project-ports-" + p.project.id}
              accessibilityLabel={t("languageProjects.morePorts")}
              class="h-7 items-center justify-center rounded focus-visible:outline"
            >
              <Text class="text-sm text-primary">{"+" + ports().extra.length}</Text>
            </Button>
          }
        >
          <View class="w-[320px]">
            <Each of={ports().extra} key={(port) => port}>
              {(port) => (
                <Button
                  testID={"project-link-" + p.project.id + "-" + port()}
                  accessibilityLabel={"http://127.0.0.1:" + port()}
                  onPress={() => open(port(), true)}
                  class="group h-8 justify-center px-4 hover:bg-dropdown-focus focus-visible:bg-dropdown-focus"
                >
                  <Text class={font + " group-hover:text-primary"}>{"http://127.0.0.1:" + port()}</Text>
                </Button>
              )}
            </Each>
            <Text class="px-4 py-[5px] text-sm leading-[22px] text-muted-foreground opacity-60">
              {t("languageProjects.additionalHint")}
            </Text>
          </View>
        </Popover>
      </If>
      <If when={ports().invalid}>
        <View
          focusable
          testID={"project-invalid-ports-" + p.project.id}
          accessibilityLabel={t("languageProjects.storedPorts")}
          tooltip={<Tip text={t("languageProjects.storedPorts")} />}
          class="size-5 items-center justify-center rounded-full border border-warning focus-visible:outline"
        >
          <Text class="text-xs text-warning">!</Text>
        </View>
      </If>
    </View>
  )
}
