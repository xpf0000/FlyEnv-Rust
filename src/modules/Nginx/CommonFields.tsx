import { CommonFields as Fields } from "../../components/Conf/CommonFields"
import type { DocumentController } from "../../core/Module/DocumentController"
import { t } from "../../lang/index"
import { defaults, editDirective, inspect, names } from "./CommonDirectives"

export function CommonFields(p: { document: DocumentController; setValid(valid: boolean): void }) {
  return <Fields document={p.document} setValid={p.setValid} defaults={defaults} names={names}
    edit={editDirective} inspect={inspect} hint={name => t("nginx.tip_" + name)}
    choices={{gzip: [{value:"off",title:"off"}, {value:"on",title:"on"}]}} />
}
