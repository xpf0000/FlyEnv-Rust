// Vendored ESM bundle of randexp 0.5.3, ret 0.2.2 and drange 1.1.1. See LICENSE.
export type Group = { type: 0 | 1; stack?: Node[]; options?: Node[][]; remember?: boolean; followedBy?: boolean; notFollowedBy?: boolean }
export type Node = Group | { type: 2; value: string } | { type: 3; set: Node[]; not: boolean } |
  { type: 4; from: number; to: number } | { type: 5; min: number; max: number; value: Node } |
  { type: 6 | 7; value: number }
export function parse(source: string): Group
export class RandExp {
  constructor(pattern: RegExp)
  gen(): string
  _gen(token: Node, groups: string[]): string
}
