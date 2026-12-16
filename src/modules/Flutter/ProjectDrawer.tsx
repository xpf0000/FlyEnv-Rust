import { Image, Scroll, Text, View, windowSize, type Signal } from "nsh"
import { Button, Dialog, Input, Sheet } from "nsh/base"
import { Block, Browse, CheckLine, FormInput, outlined } from "../../components/LanguageProjects/ProjectFields"
import type { ProjectStore } from "../../components/LanguageProjects/ProjectStore"
import { Action, IconButton, Segments } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { t } from "../../lang"
import { projectLabel as tr } from "./ProjectMessages"
import { ProjectPackages, Version } from "./ProjectPackages"
import { projectState, type ProjectContext, type ProjectState } from "./ProjectState"
import type { FlutterTemplate, PlatformFiles } from "./Wire"

// CreateProject.vue / EditProject.vue share the form shell. Sheet and Dialog
// own presentation and Escape, Select owns keyboard navigation and filtering,
// form switches use ProjectFields transitions and only pending actions spin.
const templates: { value: FlutterTemplate; title: string }[] = [
  { value: "app", title: "App" }, { value: "package", title: "Package" }, { value: "plugin", title: "Plugin" },
  { value: "module", title: "Module" }, { value: "skeleton", title: "Skeleton" },
]
const packageFields = [
  { key: "android", label: "androidPackage" }, { key: "ios", label: "iosBundleId" },
  { key: "web", label: "webAppName" }, { key: "desktop", label: "desktopBundleId" },
] as const
const platforms: (keyof PlatformFiles)[] = ["android", "ios", "web", "windows", "linux", "macos"]
const hint = "text-xs leading-[18px] text-foreground opacity-40"

function Label(p: { title: string; required?: boolean }) {
  return <View class="flex-row mb-1 gap-1">
    <Text class="text-xs leading-[18px] text-foreground opacity-60">{p.title}</Text>
    <If when={p.required}><Text class="text-xs text-error-label">*</Text></If>
  </View>
}

function Path(p: { id: string; value: string; placeholder: string; disabled: boolean; choose?: () => void; directory?: boolean }) {
  return <View class="flex-row items-end">
    <Input readonly testID={p.id} value={p.value} placeholder={p.placeholder} accessibilityLabel={p.placeholder}
      class="min-w-0 flex-1 h-[42px] text-sm text-foreground placeholder:text-muted-foreground dark:placeholder:text-form-line border-b border-form-line focus:border-success" />
    <If when={!!p.choose}>
      <Browse id={p.id + "-choose"} disabled={p.disabled} directory={p.directory} choose={() => p.choose?.()} />
    </If>
  </View>
}

