# Apache 普通前台服务独立后审

审查对象为 `758fd48`，原版为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。macOS arm64 的两套直接 httpd、每个二进制的配置、共享日志、端口冲突保留服务及退出通过。首次后审发现普通安装行不能从 A 直接切换到 B，以及 Env 列遗漏次选目录。 本报告与 Host → Apache 站点集成分立。

## 两项修订复验

2026-12-11，普通行切换修订 `3895002` 与 PATH 回执 `461e6ae` 均经独立复验。**Apache 普通用户服务首段在 macOS arm64 通过。**

- 应用路由三个用例通过。A 运行时对 B 的具名组启动/停止和 restart 保持严格身份检查。普通启动 B 先检查、保留新端口；端口占用保留 A 的 PID/generation、HTTP 和偏好。另有目标通过预检但在前台启动阶段退出，真实 A 重新以原运行配置启动并恢复 HTTP。成功直切后 B 返回 HTTP，A 监听关闭。
- 真实 AppKit 宽窗两轮通过。最终复验先仅勾 B，A PID 86496 仍在 56843 服务；选回 A 时，向外部占用端口启动 B 失败，A 偏好、PID 和 HTTP 保留。释放端口再点 B 行启动，改为 B PID 86679、端口 56871，实际响应及 `apache/preferences.json` 一致；随后 B 行停止，下一次独立启动 B 在 56890 的 PID 86733 经确认退出后消失。测试最初在新停止按钮挂载前直接读取 enabled，被原生驱动拒绝；修订测试先等待该控件，再核实可用及实际状态。[仅勾 B、A 仍运行](../evidence/macos/apache-audit/apache-cross-selection-retested.png) · [普通行已切到 B](../evidence/macos/apache-audit/apache-switched-service.png)
- 两个实际目录均有 Env 勾，首选命令单独标识，实际运行与首选命令可分别属于不同安装。窄窗及旧回执回落另经三个原生表用例验证。FlyEnv 管理或外部设置的来源标识、系统 PATH 写入及其他 OS 仍分开验收。[环境列与 A8.6 实测](../evidence/macos/installation-environment.md)

## 首次后审的遗漏与复验条件

1. 普通安装表从正在运行的 A 切到 B。原版 `ServiceManager/index.vue` 与 `setup.ts` 只在转换期间禁用操作。点 B 的启动，经 `ModuleInstalledItem.startInternal`、`Module.onItemStart` 等待旧服务停止，成功后更新所选并启动 B。原始 renderer 中 A 运行时，B 行仍有可点的启动按钮。冻结版共用表 `src/components/ServiceManager/Index.tsx` 的 `!live() && rowRunning()` 会灰掉 B，后端 `apache/src/service.rs` 对任何不同运行 bin 的控制报 `inUse`。若只取消 UI 禁用，普通行的 `Installations.ts` 又会先存 B 的偏好。需要覆盖普通启动 B、B 配置/端口预检查失败、偏好及原 A 的 HTTP/PID 保留，以及明确绑定到版本的启动组和停止操作。单纯勾选另一行现已实测可以保留 A 运行，两类动作需分别测试。[原版切换状态](../evidence/macos/apache-audit/original-apache-cross-selection.png) · [新版切换状态](../evidence/macos/apache-audit/apache-cross-selection.png)
2. 两行的 Env 列有不同含义。测试 PATH 同时包含两套可执行文件所在目录，Homebrew 排在前面。原版 `ServiceActionStore.isInEnv` 对 PATH 里每个规范化目录检查，原版画面两行都有勾。原生 `platform::discovery` 只把命令查找首个命中的规范文件标为 `in_path`。新版 Homebrew 行有勾，Apple 行为空。这是公共安装表契约差异，宜分别追踪「目录在 PATH」及「当前解析到此命令」。[原版服务](../evidence/macos/apache-audit/original-apache-service.png) · [新版服务](../evidence/macos/apache-audit/apache-service.png)

## 实际运行

