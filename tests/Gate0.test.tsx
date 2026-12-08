import { expect, open, test } from "nsh/test";

test("native controls, Rust callback, editor and dynamic appearance", async () => {
    const app = await open("./NativeProbe.tsx", { platform: "macos", width: 900, height: 600 });
    await app.waitFor("text:en · idle");
    await app.press("id:probe-switch");
    expect(app.texts()).toContain("Dark");
    await app.type("id:probe-editor", "abc");
    expect(app.texts().some(line => line.includes("abc"))).toBe(true);
});
