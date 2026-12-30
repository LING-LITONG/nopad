<p align="center">
  <img src="assets/nopad.png" width="88" alt="Nopad 纸飞机图标">
</p>

<h1 align="center">Nopad</h1>

<p align="center">
  轻量级桌面代码编辑器，打开文件就能编辑，无需创建项目。
</p>

<p align="center">
  <a href="https://github.com/LING-LITONG/nopad/releases">下载与版本记录</a> ·
  <a href="doc/usage.md">使用指南</a> ·
  <a href="doc/development.md">开发指南</a> ·
  <a href="https://github.com/LING-LITONG/nopad/issues">反馈问题</a> ·
  <a href="LICENSE">MIT License</a>
</p>

Nopad 使用 Rust 和 GPUI Kit 构建，面向 Windows 和 Linux。你可以把几份源码和配置文件一起拖进窗口，用多光标批量改名，或在查看长日志时只为当前标签开启折行。

![Nopad 紧凑布局，纸张主题与默认代码配色](doc/images/2026-12-17-windows-compact.png)

*图为 Windows 版在 Wine 下的界面，截图保留了原名 Nodepad。老用户请参阅[升级说明](doc/usage.md#从-nodepad-升级)。*

## 快速开始

在 [GitHub Releases](https://github.com/LING-LITONG/nopad/releases) 选择适合系统的压缩包。当前源码版本为 **1.0.0-rc.2**，仍处于候选阶段，Windows 原生桌面验收尚未完成。

| 平台 | 压缩包 | 启动方式 |
| --- | --- | --- |
| [Windows x64](doc/usage.md#试用-windows-x64-版) | `Nopad-Windows-x64.zip` | 解压后双击 `nopad.exe` |
| [Linux x86_64](doc/usage.md#linux-试用注意事项) | `Nopad-Linux-x86_64.tar.gz` | 在图形桌面打开终端，进入解压后的程序目录，运行 `./nopad main.cpp` |

Linux 包在 Ubuntu 24.04 上构建，依赖系统图形库、字体和桌面服务。

**第一次试用**可以打开随包附带的 `main.cpp`。按 `Ctrl+G`，输入 `12` 并回车，修改这一行。标签上的圆点表示修改尚未保存，按 `Ctrl+S` 保存后圆点消失。

To switch to English, choose **文件 → 设置… → English**.

## 主要功能

| 功能 | 用法 |
| --- | --- |
| [多标签编辑](doc/usage.md#打开和切换文件) | 用 `Ctrl+O` 多选文件，按 `Ctrl+Tab` 切换。每个标签独立保留光标、滚动位置和撤销记录。 |
| [代码编辑](doc/usage.md#多光标与代码折叠) | 支持 21 种语法高亮、代码折叠和括号补全。按 `Ctrl+D` 逐个选中同名词，或用 `Alt+单击` 添加光标。 |
| [正则查找与替换](doc/usage.md#正则查找与替换) | 按 `Ctrl+H` 开启替换，点击 `.*` 使用正则表达式。支持捕获组，全部替换可一次撤销。 |
| [编码与换行](doc/usage.md#文件编码与换行) | 支持 UTF-8、GBK、GB18030 和 UTF-16 LE / BE。遇到乱码可指定编码重新打开，保存时可转换编码和换行符。 |
| [大文件](doc/usage.md#大文件) | 解码后的 UTF-8 正文达到 2 MiB 时默认关闭折行。点击底栏即可为当前文件单独切换。 |
| [外观与布局](doc/usage.md#外观与个性化) | 按 `Ctrl+,` 设置主题、字体和缩进，支持导入和导出 JSON 主题。按 `F11` 进入或退出专注模式。 |

**保存时的限制** · 混用 LF 和 CRLF 的文件以只读方式打开。若目标编码无法无损表示文本，Nopad 会停止保存，保留原文件和未保存的修改。详见[文件格式与限制](doc/usage.md#文件格式与限制)。

## 从源码运行

先按 [Windows 构建指南](doc/development.md#windows-x64-构建)或 [Ubuntu 构建指南](doc/development.md#ubuntu-2404-开发与测试)安装 Rust 稳定版及系统依赖，再运行以下命令打开项目自己的入口文件。

```sh
git clone https://github.com/LING-LITONG/nopad.git
cd nopad
cargo run --locked -- src/main.rs
```

## 参与开发

提交 [Issue](https://github.com/LING-LITONG/nopad/issues) 前可以先查看[已知问题](doc/issues.md)。报告缺陷时，请附上系统版本、Nopad 版本、复现步骤、预期和实际结果。涉及编码或换行时，一份去除敏感信息的最小样本会很有帮助。

准备提交 Pull Request 时，请说明改动解决的问题和验证方法。界面改动可附上前后截图。代码检查可在仓库根目录运行。

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

[开发计划](doc/plan.md) · [工作日志](doc/WORK_LOG.md) · [文档索引](doc/README.md)

## 许可证

Nopad 采用 [MIT 许可证](LICENSE)。第三方依赖及仓库中随附的第三方代码沿用各自的许可证。
