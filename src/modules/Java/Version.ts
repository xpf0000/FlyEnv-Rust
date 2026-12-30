// Java/index.ts kept only the dotted components of the old Java 8 banner.
export function originalJavaVersion(version: string) {
  return /^1\.8\.0_\d+$/.test(version) ? "1.8.0" : undefined
}
