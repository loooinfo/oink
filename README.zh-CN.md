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
  <a href="https://github.com/loooinfo/oink/releases"><img src="https://img.shields.io/github/v/release/loooinfo/oink?include_prereleases&amp;label=release&amp;color=2563eb" alt="Personal test release"></a>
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

本仓库是 [oinkvm/oink](https://github.com/oinkvm/oink) 的 **个人自用复刻**，由 [loooinfo](https://github.com/loooinfo) 维护。默认分支 `main` 包含自用功能和修复，发布包为个人修改测试版。

This fork of [oinkvm/oink](https://github.com/oinkvm/oink) is maintained by [loooinfo](https://github.com/loooinfo) for **personal use**. The default `main` branch contains the additions and fixes below. Packages are modified personal test releases.

> **对比基准 / Comparison base:** 上游提交 [`3e663a6`](https://github.com/oinkvm/oink/commit/3e663a654b328193cef072972d4f26e32846cd09)，正式版 **0.3.7**。<br>
> Upstream commit `3e663a6`, stable version **0.3.7**.

> **差异核对 / Reviewed:** 2026-12-14。以下列出相对该上游基准的新增与修订。<br>
> Additions and fixes relative to this upstream base are listed below.

## ✨ 新增功能 · Added

- **共享快捷键 · Shared shortcuts**<br>
  最多 5 组可命名的自定义映射，分别设置本机触发键与 Windows / macOS 执行键。作用范围可选指针所在设备、全部可用设备或指定设备，并可选择包含本机。松开触发键后，各目标设备执行一次。<br>
  Up to five named mappings with separate local triggers and Windows / macOS execution chords. Target the pointer's device, all available devices or selected devices, with optional local inclusion. Each target executes once after the trigger is released.

- **可编辑的显示桌面示例 · Editable Show Desktop example**<br>
  默认只提供一组关闭的示例：Ctrl+Alt+Shift+D → Windows Win+D / macOS F11。可以修改、改名或删除；Windows 再次触发恢复窗口。macOS 执行键可按系统实际配置调整。<br>
  One disabled example: Ctrl+Alt+Shift+D → Windows Win+D / macOS F11. Edit, rename or delete it like any other mapping. Trigger again to restore Windows windows; adapt the macOS chord to the system's settings.

- **独立设置与接收开关 · Dedicated settings and receiving control**<br>
  “设置 → 共享快捷键”使用浅色 / 深色主题、编号折叠卡片和触发到执行的配置布局。“接受其他设备共享快捷动作”默认开启，每台设备独立保存。<br>
  Settings → Shared Shortcuts uses light / dark themes, numbered collapsible cards and trigger-to-execution panels. Receiving shared shortcut actions is enabled by default and saved separately on each device.

## 🔧 修订内容 · Revised

- **原生快捷键录制 · Native shortcut recording**<br>
  录制触发键和设备组执行键时，在原生输入入口拦截按键，避免 Win+D、Alt+Tab 或已启用的 Oink 快捷键抢先执行。取消、超时和松键后正确恢复；旧录制请求不能取消新的录制。<br>
  Capture trigger and execution chords at the native input entry point so Win+D, Alt+Tab and enabled Oink shortcuts can be recorded. Restore normal input after cancellation, timeout and key release; stale requests cannot cancel a newer recorder.

- **跨设备执行与配置保留 · Remote execution and configuration preservation**<br>
  补齐实际连接中的功能协商，修复仅本机执行；保留未保存的编辑，修复规则和目标列表保存时的重复、删除恢复问题。旧显示桌面 / 锁屏规则转成可编辑组合键，并保留原配置。<br>
  Fix the actual capability handshake so supported peers execute shared actions. Preserve unsaved edits and prevent duplicate rules, duplicate targets and deleted rules reappearing. Convert legacy Show Desktop / Lock Screen rules to editable chords while preserving their settings.

- **执行与录制状态保护 · Execution and recording state**<br>
  校验连接实例与重复请求；关闭接收时撤销排队的远端动作。执行组合键不改写其他来源按住的键；目标键盘仍忙时短暂等待后跳过。录制启动失败或确认超时后清理捕获状态。详情见[审计报告](docs/scoped-shortcuts-audit.md)。<br>
  Validate connection instances and duplicate requests, and revoke queued remote actions when receiving is disabled. Preserve keys held by other sources and skip execution if the target remains busy. Clean up recording after failed or timed-out admission. See the [audit report](docs/scoped-shortcuts-audit.md).

- **手动更新 · Manual updates**<br>
  自用源码和发布包关闭上游自动更新，下载入口统一指向本仓库 Releases。<br>
  Upstream automatic updates are disabled in personal source builds and packages. Downloads point to this fork's Releases.

## 下载与更新 · Downloads & updates

**Windows x64 安装版：** 从[本仓库 Releases](https://github.com/loooinfo/oink/releases) 选择最新测试修订，下载 `Oink-0.3.8-windows-x64.msi`。每台参与设备退出 Oink 后直接运行 MSI 升级，启动并重新连接。在键盘所在设备配置映射，接收端保持接收开关开启即可。

**Windows x64 installer:** Select the newest test revision in [this fork's Releases](https://github.com/loooinfo/oink/releases), download `Oink-0.3.8-windows-x64.msi`, quit Oink and run the installer on each participating device. Restart and reconnect. Configure mappings on the physical-keyboard device and enable receiving on targets.

本分支版本固定为 **上游正式版 + `0.0.1`**。当前为 **0.3.7 → 0.3.8**；后续修复继续使用 0.3.8，通过构建号和 `-rN` 标签区分。本轮为 **构建 308004 / `v0.3.8-r4`**，后续更新请手动下载。

The fork version is **upstream stable + `0.0.1`**: currently **0.3.7 → 0.3.8**. Further fixes keep 0.3.8 and increment the build number and `-rN` tag. This revision is **build 308004 / `v0.3.8-r4`**. Download updates manually.

当前提供未签名 Windows x64 MSI、对应源码和校验文件。macOS 功能保留，本次发行不提供 macOS 安装包。参与共享快捷动作的设备需使用支持该功能的版本并重新连接；旧设备跳过这些动作。

This release provides an unsigned Windows x64 MSI, matching source and checksums. macOS functionality is retained; this release includes no macOS installer. Devices need a supporting version and a fresh connection to participate in shared actions; older devices skip them.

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
