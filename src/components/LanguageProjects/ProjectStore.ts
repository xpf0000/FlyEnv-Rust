import { signal } from "nsh"
import type { LanguageProject, ProjectList } from "./Wire"

export function newProject(): LanguageProject {
  return {
    id: "",
    path: "",
    comment: "",
    binBin: "",
    binPath: "",
    binVersion: "",
    isService: true,
    commandType: "command",
    runCommand: "",
    runFile: "",
    projectPort: 3000,
    additionalProjectPorts: [],
    configPath: [],
    logPath: [],
    pidPath: "",
    isSudo: false,
    envVarType: "none",
    envVar: "",
    envFile: "",
    runInTerminal: false,
  }
}

interface ProjectStorage {
  read(): Promise<ProjectList>
  save(revision: string, item: LanguageProject, fullEdit: boolean): Promise<ProjectList | undefined>
  move(revision: string, id: string, index: number): Promise<ProjectList>
  remove(revision: string, id: string): Promise<ProjectList>
}

export class ProjectStore {
  readonly search = signal("")
  readonly fetching = signal(false)
  readonly snapshot = signal<ProjectList | undefined>(undefined)
  readonly busy = signal(false)
  readonly error = signal("")
  private request?: Promise<boolean>

  constructor(
    private storage: ProjectStorage,
    private current: () => boolean,
  ) {}

  private run(operation: () => Promise<ProjectList | undefined>): Promise<boolean> {
    if (!this.current() || this.request) return Promise.resolve(false)
    this.busy.set(true)
    this.error.set("")
    this.request = Promise.resolve()
      .then(async () => {
        if (!this.current()) return false
        const result = await operation()
        if (!this.current() || !result) return false
        this.snapshot.set(result)
        return true
      })
      .catch((error) => {
        if (this.current()) this.error.set(error instanceof Error ? error.message : String(error))
        return false
      })
      .finally(() => {
        this.request = undefined
        if (this.current()) this.busy.set(false)
      })
    return this.request
  }

  load(force = false): Promise<boolean> {
    if (this.request) return this.request
    if (this.snapshot() && !force) return Promise.resolve(true)
    this.fetching.set(true)
    return this.run(() => this.storage.read()).finally(() => this.fetching.set(false))
  }

  save(revision: string, project: LanguageProject, fullEdit = false) {
    return this.run(() => this.storage.save(revision, project, fullEdit))
  }

  registerCreated(operation: () => Promise<ProjectList | undefined>) {
    return this.run(operation)
  }

  move(revision: string, id: string, index: number) {
    return this.run(() => this.storage.move(revision, id, index))
  }

  remove(revision: string, id: string) {
    return this.run(() => this.storage.remove(revision, id))
  }
}
