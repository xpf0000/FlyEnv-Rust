// The renderer preserves declaration order for autocomplete. Rust checks the
// same package and version pairs before opening the Composer terminal.
import catalog from "../../../../contracts/php-templates.json"
export const frameworks: Record<string, {
  url: string
  package: string
  rootSuffix?: string
  rewrite?: string
  list: { name: string; version: string }[]
}> = catalog
