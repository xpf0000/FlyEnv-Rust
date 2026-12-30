# Java 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## java.bound-foreground-projects

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/LanguageProject/index.ts)

PARITY module.java java.bound-foreground-projects java.bound-foreground-projects.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Java 实窗运行 25.0.4.1 和 21.0.2 两项服务，分别回报自己的 JAVA_HOME、目录和环境，输出进入相应日志。

PARITY module.java java.bound-foreground-projects java.bound-foreground-projects.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 两个进程的 PID 和监听端口不同，关闭时检查服务回收。同版本不同厂商的安装、识别与删除另用两个发行包复核。

## java.runtime-entry

[独立前审](../../../../reviews/language-runtime/java-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Java/Index.vue)

PARITY module.java java.runtime-entry java.runtime-entry.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 侧栏 Java 进入项目、服务、版本与 Maven，已装页标题 JAVA。两个实际 JDK 项目和经典托盘的 Java 项目开关均完成启停。

PARITY module.java java.runtime-entry java.runtime-entry.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Maven 只在第四个页签进入，没有独立的语言组入口。切换版本来源不会把 Java 项目改绑为 Maven 的程序。

## java.runtime-installations

[独立前审](../../../../reviews/language-runtime/java-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/base.vue)

PARITY module.java java.runtime-installations java.runtime-installations.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 服务页按 JDK 行显示路径、备注、环境、别名与操作，Java 版本为文本。AppKit 目录新增后重扫读到带引号的 7.10.1。

PARITY module.java java.runtime-installations java.runtime-installations.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 未带引号的受控 java 输出进入诊断行，不能当成选择项。替换目录后原行消失。冷暖重扫只重新执行变更的文件。

## java.installed-jdks

[独立前审](../../../../reviews/language-runtime/java-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Java/index.ts)

PARITY module.java java.installed-jdks java.installed-jdks.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实测 Contents/Home/bin/java、系统 JavaVirtualMachines 和 SDKMAN 候选，jdk 25.0.4.1、21.0.2 分别用于项目。解析器保留同版本的两个不同发行根。

PARITY module.java java.installed-jdks java.installed-jdks.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无法确认的输出不能冒充成功版本。相同版本在不同厂商、不同路径下仍有独立身份，java_discovery 及供应商回归都经过反例。

## java.vendor-static-archives

[独立前审](../../../../reviews/language-runtime/java-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Java/index.ts)

PARITY module.java java.vendor-static-archives java.vendor-static-archives.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Microsoft 21.0.13.1 安装及删除通过。另以官方 Temurin 和 Zulu 的 21.0.8 两份真实归档验证目录、可执行文件、已装状态与受管移除。

PARITY module.java java.vendor-static-archives java.vendor-static-archives.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 临时目录替换、错误来源及旧目录缓存不能授权同版另一来源的删除。Zulu 的包内许可文件在受控解包时落为文件，外部链接不跟随。

## java.jdk-package-sources

[独立前审](../../../../reviews/language-runtime/java-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Java/index.ts)

PARITY module.java java.jdk-package-sources java.jdk-package-sources.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 版本页按原顺序列出 Static、Homebrew、MacPorts、SDKMAN，分开核对各来源。Microsoft OpenJDK 作为发布链接。包目录和本地扫描独立识别不同 JDK。

PARITY module.java java.jdk-package-sources java.jdk-package-sources.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Maven 的匹配和安装操作不混入 Java 的包表。错误及未授权的包行不作为安装凭据，来源切换未改变项目所选 JDK。

## java.maven-installed-and-catalogs

[独立前审](../../../../reviews/language-runtime/java-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/VersionManager/all.vue)

PARITY module.java java.maven-installed-and-catalogs java.maven-installed-and-catalogs.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Maven 首开 Local，真实 mvn 检出 3.9.13 与 4.0.0-rc-5，重开恢复同一选择。另有 Static、Homebrew、MacPorts 和 SDKMAN。

PARITY module.java java.maven-installed-and-catalogs java.maven-installed-and-catalogs.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Maven 管理路径与 Java 各自保存，探测失败保留诊断而不产生可选版本。替换目录后仍可在当前 Static 来源操作。

## maven.static-release-archives

[独立前审](../../../../reviews/language-runtime/java-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Maven/index.ts)

PARITY module.java maven.static-release-archives maven.static-release-archives.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 在隔离安装根解包 Maven 3.9.16，重新扫描识别 bin/mvn，重开再移除。预发布 4.0.0-rc-5 的完整标识也能保留。

