import { Scroll, Text, View } from "nsh"
import { Button, Select } from "nsh/base"
import { Block, CheckLine } from "../../components/LanguageProjects/ProjectFields"
import { Field, Toggle, type Choice } from "../../components/UI"
import { t } from "../../lang"
import { projectLabel as tr } from "./ProjectMessages"
import type { ProjectState } from "./ProjectState"

const clip = { numberOfLines: 1, textOverflow: "ellipsis" } as const
const info = "text-xs leading-[18px] text-foreground"
const action = "h-6 rounded border border-input bg-dialog justify-center px-[11px] hover:bg-accent active:opacity-70 focus-visible:outline disabled:opacity-50"

export function Version(p: {
  id: string; label: string; items: Choice[]; value: string; placeholder: string; disabled: boolean
  searchable?: boolean; change(value: string): void; selecting(value: boolean): void
}) {
  const text = () => p.value === "default" ? p.placeholder :
    p.items.find(item => item.value === p.value)?.title || p.value || p.placeholder
  return <Select testID={p.id} value={p.value} items={p.items} disabled={p.disabled}
    searchable={p.searchable} searchAccessibilityLabel={t("search")} searchPlaceholder={t("search")}
    searchClass="h-8 text-sm px-3 text-foreground placeholder:text-muted-foreground border-b border-border"
    accessibilityLabel={p.label} cover={false} offset={8}
    onChange={({ value }) => { if (value) p.change(value) }} onOpenChange={({ open }) => p.selecting(open)}
    class="disabled:opacity-50 focus-visible:outline"
    popupClass="rounded border border-input bg-dialog py-1 shadow-md"
    itemClass="h-[34px] justify-center px-5 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
    trigger={<View class="w-full h-8 flex-row items-center justify-between rounded border border-input bg-dialog px-3">
      <Text style={clip} class={"min-w-0 flex-1 text-sm " + (p.value === "default" ? "text-disabled" : "text-foreground")}>{text()}</Text>
      <View class="size-[7px] rotate-45 mb-1 border-b border-r border-disabled" />
    </View>} />
}

function Outdated(p: { state: ProjectState }) {
  const s = p.state
  const columns = ["package", "current", "latest", "upgradable"] as const
  return <If when={s.editing && s.outdated().length > 0}>
    <Text class={info + " opacity-60 mt-4 mb-2"}>{tr("outdatedPackages")}</Text>
    <View class="bg-card">
      <View class="h-8 flex-row items-center border-b border-border">
        <Each of={columns} key={key => key}>{key =>
          <Text class={(key() === "package" ? "flex-1" : "w-[110px]") + " px-2 text-xs font-semibold text-foreground"}>{tr(key())}</Text>
        }</Each>
      </View>
      <Each of={s.outdated()} key={row => row.package + ":" + row.kind}>{row =>
        <View class="h-8 flex-row items-center border-b border-border">
          <Each of={columns} key={key => key}>{key =>
            <Text style={clip} class={(key() === "package" ? "flex-1" : "w-[110px]") + " px-2 text-xs text-foreground"}>{row()[key()]}</Text>
          }</Each>
        </View>
      }</Each>
    </View>
  </If>
}

