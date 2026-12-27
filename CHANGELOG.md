# Changelog

Release notes for the personal fork of [oinkvm/oink](https://github.com/oinkvm/oink). These releases include personal modifications and are maintained separately from upstream.

## 0.3.9 (2026-12-27)

- 基于上游 **0.3.8 / 2889957**，保留原有五组共享快捷键、原生录制、独立接收开关和配置修复。
- 合并上游屏幕穿越阻力、角落阻止、同步锁屏、设备命名、新语言及平台修复。
- 共享快捷键协议调整为 `0x13f0`，与上游同步锁屏共存。共享动作参与设备需全部升级至自用 0.3.9。
- 新增 **macOS ARM64 DMG/ZIP**（ad-hoc 签名、未公证），保留 Windows x64 MSI（未签名）、对应源码与校验文件。
- 强制自有版本 = 上游补丁号 +1；当前 **0.3.8 → 0.3.9 / 构建 309003**，两平台校验通过后统一发布。
- Mac ARM64 包在 GitHub 托管 Intel Mac 上交叉编译；执行 Intel 原生回归和音频插件测试，明确记录 ARM64 启动检查未执行。

- Based on upstream **0.3.8 / 2889957**, preserving five shared shortcut mappings, native recording, independent receiving and persistence fixes.
- Merge crossing resistance, corner blocking, synchronized locking, device names, new languages and upstream platform fixes.
- Move shared shortcuts to wire ID `0x13f0` alongside upstream synchronized locking. Upgrade all action participants to personal 0.3.9.
- Add **macOS ARM64 DMG/ZIP** (ad-hoc signed, not notarized), alongside the unsigned Windows x64 MSI, matching source and checksums.
- Enforce upstream patch +1: **0.3.8 → 0.3.9 / build 309003**. Publish both platforms together after verification.
- Cross-compile Mac ARM64 on a GitHub-hosted Intel Mac; run native Intel regressions and audio-plugin tests, and explicitly record unavailable ARM64 launch smoke.

## 0.3.8 (2026-12-14)

### 简体中文

- 共享快捷键：最多 5 组可命名的自定义映射，分别设置本机触发键与 Windows/macOS 执行键。目标可选指针所在设备、全部可用设备或指定设备，并选择是否包含本机。
- 默认提供一个关闭的“显示桌面”示例，可编辑、改名或删除；Windows 执行 Win+D，再次触发恢复窗口。
- 独立的共享快捷键设置页，支持浅色/深色主题、折叠卡片及默认开启的接收开关；接收设置在每台设备独立保存。
- 原生录制 Win+D、Alt+Tab 和已有 Oink 快捷键，避免录入时命令先执行；取消、超时和松键后恢复正常输入。
- 修复跨设备能力声明、配置保存重复与删除恢复、未保存编辑被刷新覆盖等问题；执行一次、过滤重复请求，断线后不补执行旧动作。
- 开发依赖 ws 更新至 8.23.2，修复 GHSA-37g9-w4hg-h9qr。
- 正式版 **0.3.8 / 构建 308004**，基于上游 **0.3.7**。提供 Windows x64 MSI、对应源码和 SHA-256 校验文件；直接安装升级，从本仓库手动下载更新。

### English

- Shared shortcuts: up to five named mappings with separate local triggers and Windows/macOS execution chords. Target the pointer's device, all available devices or selected devices, with optional local inclusion.
- One disabled Show Desktop example that can be edited, renamed or removed. Windows executes Win+D; trigger again to restore windows.
- Dedicated settings with light/dark themes, collapsible cards and receiving enabled by default, saved independently on each device.
- Native recording for Win+D, Alt+Tab and existing Oink bindings, with normal input restored after cancellation, timeout and key release.
- Fix capability negotiation, duplicate configuration entries, deleted rules reappearing and unsaved edits being overwritten. Execute once, filter duplicate requests and do not replay actions after reconnecting.
- Update development dependency ws to 8.23.2 to address GHSA-37g9-w4hg-h9qr.
- Stable fork release **0.3.8 / build 308004**, based on upstream **0.3.7**. Windows x64 MSI, matching source and SHA-256 checksums. Install directly to upgrade; download updates manually from this fork.
