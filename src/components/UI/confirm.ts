import { AlertDialog } from "nsh/base"
import { t } from "../../lang/index"

export async function confirm(title: string, description: string) {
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
