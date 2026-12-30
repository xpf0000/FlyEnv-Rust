import { helperOperationError, type Installation, type Service } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { Confirmation, Operations } from "./Wire"

export type CompleteTrust = <T extends Confirmation>(saved: T) => Promise<Omit<T, "certificateRequest">>

// The application can restore an older JVM after a failed launch. Ask for
// repairs only on a successful interactive start, for its exact generation.
// A refusal here must not restart the process or turn success into a retry.
export function bindDeployment(client: ModuleClient<Installation, Operations>, current: () => boolean,
  complete: CompleteTrust | undefined, enableWriter: (() => Promise<boolean>) | undefined,
  report: (cause: unknown) => void) {
  const finish = async (running: Promise<Service>, interactive: boolean) => {
    const state = await running
    if (!interactive || !current() || state.state !== "running") return state
    try {
      const receipt = await client.specific("trustDeployment", { generation: state.generation })
      const result = receipt.certificateRequest && complete ? await complete(receipt) : receipt
      if (current() && result.certificateError) {
        report(helperOperationError(result.certificateError, result.certificateNeedsHelper))
      }
      if (current() && result.certificateNeedsHelper) void enableWriter?.()
    } catch (error) {
      if (current()) report(error)
    }
    return state
  }
  const { control, startVersion, restartSaved } = client
  client.control = (action, bin, interactive = true) =>
    finish(control(action, bin, interactive), interactive && action !== "stop")
  client.startVersion = (bin, interactive = true) => finish(startVersion(bin, interactive), interactive)
  client.restartSaved = (bin, generation) => finish(restartSaved(bin, generation), true)
}