PARITY module.java maven.static-release-archives maven.static-release-archives.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 发行地址的版本和主机必须相符。Maven 不使用 Contents/Home 层级，替换收据或伪造目标均不能删除旁边的 Java 包。

## java.maven-package-sources

[独立前审](../../../../reviews/language-runtime/java-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Maven/index.ts)

PARITY module.java java.maven-package-sources java.maven-package-sources.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Maven 本地表和包管理来源同属 Java 的 Maven 组合页。私有目录与真实包表读取检查 mvn、maven、带数字的 Port 包各自身份。

PARITY module.java java.maven-package-sources java.maven-package-sources.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 切换来源不覆盖本地已装位置和选择。空目录和失败目录不是空白成功行，Maven 的请求不会改 Java 的偏好。

## sdkman.java-maven-catalog

[独立前审](../../../../reviews/language-runtime/java-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Sdkman/parser.ts)

PARITY module.java sdkman.java-maven-catalog sdkman.java-maven-catalog.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d SDKMAN 的独立副本列出 Java 8.0.472-amzn、Maven 4.0.0-rc-5 和 Gradle 9.4.1 的已装与当前标志。原版 Java 列解析回归保留 vendor 和 identifier。

PARITY module.java sdkman.java-maven-catalog sdkman.java-maven-catalog.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Java local 标识与 Maven 的非 local 分开。未知候选先被拒绝，不启动任意 shell。旧布局与空白厂商续行按列识别。

## sdkman.java-package-actions

[独立前审](../../../../reviews/language-runtime/java-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/VersionManager/sdkman/setup.ts)

PARITY module.java sdkman.java-package-actions sdkman.java-package-actions.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 通过正式窗口和独立 SDKMAN 安装 8.0.512.0+8.1-amzn，实际 javac 编译，JVM 运行成功，重开恢复。另一次私有卸载只删除 8.0.472-amzn。

PARITY module.java sdkman.java-package-actions sdkman.java-package-actions.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无确认或过期 identifier 不派发。操作成功后独立刷新候选与已装，最后的 current 及其他候选不被跨语言删除。

## sdkman.maven-package-actions

[独立前审](../../../../reviews/language-runtime/java-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/VersionManager/sdkman/setup.ts)

PARITY module.java sdkman.maven-package-actions sdkman.maven-package-actions.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 真实 SDKMAN 在受管终端安装及卸载 Maven 3.9.11，回到页面检查实际候选和重开状态。

PARITY module.java sdkman.maven-package-actions sdkman.maven-package-actions.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 该次操作后 Maven 4 和 Java 均保留。只允许当前目录中的准确 identifier，未把用户提供的任意文本传给管理器。

## sdkman.manager-bootstrap

[独立前审](../../../../reviews/language-runtime/java-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/VersionManager/sdkman/setup.ts)

PARITY module.java sdkman.manager-bootstrap sdkman.manager-bootstrap.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 中英文实窗在缺 SDKMAN 的隔离根验证安装确认、切页复挂、取消与完成重探测。受控 brew bash 和脚本记录初始化顺序。

PARITY module.java sdkman.manager-bootstrap sdkman.manager-bootstrap.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 拒绝与取消不会伪造已装状态。初始化不取得候选安装的额外代理行为，存在有效管理器时不再次启动初装脚本。

## java.maven-note-identity

[独立前审](../../../../reviews/language-runtime/shared-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/VersionManager/local/index.vue)

PARITY module.java java.maven-note-identity java.maven-note-identity.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Maven 在 Java 下以独立身份读取 3.9.13、4.0.0-rc-5，重开恢复先前选项。失败示例写入 maven 空版本的四元组备注。

PARITY module.java java.maven-note-identity java.maven-note-identity.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 坏行不提供别名写入。Maven 切换静态来源后换目录仍停在 Static，回 Local 只见新路径。操作前后 Java 偏好原始字节一致。

## java.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Java/Index.vue)

PARITY module.java java.project-file-bindings java.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Java 的两个项目分别绑定目录。配置从 First 切到 Second，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.java java.project-file-bindings java.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Java 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。

## java.maven-scan-directory-preferences

[独立前审](../../../../reviews/language-runtime/shared-files-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/VersionManager/setupAll.ts)

PARITY module.java java.maven-scan-directory-preferences java.maven-scan-directory-preferences.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 由 Java 的 Maven 页在 Local 新增扫描目录，再切 Static 替换。关闭时 Static 仍选中，回 Local 只见新行。

PARITY module.java java.maven-scan-directory-preferences java.maven-scan-directory-preferences.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 两次取消都保留原偏好。添加、更换、移除只更新 Maven，整个流程前后 Java 的偏好文件逐字节相同。
