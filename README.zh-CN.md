<p align="center">
  <img src="assets/logo.svg" alt="ccgotchi" width="680">
</p>

<p align="center">
  <a href="README.md">English</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>
</p>

<p align="center">
  一个带用量进度条和动画 ASCII <b>萌宠</b>的 <a href="https://docs.claude.com/en/docs/claude-code">Claude Code</a> &amp; <a href="https://antigravity.google/docs/cli/statusline">Antigravity CLI</a>（<code>agy</code>）<b>状态栏</b> —— 你终端里的电子宠物。
</p>

额度还充裕时萌宠开心，额度快烧光时它就蔫了。18 种宠物，外加隐藏的 **✨ 七彩（shiny）** 模式。

<p align="center">
  <img src="assets/demo.svg" alt="ccgotchi 状态栏演示" width="900">
</p>

它读取 Claude Code 或 Antigravity CLI 传给状态栏命令的 JSON，输出一行（或多行）。无后台进程、无遥测 —— 就一个小小的二进制。

## 功能

- **用量进度条**：**5 小时**和 **7 天（周）**额度窗口（Pro/Max/Ultra），并显示**重置倒计时**；在 Antigravity CLI 下会按当前模型自动匹配对应的额度池（`gemini-*` / `3p-*`）。
- **上下文窗口**进度条（API 模式同样可用 —— API 模式没有 5h/周窗口，那两段会自动省略）。
- **右侧常驻动画萌宠**：表情/健康 = `100 − 你用得最多的那个窗口`，随你的使用实时变化。会眨眼、动嘴，每秒重绘一次。
- **18 种宠物**（Claude Buddy 全家桶）：cat、chonk、rabbit、duck、goose、owl、penguin、turtle、snail、dragon、octopus、axolotl、ghost、robot、blob、cactus、mushroom、capybara。
- **✨ 七彩模式** —— 逐字符流动的彩虹（真彩色），隐藏款。
- **自定义宠物颜色** —— 自动（随健康变色）或固定颜色（橙、粉、蓝……）。
- **左侧显示模型名**(如 `Opus 4.8`)—— 随时知道当前用的是哪个模型。
- **每段可显示/隐藏** —— 模型 / 5h / 7d / 上下文 各自独立开关。
- **进度条样式可换**：点状 / 实心块 / 阴影 / 方块 / 斜线 / 电池，彩色或单色皆可。

## 安装

### macOS 应用（菜单栏托盘）—— 推荐

构建应用后，点菜单栏图标即可完成全部配置，不用记任何命令：

```bash
git clone https://github.com/yunyang906/ccgotchi
cd ccgotchi
cargo build --release --workspace
./package_macos.sh
open build/ccgotchi.app
```

启动后会自动把状态栏接入已安装的终端工具（Claude Code 与/或 Antigravity CLI），并在菜单栏加一个 🐈 图标。从菜单里：选宠物、开关 ✨ 七彩、改进度条样式 / 颜色 / 语言，或在「接入工具」里分别开关 —— 改动实时生效。点「卸载还原」即可还原。

### CLI（任意平台）

```bash
cargo install --git https://github.com/yunyang906/ccgotchi ccgotchi
ccgotchi setup            # 自动检测并接入 Claude Code 和/或 Antigravity CLI
ccgotchi setup agy        # 仅接入 Antigravity CLI（~/.gemini/antigravity-cli/settings.json）
ccgotchi setup claude     # 仅接入 Claude Code（~/.claude/settings.json）
ccgotchi restore          # 还原（恢复你之前的 statusLine）
```

`setup` 会写入（并备份已有的 statusLine）：

- **Claude Code**（`~/.claude/settings.json`）：
  ```json
  { "statusLine": { "type": "command", "command": "ccgotchi statusline", "refreshInterval": 1 } }
  ```
- **Antigravity CLI**（`~/.gemini/antigravity-cli/settings.json`）：
  ```json
  { "statusLine": { "type": "command", "command": "ccgotchi statusline", "enabled": true } }
  ```

Claude Code 中 `refreshInterval: 1` 让宠物在空闲时也能持续动起来；Antigravity CLI 会在状态变化时自动刷新。新开一个会话（或等一秒）即可看到；在 `agy` 里也可以直接输入 `/statusline "/path/to/ccgotchi" statusline` 启用。

