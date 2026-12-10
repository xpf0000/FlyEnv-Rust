import { request } from "../../bridge"
import {
  nativeTerminalChannel,
  type TerminalOpened,
  type TerminalRequest,
} from "../../components/Terminal/Provider"
import { t } from "../../lang/index"

type PackageAction = "version" | "install" | "uninstall"

export function nginxPackageTerminal(
  action: PackageAction,
  confirmed: boolean,
  onExit?: (code: number) => void,
  key = "flyenv-" + action,
): TerminalRequest {
  return {
    namespace: "nginx",
    key,
    title: () => (action === "version" ? "brew --version" : "brew " + action + " nginx"),
    open: async (size) => {
      try {
        return await request<TerminalOpened>("terminal.open", {
          module: "nginx",
          action,
          key,
          ...size,
          confirmed: confirmed && !size.resumeOnly,
        })
      } catch (error) {
        if (error instanceof Error && error.message === "terminal.brew_busy")
          throw new Error(t("busy"))
        throw error
      }
    },
    channel: nativeTerminalChannel,
    observeWhileHidden: action !== "version",
    onExit,
  }
}
