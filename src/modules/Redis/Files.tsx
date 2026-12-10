import { CommonFields } from "../../components/Conf/CommonFields"
import { VersionDocuments, type FileOwner } from "../../components/ModulePage/VersionDocuments"
import { t } from "../../lang/index"
import { defaults, editDirective, inspect, names } from "./CommonDirectives"

export class RedisFiles extends VersionDocuments {
  constructor(owner: FileOwner) {
    super(owner, {
      configId: "redis-config-editor",
      logId: "redis-server-log",
      logLabel: () => t("redis.serverLog"),
      common: (document, setValid) => <CommonFields document={document} setValid={setValid}
        names={names} defaults={defaults} inspect={inspect} edit={editDirective}
        hint={name => t("redis." + name)} masked="requirepass" />,
    })
  }
}
