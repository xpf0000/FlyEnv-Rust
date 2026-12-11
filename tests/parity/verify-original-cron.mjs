import { strict as assert } from "node:assert"
import { resolve } from "node:path"
import { pathToFileURL } from "node:url"

const source = process.argv[2] ?? "../FlyEnv"
const load = (path) => import(pathToFileURL(resolve(source, path)).href)
const { getPortableCronSchedule, computeNextCronRun, validateCronExpression } = await load("src/shared/CronExpression.ts")
const { getNextRuns } = await load("src/render/components/Tools/CronParser/cron-parser.service.ts")

assert.deepEqual(getPortableCronSchedule("*/15 * * * *"), { type: "minute", interval: 15 })
assert.deepEqual(getPortableCronSchedule("2 */6 * * *"), { type: "hourly", minute: 2, interval: 6 })
assert.deepEqual(getPortableCronSchedule("10 9 * * 1-3,7"), { type: "weekly", minute: 10, hour: 9, weekdays: [0, 1, 2, 3] })
assert.deepEqual(getPortableCronSchedule("45 7 12 2 *"), { type: "monthly", minute: 45, hour: 7, day: 12, months: [2] })
for (const expression of ["*/7 * * * *", "3 12 * * MON", "0 12 1 1,6 *", "0 0 30 * 6"])
  assert.throws(() => getPortableCronSchedule(expression), Error, expression)

const anchor = new Date(2026, 11, 1, 9, 16)
for (const [expression, expected] of [
  ["*/15 * * * *", new Date(2026, 11, 1, 9, 30)],
  ["0 9 L * ?", new Date(2026, 11, 31, 9)],
  ["0 9 1W * *", new Date(2027, 0, 1, 9)],
  ["0 9 ? * FRI#2", new Date(2026, 11, 11, 9)],
  ["0 9 21 * FRI", new Date(2026, 11, 4, 9)],
]) assert.equal(computeNextCronRun(expression, anchor), expected.getTime(), expression)
for (const invalid of ["*/0 * * * *", "0 99 * * *", "0 0 1? * *", "0 * * JAN,"])
  assert.equal(validateCronExpression(invalid).valid, false, invalid)

const expectedMinutes = [9, 10, 11].map((minute) => new Date(2026, 11, 1, 9, minute))
const early = new Date(2026, 11, 1, 9, 8, 50)
const expectedSeconds = [0, 20, 40].map((second) => new Date(2026, 11, 1, 9, 9, second))
const NativeDate = Date
globalThis.Date = class FixtureDate extends NativeDate {
  constructor(...args) { super(...(args.length ? args : [early.getTime()])) }
}
try {
  const linux = getNextRuns("* * * * *", 3)
  assert.equal(linux.detectedMode, "linux")
  assert.deepEqual(linux.runs.map(Number), expectedMinutes.map(Number))
  const seconds = getNextRuns("*/20 * * * * *", 3)
  assert.equal(seconds.detectedMode, "seconds")
  assert.deepEqual(seconds.runs.map(Number), expectedSeconds.map(Number))
  assert.throws(() => getNextRuns("* * * * * *", 1, "linux"))
} finally {
  globalThis.Date = NativeDate
}

console.log("Original scheduler and calculator expression fixtures passed.")