function Identity(p: { state: ProjectState }) {
  const s = p.state
  const description = () => templates.find(item => item.value === s.template())?.title
  return <>
    <If when={s.editing}>
      <Block first title={tr("projectTarget")}>
        <Path id="flutter-project-target" value={s.projectDir} placeholder={tr("projectTarget")} disabled={s.locked()} />
      </Block>
    </If>
    <Block first={!s.editing} title={tr(s.editing ? "projectIdentity" : "projectInfo")}>
      <View class={s.editing ? "mb-3" : "mb-4"}>
        <Label title={tr("projectName")} required={!s.editing} />
        <FormInput compactWidth={s.editing} id="flutter-project-name" placeholder="my_flutter_app" accessibilityLabel={tr("projectName")}
          value={s.name()} disabled={s.locked()} composition={s.composing.set} change={s.setName} error={!!s.invalid()} />
        <If when={!!s.invalid()}><Text accessibilityLiveRegion="assertive" class="text-xs text-destructive mt-1">{s.invalid()}</Text></If>
        <If when={!s.editing}><Text class={hint + " mt-1"}>{tr("lowercaseHint")}</Text></If>
      </View>
      <View class={s.editing ? "" : "mb-4"}>
        <Label title={tr("organizationOptional")} />
        <FormInput compactWidth={s.editing} id="flutter-project-org" placeholder="com.example" accessibilityLabel={tr("organizationOptional")}
          value={s.org()} disabled={s.locked()} composition={s.composing.set}
          change={value => { s.org.set(value); s.change() }} />
        <If when={!s.editing}>
          <Text class={hint + " mt-1"}>Used as the bundle identifier prefix (e.g. com.example).</Text>
        </If>
      </View>
      <If when={!s.editing}>
        <View class="mb-4">
          <Label title={tr("outputDirectory")} required />
          <Path id="flutter-project-directory" value={s.directory()} placeholder={tr("chooseCreateDir")} directory
            disabled={s.locked()} choose={() => void s.choose()} />
          <If when={!!s.directory() && !!s.name()}>
            <Text class={hint + " mt-1"}>{tr("willCreate") + ": " + s.directory() + "/" + s.name()}</Text>
          </If>
        </View>
      </If>
    </Block>
    <If when={!s.editing}>
      <Block title={tr("projectTemplate")}>
        <Segments id="flutter-project-template" joined="small" onCard items={templates.map(item => ({ ...item, disabled: s.locked() }))}
          value={s.template()} onChange={value => {
            const template = templates.find(item => item.value === value)
            if (template) { s.template.set(template.value); s.change() }
          }} />
        <Text class={hint + " mt-2"}>{tr("template" + description() + "Desc")}</Text>
      </Block>
    </If>
    <Block title={tr("flutterVersion")}>
      <Version id="flutter-project-sdk" label={tr("flutterVersion")} value={s.bin() || "default"} items={s.options()}
        placeholder={s.editing ? tr("noVersionUsePath") : "System / PATH flutter"} disabled={s.locked()}
        selecting={s.selecting.set} change={value => { s.bin.set(value === "default" ? "" : value); s.change() }} />
      <If when={!s.editing && s.options().length === 1}><Text class={hint + " mt-2"}>{tr("noVersionUsePath")}</Text></If>
    </Block>
    <Block title={tr("packageNames")}>
      <View class="gap-3">
        <Each of={packageFields} key={item => item.key}>{item =>
          <View>
            <Label title={tr(item().label)} />
            <FormInput compactWidth={s.editing} id={"flutter-project-" + item().key} accessibilityLabel={tr(item().label)}
              placeholder={item().key === "web" ? "my_app_web" : "com.example.my_app"}
              value={s.packageNames()[item().key]} composition={s.composing.set} disabled={s.locked()}
              change={value => {
                s.packageNames.update(previous => ({ ...previous, [item().key]: value.trim() }))
                s.change()
              }} />
          </View>
        }</Each>
      </View>
    </Block>
  </>
}

function FileChoices(p: { state: ProjectState; files: Signal<PlatformFiles>; icons?: boolean }) {
  return <Block title={tr(p.icons ? "appIconsByPlatform" : "firebaseFilesByPlatform")}>
    <Each of={platforms} key={key => key}>{key =>
      <View class="mb-3">
        <Path id={(p.icons ? "flutter-icon-" : "flutter-firebase-") + key()} value={p.files()[key()]}
          placeholder={tr(p.icons ? "iconFileFor" : "firebaseFileFor") + " " + key()}
          disabled={p.state.locked()} choose={() => void p.state.choose(p.files, key())} />
      </View>
    }</Each>
  </Block>
}

function Output(p: { preview?: boolean; text: string }) {
  return <Scroll class={(p.preview ? "max-h-[420px]" : "max-h-[300px]") + " rounded-b-md bg-[#1a1a1e]"}>
    <Text class="select-text py-3 px-[14px] font-mono text-[11px] leading-[18px] text-[#cdd6f4]">{p.text}</Text>
  </Scroll>
}

