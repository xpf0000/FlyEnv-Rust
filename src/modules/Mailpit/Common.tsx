import { FlyEnv } from "flyenv-native"
import { CommonFields } from "../../components/Conf/CommonFields"
import type { DocumentController } from "../../core/Module/DocumentController"
import { t } from "../../lang"
import { booleans, defaults, files } from "./Fields"
import { inspect, edit } from "./Directives"
import "./Hints"

const options = ["false", "true"].map(value => ({ value, title: value }))
const choices = Object.fromEntries(booleans.map(name => [name, options]))

export function Common(p: { document: DocumentController; setValid(valid: boolean): void }) {
  return <CommonFields<string> userFile document={p.document} setValid={p.setValid}
    names={Object.keys(defaults)} defaults={defaults} inspect={inspect} edit={edit}
    hint={name => t("mailpitFields." + name)} choices={choices}
    file={{ names: files, choose: current => FlyEnv.chooseConfigPath(current) }} />
}
