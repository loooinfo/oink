<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-zh-CN-dark.png">
    <img alt="Oink — Oink Is Not only a KVM。你的电脑，合而为一" src=".github/assets/banner-zh-CN-light.png" width="860">
  </picture>
</p>

# Oink — 个人自用复刻

[English](README.md) | **简体中文** | [日本語](README.ja.md) | [한국어](README.ko.md)

Oink 是 Oink Is Not only a KVM 的缩写，是一款在多台 Windows 和 Mac 设备间建立对等共享网络的现代软件。同时使用任何设备的键盘、鼠标、触摸板操控任意邻近设备，保持统一、原生的操作手感；将多台设备的音频通过连接至一台设备的扬声器或耳机播放；支持剪贴板共享和跨设备拖拽；支持局域网设备自动发现；默认加密传输。

独立的[共享快捷键](docs/scoped-shortcuts.md)设置支持最多 5 组全自定义映射，可命名并分别设置触发键、Windows/macOS 执行键和作用范围。默认仅提供一个关闭的“显示桌面”示例，可编辑或删除；Windows 执行 Win+D，再触发即可恢复窗口。

## 关于本复刻

本仓库是 [oinkvm/oink](https://github.com/oinkvm/oink) 的**个人自用修改版**，由 [loooinfo](https://github.com/loooinfo) 维护。不是上游官方发行版，保留 Oink 原项目署名和许可证。

上游比较基准：[`3e663a6`](https://github.com/oinkvm/oink/commit/3e663a654b328193cef072972d4f26e32846cd09)，正式版 **0.3.7**；本复刻测试版 **0.3.8**。差异核对日期：2026-12-14。

- **[新增]** [共享快捷键](docs/scoped-shortcuts.md)：最多 5 组全自定义、可命名的快捷键映射，Windows/macOS 分别设置执行键；支持指针所在设备、全部可用设备、指定设备及包含本机开关。仅保留可编辑、可删除的“显示桌面”示例，默认关闭。
- **[修订]** 修复快捷动作录制、草稿保留、许可回收和按键状态副作用，详见 [审计报告](docs/scoped-shortcuts-audit.md)。
- **[0.3.8 修复]** 补齐实际连接的快捷动作能力声明，解决仅本机执行的问题；所有参与设备都需升级并重新连接。
- **[0.3.8 新增]** 默认开启“接受其他设备共享快捷动作”，各设备独立保存；独立设置章节使用可折叠映射卡片，配色适配原有浅色与深色主题。
- **[修订]** 自用源码与发行包关闭上游自动更新，下载入口指向本复刻；采用手动升级。
- **[新增]** Windows x64 测试发行流程、双语 [CHANGELOG](CHANGELOG.md)、匹配源码、SHA-256 校验和 `BUILD_INFO.json`。

版本固定为上游正式版加 **0.0.1**。后续修复保持版本号，通过构建号区分；本次为 **0.3.8 / 构建 308003**（标签 `v0.3.8-r3`）。本次提供 Windows x64 未签名 MSI；macOS 功能保留，但本次不提供 macOS 安装包。所有参与新快捷动作的机器都需要支持该功能的版本；旧版仍可共享输入，但会跳过新动作。

## 安装

从 [GitHub Releases](https://github.com/loooinfo/oink/releases) 下载安装包和对应的源码。

下载 `Oink-0.3.8-windows-x64.msi`，退出现有 Oink 后运行安装程序；所有参与动作的 Windows 设备均安装此版。在设置 → 共享快捷键中配置并启用映射，再按[实机步骤](docs/scoped-shortcuts.md#实机验证)测试。升级以后请从本复刻重新下载安装包。发行附件中的源码 ZIP 与安装包来自同一提交，`SHA256SUMS` 和 `BUILD_INFO.json` 可核对来源。

支持的操作系统和版本：

- **Mac**：Apple 芯片（arm64），macOS 14.2 及以上；Intel（x64），macOS 14.2 及以上（未经测试）
- **Windows**：x64，Windows 10 1809（build 17763）及以上，或 Windows 11。22H2 之前的 Windows 10 版本未经测试。Windows 10 LTSC（如 LTSC 2019 / LTSC 2021）不自带 WebView2 Runtime，请先安装 Microsoft Edge WebView2 Runtime（Evergreen）：https://developer.microsoft.com/microsoft-edge/webview2/

如果 SmartScreen 提示“Windows 已保护你的电脑”，仅在出现相应选项时点击 **更多信息 → 仍要运行**。UAC 可能显示发布者未知。

### 赞助

以下为上游作者的赞助入口。如果这个项目帮助到了你，可以考虑支持上游作者的 AI 订阅费用。这些 Token 会让 Oink 发展得更好。

<a href="https://ko-fi.com/hachiwii"><img alt="Ko-fi" src="https://ko-fi.com/img/githubbutton_sm.svg" height="36"></a>

## 贡献

本项目不接受没有上下文的 PR，因为没有人能对代码进行 Review。欢迎通过 [Issues](https://github.com/oinkvm/oink/issues) 提交一切问题反馈和功能请求，在反馈问题时，最好能带上你的设备环境、诊断数据、复现流程和 AI 排查结论。在真实环境中使用和反馈是对该项目的最大贡献。

## 常见问题

**Oink 是基于 Deskflow 或兼容 Deskflow 的吗？**\
不是。Oink 是完全从零开始的项目，使用自研的对等（非客户端-服务端）协议，不兼容其他软件 KVM。

**必须指定一台设备为控制端吗？**\
不必须。Oink 采用对等网络设计，连接在任何设备上的键鼠都可以用来控制其他设备。

**支持共享触摸板手势吗？**\
支持，但 Windows 触摸板未经过测试。

**支持跨操作系统的剪贴板共享和跨设备拖拽吗？**\
支持。剪贴板会在设备间自动同步，也可以直接将文字、图片、文件从一台设备拖拽到另一台设备，甚至直接拖进 Chrome 等应用内。

**个人或商业使用 Oink 需要购买许可吗？**\
不需要。Oink 是以 GPL-3.0-only（附带附加条款）发布的自由软件，可以用于任何个人或商业用途，无需申请额外许可。如果分发 Oink 或基于它修改的版本，必须以同一许可证提供完整源码，保留原作者署名和许可声明，并标明所做的修改；按附加条款，也不得以 Oink 的名义推广衍生产品。仅供自己使用的修改、不对外分发时，没有这些义务。

## 许可证

本项目以 [GPL-3.0-only](LICENSE) 许可证发布，并附有[附加条款](LICENSE-ADDITIONAL-TERMS.md)。
