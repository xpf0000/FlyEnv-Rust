// NSH screenshots settle native animations. Read intermediate UI-thread values
// in an isolated App.tsx host, including manual error and timed success exits.
import "../../App"
import { AnimatedValue, reduceMotion } from "nsh"
import { notify } from "../../src/core/Notification"

const timing = AnimatedValue.prototype.timing
const samples: Promise<boolean>[] = []
const channels: AnimatedValue[] = []
AnimatedValue.prototype.timing = function (to, options) {
  const done = timing.call(this, to, options)
  if (reduceMotion() || (options?.duration !== 300 && options?.duration !== 400)) return done
  const index = samples.length
  const fade = index % 2 === 0
  const entering = index % 4 < 2
  if (entering) channels.push(this)
  const correctChannel = channels[Math.floor(index / 4) * 2 + index % 2] === this
  const height = index < 4 ? 44 : 42
  const values: number[] = []
  let running = true
  const sample = async () => {
    if (!running) return
    values.push(await this.getValue())
    if (running) setTimeout(sample, 32)
  }
  setTimeout(sample, 32)
  samples.push(done.then(({ finished }) => {
    running = false
    console.log("Toast motion", index, to, options.duration, values, finished)
    return correctChannel && finished && (fade
      ? options.duration === 300 && to === Number(entering) && values.some(v => v > 0 && v < 1)
      : options.duration === 400 && to === (entering ? 0 : -height) && values.some(v => v > -height && v < 0))
  }))
  if (samples.length === 8) {
    AnimatedValue.prototype.timing = timing
    void Promise.all(samples).then(results => {
      setTimeout(() => notify(undefined, results.every(Boolean) ? "Toast motion verified" : "Invalid motion"), 150)
    })
  }
  return done
}
