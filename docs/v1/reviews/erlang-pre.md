# Erlang 前审

runtime_first 先独立调查 Erlang、Zig、Gradle、.NET，核对实际入口与 fork、历史和已删脚本。Erlang 没有 macOS Static，不把 ERTS 探测值误当 OTP 的安装版本。服务表只操作运行时，项目独立负责生命周期。见[本包范围](../modules/erlang.md)。

交叉核对通过。portinfo 仅按名称和描述，不要求 lang 分类，所有匹配记录共用 /opt/local/lib/erlang/bin/erl 的存在判断。用现有 PortQuery.installed，不按 ERTS、OTP 或 port installed 对号。Homebrew 既有 Versioned 正则要求每段非空，保留较严校验。原版[四模块 Vue 对照](../evidence/macos/original/runtime-pages/README.md)提供 44 组入口和来源图。
