# RSA Key/Pair Generator · macOS arm64

基线 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c（master 干净），FlyEnv-Rust main 5f0bb2c4be19f1dfa85f82205c42a94c2011c5b0 起步。代码 dfa55151，AppKit 使用当前工作区已有 Tools 外框、图标、主题与词典差异，未将这些改动纳入提交。macOS 15.0.1，NSH 0.8.1 (98b97b1)，rustup 1.100.1，/usr/bin/openssl LibreSSL 3.3.6。均为隔离数据根的开发宿主或指定测试，未打包。先按 README 将 ~/.cargo/bin、~/.local/bin 置于当前 shell PATH 首位。下列 ID 省略 tool.rsa-key-generator 前缀。

## 入口与对照

- R1、R2、R6 的原版依据为 Tools/Index.vue、RSAKeyGenerator/Module.ts、index.vue 和 store.ts。git log 与 -S 追到 2c815da0 及 94291e9d。保留标题后星标、英文控件、Bits :、步进器、刷新、公私钥顺序及外层滚动。按既有 Crypto 顺序插在 EncryptDecryptText 后，未移动已有 Token。NSH readonly 允许选择，去掉原版 DOM 拖角；沿用原生边框、焦点、滚动条与 DocumentCopy 图标。
- python3 -B tests/parity/original-renderer/tools-rsa-probe.py 通过。固定 Vue 组件和 ElConfigProvider，单工具目录，NodeFn 空值夹具，仅测布局。首次适配器引号缺失导致 Vite 失败，修正后通过。首次 800 度量取在侧栏动画中途，后审要求改为布局稳定后读取。[原版中文深色](original-tools-rsa-800-zh-dark.png) · [原版英文浅色](original-tools-rsa-1280-en-light.png)。
- R6 与 R3 首次真实运行使用 python3 -B tests/ui/verify-rsa.py --width 800 和 --width 1280。窗口均高 800，正式 App.tsx → nav-tools → tools-aside-rsa-key-generator，自动生成、刷新清空两栏、换对通过。800 单列 x88 宽669，公私输入高 220/598，1280 双列 x563/906 宽331，间距12，输入高451/1501。首轮 800 截图时已生成一次性测试密钥，删除临时图，改在临时目录断言两栏空后才导出。初版进程所有权改变后沿用布局数据，生成与回收单独复测。

## 系统与异常

- R3、R4，cargo test --locked -p flyenv-tools --lib rsa:: 通过 2 项。0/504/513/16392 拒绝，512 完整生成，16384 启动后替换、取消与 shutdown，过期 ID、重复收取、无效私钥的导出错误。原版 AppNodeFn 以 forge workers 4 生成；新版 Tools 以单个私有进程组生成 PKCS#1，经匿名管道给短命 rsa -pubout 导出 SPKI，成对交付并转换 CRLF。900 秒上限在轮询生成阶段检查，导出阶段同步执行。未等待 16384 完整生成。历史兼容下限 512，默认 2048。
- 初次 controls 在测试宿主退出后发现 16384 位进程 PPID=1，确认归属后清理。改用 OwnedProcess::start_group 和管道，复测 rsa_host_exit 跳过析构后 ps 确认进程组消失。仅进程监管依赖增加到两个锁文件，无新包。无磁盘缓存、配置、服务、安装、托盘、网络、Helper 或旧数据迁移业务。仅收藏由既有 Tools 偏好保存，bits 在模块实例内保留，密钥限页面，用户主动复制后由系统剪贴板管理。
- R5，Swift 包装器运行 verify-rsa.py --case copy。实测 pbpaste 读两份 PEM，公钥头和私钥尾含 CRLF，用 /usr/bin/openssl rsa -pubout 从剪贴板私钥再次导出，逐字节等于公钥；刷新后复制空串，恢复原剪贴板。首次通过时开发宿主与进程监管改动构建有交叠，仅沿用复制行为。后审加严非文本外部变化保护，另用固定宿主复验。

## L1 / L2 边界

- Rust 首次检查命中 MacPorts rustc 1.86，切换当前 shell 的 rustup 后继续。首轮 wire 生成时 Rust 文件尚缺，接入实现后检出 tools 样本不全，补应用层真实 startRsa/pollRsa/cancelRsa 与非法入参拒绝，序列化样本前清除密钥。进程监管引入 flyenv-platform 依赖后重跑 python3 scripts/check-wire.py --write --self-test，通过 81 类型及 560 方法，原接口样本保留。
- python3 scripts/check-architecture.py、--runtime、--self-test 通过。仅 Tools 私有扩展，无共享运行时代码改动。ohmyrust doctor 无阻塞，deps 为 ok（32 组重复依赖）；audit 仓库级退出 2，388 项错误，命中 rsa.rs:156 的 HARDCODED_SECRET 是解析 PEM 时匹配格式头，未嵌入密钥。cargo clippy --locked -p flyenv-tools --lib --tests --no-deps -- -D warnings 非零，6 项仅在未改动的 converters.rs:342 及 json_converter.rs:105/364/680/1114/1362。未放宽检查或修其他工具。未跑全工作区或发行 gate。
- [800 原生](app-800.png) · [1280 原生](app-1280.png)。原版等待 500ms 后复测得到单列 x88 y188/331 宽669，双列 x563/906 y188 宽331。两边空卡高131，原生短暂可见滚动条。复拍用 python3 -B tests/ui/verify-rsa.py --case empty --width 800 或 1280。原版归档夹具未包含应用左侧全局菜单，正式宿主使用实际菜单。

## 冻结结果

dfa55151，开发宿主 target/debug/nsh-app-flyenv-native-macos-host SHA256 6b2607a5b8988ab6f64c7b1645b7f9423679bacffb84b37ff0ad6f56219cdfb1。背景 AppKit，不改生产源码或热重载，测试脚本单独修订。nsh check 与默认 cargo clippy --locked -p flyenv-tools --lib --tests --no-deps 退出 0，警告见上。
- R1.1–2、R2.3，python3 -B tests/ui/verify-rsa.py --case navigation 退出 0。滑条 press 无可按节点，改用真实 drag，位数变化且为8的倍数。收藏出现，Home 搜索 RSA 后重新进入，再次生成且保留位数。
- R3.1、R4.4、R6.2，--case layout 退出 0。实际两栏有值，刷新立即双空、随后公钥不同，1280 双列，私钥高1522。--case empty --width 800 退出 0，R6.1 空态复拍成功。检查隔离数据根文件和宿主日志未见私钥头。
- R3.2、R5.1–3，swiftc tests/ui/rsa-pasteboard.swift -o /tmp/rsa-pasteboard 后运行 /tmp/rsa-pasteboard，退出 0，输出 Both clipboard PEMs match 和 Restored pasteboard；前后宿主摘要一致。
- R4.2，nsh test tests/ui/Rsa.test.tsx --target macos 退出 0。首次真实时钟下独立 press 的耗时跨过防抖窗，出现 started 4、canceled 1；改用 NSH 手动时钟，修正一次插行语法错误后通过。AppKit 夹具验证 349ms 未发出、350ms 后失败双空、刷新重试、连续刷新合并、慢结果不覆盖、离页取消。R4.1、R4.3 见 Rust 实测。
- R2.1–2、R6.3，--case controls 退出 0。NumberInput 外壳不能 press，换键盘上键；type 默认追加导致上限 16384，改用 clear。旧合并脚本在 slider press 处失败，拆出 navigation 后补测原来未到达的数据检查、新增只读选中删除与长度断言。2048→2056、513 显错、1024 恢复且 PEM 变短，滚动后私钥 y 减小。数值控件无自然语言输入需求。
