import { SitePathLine } from "../../components/SiteForm"
import { siteText as text } from "./lang"

export function SitePath(p: { id: string; placeholder: string; value: string; disabled: boolean; invalid?: boolean
  change(value: string): void; choose(): void }) {
  return <SitePathLine id={"site-"+p.id} chooseId={"site-choose-"+p.id}
    chooseLabel={text(p.id === "root" ? "choose" : "chooseFile")} placeholder={p.placeholder}
    disabled={p.disabled} invalid={p.invalid} value={p.value} change={p.change} choose={p.choose} />
}
