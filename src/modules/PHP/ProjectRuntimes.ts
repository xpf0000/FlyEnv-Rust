import type { Installation } from "../../bridge"

// Both project editors select the CLI. The shared service table and FPM
// operations keep the original row, including its supervisor identity.
export function projectRuntimes(rows: readonly (Installation & { enable?: boolean })[]) {
  return rows.flatMap(row => {
    if (row.enable === false || !row.version) return []
    const bin = row.phpBin ?? (row.installDir ? row.installDir.replace(/\/+$/, "") + "/bin/php" : "")
    return bin && bin !== row.bin ? [{ ...row, bin }] : []
  })
}
