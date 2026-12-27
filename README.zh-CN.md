<p align="center">
  <img src="apps/oink/src-tauri/icons/icon.png" width="72" height="72" alt="Oink icon">
</p>

<h1 align="center">Oink</h1>

<p align="center"><b>自用复刻分支 · Personal fork</b></p>

<p align="center">
  基于 <a href="https://github.com/oinkvm/oink">oinkvm/oink</a> 的个人自用分支，让多台 Windows / Mac 共享键鼠、音频与剪贴板。<br>
  A personal fork of <a href="https://github.com/oinkvm/oink">oinkvm/oink</a> for sharing input, audio and clipboard across Windows and Mac computers.
</p>

<p align="center">
  <a href="https://github.com/loooinfo/oink/releases/latest"><img src="https://img.shields.io/github/v/release/loooinfo/oink?label=release&amp;color=2563eb" alt="Personal fork release"></a>
  <a href="https://github.com/loooinfo/oink/tree/main"><img src="https://img.shields.io/badge/branch-main-16a34a" alt="Default branch: main"></a>
  <img src="https://img.shields.io/badge/updates-manual-64748b" alt="Manual updates">
</p>

<p align="center">
  <a href="https://github.com/loooinfo/oink/releases">下载 / Downloads</a> ·
  <a href="CHANGELOG.md">更新记录 / Changelog</a> ·
  <a href="docs/scoped-shortcuts.md">使用说明 / Guide</a> ·
  <a href="https://github.com/oinkvm/oink">上游 / Upstream</a>
</p>

<p align="center">
  English / 简体中文 · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>
</p>

---

## 关于本仓库 · About

