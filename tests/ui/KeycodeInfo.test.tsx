import { expect, test } from "nsh/test"
import { keyFields } from "../../src/modules/Tools/KeycodeInfo"

function press(key: string, code: string, all = false) {
  return keyFields({ key, code, repeat: true, defaultPrevented: false,
    modifiers: { platform: all, shift: all, control: all, alt: all, altGraph: false } })
}

test("K.C1 distinguishes character, legacy virtual key, physical position and modifier order", () => {
  expect(press("!", "Digit1", true)).toEqual({
    key: "!", keycode: "49", code: "Digit1", location: "0", modifiers: "Meta + Shift + Ctrl + Alt",
  })
  expect(press("å", "KeyA").keycode).toBe("65")
  expect(press(" ", "Space").key).toBe(" ")
  expect(press("Shift", "ShiftLeft").location).toBe("1")
  expect(press("Control", "ControlRight").location).toBe("2")
  expect(press("ArrowLeft", "ArrowLeft").location).toBe("0")
  expect(press("7", "Numpad7")).toEqual({
    key: "7", keycode: "103", code: "Numpad7", location: "3", modifiers: "",
  })
  expect(press("Enter", "NumpadEnter").keycode).toBe("13")
  expect(press("F12", "F12").keycode).toBe("123")
  expect(press("?", "Slash").keycode).toBe("191")
  expect(press("Unidentified", "")).toEqual({
    key: "Unidentified", keycode: "0", code: "", location: "0", modifiers: "",
  })
})

test("K.C2 macOS Clear, ISO and right Command match Electron", () => {
  const mac = (key: string, code: string) => keyFields({ key, code, repeat: false, defaultPrevented: false,
    modifiers: { platform: code === "MetaRight", shift: false, control: false, alt: false, altGraph: false } }, true)
  expect(mac("Unidentified", "NumLock")).toEqual({
    key: "Clear", code: "NumLock", keycode: "12", location: "0", modifiers: "",
  })
  expect(mac("§", "IntlBackslash").keycode).toBe("192")
  expect(mac("Meta", "MetaRight").keycode).toBe("93")
  expect(mac("Unidentified", "NumpadComma").keycode).toBe("0")
})
