import { test, expect } from "nsh/test"
import { diagram } from "../../src/modules/Tools/RegexTester/Diagram"

test("R3.3 lazy quantifiers have a single repeat path", () => {
  expect(diagram("a+?")?.height).toBe(diagram("a+")?.height)
  expect(diagram("a**")).toBe(undefined)
})
