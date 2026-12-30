"""Shared native assertions for the file footer, in logical points."""


def file_toolbar(log=False, *, disabled=False, right=None):
    search, refresh, left = ("log-find", "log-refresh", "log-clear") if log else (
        "config-search", "config-reload", "config-save")
    return f'''{{
const findID = "id:{search}", reloadID = "id:{refresh}"
await app.waitFor(findID)
await app.waitFor(reloadID)
for (const id of [findID, reloadID]) {{
  expect(app.count(id)).toBe(1)
  expect(app.layout(id).width).toBe(52)
  expect(app.layout(id).height).toBe(32)
}}
const leftTool = app.layout("id:{left}"), findTool = app.layout(findID), reloadTool = app.layout(reloadID)
expect(reloadTool.x-findTool.x).toBe(51)
expect(reloadTool.y).toBe(findTool.y)
expect(findTool.x >= leftTool.x+leftTool.width || findTool.y >= leftTool.y+leftTool.height).toBe(true)
''' + (f'expect(reloadTool.x+reloadTool.width).toBe({right})\n' if right else "") + (
        'expect(app.enabled(findID)).toBe(false)\nexpect(app.enabled(reloadID)).toBe(false)\n' if disabled else ""
    ) + '}\n'