| 入口 | 独立复验结果 |
| --- | --- |
| 正常 AppKit → 服务 → 配置 | 1200×800 pt 英文窗口。2.4.66 配置保存 Listen 52696、LogLevel info，真实父 PID 66810；切选 2.4.59 后仍有 A 的停止按钮和 HTTP 200，B 的编辑器读 18089 默认值。再选 A，编辑器准确恢复 52696。2.4.59 随后单独保存 Listen 52746、启动 PID 66978。 |
| 错误日志、访问日志和退出 | 两个实际 httpd 都向各自的私有 HTTP 地址返回首页和 404；两个日志页可读本次启动及访问标记。第一个父进程按行停止，第二个由侧栏确认退出。测试分别等到原 PID 消失、监听断开。 |
| AppContext 真实服务 | 2.4.66 在 52860 上 PID 67962→68010；2.4.59 在 52871 上 68041→68074。真实 `-t`、成功重启、被占新端口的条件重启失败、旧 PID/generation/HTTP 保留、错误版本停止被拒绝、过期配置读/保存失败、退出和运行目录回收均通过。 |
| AppContext 探测缓存 | 受控命令计数。两次强刷加全新 AppContext 打开并再次扫描，共执行一次 `-v`。原位换成不同文件后，未重新扫描的检查被拒绝；新扫描报告新版本，计数变为二。 |
| 固定原版 Electron | 从 git archive 加载实际 Apache/Index、Config、Logs、ServiceManager、Conf、Log、Monaco 与原样式。只读绑定同一两行、选中与运行身份，以及 AppKit 读到的私有配置和日志。实际 DOM 断言五个页签、两行版本、选中样式与正在运行行。四份文件的原版 Monaco 模型逐字相等。 |

| 原始字节 | 长度 | SHA-256 |
| --- | ---: | --- |
| Homebrew 已保存配置 | 37 | 820e9a995f2da27a09e65654909dcb10c750e73471f1c26e81c39c5a93d4d380 |
| Apple 初始配置 | 75 | ced18db3cb47917b2478bd0120d118822ed4d7f77d30124358cebbdcb754cd66 |
| Apache 错误日志 | 936 | 5d238d167a6eaf80db8f491c1bf4c264978dc8b49ccdfdc83ce6731ecd2b1f2c |
| Apache 访问日志 | 305 | 0202eb2b04c71b201c1e6be5a0a68c86fa0b86ebed4f8ec3d04126b7c8408d94 |

## 画面对照与未验范围

- 服务页两行、运行标记及配置绑定位置相符。原版突出选中文字；新版另给整行背景色，底部还含运行 PID。原版回放只挂载 Apache 内容区，左侧为布局留白。真实原版工作进程和服务动作的证据来自固定源码及独立前核，回放中的按钮状态通过 DOM 检查。[独立前核](apache-service-independent-pre.md)
- 原版五页含版本管理，新版首段四页。原版配置视图带原文/常用切换及五个常用指令；新版此段只接私有高端口 Listen 和 LogLevel。原版 Monaco 的语法色与新版原生编辑器不同。实际配置的两条指令和末尾空行一致。[原版配置](../evidence/macos/apache-audit/original-apache-config.png) · [新版配置](../evidence/macos/apache-audit/apache-config.png)
- 错误及访问日志在 Unix 下均为模块共享文件，两个画面的日志内容相同。原版 Monaco 提前折行，访问日志含四条记录及尾空行，有两条在原版换行、原生宽度下各占一行。错误日志的长命令行也在两版折在不同位置。日志三项文件动作及 minimap 可见。[原版错误日志](../evidence/macos/apache-audit/original-apache-error-log.png) · [新版错误日志](../evidence/macos/apache-audit/apache-error-log.png) · [原版访问日志](../evidence/macos/apache-audit/original-apache-access-log.png) · [新版访问日志](../evidence/macos/apache-audit/apache-access-log.png)
- 首段生产运行配置是应用自己的模板。原版按选中命令 `-V` 读取 SERVER_CONFIG_FILE、按路径 MD5 命名配置与备份，并有 Host、SSL、PHP-FPM 及 Linux wrapper/envvars/低端口路径；这些能力和 Windows 服务仍需自己的结果。测试使用两个已安装可执行文件，各写私有临时根及回环端口。[模块范围](../modules/apache.md)

## 复现

在 macOS 与上述两个已安装版本下运行，`$PROOF` 指向一个新建的本地临时目录，`$ORIGINAL` 指向有渲染依赖的原版检出。

```sh
FLYENV_TEST_APACHE_BINS=/opt/homebrew/opt/httpd/bin/httpd:/usr/sbin/httpd \
  cargo test --locked -p flyenv-application --test apache_service -- --include-ignored --nocapture
python3 tests/ui/verify-apache.py --httpd /opt/homebrew/opt/httpd/bin/httpd \
  --httpd /usr/sbin/httpd --screenshots-dir "$PROOF/native" --original-fixtures "$PROOF/data"
python3 tests/parity/verify-original-renderer.py --views apache --original-checkout "$ORIGINAL" \
  --apache-fixtures "$PROOF/data" --screenshots-dir "$PROOF/original"
```
