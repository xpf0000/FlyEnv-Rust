import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { Doctor, Operations } from "./Wire"

// The SDK holds a startup lock while probing. Share only the in-flight
// report between General and Android, never cache it across refreshes.
type Client = ModuleClient<Installation, Operations>
const running = new WeakMap<Client, Promise<Doctor>>()
export function releaseDoctorReport(client: Client, request: Promise<Doctor>) {
  // A timed-out request can settle after a user has already started another.
  if (running.get(client) === request) running.delete(client)
}

export function doctorReport(client: Client) {
  const current = running.get(client)
  if (current) return current
  const request: Promise<Doctor> = client.specific("doctor", {}).finally(() => releaseDoctorReport(client, request))
  running.set(client, request)
  return request
}
