// FlyEnv c39c72d plugins/llamacpp/render/models/Index.vue.
// The header refresh spins while scanning/searching and respects reduced
// motion. Expansion and pagination update the native virtual list in place.
import { computed, Image, List, reduceMotion, signal, Text, View } from "nsh"
import { Button, Input } from "nsh/base"
import { Action, button, confirm, Header, panel, Segments } from "../../../../src/components/UI"
import { RowButton } from "../../../../src/components/ServiceManager/RowButton"
import { registerMessages, t } from "../../../../src/lang"
import refreshIcon from "../../../../assets/icons/icon_refresh.svg"
import { modelFileKey } from "../../shared/modelFile"
import type { HubModel, HubModelFile, LocalModel } from "../../shared/types"
import { LlamaCppT as T } from "../lang"
import { createModelState } from "./State"
import { line, ModelRow, type Row, type Widths } from "./Rows"

type PageActions = {
  configure?(model: LocalModel): void | Promise<void>
  associate?(model: LocalModel): void | Promise<void>
}

registerMessages("llamaCppModels", { size: ["Size", "大小"] })

const head = "text-sm text-muted-foreground font-bold shrink-0"
const searchInput = "h-8 flex-1 min-w-0 px-2.5 text-sm text-foreground placeholder:text-muted-foreground"

