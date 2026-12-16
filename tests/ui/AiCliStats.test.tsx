import { expect, test } from "nsh/test"
import { locale } from "../../src/lang"
import { localizeStatText, statTranslationKey } from "../../src/modules/AiCli/StatsI18n"
import { createStatsState } from "../../src/modules/AiCli/StatsState"
import type { StatGroup } from "../../src/modules/AiCli/OpenCode/Wire"

test("OpenCode localizes both section headings and row labels, retaining future fields", () => {
  const initial = locale()
  try {
    locale.set("en")
    expect(localizeStatText("  model   usage ")).toBe("Models")
    expect(localizeStatText("CACHE READ")).toBe("Cache Read Tokens")
    locale.set("zh-CN")
    expect(localizeStatText("OVERVIEW")).toBe("概览")
    expect(localizeStatText("Sessions")).toBe("会话数")
    expect(localizeStatText("A future OpenCode field")).toBe("A future OpenCode field")
    // Original 42dce943 aliases and all keys from scripts/opencode-stats-i18n-test.ts.
    const expectedKeys = {
      OVERVIEW: "openCode.statsLabels.overview",
      SESSIONS: "openCode.statsLabels.sessions",
      MESSAGES: "openCode.statsLabels.messages",
      DAYS: "openCode.statsLabels.days",
      "COST & TOKENS": "openCode.statsLabels.costAndTokens",
      "MODEL USAGE": "openCode.statsLabels.models",
      "TOOL USAGE": "openCode.statsLabels.toolUsage",
      "AVG COST/DAY": "openCode.statsLabels.avgCostPerDay",
      "AVG TOKENS/SESSION": "openCode.statsLabels.avgTokensPerSession",
      "MEDIAN TOKENS/SESSION": "openCode.statsLabels.medianTokensPerSession",
      SUMMARY: "openCode.statsLabels.summary",
      MODELS: "openCode.statsLabels.models",
      "TOTAL COST": "openCode.statsLabels.totalCost",
      "TOTAL TOKENS": "openCode.statsLabels.totalTokens",
      "INPUT TOKENS": "openCode.statsLabels.inputTokens",
      "OUTPUT TOKENS": "openCode.statsLabels.outputTokens",
      "REASONING TOKENS": "openCode.statsLabels.reasoningTokens",
      "CACHE READ TOKENS": "openCode.statsLabels.cacheReadTokens",
      "CACHE WRITE TOKENS": "openCode.statsLabels.cacheWriteTokens",
      COST: "openCode.statsLabels.cost",
      "TOTAL REQUESTS": "openCode.statsLabels.totalRequests",
      "TOTAL SESSIONS": "openCode.statsLabels.totalSessions"
    } as const
    for (const [label, key] of Object.entries(expectedKeys)) {
      expect(statTranslationKey(label)).toBe(key)
      expect(localizeStatText(label) === key).toBe(false)
    }
  } finally {
    locale.set(initial)
  }
})

test("OpenCode coalesces repeated refreshes, loads the latest period and keeps provider reads independent", async () => {
  let release!: (rows: StatGroup[]) => void
  const calls: number[] = []
  const state = createStatsState({
    current: () => true,
    stats: async days => {
      calls.push(days)
      if (!days) return new Promise<StatGroup[]>(resolve => { release = resolve })
      return [{ title: String(days), rows: [] }]
    },
    providers: async () => [{ id: "sample", name: "sample", type: "api" }],
  })
  const first = state.stats.refresh()
  await state.stats.refresh()
  state.select(7)
  state.select(30)
  await state.providers.refresh()
  expect(state.providers.rows()[0].type).toBe("api")
  expect(state.stats.loading()).toBe(true)
  release([{ title: "stale", rows: [] }])
  await first
  expect(calls.join(",")).toBe("0,30")
  expect(state.stats.rows()[0].title).toBe("30")
  await state.stats.refresh()
  expect(calls.join(",")).toBe("0,30,30")
  expect(state.inUse()).toBe(false)
  state.dispose()
})

test("OpenCode discards late replies after the module is released", async () => {
  let release!: (rows: StatGroup[]) => void
  const state = createStatsState({
    current: () => true,
    stats: () => new Promise<StatGroup[]>(resolve => { release = resolve }),
    providers: async () => [],
  })
  const pending = state.stats.refresh()
  state.dispose()
  release([{ title: "late", rows: [] }])
  await pending
  expect(state.stats.rows().length).toBe(0)
  expect(state.inUse()).toBe(false)
})
