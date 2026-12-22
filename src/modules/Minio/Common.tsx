import { FlyEnv } from "flyenv-native"
import { CommonFields } from "../../components/Conf/CommonFields"
import type { DocumentController } from "../../core/Module/DocumentController"
import { t } from "../../lang"
import { choices, defaults, names, groups } from "./Fields"
import { inspect, edit } from "./Directives"
import "./Hints"

const directories = new Set(["MINIO_CERTS_DIR"])

export function Common(p: { document: DocumentController; setValid(valid: boolean): void }) {
  return <CommonFields<string> userFile blankPlaceholder document={p.document} setValid={p.setValid}
    names={names} groups={groups} defaults={defaults} inspect={inspect} edit={edit}
    hint={name => t("minioFields." + name)} choices={choices} masked="MINIO_ROOT_PASSWORD"
    file={{ names: directories, choose: current => FlyEnv.chooseConfigDirectory(current) }} />
}
