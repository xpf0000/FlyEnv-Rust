import { signal } from "nsh"

export function reactiveBind<T extends object>(instance: T, fields: readonly (keyof T)[]): T {
  for (const key of fields) {
    const slot = signal<T[keyof T]>(instance[key])
    Object.defineProperty(instance, key, {
      enumerable: true,
      configurable: true,
      get: () => slot(),
      set: (value: T[keyof T]) => slot.set(value),
    })
  }
  return instance
}
