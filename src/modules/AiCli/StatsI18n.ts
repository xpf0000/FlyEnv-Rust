import { registerMessages, t } from "../../lang"

registerMessages("openCode", {
  stats: ["Stats", "统计"],
  allTime: ["All Time", "全部时间"],
  last7Days: ["Last 7 Days", "最近 7 天"],
  last30Days: ["Last 30 Days", "最近 30 天"],
  providers: ["Providers", "模型商"],
  providerId: ["Provider", "模型商"],
  noProviders: ["No credentials configured. Run `opencode auth login` to add one.", "尚未配置凭据。运行 `opencode auth login` 添加。"],
  "statsLabels.overview": ["Overview", "概览"],
  "statsLabels.sessions": ["Sessions", "会话数"],
  "statsLabels.messages": ["Messages", "消息数"],
  "statsLabels.days": ["Days", "天数"],
  "statsLabels.costAndTokens": ["Cost & Tokens", "费用与 Token"],
  "statsLabels.toolUsage": ["Tool Usage", "工具使用情况"],
  "statsLabels.avgCostPerDay": ["Avg Cost/Day", "日均费用"],
  "statsLabels.avgTokensPerSession": ["Avg Tokens/Session", "每会话平均 Token 数"],
  "statsLabels.medianTokensPerSession": ["Median Tokens/Session", "每会话 Token 数中位数"],
  "statsLabels.summary": ["Summary", "汇总"],
  "statsLabels.models": ["Models", "模型"],
  "statsLabels.totalCost": ["Total Cost", "总费用"],
  "statsLabels.cost": ["Cost", "费用"],
  "statsLabels.totalTokens": ["Total Tokens", "总 Token 数"],
  "statsLabels.inputTokens": ["Input Tokens", "输入 Token 数"],
  "statsLabels.outputTokens": ["Output Tokens", "输出 Token 数"],
  "statsLabels.reasoningTokens": ["Reasoning Tokens", "推理 Token 数"],
  "statsLabels.cacheReadTokens": ["Cache Read Tokens", "缓存读取 Token 数"],
  "statsLabels.cacheWriteTokens": ["Cache Write Tokens", "缓存写入 Token 数"],
  "statsLabels.totalRequests": ["Total Requests", "总请求数"],
  "statsLabels.totalSessions": ["Total Sessions", "总会话数"],
  empty: ["No Data", "暂无数据"],
  type: ["Type", "类型"],
})

const statLabelKeys: Readonly<Record<string, string>> = {
  OVERVIEW: "openCode.statsLabels.overview",
  SESSIONS: "openCode.statsLabels.sessions",
  MESSAGES: "openCode.statsLabels.messages",
  DAYS: "openCode.statsLabels.days",
  "COST & TOKENS": "openCode.statsLabels.costAndTokens",
  "TOOL USAGE": "openCode.statsLabels.toolUsage",
  "AVG COST/DAY": "openCode.statsLabels.avgCostPerDay",
  "AVG TOKENS/SESSION": "openCode.statsLabels.avgTokensPerSession",
  "MEDIAN TOKENS/SESSION": "openCode.statsLabels.medianTokensPerSession",
  SUMMARY: "openCode.statsLabels.summary",
  MODELS: "openCode.statsLabels.models",
  "MODEL USAGE": "openCode.statsLabels.models",
  "TOTAL COST": "openCode.statsLabels.totalCost",
  COST: "openCode.statsLabels.cost",
  "TOTAL TOKENS": "openCode.statsLabels.totalTokens",
  "INPUT TOKENS": "openCode.statsLabels.inputTokens",
  INPUT: "openCode.statsLabels.inputTokens",
  "OUTPUT TOKENS": "openCode.statsLabels.outputTokens",
  OUTPUT: "openCode.statsLabels.outputTokens",
  "REASONING TOKENS": "openCode.statsLabels.reasoningTokens",
  REASONING: "openCode.statsLabels.reasoningTokens",
  "CACHE READ TOKENS": "openCode.statsLabels.cacheReadTokens",
  "CACHE READ": "openCode.statsLabels.cacheReadTokens",
  "CACHE WRITE TOKENS": "openCode.statsLabels.cacheWriteTokens",
  "CACHE WRITE": "openCode.statsLabels.cacheWriteTokens",
  "TOTAL REQUESTS": "openCode.statsLabels.totalRequests",
  "TOTAL SESSIONS": "openCode.statsLabels.totalSessions"
}

export const statTranslationKey = (label: string): string | undefined => {
  const normalized = label.trim().replace(/\s+/g, " ").toUpperCase()
  return statLabelKeys[normalized]
}

export function localizeStatText(text: string) {
  const key = statTranslationKey(text)
  return key ? t(key) : text
}
