import { ProcessRuns, type ProcessRunProvider } from "../../core/Module/ProcessRuns"
import type { LanguageProject } from "./Wire"

export class ProjectRuns extends ProcessRuns {
  constructor(
    provider: ProcessRunProvider,
    current: () => boolean,
    private report: (error: string) => void,
  ) {
    super(provider, current)
  }

  toggleGroup(items: LanguageProject[]) {
    const stopping = items.some(item => item.isService && this.owned(item.id))
    return this.runGroup(items, stopping ? "stop" : "start")
  }
  async runGroup(items: LanguageProject[], action: "start" | "stop") {
    if (this.groupBusy() || !this.current()) return false
    const services = items.filter((item) => item.isService)
    const stopping = action === "stop"
    const seen = new Set(services.filter(item => this.owned(item.id)).map(item => item.projectPort))
    const targets = services.filter((item) => {
      if (stopping) return this.owned(item.id)
      if (this.owned(item.id) || seen.has(item.projectPort)) return false
      seen.add(item.projectPort)
      return true
    })
    const results = await Promise.all(
      targets.map((item) => this.run(item.id, stopping ? "stop" : "start")),
    )
    if (this.current()) {
      const errors = targets.flatMap((item, i) =>
        results[i] ? [] : [this.rowError(item.id) || item.path],
      )
      if (errors.length) this.report(errors.join("\n"))
      return !errors.length
    }
    return false
  }
}
