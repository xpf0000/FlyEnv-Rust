# macOS n8n 原版 Vue 基准

在 FlyEnv-Rust 根目录运行以下命令。依赖相邻 FlyEnv 检出的 Electron、Vite 及原版 node_modules，要求 macOS、APFS 和 2× 屏幕。移动此目录后将第一个路径替换为实际位置。

```sh
dir=docs/v1/evidence/macos/original/n8n
sh "$dir/run.sh"
python3 -B "$dir/verify.py"
```

原版固定在 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。复用 tests/parity/original-renderer/composer-probe.py，在临时目录解开 git archive，APFS 克隆依赖，用独立 HOME 和 Electron 数据目录运行隐藏窗口，退出回收。宿主启用 sandbox、contextIsolation，阻止打开新窗口、网页导航和网络请求，只允许加载本次构建资源及 data URL。渲染层挂载原版 N8N/Index.vue、aside.vue、Manager.vue、setup.ts、Config.vue、Users.vue、Logs.vue、ServiceManager 模板、Monaco、XTerm、ElConfigProvider 和原版语言包。侧栏只保留 n8n 一项。共享服务控制、目录和文件、版本列表、用户数据、服务进程及 PTY 边界使用内存替身。FileWatcher 不访问磁盘。安装命令只核对字符串，没有调用 npm。未接触真实账户、服务或数据库。

每档保留 26 个状态。英文亮色 1200×800，中文暗色 900×800。原图为设备像素，layout.jsonl 为逻辑像素，包含 DOM 框、样式及裁切信息，滚动区域外元素可能有非零尺寸。renderer.log 记录模拟请求和操作。verify.py 检查两档实际尺寸、摘要、折叠状态、服务与版本行数、终端、13 项配置、重置提示、用户和菜单数量、各弹窗宽度及编辑器。光标、动画帧会影响再次生成的 PNG，摘要只用于核对本次证据。

- 空安装首次进入版本管理，手动切换至空服务列表。安装夹具含 2.2.1 和 2.1.0，记录服务停止与运行、版本列表、空列表、加载、安装和结束确认。版本管理页实际调用原版 setup.ts，NodePty 替身只接收受限命令和窗口生命周期事件。
- 配置含源文件、常用设置首屏和底部、重置确认框。仅取消，不触发 resetOwnerDB。日志读取合成的 2.2.1 启动日志。
- 用户页有正常所有者、停用管理员和待激活成员。记录目录扫描、创建和角色选择、修改所有者密码、两种权限的菜单、名称、密码、角色和删除弹窗及空表。弹窗均取消。Users.vue 保留邀请链接分支，但固定版本 src/fork/module/N8N/database.ts 的 userCreate 不返回 inviteAcceptUrl，未人为构造此状态。

首轮错误地要求两行启动按钮同时可见。原版 src/render/style/index.scss 的 .start:not(.current) 在非悬停时隐藏，改为核对两条记录和一枚当前启动按钮。第二轮英文拍完后，Electron 无法跨进程序列化含回调的记录对象，改为在渲染端先序列化记录。宿主关闭 GPU，XTerm 在 WebGL 上下文创建失败时走原版备用渲染路径。