本仓库是 [oinkvm/oink](https://github.com/oinkvm/oink) 的 **个人自用复刻**，由 [loooinfo](https://github.com/loooinfo) 维护。默认分支 `main` 包含下述共享快捷键功能，当前正式版为 **0.3.9**。

This fork of [oinkvm/oink](https://github.com/oinkvm/oink) is maintained by [loooinfo](https://github.com/loooinfo) for **personal use**. The default `main` branch includes shared shortcuts, described below. The current stable fork release is **0.3.9**.

> **对比基准 / Comparison base:** 上游提交 [`2889957`](https://github.com/oinkvm/oink/commit/28899575d79074fdd14900156616517710142b63)，正式版 **0.3.8**。<br>
> Upstream commit `2889957`, stable version **0.3.8**.

> **差异核对 / Reviewed:** 2026-12-14。以下列出相对该上游基准的新增与修订。<br>
> Additions and fixes relative to this upstream base are listed below.

## ✨ 共享快捷键 · Shared shortcuts

把本机的一个快捷键映射为多台设备各自执行的组合键，无需移动指针或切换控制设备。功能位于 **设置 → 共享快捷键**，可用于显示桌面、切换窗口或应用自身的快捷操作。

Map one local trigger to keyboard shortcuts executed on selected computers, without moving the pointer or changing the controlled device. Open **Settings → Shared Shortcuts** to configure desktop, window or application shortcuts.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/shared-shortcuts-dark.png">
    <img src=".github/assets/shared-shortcuts-light.png" width="960" alt="共享快捷键设置：自定义组名、本机触发键、Windows/macOS 执行键、作用范围与接收开关 / Shared Shortcuts settings">
  </picture>
</p>

<p align="center">
  可编辑的“显示桌面”示例：一个本机触发键 → Windows / macOS 执行键，支持设备范围和独立接收开关。<br>
  Editable Show Desktop example: one local trigger → Windows / macOS execution chords, with device scope and independent receiving control.
</p>

- **自定义映射 · Custom mappings**<br>
  最多 5 组可命名的自定义映射，分别设置本机触发键与 Windows / macOS 执行键。作用范围可选指针所在设备、全部可用设备或指定设备，并可选择包含本机。松开触发键后，各目标设备执行一次。<br>
  Up to five named mappings with separate local triggers and Windows / macOS execution chords. Target the pointer's device, all available devices or selected devices, with optional local inclusion. Each target executes once after the trigger is released.

- **可编辑的显示桌面示例 · Editable Show Desktop example**<br>
  默认只提供一组关闭的示例：Ctrl+Alt+Shift+D → Windows Win+D / macOS F11。可以修改、改名或删除；Windows 再次触发恢复窗口。macOS 执行键可按系统实际配置调整。<br>
  One disabled example: Ctrl+Alt+Shift+D → Windows Win+D / macOS F11. Edit, rename or delete it like any other mapping. Trigger again to restore Windows windows; adapt the macOS chord to the system's settings.

- **接收开关与设置界面 · Receiving control and settings**<br>
  “设置 → 共享快捷键”使用浅色 / 深色主题、编号折叠卡片和触发到执行的配置布局。“接受其他设备共享快捷动作”默认开启，每台设备独立保存。<br>
  Settings → Shared Shortcuts uses light / dark themes, numbered collapsible cards and trigger-to-execution panels. Receiving shared shortcut actions is enabled by default and saved separately on each device.

- **原生快捷键录制 · Native shortcut recording**<br>
  录制触发键和设备组执行键时，在原生输入入口拦截按键，避免 Win+D、Alt+Tab 或已启用的 Oink 快捷键抢先执行。取消、超时和松键后正确恢复；旧录制请求不能取消新的录制。<br>
  Capture trigger and execution chords at the native input entry point so Win+D, Alt+Tab and enabled Oink shortcuts can be recorded. Restore normal input after cancellation, timeout and key release; stale requests cannot cancel a newer recorder.

- **配置保留与兼容 · Configuration and compatibility**<br>
  保存并重启后保留名称、快捷键、目标与开关；修改接收开关保留尚未保存的映射编辑。旧显示桌面 / 锁屏规则自动转成可编辑组合键。参与设备需使用支持共享快捷键的版本并重新连接。<br>
  Keep names, chords, targets and switches after saving and restarting. Changing the receiving switch preserves unsaved mapping edits. Convert legacy Show Desktop / Lock Screen rules to editable chords. Participating devices need a supporting version and a fresh connection.

- **执行行为 · Execution behavior**<br>
  触发键松开后执行一次；长按不重复，断线重连不补执行旧动作。关闭接收时取消排队的远端动作；目标键盘仍忙时跳过，避免干扰正在进行的输入。详情见[使用说明](docs/scoped-shortcuts.md)。<br>
  Execute once after releasing the trigger. Holding it does not repeat the action, and reconnecting does not replay old requests. Disabling receiving cancels queued remote actions; busy target keyboards skip execution to preserve ongoing input. See the [guide](docs/scoped-shortcuts.md).

## 下载与更新 · Downloads & updates

**Windows x64 正式版：** 下载 [0.3.9 安装包](https://github.com/loooinfo/oink/releases/download/v0.3.9/Oink-0.3.9-windows-x64.msi)。每台参与设备退出 Oink 后直接运行 MSI 升级，启动并重新连接。在键盘所在设备配置映射，接收端保持接收开关开启即可。

**Windows x64 stable installer:** Download the [0.3.9 installer](https://github.com/loooinfo/oink/releases/download/v0.3.9/Oink-0.3.9-windows-x64.msi), quit Oink and run it on each participating device. Restart and reconnect. Configure mappings on the physical-keyboard device and enable receiving on targets.

**macOS ARM64：** 下载 [0.3.9 DMG](https://github.com/loooinfo/oink/releases/download/v0.3.9/Oink-0.3.9-macos-arm64.dmg)，拖入「应用程序」。要求 Apple silicon、macOS 14.2 或更新版本；本包采用 ad-hoc 签名，未 Apple 公证。若被系统阻止，请在「系统设置 → 隐私与安全性」允许打开。文件提供器、Finder 扩展和虚拟麦克风需在实际设备验证。

**macOS ARM64:** Download the [0.3.9 DMG](https://github.com/loooinfo/oink/releases/download/v0.3.9/Oink-0.3.9-macos-arm64.dmg) and drag Oink into Applications. Requires Apple silicon and macOS 14.2 or later. Ad-hoc signed, not Apple-notarized; allow opening in System Settings → Privacy & Security if blocked. File Provider, Finder extensions and virtual microphone need validation on actual devices.

Mac ARM64 包通过 GitHub 托管 Intel Mac 交叉编译；Mac 平台回归和音频插件测试已在 Intel 上执行，ARM64 实际启动尚待设备验证。详情见[自用发行说明](docs/personal-release.md)。

The ARM64 Mac package is cross-compiled on a GitHub-hosted Intel Mac. Mac platform regressions and audio-plugin tests run on Intel; actual ARM64 startup still needs device validation. See the [personal release guide](docs/personal-release.md).

共享快捷键参与设备请全部升级至自用 0.3.9；协议编号已调整以兼容上游同步锁屏，旧自用 0.3.8 与 0.3.9 的共享动作不互通。普通键鼠共享仍可与上游连接。

Upgrade all shared-shortcut participants to personal 0.3.9. Its wire ID changed to coexist with upstream synchronized locking; personal 0.3.8 and 0.3.9 cannot exchange shared actions. Ordinary input sharing can still connect to upstream.

本分支版本为 **上游正式版 + `0.0.1`**，当前为 **0.3.8 → 0.3.9**，构建 **309003**。自用版关闭上游自动更新，后续请从[本仓库 Releases](https://github.com/loooinfo/oink/releases) 手动下载升级。

The fork version is **upstream stable + `0.0.1`**: currently **0.3.8 → 0.3.9**, build **309003**. Upstream automatic updates are disabled in this fork; download future updates manually from [this fork's Releases](https://github.com/loooinfo/oink/releases).

当前提供未签名 Windows x64 MSI、对应源码和校验文件。macOS 功能保留，本次发行提供 macOS ARM64 DMG/ZIP。参与共享快捷动作的设备需使用支持该功能的版本并重新连接；旧设备跳过这些动作。

This release provides an unsigned Windows x64 MSI, matching source and checksums. macOS functionality is retained; this release includes macOS ARM64 DMG/ZIP. Devices need a supporting version and a fresh connection to participate in shared actions; older devices skip them.

<details>
<summary><b>版本说明与校验 / Release notes & checksums</b></summary>

各版本变更见 [CHANGELOG](CHANGELOG.md) 与 [Releases](https://github.com/loooinfo/oink/releases)。`SHA256SUMS` 用于校验附件；`BUILD_INFO.json` 记录源码提交、上游基准、构建号及验证信息，源码 ZIP 与安装包对应。

See the [changelog](CHANGELOG.md) and [Releases](https://github.com/loooinfo/oink/releases) for version-specific changes. `SHA256SUMS` checks the assets; `BUILD_INFO.json` records the source commit, upstream base, build and verification details. The source ZIP matches the installer.

自动化及交叉编译验证不等于真实 Windows / macOS 桌面或多机实测。测试步骤见[使用说明](docs/scoped-shortcuts.md#实机验证)。

Automated and cross-compilation checks do not replace native desktop or multi-device testing. See the [manual test guide](docs/scoped-shortcuts.md#实机验证).

</details>

<details>
<summary><b>上游功能与系统要求 / Upstream features & system requirements</b></summary>

Oink 是 “Oink Is Not only a KVM” 的缩写，使用对等网络共享键盘、鼠标和触摸板，同时支持共享音频、剪贴板、跨设备拖拽与局域网发现，通信默认加密。任意设备的键鼠都能控制其他设备，无需指定固定控制端。Oink 使用自己的协议，与 Deskflow 等其他 KVM 不兼容。

Oink means “Oink Is Not only a KVM”. It shares keyboard, mouse and trackpad through a peer-to-peer network, with shared audio, clipboard, drag and drop and local discovery. Traffic is encrypted by default. Any device's input can control another without a fixed controller. Oink uses its own protocol and is incompatible with Deskflow and other KVMs.

- **Windows:** x64，Windows 10 1809（17763）或更新 / Windows 11；Windows 10 22H2 之前版本未测试。Windows LTSC 需先安装 [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。<br>
  x64, Windows 10 1809 (17763) or later / Windows 11. Windows 10 versions before 22H2 are untested. Install WebView2 Runtime first on Windows LTSC.
- **Mac:** Apple silicon arm64，macOS 14.2+；Intel x64 未测试。Windows 触摸板未测试。<br>
  Apple silicon arm64, macOS 14.2+. Intel x64 and Windows trackpads are untested.

</details>

<details>
<summary><b>原项目与支持 / Original project & support</b></summary>

原项目及作者信息见 [oinkvm/oink](https://github.com/oinkvm/oink)。上游建议反馈时包含设备环境、诊断数据、复现步骤与调查结论；参与上游贡献前请阅读其最新说明。

See [oinkvm/oink](https://github.com/oinkvm/oink) for the original project and author. Upstream requests device details, diagnostics, reproduction steps and investigation results. Read its current contribution instructions before contributing.

以下赞助链接属于原作者 / The following sponsorship link belongs to the upstream author:

<a href="https://ko-fi.com/hachiwii"><img alt="Ko-fi" src="https://ko-fi.com/img/githubbutton_sm.svg" height="36"></a>

</details>

---

原项目与作者信息：[上游仓库](https://github.com/oinkvm/oink) · [GPL-3.0-only](LICENSE) · [附加条款 / Additional terms](LICENSE-ADDITIONAL-TERMS.md)。本仓库保留原作者署名与许可声明，并标明自用修改。

Original project and attribution: [upstream](https://github.com/oinkvm/oink) · [GPL-3.0-only](LICENSE) · [additional terms](LICENSE-ADDITIONAL-TERMS.md). Original attribution and license notices are retained; personal modifications are identified.
