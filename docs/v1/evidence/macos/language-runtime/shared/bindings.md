# 已装表的持久化和 Shell 解析

2026-12-29，macOS arm64。使用 [verify-runtime-bindings.py](../../../../../../tests/ui/verify-runtime-bindings.py) 驱动真实窗口，启动时选择临时 HOME 内的标准数据目录。每个目标启动两次，模块间目录互不相同。测试自备两份可执行文件并控制版本输出，以确认匹配的是指定路径。真实解释器或官方发行包的验证另见[实测记录](../measurements.md)。

```sh
python3 -B tests/ui/verify-runtime-bindings.py
python3 -B tests/ui/verify-runtime-bindings.py --module python --module maven
```

第一次进入服务页，Maven 从 Java 的 Local 进入。在第一项输入两端有空格的备注并按 Enter，检查存盘值已去空白，键由模块、版本、命令绝对路径、安装根组成。确认加入 PATH，创建别名，检查别名记录的命令与实际选择一致。

第二次进入时先读页面和配置，核对 PATH 提示、备注、别名及原始选择。用 /bin/bash 和 /bin/zsh 分别载入两份临时配置。先用 `command -v` 核对别名和原命令各自解析到子目录内的预期路径，再执行 `--version`。仅核对版本字符串不足以区分主机命令和受控命令。

删除别名，确认启动器移除、记录清空。移除 PATH 后应找不到有效目录或悬空链接，Bash 和 Zsh 均不再包含此槽位路径。通过清空按钮和 Enter 移除备注。其余偏好、目录和已选版本维持原值。

初轮在 Python 的目录形态断言失败。核对原有 `command_env/slots.rs` 后将该分支改为要求 python 和 python3 都指向同一私有解释器，并加强所有模块的命令路径检查。没有修改程序的目录布局。最终逐个指定 `--module`，下列 17 个目标退出码全部为 0。

| 模块 | 受管命令 | 复测 |
| --- | --- | --- |
| Bun | bun | 通过 |
| Deno | deno | 通过 |
| .NET | dotnet | 通过 |
| Erlang | erl | 通过 |
| Flutter | flutter | 通过 |
| Go | go | 通过 |
| Gradle | gradle | 通过 |
| Java | java | 通过 |
| Java / Maven | mvn | 通过 |
| NodeJS | node | 通过 |
| Perl | perl | 通过 |
| Python | python3、python | 通过 |
| RoadRunner | rr | 通过 |
| Ruby | ruby | 通过 |
| Rust | rustc | 通过 |
| Swoole CLI | swoole-cli | 通过 |
| Zig | zig | 通过 |

原生权限、非法别名、手工覆盖、用户已有配置与部分写入后修复分别见[真实 Ruby 测试](../../../../../../tests/ui/verify-command-env.py)和 [NodeJS 共用安装表](../node/installations.md)。
