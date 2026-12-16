// FlyEnv c39c72d plugins/ntp-server/fork/index.ts
import { parallelArchiveSource } from "../ParallelArchiveSource"
import { ntpModuleId } from "./config"

export function ntpVersions(client: Parameters<typeof parallelArchiveSource>[0],
  table: Parameters<typeof parallelArchiveSource>[1]) {
  return parallelArchiveSource(client, table, {
    module: ntpModuleId,
    label: "NTP Server",
    name: version => "NTP Server " + version,
    matches: (directory, bin, version) => directory.endsWith("/ntp-server/packages/" + version) &&
      (bin === directory + "/ntp-server-darwin-arm64" || bin === directory + "/ntp-server-darwin-amd64"),
  })
}
