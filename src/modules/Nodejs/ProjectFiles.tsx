import { Text, View, windowSize } from "nsh"
import { Sheet } from "nsh/base"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import { Action, Empty, font, IconButton, Segments } from "../../components/UI/index"
import { t } from "../../lang/index"
import type { ProjectDocuments } from "./ProjectDocuments"
import type { Operations, ProjectDocument } from "./Wire"

export type ProjectFileClient = ModuleClient<Installation, Operations>

export function ProjectFileDrawer(p: { files: ProjectDocuments; client: ProjectFileClient }) {
  const state = p.files
  const title = () => t(state.active()?.group === "configs" ? "config" : "accessLog")
  const fileName = (file: ProjectDocument, index: number) => {
    if (state.active()?.group === "logs") {
      if (!index && file.name === "stdout") return t("accessLog")
      if (index === 1 && file.name === "stderr") return t("errorLog")
    }
    return file.name || file.path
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
      backdropClass="bg-overlay"
    >
      <View class="min-h-0 flex-1">
        <View class="flex-row items-center gap-3 border-b border-border p-3">
          <IconButton
            id="project-file-close"
            name="close"
            label={t("close")}
            disabled={state.saving()}
            onPress={() => void state.close()}
          />
          <Text class={"min-w-0 flex-1 select-text " + font} style={{ numberOfLines: 1 }}>
            {state.selected()?.path || title()}
          </Text>
        </View>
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
          <View class="p-3">
            <Segments
              id="project-file-tabs"
              value={state.selected()?.key || ""}
              items={state.files().map((f, i) => ({ value: f.key, title: fileName(f, i) }))}
              onChange={(key) => void state.select(key)}
            />
          </View>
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
              if (doc)
                return (
                  <Configuration
                    editorId="project-config-editor"
                    document={doc}
                    language={selected.path.split(/[\\/]/).pop()?.split(".").pop() || "ini"}
                    tools={p.client.configToolsFor(selected.key)}
                  />
                )
              return (
                <LogView
                  editorId="project-log-editor"
                  label={selected.path}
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
