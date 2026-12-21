import { expect, open, test } from "nsh/test"

for (const width of [800, 1200]) {
  test("MySQL creation, credentials and generation " + width, async () => {
    const app = await open("./MySQLManageProbe.tsx", { platform: "macos", width, height: 800 })
    await app.waitFor("id:mysql-add")
    expect(app.enabled("id:mysql-backup")).toBe(false)
    expect(app.layout("id:mysql-dir")?.clipped).toBe(false)
    await app.press("id:mysql-add")
    await app.waitFor("id:mysql-database")
    await app.paste("id:mysql-database", { text: "ab" })
    expect(app.value("id:mysql-user")).toBe("ab")
    await app.press("id:mysql-submit")
    await app.waitFor("id:mysql-form-error")
    await app.paste("id:mysql-database", { text: "c" })
    await app.press("id:mysql-collation")
    await app.press("role:option[utf8mb4_bin]")
    await app.press("id:mysql-charset")
    await app.press("role:option[gbk]")
    await app.press("id:mysql-submit")
    await app.waitFor("id:mysql-show-abc")
    await app.press("id:mysql-select-all")
    expect(app.enabled("id:mysql-backup")).toBe(true)
    await app.press("id:mysql-select-abc")
    expect(app.enabled("id:mysql-backup")).toBe(false)
    expect(app.texts().includes("only-on-explicit-request")).toBe(false)
    await app.press("id:mysql-show-abc")
    await app.waitUntil(() => app.texts().includes("only-on-explicit-request"))
    await app.press("id:mysql-show-abc")
    await app.waitUntil(() => !app.texts().includes("only-on-explicit-request"))
    await app.press("id:mysql-root")
    await app.waitFor("id:mysql-save")
    await app.press("id:mysql-cancel")
    await app.waitUntil(() => app.count("id:mysql-save") === 0)
  })
}

import { collations } from "../../src/modules/MySQL/Management"
import { editMysql, inspectMysql } from "../../src/modules/MySQL/Common"

test("MariaDB uses its own version boundary and keeps legacy INI files editable", () => {
  const choices = (v: string) => collations(v, "utf8mb4", "mariadb")
  expect(choices("10.10.0")[0]).toBe("utf8mb4_unicode_ci")
  expect(choices("10.10.1")[0]).toBe("utf8mb4_uca1400_ai_ci")
  expect(choices("11.8.8").includes("utf8mb4_0900_ai_ci")).toBe(false)
  expect(choices("bad")[0]).toBe("utf8mb4_unicode_ci")
  expect(collations("8.4.0", "utf8mb4")[0]).toBe("utf8mb4_0900_ai_ci")
  for (const section of ["mariadbd", "mysqld"]) {
    const file = "# original\n[" + section + "]\nport = 3306\n"
    const tuned = editMysql(file, "query_cache_size", "32M", true)
    const changed = editMysql(tuned, "socket", "/tmp/local db.sock", true)
    expect(inspectMysql(changed, true).entries.get("socket")?.value).toBe("/tmp/local db.sock")
    expect(editMysql(changed, "socket", null, true)).toBe(tuned)
    expect(editMysql(tuned, "query_cache_size", null, true)).toBe(file)
    expect(editMysql(tuned, "socket", "../foreign", true)).toBe(tuned)
  }
})
