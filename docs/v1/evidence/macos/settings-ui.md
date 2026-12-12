# macOS 设置中的字体与编辑器

实测环境为 macOS 15.0.1 arm64、NSH 0.8.1、Rust 1.100.1。固定原版 c39c72d 的[同状态测量、控件与消费链](original/settings-ui.md)供复核。全部窗口使用隔离数据目录。

## 从设置到实际文档

- [英文浅色 1200×800](settings-ui-light.png) 进入 UI 即有系统字族、vs-dark、16、2，首次进入未写文件。原版首次异步预览偶尔显示浅色，原生从第一帧遵循已选深色。首次测试发现 NSH 内置高亮随应用底色导致对比度低，已使用原版共享编辑器的 INI 颜色规则，按编辑器主题为可见行着色。
- [深色中文选择器 860×640](settings-ui-options.png) 已设置 Arial。代码字体可过滤，显示字族与两个示例。[Monaco、hc-light、18、1.5](settings-ui-dark.png) 与[滚动后六行预览](settings-ui-preview.png) 保持约 27 点行距。编辑示例后设置文件字节对应的 JSON 值不变，重开时样文恢复。原生滚动条、行号和缩略图有绘制差异。
- [Nginx 配置](settings-ui-config.png) 与[只读日志](settings-ui-log.png) 延续独立浅色编辑器、深色外壳和代码字体。尝试粘贴未改变日志内容。重开后尝试无效数字及把隔离 settings.json 临时换成目录，保存失败显示通知，原 hc-light 仍被选中。恢复文件后 hc-black 能保存，选择 Default 只清空代码字体。测试初版直接按 Default 会撞到输入框同名文本，改为过滤前缀后选择完整行。
- 另一个普通窗口中 npm 任务运行期间切换到设置改为 Monaco，再运行另一个项目并恢复原任务。两次记录均为 PID 74465 且只启动一次。切换版本后重新运行、pnpm 退出 7、过期脚本拒绝、退出时回收后台 PID 74920 均通过。用本机已存在的 npm、Yarn 1.22.22 和 pnpm 10.28.1 执行离线测试脚本，两个隔离项目均未生成 node_modules。

## 可重复验证

```sh
cargo test --locked -p flyenv-application --test editor_preferences --test onboarding -- --nocapture
cargo clippy --locked -p flyenv-platform -p flyenv-application --tests -- -D warnings
node --experimental-transform-types tests/architecture/scheduling.mjs
python3 tests/ui/verify-editor-settings.py --screenshots-dir "$OUTPUT"
python3 tests/ui/verify-node-scripts.py --manager-bin "$PRIVATE_BIN"
for test in LogReader TerminalProviders ConfigActionsReview EditorCommands
do
  nsh test "tests/ui/$test.test.tsx"
done
```

PRIVATE_BIN 为含 pnpm 可执行入口的临时 bin。Rust 新增的旧版本红测曾返回 unknown_operation 和缺失首次 editorConfig，现两组各 2/2，通过 Core Text 查询到 180 个字族，含 Menlo。调度测试验证拒写之后的字段合并和 Monaco 边界，四个 NSH 用例文件共 5 项通过。另通过 cargo fmt、TS 7.0.2、架构负例、迁移门禁及定向 Clippy。以上窗口是开发构建。独立后审、签名包、系统 Hosts、AppLog 和其他独立工具的消费范围仍分别追踪。

独立后审发现配置区使用单行日志规则会把跨行闭括号标红，同时覆盖专属语言。已保留原有文档的语言和同色系原生语法，反转时根据配置格式使用可见行配色。修订后的截图来自两次启动的 AppKit 复跑。LogReader 增加一项 XML、YAML、TOML、跨行及双向主题回归。Base64 和 URL 的普通输入及结果只跟随应用字族。
