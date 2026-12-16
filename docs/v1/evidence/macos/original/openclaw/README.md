# OpenClaw 原版窗口基准

在 FlyEnv-Rust 根目录运行 `sh docs/v1/evidence/macos/original/openclaw/run.sh` 复拍并校验。复拍需要 macOS、2× 显示和相邻原仓已安装的 Electron 依赖。仅检查已保存的证据时运行 `python3 -B docs/v1/evidence/macos/original/openclaw/verify.py`。

从 FlyEnv 提交 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 归档原始源码。沿用 tests/parity/original-renderer 的 Composer 宿主、全局样式、Element Plus 语言上下文、词典、Monaco 和 XTerm。隐藏窗口挂载 OpenClaw 的 aside、Index、Service、Config 与公共 Conf，侧栏只放该模块。依赖使用 APFS 克隆，退出后清理临时副本。

## 两套状态

英文浅色 1200×800 与中文深色 900×800 各 30 帧。编辑器沿用独立 vs-dark 主题。

- 未安装、刷新中、CLI 安装中和完成、网关缺失、网关安装中和完成、已安装、全部折叠。七组配对截图展开 14 个分类，记录 119 个不同的命令按钮。
- 待输入的 `openclaw config get ` 末尾保留空格，取消后运行帮助命令。分开验证命令组的普通网关安装和服务页专用网关安装。前者只传单条安装指令，后者在 macOS 按顺序传强制安装、bootstrap、深度检查。
- 网关启动中、运行且具备面板地址、运行但没有面板地址、停止中和启动失败。配置文件位于模拟目录 `~/.openclaw/openclaw.json`，断言 Monaco 已加载示例端口。
- 保留 ec122bef 的版本行更新入口和备份组更新入口。原仓 043533fa 的 openclaw-service-test 与 openclaw-command-i18n-test 断言源码入口、更新刷新标志及命令描述。本轮另用实际 Vue 点击核实运行结果。

## 原版差异

版本行点击更新时，模板先解包 xtermDom，setup.ts 的 doAction 在临时终端挂载前读取未定义引用的 value，窗口仅出现取消按钮。首次试拍在执行其他任务后得到 null，切配置再回服务得到 undefined。update-ref-error 保存切页返回后的异常画面，renderer.log 记录对应 TypeError。命令组中的同一更新指令可正常执行，update 和 update-done 保存该路径。英文展开侧栏的一次点击同时触发 v-model setter 和 change，两次提交停止请求。中文折叠时从主面板停止只提交一次。

## 离线范围

宿主阻止网络访问及窗口导航。IPC、终端输出、文件、外链均为内存适配器，记录命令和目标供校验。没有执行实际安装、提权、服务操作或打开面板，没有接触账号及用户配置。宿主关闭 GPU，终端使用 DOM 渲染。未验证后端的状态解析、延时复查和真实文件写入。适配器单独模拟网关未安装分支，macOS 上原版状态解析器可能把空输出当作已安装。该截图只验证前端收到未安装状态后的表现。
