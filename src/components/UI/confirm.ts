import { AlertDialog } from "nsh/base"
import { t } from "../../lang/index"

export interface WindowAlert {
  title: string
  description: string
  accept: string
  cancel?: string
}

// A native sheet that obscures its window's alerts can provide a presenter
// for the lifetime of that sheet. Outside it, keep native AlertDialog.
type Presenter = (alert: WindowAlert) => Promise<boolean>
const presenters: Presenter[] = []

export function presentSheetAlerts(present: Presenter) {
  presenters.push(present)
  return () => {
    const index = presenters.indexOf(present)
    if (index >= 0) presenters.splice(index, 1)
  }
}

export function acknowledge(title: string, description: string, accept: string) {
  const present = presenters.at(-1)
  if (present) return present({ title, description, accept })
  return AlertDialog.show({ title, description, actions: [{id:"ok", role:"default", label:accept}] })
}

export async function confirm(title: string, description: string) {
  const present = presenters.at(-1)
  if (present) return present({ title, description, accept: t("confirm"), cancel: t("cancel") })
  const result = await AlertDialog.show({
    title,
    description,
    actions: [
      { id: "cancel", label: t("cancel"), role: "cancel" },
      { id: "accept", label: t("confirm"), role: "default" },
    ],
  })
  return result.action === "accept"
}
