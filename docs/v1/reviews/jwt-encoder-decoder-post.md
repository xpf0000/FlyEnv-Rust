# JWT 独立后审

/root/post 对照 c39c72df、0a535e28 与工作树实测材料，复核两次增量，全部 APPROVED。审查只读，未另行重跑。

- tool.jwt-encoder-decoder.J1 双入口、收藏、会话、拖动、只读、两档布局通过。b9775220 挪至 Crypto 第五，复核默认图和 order。旧宽窗滚底及错误截图仅作卡片依据。
- tool.jwt-encoder-decoder.J2 四种算法、压紧 JSON、错误保留旧结果、修复和传递通过。
- tool.jwt-encoder-decoder.J3 外部验签、警告与解析失败、恢复和模拟乱序通过。指出去空白后无填充差异，313e95b6 修复，Rust 与第二轮冻结 AppKit 结果通过，首轮因重建弃用。

无未关闭问题。既有 Clippy 限制见证据，其他平台未验。
