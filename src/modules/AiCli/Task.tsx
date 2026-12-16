import { createManagedTask } from "../../components/Terminal/ManagedTask"
import { catalog, type AiCliId } from "./Catalog"

export function createTask(id: AiCliId, current: () => boolean) {
  return createManagedTask(id, current, () => catalog[id].label, "ai-cli-task", "ai-task")
}
