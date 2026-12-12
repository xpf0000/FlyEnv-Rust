import { registerMessages } from "../../lang/index"

export const descriptions = ["consul", "etcd", "rnacos", "temporal", "temporal-cli"]
registerMessages("setup", {
  "consul": [
    "Service discovery and configuration for distributed applications.",
    "为分布式应用提供服务发现和配置。"
  ],
  "etcd": [
    "Distributed key-value store for service configuration and state.",
    "用于服务配置和状态的分布式键值存储。"
  ],
  "rnacos": [
    "Service discovery and centralized configuration management.",
    "服务发现和集中式配置管理。"
  ],
  "temporal": [
    "Reliable orchestration of application workflows and long-running processes.",
    "可靠地编排应用工作流和长时间运行的进程。"
  ],
  "temporal-cli": [
    "Command-line tool for managing and interacting with Temporal.",
    "用于管理和操作 Temporal 的命令行工具。"
  ],
  "base": [
    "Setting",
    "通用"
  ],
  "module": [
    "Module",
    "模块"
  ],
  licenses: ["Licenses", "许可证"],
  licenseCurrent: ["Current License Status", "当前许可证状态"],
  licenseOffline: ["Offline Activation", "离线激活"],
  licenseCode: ["Existing License Code", "已有许可证代码"],
  licenseActivate: ["Activate", "激活"],
  licenseImport: ["Import from user.json…", "从 user.json 导入…"],
  licenseImportEmpty: ["This file contains no offline license code.", "此文件没有离线许可证代码。"],
  licenseImportFailed: ["Could not import the offline license from user.json.", "无法从 user.json 导入离线许可证。"],
  licenseReadFailed: ["Could not read the offline license.", "无法读取离线许可证。"],
  licenseSaveFailed: ["Could not save the offline license.", "无法保存离线许可证。"],
  licenseUnknown: ["License status unavailable", "无法获取许可证状态"],
  active: ["License activated", "许可证已激活"],
  inactive: ["License not activated", "许可证未激活"],
  invalid: ["This license code is invalid for this machine.", "此许可证代码对此设备无效。"],
  identityUnavailable: ["Could not verify this device.", "无法验证此设备。"],
  plugins: ["Plugins", "插件"],
  about: ["About", "关于我们"],
  aboutVersionUnavailable: ["Version unavailable", "版本信息不可用"],
  aboutThanks: [
    "Thanks for using FlyEnv. Join the community to discuss questions and suggestions, or report them on GitHub.",
    "感谢使用 FlyEnv。欢迎在社区讨论使用问题和建议，也可以通过 GitHub 提交反馈。",
  ],
  aboutSupport: [
    "If FlyEnv is helpful to you, you can star the project on GitHub or support its development.",
    "如果 FlyEnv 对你有帮助，欢迎在 GitHub 为项目加星或赞助开发。",
  ],
  aboutSponsor: ["Sponsor", "赞助"],
  trayStyle: ["Tray Popup Style", "托盘弹窗样式"],
  classic: ["Classic", "经典"],
  modern: ["Modern", "现代"],
})
