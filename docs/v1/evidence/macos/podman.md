# Podman · macOS arm64

对应 [POD1–31](../../reviews/podman-pre.md)、[后审](../../reviews/podman-post.md)与[原版 134 张基准](original/podman/README.md)。普通侧栏进入 Podman。原版仅显示单模块，实际 AppKit 保留正常侧栏。AppKit 后台窗口使用 NSH 进程内截图，CLI、机器、镜像与容器数据来自临时目录。截图不代表系统真的执行安装或创建虚拟机。

- cargo test --locked --offline -p flyenv-podman --lib 通过 18 项。cargo clippy --locked --offline -p flyenv-podman --all-targets --no-deps -- -D warnings 通过。
- python3 scripts/check-wire.py --write --self-test 通过 63 项类型及 483 个模块方法。Podman 的 18 个操作由独立子进程使用私有 HOME 和命令文件验证，包含 PTY、过期连接、拒绝覆盖和无效新文件不触发 down。python3 scripts/check-architecture.py 的普通、--runtime 与 --self-test 检查通过。
- node tests/parity/podman-builder/compare.cjs 对照固定提交，覆盖两种语言、默认与自定义的 26 个模板，104 个用例。生成器修正 Bun、Deno 的键冲突与 Java、Elasticsearch、Meilisearch 的镜像引用。多词参数保留分组，自定义 bridge 网络写入 YAML。多文件逐个原子发布，中途失败不会回滚已成功的独立文件。
- nsh test tests/ui/PodmanBuilder.test.tsx --target macos 通过 5 项，PodmanResources.test.tsx 同命令通过 4 项。两轮实际界面使用 python3 -B tests/ui/verify-podman.py --screenshots-dir OUTPUT --language en --section resources 及 zh，各自分 onboarding、legacy、resources、builder 验证。英语 1200×800 浅色、中文 900×800 深色，各 66 张。原生删除确认框用驱动断言文案、取消和确认后 CLI 参数。[图片校验](podman/sha256.txt)。
- /opt/homebrew/bin/podman --version 在独立 HOME、CFFIXED_USER_HOME、XDG_CONFIG_HOME、XDG_DATA_HOME、XDG_CACHE_HOME 和 XDG_RUNTIME_DIR 中返回 5.6.2。machine list --format json 和 system connection ls --format json 均为 []。已核对 machine init、set、rm、untag、export、save 和 rmi 的本机帮助。

仍需实测真实虚拟机、Rosetta 启用、包管理器安装、镜像网络传输、交互容器和 Docker Compose 引擎。尚未验证 Finder 选中效果和真实外部 CLI 异常中止。原版代理相关路径待联调。