export function ProjectDrawer(p: { context: ProjectContext; store: ProjectStore; id?: string; close(): void }) {
  const s = projectState(p.context, p.store, p.id ?? "", p.close)
  const title = () => tr(s.editing ? "flutterProjectSettings" : "createProjectTitle")
  const submit = () => s.registration() ? tr("retryRegistration") : s.editing ? t("save") : tr("create")
  return <Sheet open side="right" accessibilityLabel={title()} closeOnBackdropPress={false} closeOnEscape={s.canClose()}
    onOpenChange={({ open }) => { if (!open && s.canClose()) p.close() }}
    popupStyle={{ width: Math.min(s.editing ? 620 : 520, windowSize().width) }}
    popupClass="bg-form-surface" backdropClass="bg-black/50">
    <View testID={s.editing ? "flutter-project-edit" : "flutter-project-create"} class="flex-1 min-h-0">
      <View class="h-[55px] flex-row items-center justify-between bg-form-nav pl-3 pr-5">
        <Button testID="flutter-project-close" accessibilityLabel={t("close")} disabled={!s.canClose()}
          class="group h-9 flex-row items-center gap-3 focus-visible:outline disabled:opacity-50" onPress={p.close}>
          <View class="size-6 items-center justify-center">
            <Image src={icon("close")} class="size-[18px] tint-foreground group-hover:tint-warning" />
          </View>
          <Text class="text-sm text-foreground">{title()}</Text>
        </Button>
        <If when={s.editing}>
          <Button testID="flutter-project-preview" accessibilityLabel={tr("preview")} class={outlined}
            disabled={s.disabled()} onPress={() => s.preview.set(true)}>
            <Text class="text-sm font-medium text-foreground">{tr("preview")}</Text>
          </Button>
        </If>
        <Button testID="flutter-project-submit" disabled={s.disabled()} accessibilityLabel={submit()}
          class="h-8 flex-row gap-1 items-center justify-center rounded bg-primary hover:bg-primary-hover px-4 focus-visible:outline disabled:opacity-50"
          onPress={() => void s.submit()}>
          <If when={s.pending() || s.loading()}><Image src={icon("icon_refresh")} class="size-3.5 animate-spin tint-primary-foreground" /></If>
          <Text class="text-sm font-medium text-primary-foreground">{submit()}</Text>
        </Button>
      </View>
      <If when={!!s.error()}>
        <View class="flex-row items-center gap-2 p-3">
          <Text accessibilityLiveRegion="assertive" class="select-text flex-1 text-sm text-destructive">{s.error()}</Text>
          <If when={s.editing && !s.revision()}>
            <Action id="flutter-project-retry" label={t("retry")} onPress={() => void s.load()} disabled={s.loading()} />
          </If>
        </View>
      </If>
      <If when={s.preview()}>
        <Dialog open accessibilityLabel={tr("previewChanges")} backdropClass="bg-black/50"
          style={{ width: 620 }} class="m-auto rounded border border-border bg-dialog p-4"
          onOpenChange={({ open }) => { if (!open) s.preview.set(false) }}>
          <View class="flex-row items-center justify-between pb-4">
            <Text class="text-lg text-dialog-foreground">{tr("previewChanges")}</Text>
            <IconButton id="flutter-project-preview-close" name="close" label={t("close")} onPress={() => s.preview.set(false)} />
          </View>
          <Output preview text={s.json()} />
        </Dialog>
      </If>
      <Scroll testID="flutter-project-scroll" class="flex-1 min-h-0">
        <View class="px-3 pt-4 pb-3 gap-1">
          <Identity state={s} />
          <ProjectPackages state={s} />
          <FileChoices state={s} files={s.firebaseFiles} />
          <FileChoices state={s} files={s.appIcons} icons />
          <If when={!s.editing}>
            <Block title={tr("afterCreation")}>
              <CheckLine standalone id="flutter-project-register" title={tr("addToProjectsAuto")} value={s.add()}
                disabled={s.locked()} change={() => { s.add.set(!s.add()); s.change() }} />
            </Block>
          </If>
          <If when={!!s.output()}>
            <View>
              <Text class="text-[15px] font-semibold text-foreground px-[10px] py-[22px]">{tr("output")}</Text>
              <Output text={s.output()} />
            </View>
          </If>
        </View>
      </Scroll>
    </View>
  </Sheet>
}
