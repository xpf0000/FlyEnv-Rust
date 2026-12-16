# Podman macOS 迁移基准

以 c39c72d 的 src/render/components/Podman、src/fork/module/Podman、src/shared/podman-rosetta.ts 和共享 XTerm、存储、Homebrew、环境解析为准。按实际挂载链转写。系统虚拟机、镜像和用户配置由 Podman 管理。FlyEnv 仅提供原版调用入口与 Compose 文件生成。不得扩展到软件构建、独立守护、通用服务组、托盘子项或自造配置日志页。

## 入口、机器与连接

- Module、aside、Index。containerRuntime、19、单个 Podman 页签。初始化加载状态、缺失分支的两个官网链接及 Homebrew 可用时的安装。延续包管理器、架构、代理与 PTY 生命周期，确认后刷新。登录环境包含 /opt/podman/bin，版本沿用带指纹缓存，机器运行状态每次重查。识别已装但不可执行、未装与空机器。
- Podman.ts、Machine.ts、left、right、dashboard。左 240px，间距 12px，行菜单，右侧 Dashboard、Compose、Image、Container 与各自刷新语义。默认首个运行机器，否则第一台。按机器持有面板、运行和加载状态。复用成功详情，手动刷新与切换时不得混入上一台结果。
- machineAdd 与 form。新建默认 4 CPU、4096 MiB、20 GiB，1–16、512–32768、10–1024，名称、默认、rootful、可选用户名。init 严格沿用 --now 和显式 --rootful=false，禁用不存在的 --rosetta 及身份文件参数。Rosetta 只在 Apple Silicon 创建界面显示，5.1.0 前禁用，未知版本不写。查 XDG_CONFIG_HOME 与覆盖文件，使用原版标识的全局 drop-in，保留用户主配置。编辑仅 CPU、内存与 rootful，按原运行态决定停机、set 和恢复。移除须确认。
- connection、list。每次作用于资源的请求都重查连接，优先匹配机器所属默认连接，再取 rootful 与单一目标回退。机器详情内一次解析供容器及镜像使用。Ports:null 视为空，Command 保留数组。删除镜像前重新校验捕获的 name 和 URI，固定 rmi -f -- ID。列表错误不得误报删除成功或丢弃独立成功的结果。

## 镜像、容器和 Compose

- image、imageAdd、Image.ts。镜像列表与多名称提示、复制、源和预设、拉取终端与进度行、取消清理、载入/导入、保存、重命名与移除。官方版本目录原 URL 及三天缓存，区分实际使用的缓存与未挂载的查询接口。
- container、containerCreate、info、preview、util 和 Container.ts。运行状态、直接与终端启停、详情、日志、预填交互、导出、提交镜像、移除。保留 networkName 不落盘，修正字符串 args 逐字符展开，含空格参数单测。创建表单映射端口、卷、环境、网络、重启等至原始 Compose 结构。先预览和保存，使用所选机器的 socket 启动，成功后日志与刷新。不可对缺失 socket 静默使用宿主默认引擎。
- compose、composeAdd、Compose.ts。持久化名称、标识、备注、有序路径。docker-compose 优先及 docker compose 回退，缺失时沿用 brew install docker-compose。按当前机器设置 DOCKER_HOST，-f 顺序、可选 -p，up -d、down、ps --format json 和日志。保留直接与终端操作、编辑、删除确认、状态刷新及失败边界。
- composeBuild、compose-build/Form 及组件。按挂载的七类 26 个模板、公共参数与专属校验逐项迁移。保留镜像源历史、目录选择、文件生成、预览、网络 flyenv-network 和登记顺序。沿用原版模板，不接入未挂载的 Perl 和 MinIO。

## 所有权和历史依据

模块持有 Homebrew 任务、机器操作和各资源的终端。按原目标串行，跨页保留任务，取消、失败、结束后分别回收或保留待确认，不得将完成归到新选中的机器。Rust 处理进程、环境、持久化、HTTP、文件和路径身份。测试使用独立 HOME、伪 CLI 和隔离配置，不操作真实机器、用户文件、容器引擎或包管理器。

前置回归包括 b5836e12、6f8671de 的连接与镜像删除、24205dcc 和 7e0afd97 的列表及命令数组、d0bda996 的 Rosetta。当前 scripts/podman-connection-test.ts 与 podman-list-parse-test.ts，以及 043533fa 删除前的 podman-machine-init-test.ts、podman-rosetta-config-test.ts。

[独立前审 POD1–31](../reviews/podman-pre.md) 与本记录共同构成验收范围。