export function ProjectPackages(p: { state: ProjectState }) {
  const s = p.state
  return <Block title={tr("packagesPubdev")}>
    <View class="flex-row items-center gap-2 mb-3">
      <Field id="flutter-package-query" placeholder={tr("searchPackagePlaceholder")} disabled={s.locked()}
        value={s.query()} onChange={s.query.set} onSubmit={() => void s.search()} />
      <Button testID="flutter-package-search" accessibilityLabel={t("search")} disabled={s.locked() || s.searching()}
        class={action + " h-8 px-[15px]"} onPress={() => void s.search()}>
        <Text class="text-sm text-foreground">{t("search") + (s.searching() ? "…" : "")}</Text>
      </Button>
      <If when={s.editing}>
        <Button testID="flutter-package-refresh" accessibilityLabel={tr("refreshInstalled")}
          disabled={s.locked()} class={action + " h-8 px-[15px]"} onPress={() => void s.load()}>
          <Text class="text-sm text-foreground">{tr("refreshInstalled") + (s.loading() ? "…" : "")}</Text>
        </Button>
      </If>
    </View>
    <If when={s.results().length > 0}>
      <Scroll testID="flutter-package-results" class="max-h-[220px] rounded-lg border border-input">
        <Each of={s.results()} key={pkg => pkg.name}>{pkg =>
          <View class="flex-row gap-2 items-center p-2.5 border-b border-input">
            <View class="min-w-0 flex-1">
              <Text class="text-sm font-medium text-foreground" style={clip}>{pkg().name}</Text>
              <Text class={info + " opacity-60"}>{tr("latest") + ": " + (pkg().latest || "unknown")}</Text>
              <Text class={info + " opacity-50"} style={clip}>{pkg().description || tr("noDescription")}</Text>
            </View>
            <Button testID={"flutter-package-add-" + pkg().name} accessibilityLabel={t("add") + " " + pkg().name}
              disabled={s.locked()} onPress={() => void s.include(pkg(), false)} class={action}>
              <Text class="text-xs text-foreground">{t("add")}</Text>
            </Button>
            <Button testID={"flutter-package-dev-" + pkg().name} accessibilityLabel={tr("addDev") + " " + pkg().name}
              disabled={s.locked()} onPress={() => void s.include(pkg(), true)}
              class="h-6 justify-center rounded bg-brew-warning px-[11px] focus-visible:outline hover:opacity-80 disabled:opacity-50">
              <Text class="text-xs text-primary-foreground">{tr("addDev")}</Text>
            </Button>
          </View>
        }</Each>
      </Scroll>
    </If>
    <Text class={info + " opacity-60 mb-2 mt-3"}>{tr("selectedDependencies")}</Text>
    <If when={!s.dependencies().length}>
      <Text class={info + " opacity-50"}>{tr(s.editing ? "noPackagesInPubspec" : "noPackagesSelected")}</Text>
    </If>
    <View class="gap-2">
      <Each of={s.dependencies()} key={dep => dep.id}>{dep =>
        <View class="flex-row items-center gap-2">
          <Text style={clip} class="w-[170px] text-sm text-foreground">{dep().name}</Text>
          <View class="flex-1 min-w-0">
            <Version searchable id={"flutter-version-" + dep().id} label={dep().name} disabled={s.locked()}
              items={dep().versions.map(version => ({ value: version, title: version }))}
              value={dep().version} placeholder="version" selecting={s.selecting.set}
              change={version => s.update(dep().id, { version })} />
          </View>
          <Text class={dep().isDev ? "text-sm text-foreground" : "text-sm text-primary"}>prod</Text>
          <Toggle preference id={"flutter-dev-" + dep().id} label={dep().name + " dev"} checked={dep().isDev}
            disabled={s.locked()} onChange={() => s.update(dep().id, { isDev: !dep().isDev })} />
          <Text class={dep().isDev ? "text-sm text-primary" : "text-sm text-foreground"}>dev</Text>
          <Button testID={"flutter-remove-" + dep().id} accessibilityLabel={tr("remove") + " " + dep().name}
            class="h-8 justify-center hover:opacity-70 focus-visible:outline disabled:opacity-50"
            disabled={s.locked()} onPress={() => s.remove(dep().id)}>
            <Text class="text-sm text-destructive">{tr("remove")}</Text>
          </Button>
        </View>
      }</Each>
    </View>
    <CheckLine id="flutter-project-check" title={tr(s.editing ? "checkUpdatesOnSave" : "checkUpdatesAfterCreate")}
      value={s.check()} disabled={s.locked()} change={() => { s.check.set(!s.check()); s.change() }} />
    <Outdated state={s} />
  </Block>
}
