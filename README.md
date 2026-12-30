# OpenCanopy Theme Studio（OpenCore 主题工坊）

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Built with Tauri v2 + Rust](https://img.shields.io/badge/Tauri%20v2-Rust-orange.svg)](https://v2.tauri.app/)
[![Platform](https://img.shields.io/badge/Platform-macOS%20%7C%20Windows-4A8FE5.svg)](#)

一款**通用、跨平台（macOS & Windows）**的 **OpenCore（OpenCanopy）开机引导主题管理器与壁纸工坊**，基于 **Rust + Tauri v2** 构建，不限任何黑苹果机型（台式机 / 笔记本 / U 盘引导均可使用）。

[English README](README.en.md)

---

## 界面预览

### 主界面画廊（多 EFI 分区切换 + 16:10 实时预览）
<p align="center">
  <img src="docs/screenshots/main-gallery.jpg" width="840" alt="OpenCanopy Theme Studio 主界面" />
</p>

### 图片一键制作壁纸主题 & 导入现有主题向导
<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/wallpaper-maker.jpg" alt="图片一键制作 OpenCore 壁纸主题" /><br/>
      <sub><b>✨ 图片一键生成 1x + 2x HiDPI 壁纸主题</b></sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/import-guide.jpg" alt="导入现有 OpenCanopy 主题目录与 3 步教程" /><br/>
      <sub><b>+ 导入现有 OpenCanopy 主题目录（内置 3 步教程）</b></sub>
    </td>
  </tr>
</table>

---

## 核心功能

- **跨平台多 EFI 分区支持（macOS & Windows）**：
  - **macOS**：自动探测本机硬盘与外接 U 盘的全部 EFI 分区（`diskutil`），支持一键挂载/卸载与系统管理员提权安全写入（并附 `plutil -lint` 校验）。
  - **Windows**：自动探测所有 GPT EFI 系统分区（ESP），支持标准 UAC 提权挂载/卸载与安全写入；同时在双平台支持点击「**选择目录…**」直接管理离线/本地 EFI 文件夹。
- **开箱内置 2 套精品主题**：
  - **`GoldenGate`（Acidanthera 官方默认深色主题）**：随时一键恢复官方默认深色引导界面。
  - **`Tachibana Sherry`（橘雪莉 2560×1600 16:10 HiDPI 二次元主题）**：随包附带全套 29 枚 `.icns` 图标与 16:10 预览图（独立开源仓库：[Tachibana-Sherry-OpenCore-Theme](https://github.com/Yangcheng811/Tachibana-Sherry-OpenCore-Theme)，独立遵循 GPL-3.0 协议）。
- **✨ 图片一键制作 OpenCore 壁纸主题**：
  - 选择任意 `PNG / JPG / WebP` 图片即可自动按目标分辨率（`2560×1600`、`2560×1440`、`1920×1080`、`3840×2160` 或原图）生成无拉伸 `ic07` (1x) + `ic13` (2x) HiDPI `Background.icns`，可选搭配 28 枚二次元清透图标集，一键加入主题库并应用。
- **导入现有 OpenCanopy 主题目录 + 内置 3 步教程**：
  - 支持直接导入任意社区 OpenCanopy 主题文件夹（如 `OcBinaryData`、`chris1111/My-Simple-OC-Theme` 等），实时解码 `Background.icns` 生成 16:10 缩略图。
- **自动浅/深色标签文字反色**：
  - 自动采样壁纸亮度计算背景色（BGR0），并同步写入 `4D1EDE05-...:DefaultBackgroundColor` 与 OpenCore 优先读取的 `4D1FDA02-...:background-color`（同时加入 `NVRAM → Delete`），彻底防止旧 NVRAM 纯黑背景色导致浅色壁纸启动项文字变白看不清，也支持手动强制浅色/深色。
- **严格安全红线与一键备份还原**：
  - 每次写入前自动备份 `config.plist` 至 `Documents/OpenCanopy Theme Studio Backups/`，应用内支持随时一键还原历史备份；
  - 严格只复制 `.icns` 与 `LICENSE`/`CREDITS.md` 文档，**自动拒绝一切 `.efi` / `.kext` / `.aml` 文件**；
  - 仅修改 `Misc → Boot` 与上述两个背景色 NVRAM 键，**绝不触碰 SMBIOS 三码、ACPI、Kext 与 UEFI Secure Boot 签名**。

---

## 下载与使用

前往 [**GitHub Releases**](https://github.com/Yangcheng811/OpenCanopy-Theme-Studio/releases) 下载对应平台安装包（由 GitHub Actions 自动编译）：
- **macOS**：`OpenCanopy Theme Studio_*.dmg`（支持 Apple Silicon 与 Intel x64；首次打开如遇 Gatekeeper 拦截，右键 → 打开，或终端执行 `xattr -dr com.apple.quarantine "/Applications/OpenCanopy Theme Studio.app"`）
- **Windows**：`OpenCanopy Theme Studio_*_x64-setup.exe` 或 `.msi`（Windows 10 / 11 x64，内置原生 WebView2）

---

## 本地从源码编译

仅需安装 [Rust 工具链](https://rustup.rs/)（前端采用零构建原生 HTML/CSS/JS，无需 `npm install`）：

```bash
# 运行全部 Rust 单元测试（icns 编解码 / 壁纸生成 / plist 修补 / 安全拦截 / 备份还原）
cd src-tauri
cargo test

# 编译打包当前平台安装包（需安装 Tauri CLI v2: cargo install tauri-cli --version "^2"）
cargo tauri build
```

---

## 开源许可与致谢

- **应用源码许可**：[MIT License](LICENSE)
- **内置主题许可声明（GPL-3.0）**：
  - 内置 `src-tauri/resources/themes/TachibanaSherry/` 主题包作为独立资源目录随应用分发，单独遵循 **GNU General Public License v3.0 (GPL-3.0)**（完整 `LICENSE` 与 `CREDITS.md` 保留在目录内）。
  - 上游原版 GRUB 主题作者：`ylhcq`（[Tachibana_Sherry_Fedora_Grub_theme](https://github.com/ylhcqN/Tachibana_Sherry_Fedora_Grub_theme) / [GNOME-Look #2369430](https://www.gnome-look.org/p/2369430)）
  - 角色版权：橘雪莉（Tachibana Sherry）出自《魔法少女的魔女审判》，© Acacia
  - `GoldenGate` 主题预览与规范源自 [Acidanthera/OcBinaryData](https://github.com/acidanthera/OcBinaryData)（BSD-3-Clause）
