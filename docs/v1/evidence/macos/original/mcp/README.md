# FlyEnv MCP 原版窗口对照

固定 FlyEnv 提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，在 macOS arm64 用原版 Electron、Vue、Element Plus、Pinia、Monaco 和公共样式渲染。服务入口保留原版 `MCP/aside.vue`、`ASide.ts` 和侧栏开关。右侧直接挂载 `MCP/Index.vue` 及四个页面，继承主窗 `ElConfigProvider` 的中英文上下文。左栏仅挂待测模块。英语浅色 1200×800，简体中文深色 900×800，均为 2 倍像素。每种语言 38 帧。

## 复拍

在 FlyEnv-Rust 根目录运行，需相邻原版仓库及其已安装依赖、Node 和 Python 3。只核对已提交证据时运行第二条命令。

```sh
sh docs/v1/evidence/macos/original/mcp/run.sh
python3 -B docs/v1/evidence/macos/original/mcp/verify.py
```

复拍复用 `tests/parity/original-renderer/composer-probe.py` 的隔离 Electron 宿主。临时工作区从 Git 归档读取固定源码，结束时回收。宿主限制导航和网络。剪贴板、配置、服务响应、文件、监视器和 Finder 调用均在内存中模拟。令牌是固定示例，日志是合成 JSON 行，插件 Example Notes 仅提供本地化目录数据。没有启动真实 MCP 服务、调用真实工具、注册客户端或访问用户文件。

## 可观察行为

- 服务页 10 帧。默认端口 7682，自动启动和独立服务开关，浏览器来源接收与拒绝，远程访问警告、取消和确认，启动和停止的等待、成功与失败状态。取消后切页再返回才点击第二次，避免 Element Plus 受控复选框保留上一次原生输入值。重新生成令牌仅记录长度。
- 客户端 10 帧。复用 `src/shared/mcpClientConfig.ts` 的六个 HTTP 片段和 stdio 片段，记录两种复制、六次添加及一次错误。OpenCode 按原版提交 remote，其他客户端提交 http。保留 Codex 的 TOML。
- 工具页 10 帧。复用 `mcpToolCatalog.ts` 和 `mcpRuntimeCatalog.ts`，18 个内置工具、默认启用 16 个、7 个高风险项默认确认。覆盖启用开关失败、审批切换、原版 `applyApprovalPolicy` 回填、插件分组和插件移除后的内置组回退。
- 审计页 8 帧。缺路径和缺文件都显示无日志，底部三个按钮禁用。正常打开后复用原版 `Log/setup.ts` 的监视刷新、手动刷新、读取回退和清空分支。两次读取都失败时原版显示空白。清空写入失败时显示错误，清空成功时提示成功，退出页面后检查监视器数量为零。

## 原生审批边界

工具执行确认由 Electron 主进程的系统对话框提供，页面中的审批策略选择和远程访问警告均有真实 Vue 截图。系统弹窗外观未拍摄。`mcp-approval.cjs` 从固定提交提取 `MCPServer.ts` 中的按钮索引及 `confirmTool` 原方法，注入内存对话框、配置和通知接口。每种语言测试取消、仅本次、始终允许、关闭、偏好写入失败和对话框失败。原版把回车与关闭映射到取消，始终允许先写偏好再通知，写入失败时仅本次放行。未进行系统弹窗点击或真实偏好写入。

`shots/layout.jsonl` 记录窗口尺寸及 DOM 度量，`renderer.log` 记录 IPC 请求与脱敏效果，`approval.json` 记录原生审批方法断言，`sha256.txt` 收录全部 PNG 摘要。
