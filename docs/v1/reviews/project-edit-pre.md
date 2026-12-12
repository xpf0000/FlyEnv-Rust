# macOS 语言项目新增与编辑前审

**APPROVED**。独立审查人 `/root/etcd_visual`。原版固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，对照探针起点 `7303ede88f3dc86f8f9f2396b43275eb08242a9c`。先独立提取 PE1–PE5，再与主审核对。双方一致，补入两类错误清除、遮罩与 Esc 和文件授权边界。批准按下列清单接入公共表单，实际进程、文件和新版视觉结果留给后审。

## 调用链与历史

路径相对原版 `src/render/components/LanguageProjects/`。

- **PE1 入口与提交**。`index.vue:17–32,260–265,448–460` 和 `Project.ts:169–214,271–295`。未激活且当前模块已有三条时锁住新增，引至许可证。更多菜单的编辑适用于停止和运行项目。RoadRunner 和 Swoole CLI 另用专属表单。新增等待 `setDirEnv` 成功才头插并保存（`42dce943`）。编辑保留项目身份，先停止，只有返回 true 才合并，保留停后状态，准备并保存，异步更新目录环境，按原运行状态恢复启动。停止失败不覆盖、不二次启动（`f84aed13`）。`ProjectItem.ts:107–158,208–215` 会等正在启动的操作、复用停止请求，非服务不启动。与仅改备注无须重启的行快编区分。目录及文件关联见[项目环境前审](project-environment-pre.md)。
- **PE2 抽屉与默认值**。`ProjectEdit.vue:1–75,363–420,571–620`、`src/render/util/AsyncComponent.ts`。左叉和标题关闭，Esc 关闭，遮罩不关闭。关闭后销毁并恢复浮钮。保存校验通过即将草稿深拷贝交给调用方并关闭。新建使用新 ID、空备注、空目录、服务开启、主端口 3000、无额外端口字段、非 sudo、命令模式、环境 None。目录必填，备注可空。关闭服务只显示基本信息和版本，保留隐藏设置，跳过服务校验，独立端口输入不会写回。无底部操作区。
- **PE3 版本及启动**。`ProjectEdit.vue:76–122,435–521`。新建为空，实拍为 Select Version。选项先列系统环境，后列本模块有版本及程序且未禁用的安装项，显示版本和完整程序路径，保留同版本不同路径。选中同步 binBin、binPath、binVersion，改回系统清空。PHP 使用 phpBin 或安装目录下 bin/php，`9f8dd196` 已移除 PHP 非服务限制。服务只校验当前命令或启动文件。文件选择后回填目录，文件值改变且命令为空时补 `./文件名`。macOS 有 sudo 开关。
- **PE4 端口和错误**。`ProjectEdit.vue:124–179,408–457,571–606`、`ports.ts`、`bae40f9f`。十进制 1–65535，接受首尾空白及前导零。附加端口可逐行增删，保持顺序，不可空、重复或等于主端口。旧记录没有附加字段且没有新增时保持省略，清空已有列表写空数组。损坏的已存值显示警告及 JSON 表示，非数组需先移除才可添加。校验失败留在抽屉，不提交。修改端口只清两类端口错误，修改 item 清所有错误。改动后在下次保存重新校验。
- **PE5 环境、配置、日志及 PID**。`ProjectEdit.vue:181–339,482–569`、`src/fork/module/LanguageProject/index.ts:116–139`。运行环境 None、Specify、File 三选一，切换保留隐藏值。与项目目录的 .flyenv 分开。原版环境文件按钮实际请求目录，执行时却按文件读取，建议按文件用途适配并在后审说明。配置和日志各有独立的名称、路径列表，空显示 None，选择文件仅为空名称补 basename。PID 单文件。取消选择不改草稿。沿用已有项目文件授权及校验，给项目登记路径不扩大读写权限。

## 固定原版实拍

英文浅色、1200 × 800、2×，按[更正后的容器](../evidence/macos/original/README.md)渲染。样式见原版 `src/render/style/index.scss:586–750,2642`、`light.scss:343–400`。[DOM 记录](../evidence/macos/original/bun-deno/project-edit/bun-deno-renderer.log)中 controls 各项依次为选择器、x、y、宽、高、字号、字重、文字色、背景色、底边色与圆角。

| 状态 | 观察 |
| --- | --- |
| [新增](../evidence/macos/original/bun-deno/project-edit/original-bun-new.png) | 黑色 50% 遮罩。右侧白色抽屉 x=650，宽 550。顶栏高 55、底色 #f4f8fd，左侧 16 号黑字，Save 高 32、14 号中等字重。下方独立滚动区高 745。首块 (662,117.5) 526 × 204，圆角 8，底色 rgba(70,108,153,0.1)。标题 15/600，输入 16/400，文字 #193252。开关 40 × 20，开 #1573e6，关 #91a4bf。 |
| [运行编辑](../evidence/macos/original/bun-deno/project-edit/original-deno-active.png) | 与停止编辑使用同一布局。选择框 (682,408) 486 × 32。Deno 列出系统和三个程序，其中 2.9.9 两项。浮层宽 510.6，每行高 34。命令框 486 × 120，切换至文件后改为单行 438 × 42 及右侧文件夹图标。 |
| [端口](../evidence/macos/original/bun-deno/project-edit/original-bun-ports.png) | 主端口 65536，红色下划线 #cc5441。附加输入宽 177，删除按钮 46 × 32。永久说明 12 号、70% 不透明，错误提示 16 号 #ef4444。 |
| [环境和文件](../evidence/macos/original/bun-deno/project-edit/original-bun-paths.png) | 环境三段高 30。Specify 编辑框 486 × 120。File 和 PID 采用单行输入。配置、日志各行名称 120 × 32，路径 279 × 32，间隔 12，右侧选择和删除。 |

## 复现与边界

`python3 tests/parity/verify-original-renderer.py --original-checkout ../FlyEnv --views bun-deno --bun-deno-fixtures <夹具目录> --screenshots-dir <临时目录>`。使用同一原生窗口导出的两份 profiles，均设 `projectEdit=true`。各有两个服务项目，首行使用命令、fixture.env，无附加端口及配置、日志行。Bun 停止，首行 1.2.23 端口 49993。Deno 两行均设 `state={isRun:true,running:false}`，首行 2.4.5 端口 50719，按已发现程序补入 Homebrew 2.9.9 作为第一选项。保留四张互补截图，其他状态可用同一探针复拍。

离屏运行原版模块、表单、异步挂载与校验，适配器只代入项目数据、模拟选择器及接收提交结果。实测关闭不提交、无效端口和重复端口不提交、分组清错，修正后提交数值 3000 与 [4100]，配置及日志回填，非服务新增保留默认端口和省略字段。在原版隔离副本执行 `node scripts/language-project-ports-test.ts` 通过，覆盖旧记录、损坏值、校验、链接、持久化及模拟 PID 契约。复跑既有 Bun 行操作及 Deno 项目、服务表、Static 和 Homebrew 渲染断言通过。未操作真实服务、终端、系统选择器或用户文件。
