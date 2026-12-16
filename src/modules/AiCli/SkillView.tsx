import { SkillEditor } from "../../components/Skills/Editor"
import type { SkillState } from "./SkillState"

export function SkillView(p: { model: SkillState }) {
  return <SkillEditor model={p.model} title={(p.model.item()?.name ?? "") + (p.model.item()?.builtin ? " (built-in)" : "")} />
}
