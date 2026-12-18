# macOS arm64 旧版软件版本偏好

固定原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。原版 Electron 39.8.10 通过 `ConfigManager` 写入隔离的 `user.json`，原版 `InstalledVersionNote` 的 localForage 存储分别写入两份 Nginx 的备注。两份安装是本机 arm64 Nginx 1.27.5 的独立可执行文件副本，位于不同目录。

```sh
python3 -B tests/parity/version-notes/run.py --native-nginx /opt/homebrew/bin/nginx
python3 -B tests/parity/version-notes/run.py
cargo test --locked -p flyenv-application --lib version_migration
node --experimental-transform-types tests/ui/verify-version-preference-selection.mjs
nsh test tests/ui/Directory.test.tsx --target macos
```

生产 `AppContext` 验证预览取消、再次预览并确认、精确选中第二份同版本安装、两条备注、普通版本列表重扫和重开。Nginx 在导入前后均为停止状态，两个旧资料目录的指纹保持一致。另行验证备注导出的正常、缺失、过期和损坏四种实际 Electron 存储，输出权限为 0600。见[真实原版备份运行日志](round-trip.log)。

七项定向 Rust 回归覆盖确认、原文件被替换、已存备注保留、旧快照保存被拒、Java 8 格式及包装器、两个目录软链接换目标场景和目录写入失败。共享服务表的迟到扫描复现验证磁盘上的新选择及扫描目录。扫描目录界面 11 项回归通过，包含导入前已经打开的目录对话框重读和再次提交。

Apple Apache 2.4.59 和 Homebrew Apache 2.4.66 用实际 `apachectl -v` 生成旧版三元组，经产品桥接导入选择和备注，重开后保留已验证的 `httpd` 路径。Homebrew 包装器通过可变的 `opt` 链接引用 `httpd`，恢复时实际声明必须解析到扫描中的同安装行。MacPorts 的相邻包装器分支和自定义安装的其他脚本布局仍待验证。由变量或多重声明决定目标时，界面保留目录并提示重新选择安装。

```sh
cargo test --locked -p flyenv-application --lib apache_original_wrapper_round_trip -- --ignored --nocapture
FLYENV_APACHE_WRAPPER=/opt/homebrew/bin/apachectl cargo test --locked -p flyenv-application --lib apache_original_wrapper_round_trip -- --ignored --nocapture
```

开发宿主已在 1200×800 和 800×640 打开 Settings 的导入面板，执行取消、重开并点击原生文件选择器。锁屏下系统前台为 `com.apple.loginwindow`，Open 面板助手返回 18。窗口服务器图像为空，NSH 进程内图仅核对了表单控件和底部按钮。系统选择、窗口内完整导入及新签名包内执行均待复验。

```sh
python3 -B tests/ui/verify-legacy-versions.py --nginx /opt/homebrew/bin/nginx --screenshots-dir /private/tmp/flyenv-legacy-versions-window
```