> 预编译下载见 [Releases](https://github.com/yunyang906/ccgotchi/releases) 页面:
> - **托盘应用** —— `ccgotchi-app-macos-arm64`、`ccgotchi-app-macos-intel`、`ccgotchi-app-windows-x64`
> - **CLI** —— `ccgotchi-cli-macos-arm64`、`ccgotchi-cli-macos-intel`、`ccgotchi-cli-windows-x64`、`ccgotchi-cli-linux-x64`

下载的 macOS 应用未做 Apple 公证（没有付费开发者证书），所以 Gatekeeper 会报*“……已损坏，无法打开”*。去掉一次隔离属性再打开即可：

```bash
xattr -dr com.apple.quarantine /path/to/ccgotchi.app
```

**Windows 托盘应用:** 下载 `ccgotchi-app-windows-x64.zip`,解压(两个 `.exe` 放同一目录),运行 `ccgotchi-app.exe` —— 它会加一个托盘图标并自动接入 Claude Code。想用命令行?`ccgotchi.exe` 是 CLI,要在终端里运行(`ccgotchi.exe setup`),别双击 —— 双击只会一闪而过(它打印了 `--help` 就退出,不是崩溃)。**Linux** 目前仅有 CLI。

## 配置

用**菜单栏应用**点点点，或用 CLI 设置任意项：

```bash
ccgotchi pet cat            # cat|chonk|rabbit|...|capybara|off（18 种）
ccgotchi petcolor auto      # auto（随健康）| orange|pink|red|yellow|green|cyan|blue|purple|white|gray
ccgotchi shiny on           # 七彩宠物（on|off）
ccgotchi barstyle dots      # dots|block|shade|square|slant|battery
ccgotchi barcolor auto      # auto（按用量绿/黄/红）| mono（单色）
ccgotchi resetfmt eta       # eta | arrow (↻) | paren | cn (余) | off
ccgotchi modelline top      # 模型名：inline | top（单独占一行）
ccgotchi show ctx off       # 隐藏/显示某段：model|5h|7d|ctx （on|off）
ccgotchi lang zh            # en | zh | ja | ko（默认从 $LANG 自动识别）
ccgotchi config             # 打印当前配置
```

### 国际化

各段标签和托盘菜单都会本地化。语言**默认跟随系统语言** —— 直接读取操作系统 locale，所以即便应用从 Finder / 资源管理器启动也能识别正确（CLI 同时也认 `$LANG` / `$LC_ALL`）。随时可用 `ccgotchi lang <code>` 覆盖：

| 语言 | 5h 窗口 | 7 天窗口 | 上下文 |
|------|---------|----------|--------|
| `en` | `5h`    | `7d`     | `ctx`   |
| `zh` | `5h`    | `周`     | `上下文` |
| `ja` | `5h`    | `週`     | `文脈`   |
| `ko` | `5h`    | `주`     | `컨텍스트` |

加一种语言只需一行 PR：在 `src/lib.rs` 的 `labels()` 里加一个匹配分支即可。

## 宠物健康

`健康 = 100 − max(5h%, 周%, 上下文%)`：

| 健康 | 心情 | 示例 |
|------|------|------|
| ≥ 60   | 开心 | `( ^.^ )` |
| 30–60  | 一般 | `( o.o )` |
| 10–30  | 难受 | `( T.T )` |
| < 10   | 濒死 | `( x.x )` |

## 说明 / 原理

- 终端宽度优先取 JSON 里的 `terminal_width`（Antigravity CLI），否则取 `COLUMNS` 环境变量（Claude Code v2.1.153+）。宠物靠它右对齐。
- Claude Code 会裁掉状态栏输出每行的行首空白（[#29206](https://github.com/anthropics/claude-code/issues/29206)），所以右对齐的填充用的是盲文空白 `U+2800`（不是普通空格，能扛过裁剪，且渲染为空白）。

## 致谢

灵感来自 [ccstatusline](https://github.com/sirmalloc/ccstatusline)、[ccpet](https://github.com/terryso/ccpet) 以及 Anthropic 的 Claude Buddy。从 [ClaudeLight](https://github.com/yunyang906/ClaudeLight) 项目（硬件红绿灯客户端）中抽离而来。

## Star 趋势

<a href="https://star-history.com/#yunyang906/ccgotchi&Date">
  <img src="https://api.star-history.com/svg?repos=yunyang906/ccgotchi&type=Date" alt="Star History Chart" width="100%">
</a>

## 许可

MIT —— 见 [LICENSE](LICENSE)。
