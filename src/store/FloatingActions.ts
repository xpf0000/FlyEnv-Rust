import { cleanup, signal } from "nsh"

// The site, Tomcat and project editors can overlap during navigation. Each
// mounted editor releases only its own claim when it leaves the view tree.
const editors = signal(0)
export const floatingActionsVisible = () => editors() === 0

export function hideFloatingActionsWhileEditing() {
  editors.update(count => count + 1)
  cleanup(() => editors.update(count => count - 1))
}
