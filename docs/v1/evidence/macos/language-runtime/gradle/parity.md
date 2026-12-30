# Gradle 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## GRD1

[独立前审](../../../../reviews/language-runtime/gradle-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Gradle/Index.vue)

PARITY module.gradle GRD1 GRD1.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 从侧栏选择 Gradle 默认显示服务安装表，随后切到版本。三个尺寸原版和 Native 窗口均只含这两个主页签。

PARITY module.gradle GRD1 GRD1.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 没有项目、项目编辑与侧栏启停。SDKMAN 位于版本来源内，没有追加独立的顶层管理器页。

## gradle.runtime-installations

[独立前审](../../../../reviews/language-runtime/gradle-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/base.vue)

PARITY module.gradle gradle.runtime-installations gradle.runtime-installations.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗使用 Gradle 9.4.1 与 8.12。已装表及其环境、备注和别名交互可达，重新启动后恢复个人选择。

PARITY module.gradle gradle.runtime-installations gradle.runtime-installations.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 空、有效及失联偏好分别进入，版本不可点击。改变测试程序一份后只有目标再次执行，旧值不挤掉未变更的行。

## GRD2

[独立前审](../../../../reviews/language-runtime/gradle-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Gradle/index.ts)

PARITY module.gradle GRD2 GRD2.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 在系统路径、SDKMAN 及 AppKit 所选目录比较 --version。临时目录新增 7.10.1 后替换为 7.9.2，关窗后列表反映新路径。

PARITY module.gradle GRD2 GRD2.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 移除临时目录后对应行消失，未删安装。gradle-completion 不属于安装候选，模板与包名匹配分开。

## GRD3

[独立前审](../../../../reviews/language-runtime/gradle-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Tool/path.ts)

PARITY module.gradle GRD3 GRD3.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 真实 gradletest 别名执行返回绑定版本，受管目录指向所选根。两份私有 Shell 配置都只出现一个管理块和正确的 GRADLE_HOME。

PARITY module.gradle GRD3 GRD3.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 重开与切源后不添加第二个管理块。未改用户实际 Shell 文件，另一份 Gradle 仍可单独探测。

## GRD4

[独立前审](../../../../reviews/language-runtime/gradle-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Gradle/index.ts)

PARITY module.gradle GRD4 GRD4.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 真实 9.4.1 ZIP 下载、校验和安装通过，SHA256 为 2ab2958f2a1e51120c326cad6f385153bb11ee93b3c216c5fccebfdfbb7ec6cb，实际可执行文件可被发现。

PARITY module.gradle GRD4 GRD4.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 切断来源后仍能经本地有效身份移除。未获受管回执的同名目录不能据版本号删除，安装失败不发起自动再次发布。

## GRD5

[独立前审](../../../../reviews/language-runtime/gradle-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Gradle/index.ts)

PARITY module.gradle GRD5 GRD5.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 从 Static 进入 Homebrew、MacPorts、SDKMAN。实窗记录 Brew 的 /^gradle$/ 和 Port 的 ^gradle$ 精确查询，官网指向 Gradle releases。

PARITY module.gradle GRD5 GRD5.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 相似包没有作为 gradle 候选。包管理器失败与可用目录各自展示，切来源未触发隐式安装。

## GRD6

[独立前审](../../../../reviews/language-runtime/gradle-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Sdkman/index.ts)

PARITY module.gradle GRD6 GRD6.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Gradle SDKMAN 终端实测取消活动操作、失败之后重试、部分刷新和重开。隔离的真实 SDKMAN 列出 9.4.1 已装且为当前版本。

PARITY module.gradle GRD6 GRD6.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 已过期的选择不能派发新安装。成功的装卸不因随后查询失败而重做，Gradle 动作不刷新 Java 的项目列表。

## gradle.scan-directory-preferences

[独立前审](../../../../reviews/language-runtime/shared-files-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Gradle/Index.vue)

PARITY module.gradle gradle.scan-directory-preferences gradle.scan-directory-preferences.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Gradle 的 AppKit 单选先添加 7.10.1 目录，再用 7.9.2 替换。两次均在关窗前读到更新的 dirs，关窗后出现相应安装行。

PARITY module.gradle gradle.scan-directory-preferences gradle.scan-directory-preferences.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 连续两次取消的文件字节均未变化，换目录后旧行消失。删掉最后一行再关窗，对应行消失且目录列表为空。
