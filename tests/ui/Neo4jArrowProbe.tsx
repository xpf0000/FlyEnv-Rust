// Observe the actual app in a disposable host. Screenshots only captured
// endpoints, so also read the animated value on the UI thread during motion.
import "../../App"
import { AnimatedValue, reduceMotion } from "nsh"
import { notify } from "../../src/core/Notification"

const timing = AnimatedValue.prototype.timing
const targets = [180, 0, 180, 0]
let arrow: AnimatedValue | undefined
let index = 0
let completed = 0
AnimatedValue.prototype.timing = function (to, options) {
  const done = timing.call(this, to, options)
  if (to === 180 && !arrow) arrow = this
  if (this === arrow && !reduceMotion()) {
    const order = index++
    setTimeout(async () => {
      const angle = await this.getValue()
      const result = await done
      console.log("Java arrow", order, to, options?.duration, options?.easing, angle, result.finished)
      if (order !== completed || to !== targets[order] || !result.finished ||
          options?.duration !== 300 || options.easing !== "ease" || !(angle > 0 && angle < 180)) return
      if (++completed === targets.length) {
        AnimatedValue.prototype.timing = timing
        notify(undefined, "Java arrow motion verified")
      }
    }, 100)
  }
  return done
}
