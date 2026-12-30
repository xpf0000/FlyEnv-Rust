"""Check the actual native service header and the visible icon, separately."""


def panel_button(widget):
    return f'''{{
const panel = "id:{widget}"
await app.waitFor(panel)
expect(app.count(panel)).toBe(1)
expect(app.layout(panel).width).toBe(32)
expect(app.layout(panel).height).toBe(32)
}}\n'''
