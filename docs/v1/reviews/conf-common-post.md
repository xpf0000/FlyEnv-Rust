# Nginx 常用配置字段后置审查

行为 `conf.nginx.common-fields`，独立 reviewer `inventory`。核对了固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 Nginx/Config.vue、Conf/common.vue 与 commonItem.vue，前审、原生 CommonFields、CommonDirectives、DocumentController、Conf 保存入口、共享 Fields 和两条测试路径。

**裁定**：通过已核实的九字段卡片、草稿和实际保存工作流。完整同状态视觉与不同平台验收仍在进行。

- 已关闭的阻塞发现一：真实 Nginx 1.27.5 原本接受带 `add_header X-Anchor https://example.invalid/#fragment;` 和 `gzip on;` 的配置。初版把 URL 内的 # 视作注释，切换 gzip 后重复声明，真实 `nginx -t` 失败。改用完整词法 token 后复测原文件、切换 gzip 的文件及进一步修改 timeout 的文件，三个独立 `nginx -t -p <临时目录> -e stderr -c <文件>` 都通过。
- 已关闭的阻塞发现二：旧键随每次保存返回的新 ConfigFile 改变，禁用字段在保存后丢失最后值。现在只在成功加载新草稿时轮换 DocumentController.editSession；保持当前会话保存和切视图保留禁用值。该判断来自实现复核，专门的禁用→保存→重启用界面操作尚待验证。
- 已关闭的阻塞发现三：初版清空中的输入实际写成 `keepalive_timeout ;`，真实 `nginx -t` 报参数数量错误。复核修正版：空白及含语句分隔符的输入只在当前常用表单提示，按钮和快捷键均走同一保存检查，切回源码取得最后合法草稿。实际解析测试覆盖空白、非法分隔符、重复或嵌套指令、尾注释与不含 http。运行 `node --experimental-transform-types tests/architecture/nginx-common.mjs` 通过。
- 已关闭的证据缺口：直接点击重新载入再查看相同编辑器内容可能读到旧屏幕。macOS arm64 的 `python3 scripts/verify-workflow.py --common-fields-only --screenshots-dir <临时目录>` 从默认 App.tsx 入口切到常用页、修改 60→137、保存并回到源码；独立进程读取磁盘内容，断言完整文件只改了目标值。此次本地日志 `/tmp/flyenv-v1-conf-workflow.log` 显示 1/1 和逐字文件核对通过。
- 实际输出图 `/tmp/flyenv-v1-conf-images/v1-common-fields.png` 可见按序的九张卡片、启用状态、说明入口、gzip 下拉与禁用值。该次截图实际为 2400×1600 像素、三列；用户原版参考为 2048×1259 像素、四列。两者窗口、侧栏宽度、配置值和启用状态不一致。尚无同状态宽度四列或窄窗两列、深色、中文、控件焦点/悬停及工具提示的完整实测；本次证据不足以宣布视觉完全对齐。配置工具栏由独立行为 `conf.file-actions` 跟进。Windows/Linux 未运行。
