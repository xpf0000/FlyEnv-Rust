# WiFi 二维码 · 独立后审

/root/post 核实原版 c39c72df、9b1cf6a3..c168a9f3 及后续测试增量（850cd9cf），13 条断言通过，未发现阻塞或高优先级问题。[证据](../evidence/macos/tools-wifi-qr/README.md)

- WQ1 当前工作区实际外框，12 pt 内边距修正后，两尺寸同状态一致。收藏和清空仅按隔离数据根和宿主输出判定。
- WQ2 核对原组件与编码、筛选、密码重新掩码、Vision 内容和两处原版缺陷适配。
- WQ3 核对颜色、queryTool 迟到结果、普通 QR 回归。输入首次冻结失败，确认仅 input 复测无重建，退出 0。
- WQ4 核对 save_tool_qr、取消、拒写、重试、解码及 Finder 选中见证。创建与覆盖沿用未变原生链路证据。
