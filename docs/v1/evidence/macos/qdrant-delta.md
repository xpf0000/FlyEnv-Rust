# Qdrant 单模块增量验收

2026-12-22，macOS 15.0.1 arm64，NSH 0.8.1 (98b97b1)，rustc 1.100.1。固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。原版工作树干净，Rust 起点 a95ca47a 已有无关工作树变更（含 Homebrew、Tools、共享 UI 和文档），未回退或纳入提交。原版依据、工作包和适用边界见[模块](../../modules/qdrant.md)。以下通过项有效，当前证据分为开发宿主、真实系统和 fixture，未做签名发行包验证。

## 生产窗口

用 [verify-qdrant-delta.py](../../../../tests/ui/verify-qdrant-delta.py) 的 App.tsx 正式入口，私有 HOME、FLYENV_DATA_ROOT 和 FLYENV_POC_HOME，原版模板限定回环、禁用遥测。测试目录内的 qdrant 是 [1.18.3 arm64 官方包](qdrant-download.md) 解出的程序，web.zip 为官方 v0.2.13。按断言单选 mode。

```sh
export PATH="$HOME/.cargo/bin:$PATH" CARGO_TARGET_DIR="$PWD/target"
python3 -B tests/ui/verify-qdrant-delta.py /tmp/flyenv-qd-check /tmp/flyenv-qd-check/shots "$mode"
```

- f94a1a4a，all，1200×800 英文浅色。Q6.register 首轮取消不登记，确认只生成一份私有记录，61 份文件摘要不变。Q1.group 首轮虚拟侧栏未挂载启动组，增加滚动定位，使用新根重新建立旧库作为前提。[启动组](qdrant/group.png)指定路径启动 PID 98937，HTTP 65342，读取已有点 42。Q5.save 编辑 YAML 并按 ⌘S，[磁盘保存](qdrant/saved.png)后 PID 99039，65344 就绪、旧端口释放、点 42 仍在。Q7.logs 轮换 stderr，[刷新](qdrant/rotated.png)显示 rotated-qdrant，取消保留，确认后 0 字节。Q1.tray 主窗隐藏后 AX 操作真实菜单栏托盘，PID 文件清除。Q6.reopen 重开后仍能读回 42，停止后 HTTP 与 gRPC 均关闭。修正定位后退出 0。
- 8988492e，freeze，宿主 SHA-256 42b924ba2244c8e3826f9f4181a347628c39f84fea96d083bb903a764733a51f。因后审发现点分键，改动有效配置解析，针对 Q6.register/reopen 与 Q1.sidebar 重新验证正常模板。[选中旧库](qdrant/registered-8988492e.png)取消及确认、61 份文件、侧栏启动 PID 2613、49273 就绪，重开查回 42，停止释放。Q7.web 之前独立启动 Chrome 只能证明渲染，补验真实点击后、启动 headless 前，服务访问日志出现浏览器 GET /dashboard HTTP/1.1 200。独立 Chrome 执行脚本的 DOM 为 23021 字节，包含 Collections。退出 0。冻结窗口期间源码和开发宿主保持不变。
- 8988492e，commands。Q2.note 输入 vector 并回车，偏好文件对应 bin 读回。Q2.path 环境入口写入临时 command-env/env/qdrant，解析至包含空格的安装目录。首次点击更多打开详情，未触发菜单。Q2.alias 用 alias 模式改为悬停并创建 qdlegacy，运行真实别名 --version 返回 1.18.3，退出 0。无系统 PATH 写入。
- Q3、Q8 见[下载](qdrant-download.md)及 [MCP](qdrant-mcp.md)。正常嵌套配置无点分键，后审修正不改变下载、MCP 映射和服务调用，正常启动以 freeze 补证。

## 代码检查

- 首次 Cargo 从 PATH 取得旧 rustc 1.86，依赖要求更高版本。前置 ~/.cargo/bin 后 cargo test --locked -p flyenv-qdrant --lib 5 项通过，2 个官方资源测试沿用旧证据。cargo test --locked -p flyenv-qdrant --test server 3 项通过，2 个双版本实测沿用[旧服务结果](qdrant-backend.md)。本次新测点分路径启动拒绝且未创建 other。
- Q6.guard，python3 scripts/check-wire.py --write --self-test 首轮及修正后 --self-test 共 82 种类型、602 个模块方法。AppContext fixture 证明停机无配置时不建目录，配置摘要、peer、软链、占用、重复登记拒绝，恢复后可登记。后审补强直接预览断言，覆盖 cluster、复合路径、大小写、快照与服务端口。两个私有操作 storagePreview、registerStorage 使用严格参数，旧 dashboardUrl 及标准接口保留。未改公共生产契约。
- nsh check、python3 scripts/check-architecture.py、--runtime、--self-test 通过。cargo fmt --check -p flyenv-qdrant、cargo clippy --locked -p flyenv-qdrant --all-targets -- -D warnings 通过。ohmyrust doctor 无阻断，deps 工作区 32 组重复依赖，audit 工作区 388 errors、218 warnings，无 Qdrant 命中，模块 audit 100。未扩大到全工作区 gate。

