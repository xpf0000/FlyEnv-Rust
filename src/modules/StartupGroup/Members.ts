import { locale } from "../../lang/index"
import { groups } from "../../navigation"
import type { Candidate, GroupModel } from "./Model"
import type { Member } from "./Wire"

export const memberKey = (item: Member) =>
  JSON.stringify(
    item.type === "service-version"
      ? [item.module, item.type, item.versionPath]
      : [item.module, item.type, item.projectId, item.projectPath],
  )
export const memberPath = (item: Member) => item.versionPath || item.projectPath || ""
const moduleName = (model: GroupModel, id: string) => {
  const label = model.moduleInfo(id)?.label
  return (locale() === "zh-CN" ? label?.zh : label?.en) || id
}
export const candidateFor = (list: Candidate[], item: Member) =>
  list.find((candidate) => memberKey(candidate.item) === memberKey(item))
export const memberName = (model: GroupModel, item: Member) => {
  const label = candidateFor(model.candidates(), item)?.label
  const module = moduleName(model, item.module)
  return label ? module + " · " + label : module
}

export function sections(model: GroupModel) {
  const members = new Map<string, Candidate[]>()
  for (const c of model.candidates()) {
    const list = members.get(c.item.module) || []
    list.push(c)
    members.set(c.item.module, list)
  }
  return groups
    .map((group) => ({
      id: group.id,
      title: locale() === "zh-CN" ? group.zh : group.en,
      modules: [...members]
        .filter(([id]) => model.moduleInfo(id)?.moduleType === group.id)
        .map(([id, items]) => ({ id, label: moduleName(model, id), items })),
    }))
    .filter((group) => group.modules.length)
}

export function toggleItem(items: Member[], candidate: Candidate) {
  const next = candidate.item,
    key = memberKey(next)
  if (items.some((item) => memberKey(item) === key)) return items.filter((item) => memberKey(item) !== key)
  const single = next.type === "service-version" && next.module !== "php-fpm"
  return [
    ...items.filter((item) => !single || item.type !== "service-version" || item.module !== next.module),
    { ...next, id: "" },
  ]
}
