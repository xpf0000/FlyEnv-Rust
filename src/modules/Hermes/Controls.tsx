import { Task as GatewayTask } from "../../components/AiGateway/Controls"
import { label } from "./lang"
import type { HermesState } from "./State"

export { header, link, primary, secondary, Refresh } from "../../components/AiGateway/Controls"
export function Task(p: { state: HermesState }) {
  return <GatewayTask id="hermes" task={p.state.task} label={label} />
}
