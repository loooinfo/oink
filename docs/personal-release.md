# 自用发行

本次发行版本 **0.3.9 / 构建 309003**，基于上游 **0.3.8 / 2889957**。下载入口为 [本仓库 Releases](https://github.com/loooinfo/oink/releases/latest)。

版本始终等于上游版本的补丁号加一；`packaging/fork-upstream.json` 固定上游版本、标签与完整提交。发行检查验证该提交已合并，并核对版本。重建只增加构建序号，不再增加补丁号。

Windows x64 提供未签名 MSI：退出 Oink 后直接运行升级。macOS ARM64 提供 ad-hoc 签名、未 Apple 公证的 DMG 与 ZIP：macOS 14.2 或更新的 Apple silicon 设备退出旧版，拖入「应用程序」，重新打开并授予辅助功能及输入监控权限。若被系统阻止，在「系统设置 → 隐私与安全性」允许打开。此包没有 Apple Developer ID，文件提供器、Finder 扩展与虚拟麦克风等系统集成需在实际设备验证。

所有共享快捷键参与设备须使用自用 0.3.9；协议编号从旧自用版的 `0x1306` 移至 `0x13f0`，避免与上游锁屏同步冲突。普通键鼠共享保持上游兼容。

本复刻关闭上游自动更新，后续从本仓库手动下载。`BUILD_INFO.json` 记录两平台安装包对应的源码提交、上游基准、源码树哈希、构建号、构建主机与实际执行的检查；源码 ZIP 对应完整构建源码，`SHA256SUMS` 覆盖全部附件。

`.github/workflows/fork-release.yml` 仅在 `loooinfo/oink` 执行。Windows x64 使用 `windows-2022`；Mac 使用 `macos-15-intel`，运行 Mac 平台原生回归与音频插件测试，再交叉编译 ARM64 应用和插件。ARM64 成品校验架构、macOS 14.2 部署目标、签名、许可和源码来源；ARM64 后端启动检查未执行，发行记录明确为 `not-run / cross-compiled`。首次在 Apple silicon 上使用时须验证实际运行及系统集成。

GitHub 托管 ARM64 runner 当前因容量不足无法启动；Intel 交叉构建无需自备 Mac ARM 主机。原生 ARM64 主机仍可不传 `--macos-cross-compile` 构建，执行实际启动检查。统一组装验证两个平台的记录与附件，任一平台构建或要求的检查失败均不发布。私有符号仅保留为 CI 附件，不进入公开发行。

共享快捷键提交独立整理给上游；复刻版本号、下载地址、自动更新设置和个人发行流程保留在本仓库。
