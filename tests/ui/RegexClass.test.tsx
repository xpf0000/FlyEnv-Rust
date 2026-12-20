import { expect, test } from "nsh/test"
import type { CanvasRenderingContext2D } from "nsh"
import { diagram } from "../../src/modules/Tools/RegexTester/Diagram"

test("R3.2 distinguish literal hyphens, ranges and nested classes", () => {
  const labels: string[] = []
  const ctx = {
    beginPath() {}, moveTo() {}, lineTo() {}, stroke() {}, fillRect() {}, arc() {}, fill() {},
    fillText(text: string) { labels.push(text) },
  } satisfies Partial<CanvasRenderingContext2D> as unknown as CanvasRenderingContext2D
  diagram(String.raw`[0\-9][\da][0-9][^\w\S][\]a]\D\w\s.`)!.draw(ctx)
  expect(labels).toEqual([String.raw`[0\-9]`, String.raw`[\da]`, "digit", String.raw`[^\w\S]`,
    String.raw`[\]a]`, "non-digit", "word", "whitespace", "any character"])
})