## 最终窗口与针对性复验

- Q1.narrow，首次将测试 locale 写为 zh，宿主提示 Invalid appearance settings，截图无效。改为 zh-CN 并直接断言中文可访问标签，暴露 800 pt 下隐藏备注、环境、别名列的问题。对照原版 ServiceManager/index.vue 及 [Q1/Q2 补审](../../reviews/qdrant-delta-pre.md)，176da696 选择既有 keepColumns，未改共享组件。dark 退出 0。[800×800 中文深色](qdrant/register-dark.png)、[横滚](qdrant/scrolled.png)、[实际详情](qdrant/details.png)。别名列移动超过 25 pt，服务和操作位移各小于 2 pt，完整路径和登记按钮可访问名称通过。长路径按原生表格截断，详情可读。当前公共 RowButton 已对未选中停止行使用 hover 和 focus-visible，取代旧后审所见常显。
- 176da696642dcef62636309a95032d437a32445c，nsh check 通过。keepColumns 改变服务表布局，freeze 用同一版宿主检查受影响的行按钮和 Web 入口，运行时拒绝 rebuilt App.tsx。1200×800 英文浅色，[停止](qdrant/registered-candidate.png)后明确登记，[行启动](qdrant/running.png) PID 3910，49590 端口收到默认浏览器请求 200，Chrome 独立渲染，重开读取点 42，退出 0。未重跑下载与 MCP。新登记操作是原生安全差异，原版无此按钮；组件沿用 IconButton 和系统确认框的焦点、悬停、取消和禁用行为。
- Q5.finder、Q7.finder，8988492e 的 panels 通过系统 AX 证实 Finder 分别选中 config.yaml 和 qdrant-1.18.3-start-out.log，使用私有目录见证文件，两次都关闭本次新开的窗口。此轮后续打开面板超时，开发窗口出现重建，未作为冻结验收。采样定位到辅助进程遍历文件面板。改为面板打开后启动限定 PID、文件名与目录的驱动并增加等待时间。files 首次确认了打开和保存位置，但脚本误查 config.yaml。依据 ext/flyenv-native/src/lib.rs 的 export_config，macOS 给文件名附加 -custom 后由面板补扩展名。
- Q5.panels，176da696，files 仅补验文件面板和默认配置，退出 0。打开 Input.yaml，另存 config-custom.yaml，导出结果和输入逐字节一致，原配置仍未改变。随后在停服状态加载默认值并保存，磁盘内容等于原版模板，全程未启动该配置。Finder 和打开、保存均使用真实系统面板和 AX，未改系统设置。

## 74d85565 后的界面回归

macOS arm64，NSH 0.8.1，1200×800 中文浅色。独立前审对照原版 c39c72df 的 ServiceManager 和 ElProgress。独立后审复核 Module.tsx（28ed70ea）与 StaticTable.tsx（3f293ca8）、真实窗口及系统结果，要求下载断言排除 0%，加强后复核通过。

- Q3.cancel，未知总量时原生不定进度指示填满轨道。共享 Static 表改为空条并显示已收字节。运行 `python3 -B tests/ui/verify-qdrant-delta.py "$Q" "$Q/shots" download`，1.19.2 从 [0 B](qdrant/starting.png) 到 [8%](qdrant/receiving.png)，断言 1–99%，取消后未发布安装。另跑 `nsh test tests/ui/StaticVersions.test.tsx --target macos` 两项通过。
- Q1.sidebar、Q6.register、Q6.guard，同命令末参改为 direct。[停止时无常规底栏](qdrant/no-footer.png)。隔离副本 1.18.3 点启动后取消，61 个文件及登记状态不变。确认登记后[继续启动](qdrant/direct.png)，PID 8649，端口 50469，读回点 42。停止后替换快照目录，拒绝启动，仅出现[顶部中文公共错误提示](qdrant/toast.png)。未修改用户数据库。此轮仅实测 macOS arm64。
