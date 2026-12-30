// A module may have a Windows installation provider before its service or
// package manager is available. Use the regular local table and its actions.
import { signal, type JSX } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { ModuleDefinition } from "../../core/AppModules"
import { lazyModule } from "../../core/Module/LazyService"
import { t } from "../../lang"
import ModulePage, { type ModuleTab } from "../ModulePage/Index"
import type { projectWorkspace } from "../LanguageProjects/Module"
import { commands } from "./Commands"
import ServiceManager from "./Index"
import { installationTable } from "./Installations"

type Child = {
  tabs: ModuleTab[]
  pending():boolean
  refreshInstalled():void
  dispose():void
}

export function commandModule(metadata:ModuleDefinition, options?:{
  catalogSelection?: boolean
  secondary?:()=>boolean
  documents?: () => {
    page(provider: ReturnType<typeof installationTable>["provider"]): JSX.Element
    dirty(): boolean
    inUse(): boolean
  }
  projects?: {
    title(): string
    create(current: () => boolean, list: Parameters<typeof projectWorkspace>[3]): ReturnType<typeof projectWorkspace>
  }
  additional?:(current:()=>boolean,rows:()=>Installation[])=>Child
}) {
  const id=metadata.typeFlag
  return lazyModule({
    ...metadata,
    isService:!!options?.projects, isTray:!!options?.projects, platforms:["Windows"],
    capabilities:options?.projects ? ["installations","projectServices","config","logs"] : ["installations"],
  }, current=>{
    const {list,provider}=installationTable(id,metadata.label.en,new ModuleClient(id),current,{ catalogSelection: options?.catalogSelection })
    provider.keepColumns=true
    provider.versionLabelOnly=true
    const child=options?.additional?.(current,list.installations)
    const documents=options?.documents?.()
    const projects=options?.projects?.create(current, {
      installations:list.installations,scanError:list.scanError,scan:()=>list.scan(false),
    })
    const selected=signal(projects ? "projects" : "service")
    const local:ModuleTab={
      id:"service",title:()=>t("service"),
      page:()=>{
        const table = options?.secondary?.()
          ? {...provider,notes:undefined,highlightEnvironment:"none" as const} : provider
        return documents ? documents.page(table) : <ServiceManager provider={table} />
      },
    }
    const tabs:ModuleTab[]=[
      ...(projects && options?.projects ? [{id:"projects",title:options.projects.title,page:projects.page}] : []),
      local,...(child?.tabs??[]),
    ]
    return {
      ...projects,
      page:()=><ModulePage id={id+"-tabs"} tabs={options?.secondary?.() ? [local] : tabs}
        selected={options?.secondary?.() ? "service" : selected()} onChange={selected.set} />,
      initialize:async()=>{
        if (!projects) return list.scan(false)
        // A failed project document must not hide installed commands. Each
        // view retains its own error and refresh rather than dropping the page.
        const [ready,installed]=await Promise.all([projects.initialize(),list.scan(false)])
        return ready || installed
      },
      refreshInstalled:()=>{void list.refreshAfterChange();child?.refreshInstalled()},
      dirty:()=>!!projects?.dirty() || !!documents?.dirty(),
      inUse:()=>!!documents?.inUse() || !!projects?.inUse() || !!child?.pending() || list.installations().some(item=>commands.pending().includes(item.bin)),
      dispose:()=>{child?.dispose();list.invalidate()},
    }
  })
}