export function createModels(refresh?: () => Promise<unknown>, proxy?: () => string | undefined) {
  const state = createModelState(refresh, proxy)
  const library = () => state.activeTab() === "library"
  const rows = computed<Row[]>(() => {
    if (!library()) return state.snapshot().map(local => ({
      key: local.localPath, name: local.path, local,
    }))
    const open = state.expanded()
    const files = state.files()
    const transfer = state.operation()
    const active = transfer?.status !== "partial" ? transfer?.target : undefined
    const target = active ? modelFileKey(active) : ""
    let visible = false
    const output: Row[] = []
    function childrenOf(model: HubModel) {
      const variants = files.get(model.id)
      if (!variants?.items?.length) {
        output.push({
          key: model.id + "/placeholder",
          name: variants?.error || T(variants?.items ? "noVariants" : "loadingVariants"),
          parent: model.id,
          retry: !!variants?.error,
        })
        return
      }
      for (const file of variants.items) {
        const key = modelFileKey(file)
        if (target === key) visible = true
        output.push({ key, name: file.path, file, parent: model.id })
      }
    }
    for (const model of state.results()) {
      output.push({ key: model.id, name: model.id, model })
      if (open.has(model.id)) childrenOf(model)
    }
    if (active && !visible) output.unshift({
      key: "active-download:" + target, name: active.repoId + "/" + active.path, file: active,
    })
    return output
  })

  let confirming = false
  async function remove(model: LocalModel) {
    if (confirming || state.pending()) return
    confirming = true
    try {
      if (await confirm(T("delete"), T("confirmDeleteModel"))) await state.remove(model)
    } finally {
      confirming = false
    }
  }

  function Page(actions: PageActions = {}) {
    const width = signal(880)
    const widths = (): Widths => {
      const columns = library() ? 740 : 490
      const ratio = Math.min(1, Math.max(.75, (width() - 76) / columns))
      return {
        type: 160 * ratio, size: 140 * ratio, operation: 190 * ratio,
        progress: 150 * ratio, installed: 100 * ratio,
      }
    }
    const loading = () => state.checking() || state.searching()
    const submit = () => void state.search(0)
    const pages = () => state.page() + 1 + (state.results().length === 20 ? 1 : 0)
    const numbered = () => {
      const current = state.page()
      const end = Math.min(pages(), current + 4)
      const first = Math.max(0, end - 7)
      return Array.from({ length: end - first }, (_, index) => index + first)
    }
    const changePage = (index: number) => {
      if (!state.searching() && index >= 0 && index < pages() && index !== state.page())
        void state.search(index)
    }

    void state.enter()

    return <View testID="llama-models-page" class={panel + " shadow-md"}
      onLayout={event => width.set(event.bounds.size.width)}>
      <Header label={T("models")} right={
        <RowButton id="llama-models-refresh" size={24} label={T("refresh")} name="icon_refresh"
          spinning={loading() && !reduceMotion()} disabled={loading()}
          onPress={() => library() ? void state.search(state.page(), true) : void state.loadLocal()} />
      }>
        <View class="ml-4">
          <Segments joined="small" onCard id="llama-models-list" value={state.activeTab()} onChange={state.choose}
            items={[
              { value: "local", title: T("localModels") },
              { value: "library", title: T("modelLibrary") },
            ]} />
        </View>
      </Header>
      <If when={!!state.scanWarning()}>
        <View class="shrink-0 bg-warning/10 px-4 py-2" testID="llama-model-scan-warning">
          <Text class="text-xs text-warning">{state.scanWarning()}</Text>
        </View>
      </If>
      <If when={state.operation()?.status === "partial"}>
        <View class="shrink-0 items-start gap-1 bg-warning/10 px-4 py-2" testID="llama-model-registration-warning">
          <Text class="text-xs text-warning">{state.operation()?.error}</Text>
          <Action id="llama-model-retry-registration" label={T("retryRegistration")}
            disabled={state.mutating()} onPress={() => void state.retryRegistration()} />
        </View>
      </If>
      <If when={library()}>
        <View class="shrink-0 p-3">
          <View class="flex-row items-center gap-2">
            <View class="h-8 flex-1 min-w-0 flex-row items-center rounded border border-input">
              <Input testID="llama-model-search" class={searchInput} accessibilityLabel={T("searchModels")}
                value={state.query()} placeholder={T("searchModels")} onChange={event => state.query.set(event.value)}
                onSubmit={submit} />
              <If when={!!state.query()}>
                <Button class={button + " size-6"} testID="llama-model-search-clear" accessibilityLabel={t("clear")}
                  onPress={() => state.query.set("")}><Text class="text-muted-foreground">×</Text></Button>
              </If>
            </View>
            <Button class={button + " h-8 min-w-[78px] px-3 border border-border flex-row gap-1.5"}
              testID="llama-model-search-submit" accessibilityLabel={T("search")} disabled={state.searching()} onPress={submit}>
              <If when={state.searching() && !reduceMotion()}>
                <Image src={refreshIcon} class="size-3 animate-spin tint-muted-foreground" />
              </If>
              <Text class="text-sm text-foreground">{T("search")}</Text>
            </Button>
          </View>
          <If when={!state.query().trim()}>
            <Text class="mt-2 text-xs text-muted-foreground">{T("popularModelsHint")}</Text>
          </If>
        </View>
      </If>
      <View class="flex-1 min-h-0">
        <View class={line}>
          <Text class="flex-1 min-w-0 px-3 text-sm font-bold text-muted-foreground"
            style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>
            {T(library() ? "modelLibrary" : "localModels")}
          </Text>
          <Text class={head + " text-center"} style={{ width: widths().type }}>{T("fileType")}</Text>
          <Text class={head + " px-3"} style={{ width: widths().size }}>{t("llamaCppModels.size")}</Text>
          <If when={library()}>
            <Text class={head + " px-3"} style={{ width: widths().progress }}>{T("downloadStatus")}</Text>
            <Text class={head + " text-center"} style={{ width: widths().installed }}>{t("isInstalled")}</Text>
          </If>
          <Text class={head + " text-center"} style={{ width: widths().operation }}>{t("action")}</Text>
        </View>
        <If when={rows().length > 0} else={
          <View class="flex-1 items-center justify-center p-8">
            <Text class="text-sm text-muted-foreground">{state.searching() ? T("loadingModels") :
              T(library() ? "noModels" : "noLocalModels")}</Text>
          </View>
        }>
          <List testID="llama-model-rows" accessibilityLabel={T(library() ? "modelLibrary" : "localModels")}
            class="flex-1 min-h-0" each={rows()} estimatedItemSize={59} keyExtractor={row => row.key}>
            {row => <ModelRow row={row()} widths={widths()} library={library()} state={state}
              remove={remove} configure={actions.configure} associate={actions.associate} />}
          </List>
        </If>
      </View>
      <If when={library()}>
        <View class="h-[68px] shrink-0 flex-row items-center gap-1 px-5 border-t border-border">
          <Button class={button + " size-7"} testID="llama-model-page-prev" accessibilityLabel={T("previous")}
            disabled={state.searching() || state.page() === 0} onPress={() => changePage(state.page() - 1)}>
            <Text class="text-sm text-muted-foreground">‹</Text>
          </Button>
          <Each of={numbered()} key={value => value}>{value =>
            <Button class={button + " size-7"} testID={"llama-model-page-" + (value() + 1)}
              accessibilityLabel={String(value() + 1)} accessibilityState={{ selected: state.page() === value() }}
              disabled={state.searching()} onPress={() => changePage(value())}>
              <Text class={state.page() === value() ? "text-sm font-semibold text-primary" : "text-sm text-foreground"}>
                {value() + 1}
              </Text>
            </Button>
          }</Each>
          <Button class={button + " size-7"} testID="llama-model-page-next" accessibilityLabel={T("next")}
            disabled={state.searching() || state.page() + 1 >= pages()} onPress={() => changePage(state.page() + 1)}>
            <Text class="text-sm text-muted-foreground">›</Text>
          </Button>
        </View>
      </If>
    </View>
  }
  return {
    page: Page,
    pending: state.pending,
    snapshot: state.snapshot,
    loadLocal: state.loadLocal,
    refreshAfterMutation: state.refreshAfterMutation,
    async openRepository(model: LocalModel) {
      state.activeTab.set("library")
      state.query.set(model.repoId)
      await state.search(0)
      if (state.query() === model.repoId && !state.expanded().has(model.repoId)) state.toggle(model.repoId)
    },
    dispose: state.dispose,
  }
}
