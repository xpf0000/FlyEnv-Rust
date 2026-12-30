import { platform, Text, View, windowSize } from "nsh"
import { Sheet } from "nsh/base"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../Conf"
import { LogView } from "../Log"
import { Action, Empty, font, IconButton, Segments } from "../UI/index"
import { t } from "../../lang/index"
import { notify } from "../../core/Notification"
import type { ProjectDocuments } from "./ProjectDocuments"
import type { ProjectDocument } from "./Wire"

export type ProjectFileClient = Pick<ModuleClient, "configToolsFor" | "readLog" | "clearLog" | "revealLog">

export function ProjectFileDrawer(p: { files: ProjectDocuments; client: ProjectFileClient; runtimeProjects?: boolean }) {
  const state = p.files
  const runtime = p.runtimeProjects && platform.os === "macos"
  const environment = () => state.active()?.group === "environment"
  const title = () => t(environment() ? "languageProjects.projectEnvironment" :
    state.active()?.group === "configs" ? "config" : "accessLog")
  const fileName = (file: ProjectDocument, index: number) => {
    if (state.active()?.group === "logs") {
      if (!index && file.name === "stdout") return t("accessLog")
      if (index === 1 && file.name === "stderr") return t("errorLog")
    }
    return file.name || file.path
  }
  const configTools = (file: ProjectDocument) => {
    const tools = p.client.configToolsFor(file.key, runtime)
    if (!runtime && !(environment() && platform.os === "windows")) return tools
    // ConfSetup uses the imported text as the comparison baseline while the
    // revision and destination still refer to the originally opened file.
    const filter = environment() ? "ps1" : file.path.split(".").pop() || "ini"
    return {
      ...tools,
      compareWithImported: true,
      // ConfigViewer has no module-level default. File-only views omit it.
      defaultAvailable: async () => false,
      exportFile: (_name: string, text: string) => tools.exportFile("apache.conf", text, filter),
    }
  }
  const retry = () => {
    const target = state.active()
    if (target) void state.open(target.id, target.group)
  }
  return (
    <Sheet
      open={!!state.active()}
      side="right"
      onOpenChange={(event) => {
        if (!event.open) void state.close()
      }}
      accessibilityLabel={title()}
      popupStyle={{ width: Math.round(windowSize().width * 0.75) }}
      popupClass="bg-card"
      backdropClass={runtime || environment() ? "bg-black/50" : "bg-overlay"}
    >
      <View class="min-h-0 flex-1">
        <If when={!runtime || environment()}>
          <View class={environment() ? "h-[55px] flex-row items-center gap-2 bg-form-nav pl-2 pr-5" :
            "flex-row items-center gap-3 border-b border-border p-3"}>
            <IconButton
              id="project-file-close"
              name={environment() ? "delete" : "close"}
              label={t("close")}
              disabled={state.saving()}
              onPress={() => void state.close()}
            />
            <Text class={"min-w-0 flex-1 select-text " + (environment() ? "text-base text-foreground" : font)} style={{ numberOfLines: 1 }}>
              {state.selected()?.path || title()}
            </Text>
          </View>
        </If>
        <If
          when={state.files().length > 0}
          else={
            <Empty
              label={state.error() || t(state.loading() ? "loading" : "unavailable")}
              action={
                <If when={!!state.error()}>
                  <Action id="project-file-retry" label={t("retry")} onPress={retry} />
                </If>
              }
            />
          }
        >
          <If when={!environment()}>
            <View class={runtime ? "my-4 px-3 shrink-0" : "p-3"}>
              <Segments
                id="project-file-tabs"
                joined={runtime}
                onCard={runtime}
                itemHeight={runtime ? 28 : undefined}
                value={state.selected()?.key || ""}
                items={state.files().map((f, i) => ({ value: f.key, title: fileName(f, i) }))}
                onChange={(key) => void state.select(key)}
              />
            </View>
          </If>
          <If when={!!state.fileError()}>
            <Text
              testID="project-file-error"
              accessibilityLiveRegion="assertive"
              class="select-text px-3 pb-2 text-sm text-destructive"
            >
              {state.fileError()}
            </Text>
          </If>
          <Each of={state.selected() ? [state.selected()!] : []} key={(file) => file.key}>
            {(file) => {
              const selected = file()
              const doc = state.document()
              const close = state.closeCurrentFile()
              const success = runtime ? () => {
                if (state.selected() === selected) notify("success", undefined, false, undefined, close)
              } : undefined
              if (doc)
                return (
                  <Configuration
                    editorId={environment() ? "project-environment-editor" : "project-config-editor"}
                    fileOnly={environment()}
                    drawer={!!runtime && !environment()}
                    monacoLayout={runtime}
                    searchRefresh={!runtime}
                    document={doc}
                    onExported={success}
                    language={environment() ? "ini" :
                      selected.path.split(/[\\/]/).pop()?.split(".").pop() || "ini"}
                    tools={configTools(selected)}
                  />
                )
              return (
                <LogView
                  editorId="project-log-editor"
                  presentation={runtime ? "project" : undefined}
                  label={selected.path}
                  onCleared={success}
                  read={(cursor) => p.client.readLog(selected.key, cursor)}
                  clear={() => {
                    state.report(selected.key)
                    return p.client.clearLog(selected.key)
                  }}
                  reveal={() => {
                    state.report(selected.key)
                    return p.client.revealLog(selected.key)
                  }}
                  fail={(error) => state.report(selected.key, error)}
                />
              )
            }}
          </Each>
        </If>
      </View>
    </Sheet>
  )
}
