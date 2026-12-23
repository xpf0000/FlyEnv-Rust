import { cleanup, createAnimatedValue, Easing, effect, reduceMotion, signal, View, type JSX } from "nsh"

// Keep the keyed view through its exit, independently of the notification's timer.
export function toastRows<T>(source: () => T[], single = false) {
  const rows = signal<T[]>([])
  effect(() => {
    const active = source()
    rows.update(previous => single && active.length ? active :
      [...previous, ...active.filter(item => !previous.includes(item))])
  })
  return {
    rows,
    remove: (item: T) => rows.update(items => items.filter(other => other !== item)),
  }
}

export function ToastMotion(p: { leaving: boolean; remove(): void; children?: JSX.Element }) {
  const opacity = createAnimatedValue(0)
  const y = createAnimatedValue(0)
  const easing = Easing.bezier(.25, .1, .25, 1)
  let height = 0
  let top = 0
  let mounted = true
  cleanup(() => { mounted = false })
  effect(() => {
    if (!p.leaving) return
    if (!height || reduceMotion()) {
      p.remove()
      return
    }
    void opacity.timing(0, { duration: 300, easing })
    void y.timing(-height, { duration: 400, easing }).then(() => {
      if (mounted && p.leaving) p.remove()
    })
  })
  return <View style={{ opacity, transform: [{ translateY: y }], pointerEvents: p.leaving ? "none" : "box-none" }}
    onLayout={({ bounds }) => {
      if (p.leaving || !bounds.size.height) return
      const offset = height ? top - bounds.origin.y : -bounds.size.height
      if (!height) {
        if (reduceMotion()) opacity.set(1)
        else void opacity.timing(1, { duration: 300, easing })
      }
      height = bounds.size.height
      top = bounds.origin.y
      if (offset && !reduceMotion()) {
        y.set(offset)
        void y.timing(0, { duration: 400, easing })
      }
    }}>{p.children}</View>
}
