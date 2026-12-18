# macOS 旧版站点登记实现后审

独立 reviewer `site_import_review` 对照固定原版源码、前审与当前实现，并复跑原版格式样本和 Sites 存储用例。

| 行为 | 审查结果 |
| --- | --- |
| LHOST01 | 预览不创建注册表。复审发现原注册表在预览后被移除时会意外重建，现已改为用只读快照判断修订。首次确认提交前校验 8 MiB 落盘上限，超限保持目标缺失。 |
| LHOST02 | 保留数值与字符串身份、PHP 次版本和原始元数据。待复核的记录不占用已生效的监听，可通过 Sites 编辑确认。Web 渲染、系统 Hosts、证书目标、DNS 与 MCP 均排除待复核记录。当前不支持的自定义 rewrite 保留在登记中，预览状态为待复核。 |
| LHOST03 | Web 重载和系统 Hosts 有独立操作。可用记录随登记进入正在运行的 DNS 查询。原版按域名导出、按 ID 恢复的 Apache、Nginx 和 rewrite 旁车仍待处理。 |

独立复审发现自定义 rewrite 用例缺少预览状态断言，已补充 `NeedsReview` 和 `customRewrite` 检查，stable macOS arm64 定向测试通过。旁车仍未恢复运行。AppKit 选择器、同状态窗口、服务消费者和签名包待验证。详见[实测](../evidence/macos/legacy-sites.md)。
