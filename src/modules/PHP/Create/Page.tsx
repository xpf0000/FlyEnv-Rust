import { openUrl, signal, View, type JSX } from "nsh"
import { panel } from "../../../components/UI"
import { fail } from "../../../core/Notification"
import { t } from "../../../lang"
import { Creation } from "./Controller"
import { frameworks } from "./Frameworks"
import { Gallery, GalleryState } from "../../../components/ProjectCreation/Gallery"
import { CreateDialog, label, type Choice } from "../../../components/ProjectCreation/Dialog"
import { sitePicker, type TemplatePage } from "../../../components/ProjectCreation/SitePicker"

type Site = { root: string; nginxRewrite: string }

function fields(state: Creation): Choice[] {
  return (["php", "composer", "version"] as const).map(key => ({
    key,
    title: () => key === "version" ? label(key) : t("phpCreate." + key),
    value: () => state.draft()[key],
    select: value => state.change({ [key]: value }),
    items: () => {
      if (key === "version")
        return frameworks[state.draft().framework]?.list.map(v => ({ value: v.version, title: v.name })) ?? []
      return [{ value: "system", title: label("system") }, ...state[key]().map(v => {
        const value = key === "composer" ? v.bin : v.phpBin ?? v.installDir.replace(/\/+$/, "") + "/bin/php"
        return { value, title: v.version + "-" + value }
      })]
    },
  }))
}

export function projectCreation(
  handoff: (site: Site) => Promise<boolean>, SiteEditor: () => JSX.Element,
  state = new Creation(), visit = (url: string) => { void openUrl(url).catch(fail) },
  languages: TemplatePage[] = [],
) {
  const gallery = new GalleryState("php", frameworks)
  const picker = signal(false)
  const choices = fields(state)
  const Cards = (p: { dialog?: boolean }) => <Gallery dialog={p.dialog} state={gallery} choose={state.open} visit={visit} />
  const Dialogs = () => <If when={state.visible()}>
    <CreateDialog state={state} fields={choices} terminal="Composer" nextAction={() => t("phpCreate.createHost")} finish={async () => {
      if (!await handoff(state.site())) return false
      picker.set(false)
      return true
    }} />
  </If>
  const entry = { module: "php", name: "PHP", Cards, Dialogs, busy: state.busy }
  return {
    tab: { id: "create", title: () => label("title"), page: () => <>
      <View class={panel + " p-8"}><Cards /></View>
      <Dialogs />
      <SiteEditor />
    </> },
    fromSite: () => picker.set(true),
    sitePicker: sitePicker([entry, ...languages], picker),
    busy: state.busy,
    siteBusy: () => state.busy() || languages.some(language => language.busy()),
    dispose: state.dispose,
  }
}
