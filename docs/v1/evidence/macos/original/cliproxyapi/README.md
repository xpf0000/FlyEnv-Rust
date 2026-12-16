# CLIProxyAPI 原版界面基准

在 FlyEnv-Rust 根目录执行 `sh docs/v1/evidence/macos/original/cliproxyapi/run.sh` 可重拍并校验。只检查已留证据时运行 `python3 -B docs/v1/evidence/macos/original/cliproxyapi/verify.py`。若目录位置变动，替换命令中的目录。复拍需要 macOS、2× 显示、邻仓 ../FlyEnv 的本地 Electron 依赖及 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 对象。

复用 tests/parity/original-renderer 的 composer-probe.py、Vite 和 Electron 宿主。git archive 读取固定版 src 与构建配置，并提取 static/tmpl/cliproxyapi{,.zh}.yaml 及 src/fork/module/CliProxyAPI/index.ts 的 envContent。用 APFS 克隆依赖，退出即清理。原版 CliProxyAPI 的 Index、aside、Config、Env、Logs 与公共表格、Monaco、控件、样式和词典在隔离窗口渲染。侧栏只挂本模块，编辑器沿用 n8n 基准的独立 vs-dark 主题。宿主拦截外部网络请求。版本记录、日志、服务动作、文件读取和监视都在内存中模拟，仅允许 app-fork:cliproxyapi 的 initConfig 请求，外链只记录目标。未调用软件安装、账号、真实服务或用户配置。

每组 11 帧，英文浅色 1200×800，中文深色 900×800。初次无安装自动进入 Static，切回服务空表及日志空态。载入两条模拟安装记录，启动后检查管理入口，再访问 Static、Homebrew、配置、环境变量、标准输出及错误日志。首次打开配置模拟创建 YAML、默认副本和环境变量。配置的恢复按钮可用，环境变量同位置禁用。再次打开管理页前将内存配置端口设为 18317，校验默认 8317、修改后 18317、发布页及两个文档地址。

shots/layout.jsonl 保留逐帧 DOM 尺寸与样式，shots/renderer.log 仅保留两条隔离交互记录，shots/sha256.txt 对应本次 PNG。verify.py 检查尺寸、哈希、页签文案、侧栏折叠、来源按钮、记录数、工具栏与调用记录。
