# Node 项目列表与编辑

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Nodejs/Index.vue 默认打开项目页；Service 展示已安装的 Node。Nodejs/projects/index.vue 复用 LanguageProjects/index.vue，附加单个项目的 package.json 抽屉。语言运行时与项目设置的 binBin 各自保存。已安装列表依据见 [Node 前审](../reviews/node-installed-pre.md)。

## 首段行为

- 打开项目页显示已登记目录的真实列表。原版由 LocalForage 的 flyenv-node-projects 存取，搜索匹配 path、comment、binVersion。按稳定项目 id 编辑和删除，筛选后删除也需命中正确项目。非服务项目保留自己的属性，服务项目另显示主端口和附加端口。
- 正常添加和编辑时接受目录、备注、项目独立 Node、服务开关。原版新项目默认服务、command 模式、主端口 3000；运行命令或文件随模式必须非空。端口必须是 1 至 65535 的整数，所有附加端口不得与主端口或同列重复。ProjectEdit.vue 与 ports.ts 区分新输入验证和读取旧数据；失效的地址不生成可点击链接。Node 选项只含同一轮已安装列表中有 bin/版本且可用的记录，多个相同版本按二进制路径区分。
- 高级项 commandType、runFile、pidPath、configPath、logPath、isSudo、envVarType、envVar、envFile、runInTerminal 均为项目数据。修改单字段须保留其他已保存项。删除操作确认后只移除登记。未激活时原版允许三项，第四项提供授权提示；本阶段不可呈现不存在的激活能力。
- Rust 持有受管项目仓库、稳定 id、检查可读目录和已验证 Node，读回真实保存结果。NSH 只能提交或删除本次打开的记录。并发更新按 revision，旧窗口保存、取消的文件选择器、延迟读取不得覆盖更新后的记录或当前草稿。业务返回错误时留住草稿，并能重新读取和重试。
- 原版 Project.ts 的项目级 .flyenv、共享授权目录及 shell hook，以及 ProjectItem 的启动/停止和 PID 收尾，需独立实现和验收；正在运行的项目在原版先停、保存后有条件重启。Nodejs/projects/scripts 通过 npm/yarn/pnpm 执行脚本，dependencies 调 packageJsonUpdate，均不是项目登记的一部分。项目侧栏开关、运行链接、打开文件、日志与配置、项目排序、.npmrc 和新建项目生成器，各自接到真实 provider 后再展示可操作入口。

## 验收输入

以正常 App.tsx 和临时数据根从空列表添加，实际保存后跨进程重开，改备注/项目运行时/端口，取消与确认删除，验证项目目录与 package.json 仍在。附加失败用例覆盖无效端口、服务命令缺失、失效选择、第四项准入、丢失目录、过期 revision、磁盘写失败、离页迟到回调和搜索下的目标身份。对保存文件还须直接读取独立核实。macOS 可先验系统目录对话框之外的流程；文件选择器、原版历史导入与其余 OS 单列实测。
