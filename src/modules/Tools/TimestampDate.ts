import { FlyEnv } from "flyenv-native"

const day = 86_400_000
const pad = (value: number) => String(value).padStart(2, "0")

export interface LocalDate {
  epoch: number
  // A UTC Date whose fields represent the local clock and calendar.
  wall: Date
}

function offset(epoch: number) {
  // The system time-zone database includes historical offsets to the second.
  if (!Number.isFinite(epoch)) return NaN
  return FlyEnv.localTimeOffset(epoch) ?? -new Date(epoch).getTimezoneOffset() * 60_000
}

export function fromEpoch(epoch: number): LocalDate {
  const instant = new Date(epoch).valueOf()
  return { epoch: instant, wall: new Date(instant + offset(instant)) }
}

// Use the earlier instant at a repeated local time and move forward through
// a gap, as the original JavaScript Date does.
export function localDate(year: number, month: number, date: number, h = 0, m = 0, s = 0, ms = 0): LocalDate {
  const wall = Date.UTC(year, month, date, h, m, s, ms)
  if (!Number.isFinite(wall)) return fromEpoch(NaN)
  const before = offset(wall - day)
  const after = offset(wall + day)
  const first = wall - before
  const second = wall - after
  if (offset(first) === before) return fromEpoch(first)
  if (offset(second) === after) return fromEpoch(second)
  return fromEpoch(Math.max(first, second))
}

export function formatLocalDate({ wall }: LocalDate) {
  return `${String(wall.getUTCFullYear()).padStart(4, "0")}-${pad(wall.getUTCMonth() + 1)}-${pad(wall.getUTCDate())}T${pad(wall.getUTCHours())}:${pad(wall.getUTCMinutes())}:${pad(wall.getUTCSeconds())}`
}
