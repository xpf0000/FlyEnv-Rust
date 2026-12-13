# 语言项目列表、快编与服务启停

macOS arm64，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。[原始对照](original/lang-projects/README.md) · [源码与清单](../../modules/language-project-list.md) · [独立复核](../../reviews/language-project-list-post.md)

## 原生窗口

```sh
python3 -B tests/ui/verify-language-list.py --screenshots-dir "$OUTPUT"
python3 -B tests/ui/verify-node-projects.py --screenshots-dir "$OUTPUT"
python3 -B tests/ui/verify-node-running.py --screenshots-dir "$OUTPUT"
python3 -B tests/ui/verify-node-running.py --python /opt/homebrew/bin/python3.12 /opt/local/bin/python3.13 --screenshots-dir "$OUTPUT"
```

App.tsx，2 倍屏，英文浅色 1200×800 与中文深色 900×800。使用隔离目录，数据和版本号同真实 Vue 探针。对照时原版只为侧栏留位，新版有真实导航。列表测试用只回报版本的程序及机器已有安装，额外选项会改变下拉高度和位置。由键盘 F2 或空格进入快编，未以此推断真实鼠标双击或输入法候选框交互通过。NSH 开发窗口在后台，由进程内原生渲染截图。

列表行 49.2、宽 940，菜单 14 个条目按原版插槽顺序检查。第一次滚动后触发器仅部分可见，NSH 继续自动横滚，指针离开原位置。改成滚动至最右端并等待控件就位之后悬停。验证预览期间磁盘原序、关闭后才换序，路径、备注、版本、首尾空格和大小写筛选，切页与各语言独立保留，清除后全量顺序正确。Node [英文附加端口](language-project-list/en-node-ports.png)和[中文](language-project-list/zh-node-ports.png)实测 320 宽、32 行高，两个项目端口与说明。列表截图按实际窗口和状态分组。

| 界面 | 列表 | 快编 | 菜单 | 排序 | 预览 | 保存 |
|---|---|---|---|---|---|---|
| en node | [list](language-project-list/en-node-list.png) | [quick](language-project-list/en-node-quick.png) | [menu](language-project-list/en-node-menu.png) | [sort](language-project-list/en-node-sort.png) | [preview](language-project-list/en-node-preview.png) | [saved](language-project-list/en-node-saved.png) |
| en python | [list](language-project-list/en-python-list.png) | [quick](language-project-list/en-python-quick.png) | [menu](language-project-list/en-python-menu.png) | [sort](language-project-list/en-python-sort.png) | [preview](language-project-list/en-python-preview.png) | [saved](language-project-list/en-python-saved.png) |
| en golang | [list](language-project-list/en-golang-list.png) | [quick](language-project-list/en-golang-quick.png) | [menu](language-project-list/en-golang-menu.png) | [sort](language-project-list/en-golang-sort.png) | [preview](language-project-list/en-golang-preview.png) | [saved](language-project-list/en-golang-saved.png) |
| zh node | [list](language-project-list/zh-node-list.png) | [quick](language-project-list/zh-node-quick.png) | [menu](language-project-list/zh-node-menu.png) | [sort](language-project-list/zh-node-sort.png) | [preview](language-project-list/zh-node-preview.png) | [saved](language-project-list/zh-node-saved.png) |
| zh python | [list](language-project-list/zh-python-list.png) | [quick](language-project-list/zh-python-quick.png) | [menu](language-project-list/zh-python-menu.png) | [sort](language-project-list/zh-python-sort.png) | [preview](language-project-list/zh-python-preview.png) | [saved](language-project-list/zh-python-saved.png) |
| zh golang | [list](language-project-list/zh-golang-list.png) | [quick](language-project-list/zh-golang-quick.png) | [menu](language-project-list/zh-golang-menu.png) | [sort](language-project-list/zh-golang-sort.png) | [preview](language-project-list/zh-golang-preview.png) | [saved](language-project-list/zh-golang-saved.png) |

## 存量记录、许可和冲突

Node 1519×934，筛到一行仍按总数锁定，进入许可后返回，取消编辑不写。外部写入触发冲突，保留本次草稿，确认重读后保存。取消删除仍保留该行，确认按 ID 删除后筛选为空，清空后检查 860×640。存量字符串端口与损坏的附加项，行内预览 3001，改备注不隐式修复，非法 0 显示短横线，Esc 退出原文件不变。完整表单保留引号，需显式修复，坏列表不允许覆盖，恢复后可重读。

[锁定](language-project-list/node-project-lock.png) · [窄窗](language-project-list/node-projects-narrow.png) · [原始字符串](language-project-list/node-quick-legacy.png) · [修改备注](language-project-list/node-quick-invalid.png) · [完整表单](language-project-list/node-project-damaged.png)

## 实际 HTTP 和进程验证

每个语言两份工作目录，分别指定运行命令、文件、环境、解释器与回环端口。请求核对 cwd、bin、版本、标记和 PID，单独停止后同组项目仍响应原 PID。启动返回 17 时兄弟保持运行。过滤只剩停止的第一行，此时侧栏仍应停止运行中的第二行。再次侧栏启动，恢复两行且 PID 均更新。切至 Nginx 后继续请求。真实服务测试使用安装好的解释器。

| 语言与版本 | HTTP 端口 | 首轮 PID | 重开服务 PID |
|---|---|---|---|
| [Node 22.23.3 / 22.14.0](language-project-list/node-running.png) | 50188 / 50189 | 81201 / 81207 | 81287 / 81288 |
| [Python 3.12.12 / 3.13.3](language-project-list/python-running.png) | 50060 / 50061 | 80583 / 80589 | 81092 / 81093 |

首次退出时，测试结束后的端口和 PID 检查通过，但发现两个 Python 临时目录未回收。把断言提前到开发宿主 SIGINT 前，两语言都失败。加入确认回调断言证明点击未触发，等通知消失的对照实验通过。成功提示的透明居中容器覆盖标题栏。仅让容器子控件参与命中后，两个系统回归均验证停组后点击 ×、再启动组显示成功、退出前提示仍在、退出确认和应用自主回收。退出前后各检查一次资源，Python 启动器目录数依次 2、1、1、0、2、0。

## 工程回归

原版 Node 24.14.0 执行 scripts/language-project-ports-test.ts 通过。新版 node --experimental-transform-types 执行 tests/architecture/ 中 project-ports、project-editor、project-license、node-project-runs。修复前实测组操作路径为 undefined，修复后启动与停止均带预期路径，普通登记变更时由 Rust 拒绝。另核对两个无效主端口、与附加端口交叉、同主多项、启停回执、失败保留独立结果和模块销毁后不再通知。

TypeScript、nsh check App.tsx、架构边界、迁移自检通过。ShellNavigation.test.tsx 在 959、960、961 点窗口和切换场景两项通过。运行 scripts/verify-redis.py，Redis 51396 获得 RESP PONG，Nginx 51428 同时返回 HTTP 200，timeout=23，停 Nginx 后 Redis 继续响应，退出后两个端口关闭。
