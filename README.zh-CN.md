<p align="center">
  <img src="extra/logo/nebula.png" alt="Pebrel 钛银图标" width="148" height="148" />
</p>

<h1 align="center">Pebrel</h1>

<p align="center">
  <strong>GPU 加速终端、SSH 工作区，以及你的 AI CLI 会话空间。</strong>
</p>

<p align="center">
  使用 Rust 与 GPUI 构建，面向 Windows、macOS 和 Linux。<br />
  分屏终端 · SSH 与 SFTP · Claude Code 与 Codex 工作流 · 原生文档阅读
</p>

<p align="center">
  <a href="https://trendshift.io/repositories/127463?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-127463" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/127463/daily?language=Rust" alt="Kuddev/pebrel | Trendshift" width="250" height="55" /></a>
</p>

<p align="center">
  <a href="https://pebrel.com"><img src="https://img.shields.io/badge/%E5%AE%98%E7%BD%91-pebrel.com-2f81f7?style=flat-square&logo=googlechrome&logoColor=white" alt="官网：pebrel.com" /></a>
  <img src="https://img.shields.io/github/stars/Kuddev/pebrel?style=flat-square&color=ffd33d&logo=github" alt="Stars" />
  <a href="https://atomgit.com/kettys/pebrel"><img src="https://atomgit.com/kettys/pebrel/star/badge.svg" alt="AtomGitStars" /></a>
  <a href="https://hub.xerj.org/contributors/Kuddev"><img src="https://hub.xerj.org/contributors/Kuddev/badge.svg" alt="XERJ Corpus Hub contributor" /></a>
  <img src="https://img.shields.io/github/forks/Kuddev/pebrel?style=flat-square&color=8957e5&logo=github" alt="Forks" />
  <img src="https://img.shields.io/github/last-commit/Kuddev/pebrel?style=flat-square&color=3fb950" alt="最近提交" />
  <a href="https://discord.gg/VFn4rcxmhn"><img src="https://img.shields.io/badge/Discord-join-5865F2?style=flat-square&logo=discord&logoColor=white" alt="Discord" /></a>
  <a href="https://linux.do"><img src="https://img.shields.io/badge/%E5%8F%8B%E9%93%BE-linux.do-ffb003?style=flat-square&logo=discourse&logoColor=white" alt="linux.do" /></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>简体中文</strong> · <a href="README.ja.md">日本語</a>
</p>

---

<p align="center">
  <img src="docs/screenshots/nebula-top-tabs.png" alt="Pebrel 终端标签" width="1040" />
</p>

<p align="center">
  <img src="docs/screenshots/nebula-claude-session.png" alt="Pebrel 中运行的 Claude Code" width="1040" />
</p>

<p align="center">
  <img src="docs/screenshots/split-ai-workflows.png" alt="OpenCode、Claude Code 与 Codex 分屏工作流" width="1040" />
</p>

## 💖 赞助商

<table>
  <tr>
    <td align="center" width="240">
      <a href="https://cn.aiapi.bot/invite?code=MCYLZ5H6FR"><img src="extra/logo/sponsor_aiapi.png" alt="AIAPI" width="200" /></a><br />
      <a href="https://cn.aiapi.bot/invite?code=MCYLZ5H6FR"><strong>AIAPI</strong></a>
    </td>
    <td>
      <p><strong>感谢 AIAPI 对本项目的强力支持！</strong></p>
      <p>AIAPI 致力于打造全网最稳定的 AI 模型中转站，面向个人开发者、技术团队与企业提供一站式统一接口。我们主打满血 Claude、满血 GPT 等顶尖模型，坚持原汁原味、绝不降智、不掺一滴水。依托动态多路调度保障高可用，性能、响应耗时与账单全程透明；配备顶级售后团队，问题极速响应、全程保驾护航。根据模型与路由策略，调用成本比官方基准价直降 40%–98%。</p>
      <p><a href="https://cn.aiapi.bot/invite?code=MCYLZ5H6FR">访问 AIAPI</a></p>
    </td>
  </tr>
</table>

商业合作或赞助，请联系：[fickleheartedkeys@163.com](mailto:fickleheartedkeys@163.com)

<p align="center">
  <strong>Pebrel 微信交流群</strong>
</p>

<p align="center">
  <a href="extra/community/wechat-group-2026-12-29.jpg"><img src="extra/community/wechat-group-2026-12-29.jpg" alt="Pebrel 微信交流群二维码，2026 年 12 月 29 日前有效" width="300" /></a>
</p>

<p align="center">
  微信扫码加入，2026 年 12 月 29 日前有效。点击图片可查看原图。
</p>

## 一个工作区

Pebrel（原名 Nebula）把本地 Shell、远程主机、文件和 AI 命令行工具放进同一个原生桌面工作区。
通过标签和分屏组织终端，关注各个 Agent 的活动，并直接在应用中阅读输出。

### 终端与会话

- 侧栏或顶部标签、可拖拽分屏，以及各窗格独立的工作目录。
- 按 `Ctrl+Alt+Shift+方向键` 与相邻窗格交换位置，会话、滚动记录和键盘焦点一起移动。
- 自定义命令分组和组内命令支持手动排序，重启后保留顺序。
- 标签标题可选保留本地目录名或 SSH 主机名，不再显示 AI 任务名；悬停标签仍可查看当前任务。
- 命令输出自动视图可以关闭。关闭后匹配的输出保留终端原有颜色与排版，手动打开的视图仍然可用。
- 识别到 Hive 和 HBase 提示符时显示蓝底高亮，不改变命令和光标位置。连续出现 4 条及以上相同的 `WARN` 或 `INFO` 记录时，右侧显示总数；点击可在展开与收起全部记录间切换，搜索和复制仍保留原文。
- 保存工作区布局，可选恢复 AI 对话。在 WSL 与 Linux 中，Codex 的 hook 未上报 ID 时，
  可从当前会话元数据补全身份。
- Windows 原生 Codex 身份刷新复用后台辅助进程，并禁用启动光标提示。每次仍读取当前
  元数据并限制等待时间；辅助进程卡住时先终止，后续刷新再创建替代进程。
- Windows 下可选择后台驻留，让关窗后的会话继续运行。进程退出后重新接续已保存的对话
  是另一项功能，需要 CLI 支持恢复，并且有可用的会话身份。
- 智能补齐与历史补齐、自定义快捷键，以及集成的 Shell 提示符。
- macOS 下 Command+方向键可跳到 Shell 输入行首或行尾；全屏应用仍保留自己的方向键语义。
- 大字号下 Git clone 的较长阶段名称和详情仍保持在各自一行内，不会互相重叠。
- 在受支持的 Bash/Readline、Zsh/ZLE 和 PowerShell/PSReadLine 提示符中，点击移动光标，
  拖选输入后删除，保留 Shell 原生编辑与撤销；不支持的键位模式和无法确认的布局仍使用终端选区。
- 显示通过 Kitty 图形协议直接传输的 RGB/RGBA 与 PNG 图像，同时保留 OSC 1337 支持。
  存储、传输与解码后的 PNG 均有上限；暂不支持文件或共享内存传输、Unicode 占位符及动画。
- 命令列表支持复选框多选和一次确认批量删除，无需再逐条确认。多选模式下不会执行
  命令，切换搜索或文件夹会清空选择。“选择当前列表”包含当前筛选下滚动区外的命令。
  “管理 → 删除全部命令”不受当前搜索或文件夹限制，会清除全部自定义命令及所有平台
  当前提供的内置命令，保留文件夹。清空内置命令也包含已移到其他文件夹的内置命令；
  空的内置文件夹会隐藏，可通过“管理 → 恢复内置命令”恢复到默认分组。自定义命令
  删除后无法在此撤销；删除自定义文件夹需确认，其中的命令会保留并移到“未分组”。
  批量操作复用原有加锁、重新读盘、原子写入事务，文件格式不变，陈旧选择不会覆盖
  其他窗口对无关命令的修改。
- 终端快捷键的改绑或清空会保留名称、命令等输入框自身的粘贴键；恢复默认立即作用于
  当前应用窗口，无需重启。运行时改为替换旧覆盖规则，避免追加方式留下禁用记录，
  配置文件格式保持兼容。详见[快捷键归属说明](architecture/notes/pebrel_app/gpui_shell/workspace/2026-10-07-keyboard-override-sources.md)。
- Windows 本地 PowerShell 提示符支持将多行剪贴板粘贴保留在 PSReadLine 中检查，
  按 Enter 才提交，一次撤销可移除整次粘贴。需要 Shell 集成生效且托管粘贴键没有被用户占用。
  PSReadLine 会统一 CRLF 换行并将 Tab 展开为四个空格；其他编辑器沿用已协商的粘贴协议
  或现有确认行为。详见[剪贴板粘贴边界](architecture/notes/pebrel_app/gpui_shell/terminal/view/2026-10-23-powershell-clipboard-paste.md)。
- 可在常驻窗口的新标签页里直接启动程序：`pebrel tab new` 与 `ctl new-tab` 控制命令支持
  程序及其字面参数，脚本无需先向 Shell 输入文本。
- 从终端目录导入的 Niu（niubash 的 `niu.exe`）配置会出现在默认 Shell 下拉中，并以
  `--login -i` 启动。
- 以空格开头的命令不会进入 Pebrel 命令历史；历史记录可以只保留在内存
  （`command_history_persist=0`）；多个实例同时保存也不再互相丢记录。

### 智能补齐

行内补全模式下开启 `inline_shell_tab`，即可用 Tab 和 Shift+Tab 让 Shell 循环补全文件名，右方向键仍可接受历史命令建议。

从当前 Git 仓库、项目脚本、SSH 配置和文件系统获取候选，第一次输入命令也能补齐。
Windows 下还支持已注册的 WSL 发行版。这些候选由 Pebrel 自带的补齐引擎提供，
无需 Shell 补齐插件或 AI 请求。

下面在真实 Windows/PowerShell 终端中演示五种命令：Git 分支、npm 脚本、SSH 别名、
WSL 发行版，以及 `cat` 读取带空格的文件名。使用内置 Powerline 提示符，逐字连续输入。

<p align="center">
  <img src="docs/screenshots/intelligent-completion.gif" alt="Pebrel 首次输入 Git、npm、SSH、WSL 和 cat 时的智能补齐" width="960" />
</p>

设置中可选择**行内补齐**（Tab 接受灰字）、**列表补齐**（Tab 接受选中候选），
或**混合补齐**（→ 接受灰字，Tab 打开列表）。

在设置中选择命令 AI 的服务商和模型后，可在已集成的本地 zsh、Bash 4+ 或 PowerShell
提示符处按 **Cmd+Shift+A**（macOS）或 **Ctrl+Shift+A**（Windows/Linux），用自然语言
搜索命令。当前行会带入为搜索词，Enter 生成、Tab 采用但不执行、Esc 返回原草稿。
仅当前输入、操作系统和 Shell 类型会发送给所选服务商；暂不支持 WSL 和 SSH。

AI 命令后缀预测需单独开启，默认关闭。在启用本地补齐的已验证本地提示符中，
非空命令空闲 500 毫秒且本地来源没有合适候选后，可显示带 AI 标识的后缀。
Tab/→ 沿用当前补齐模式，Esc 隐藏预测，仍需单独按 Enter 执行。
仅发送当前输入、操作系统和 Shell 类型；暂不支持 WSL 和 SSH。

在已集成的本地 zsh 历史提示中，保留 Shell 原生灰字，并在独立列表同时查看历史与 AI 候选。
命令 AI 设置可分别选择 Tab、→ 接受哪个来源（默认分别为 AI、历史）；点击或用 ↑/↓ 选择候选后，
两个接受键均以手选结果为准，采用不会执行。原生历史提示仅在本地使用，不发送给模型；并列模式下即使已有历史候选，也会请求 AI。

Pebrel 能查询窗格的文件系统时，`nvim`、`code` 和 `cat` 的文件参数从当前目录获取候选，
历史只给已发现的候选排序。需要在多个文件间选择时，选用**混合补齐**：
Tab 打开列表，再次按 Tab 轮换候选，Enter 插入选中项但不执行命令；→ 直接接受灰字。

<details>
<summary>历史补齐有什么不同？</summary>

历史补齐回填已经执行过的命令。下面先运行 `echo deployment finished`，再输入
`echo dep` 从历史中补齐；上面的五个例子则从当前环境发现候选，无需相应的命令历史。

<p align="center">
  <img src="docs/screenshots/history-completion.gif" alt="从历史记录补齐已执行过的命令" width="960" />
</p>

</details>

### SSH 与文件

- 主机页、启动器、命令面板和 Quick Jump 均可按名称、地址、分组、标签和备注搜索 SSH 主机。
  空格分隔的关键词需同时匹配，搜索不区分大小写；启动入口现与主机页使用相同的搜索字段。
- 保存主机、读取 SSH 配置别名、设置代理与跳板，支持私钥和交互式认证，并验证主机密钥。
- 对信任的主机设置 `ForwardAgent yes`，允许远端 Shell 向本机系统 SSH 代理请求签名。此功能默认关闭。
- SSH 直连按 OpenSSH 配置中的 `BindAddress` 指定源地址，或按 `BindInterface` 指定网卡。
- 读取 OpenSSH 配置中的 TCP `RemoteForward` 规则。转发被拒绝或端口冲突时会提示，Shell 仍可使用；设置 `ExitOnForwardFailure yes` 后，转发失败会中止本次连接。
- SSH 分屏会连接同一主机，并在已知时继承远端目录。按 `F2` 可重命名 SFTP 文件或文件夹。
- SFTP 文件浏览、上传下载、文件夹传输、进度显示与取消；支持 Ctrl/Shift 选择后批量下载，
  悬停操作、远端复制粘贴及拖出下载。上传/下载快捷键要求远端文件列表获得焦点。
- 加载期间预览远端 UTF-8 文档；完整校验后，可编辑并保存不超过 8 MiB 的文本，保留 BOM
  与换行格式。无效或超限文本保持只读，服务端文件变化时拒绝冲突保存。
- 双击远端 PNG、JPEG、WebP、BMP 或 GIF 文件预览图片，提供进度、取消与重试；GIF 使用首帧。
  图片源文件上限为 64 MiB，解码帧上限为 128 MiB。
- 在终端旁浏览本地文件并执行 Git 操作。
- 复制 WSL 与 SSH 标签时保留已知工作目录。
- 在主机页保存 `serial:COM3,115200,8N1` 或 `serial:/dev/ttyUSB0,9600,7E2`
  这样的地址，再打开保存的条目即可连接串口终端。
- 本地 OSC 8 文件链接的标识符被 UTF-8 `0x9C` 碰撞破坏后仍可使用，并在硬换行后保留
  显式的链接身份。
- SSH 连接断开后，可用 R、输入法提交的 `r`，或断线提示里的「重新连接」按钮重连；
  按钮不受当前键盘输入源影响。
- SSH 终端重连后会回到断开前 shell 所在的目录（该目录仍存在时）；服务器 shell 不上报
  目录时同样生效。

<p align="center">
  <img src="docs/screenshots/ssh.gif" alt="原生 SSH 会话" width="1040" />
</p>

### AI CLI 工作流

- 在外观设置中开启「显示 AI 输出速度（TPS）」，可在标签或窗格标题中查看本地 Codex、Claude Code 和 OpenCode 每轮平均每秒输出的 token 数。需启用对应的 Hook，更新后重启 CLI。统计包含工具等待时间，无用量数据时隐藏，默认关闭。
- Claude Code、Codex 等可识别的 CLI 显示各自图标与活动状态；受支持的 hook 事件提供更准确的进度和待处理信号。
- 任务名称去除重复的 CLI 转圈与进度装饰；明确上报的运行、权限/输入请求和完成事件保留
  对应状态指示。完整 hook 生命周期不会被静默时间或屏幕猜测覆盖。
- 受支持的 SSH 持久会话重新挂接 Agent hook，并跟随活动窗格的任务身份。需要已安装 Python
  集成且能够确认 POSIX 客户端身份；暂不覆盖嵌套服务会话与非 POSIX 主机。
- 对通过 Pebrel 本地启动或恢复的受支持 Claude Code、Pi 和 OpenCode 会话，可在输入为空时
  基于近期对话提供下一条消息建议。预测默认关闭，可单独使用服务商/模型，不改变 Agent 主模型，
  适配器随应用提供。
- 通知跟随来源窗格，点击即可返回对应终端。
- 新增对 Command Code 的识别，与其他 Agent CLI 并列，支持恢复与分叉。
- 新增对 DeepSeek Harness（`dsh`）的识别，显示独立图标，并可按保存的会话 ID 恢复。
  完成通知需要外部安装的 DSH 插件：开启 `ai_hooks_dsh=1`，由插件以 Claude 风格 JSON
  载荷调用 `pebrel-hook dsh`。
- Agent 可通过 `pane.notify` 主动提醒：触发已配置的响铃，并把消息送到通知中心，例如
  需要触碰 SSH 密钥时。
- 已捕获的 Claude Code 与 Codex 回答可在阅读器中打开，支持 Markdown、公式、原文和本地图片预览。
  阅读器控件与提示随所选语言显示；复制原文保留完整回答。详见[阅读器语言说明](docs/answer-reader-language.md)。
- 剪贴板图片会保存为 PNG，并把路径插入本地、WSL 或 SSH 会话。每个窗格可暂存 128 MiB；
  接收图片的命令或 Agent 回合结束后，文件至少再保留两分钟，关闭窗格会删除本地临时图片。
  终端内直接显示图片需要 CLI 输出 OSC 1337、Kitty protocol（APC，直接传输 RGB/RGBA 或 PNG）
  或 Sixel（7 位 DCS）协议；存储、传输与解码后的 PNG 均有上限，附件缩略图取决于 CLI 自身。

<p align="center">
  <img src="docs/screenshots/ai-sidebar.png" alt="AI 活动侧栏" width="300" />
</p>

### 原生、可配置的界面

- GPU 加速的 GPUI 界面、浅色与深色主题、背景及不透明度设置。
- 可在 Windows、macOS 和 Linux X11 上使用 `pebrel ctl shot` 截取 Pebrel 窗口；用 `--before` 生成并排对照图，或用 `--highlight` 标注更新条目，截图不会自动脱敏。可通过 `pebrel tab color` 或 Runtime API 即时设置标签颜色。
- 应用图标配色与十一种界面语言，未翻译内容回退英文。
- 工作区对话框、命令操作反馈、Git/SVN 控件与默认通知随所选语言显示；切换语言保留
  命令搜索内容与选区。详见[多语言说明](docs/internationalization.md)。
- 可搜索的设置、命令面板，以及支持检查和热重载的 Luau 配置；兼容旧 `.lua` 文件名，
  但使用 Luau 的语法和标准库，不保证 Lua 5.4 全量兼容。已有 TOML 配置仍可使用。
- 在分组行的铅笔按钮上重命名已保存的命令组；内置分组与未分组条目不能改名，重复或
  非法名称会被拒绝，组内已有命令不受影响。
- 在 `pebrel.luau` 中配置原生字体、标签/侧栏、不透明度与窗格默认值；设置界面已保存的值
  优先，修改脚本后需重启生效。
- 使用 GLSL（`.glsl`/`.frag`）或 WGSL 背景/终端效果，并配置动画速度、帧率与数值参数。
  效果需要显式启用，终端 shader 按列表顺序运行。
- Markdown 文档标签与原生数学公式排版，不依赖 WebView。
- 自定义键位除了具名动作，还可以发送固定文本或精确的控制序列。
- Pebrel 处于前台时，macOS 的提醒也会进入通知中心，而不只显示应用内提示。
- 用 `pebrel --new-instance` 启动独立的桌面进程：共用你的设置，且不影响常驻实例和
  已保存的会话。
- 外观设置折叠在一个设置项下：点击父项可收起或重新展开子项，每个子项只显示自己的页面。
  设置壁纸后，侧栏与正文共用同一张经过缓存的模糊图，设置页另有独立的 Mica 纹理。
- 可配置全局快捷键用于显示或隐藏窗口，可在键位设置中录入。macOS 与 Linux 的动画跟随
  系统“减少动态效果”偏好；macOS 背景视频在窗口失去焦点时暂停。
- 设置页滚动条只在指针进入边缘或拖动时显示细滑块；可选开关让设置页跟随窗口不透明度，
  文字与控件保持可见。

<p align="center">
  <img src="docs/screenshots/native-math-rendering.png" alt="原生公式排版" width="1040" />
</p>

<p align="center">
  <img src="docs/screenshots/themes.png" alt="应用主题" width="1040" />
</p>

## 下载

从 **[最新发布](https://github.com/Attiv/pebrel/releases/latest)** 选择对应安装包。本 fork 提供 Windows x64、ARM64 安装包和适用于 Apple Silicon 的 macOS 预览版。

| 系统 | 架构 | 安装包 |
| --- | --- | --- |
| Windows 10 1809+ / 11 | x64 | `.exe` 安装器、`.zip` 便携包 |
| Windows 11 | ARM64 | 安装器 `.exe`、便携 `.zip` |
| macOS Preview，部署目标为 14+ | Apple Silicon / arm64 | `.dmg` |

安装包统一采用 `Pebrel-v<版本>-<系统>-<架构>` 命名，Windows 安装器以 `-setup.exe` 结尾。
Windows 为正式版，macOS 文件名在扩展名前带有 `-preview` 标记。
1.7.0 以前的历史发布还包含旧名称安装器，用于兼容旧版自动更新客户端。

Windows 可运行安装器，或解压 ZIP 后启动 `pebrel.exe`，保留随包目录结构。
macOS 打开 DMG，把 Pebrel 拖入“应用程序”。
采用临时签名的 macOS 包首次启动可能需要在“系统设置 > 隐私与安全性”中选择“仍要打开”。
原生 macOS CI 使用 macOS 26 runner，部署目标并不代表每个较早系统版本都已通过运行验证。

Pebrel 2.1 在 Windows、macOS 和 Linux 上接通原生托盘操作、快速终端快捷键、登录自启和
本地 AI Hook 配置。Linux 托盘使用状态通知器，Wayland 快捷键使用桌面 Portal。
Windows 与 macOS 提供原生更新安装；Linux 通过包管理器或新安装包升级。
平台要求和旧版 Nebula 升级步骤见[安装说明](INSTALL.md)。

## 自建中转

在手机端先添加 SSH 主机，选择密码或私钥认证，再到中转安装页选择该主机。
密钥认证的输入框用于私钥口令，未加密私钥留空；它不是中转连接密码。
安装后，在电脑“设置 → 手机连接 → 中转服务器”选择这台 SSH 主机，再生成
配对二维码供手机扫描。

手动安装的服务器要求、校验及管理步骤见
[离线中转安装说明](mobile/relay-native/INSTALL.md)。v2.1.1 最初的 Release
资产没有离线中转包；包含上述安装器的源码提供 `mobile/tools/package_manual_relay.py`，
可从经过校验的 APK 生成两种 Linux 架构的离线包和 SHA256 校验文件。
旧 APK 还需配套源码生成的 Cargo 依赖许可材料，具体命令见上述说明。
这个工具不下载可执行文件，也不会自动发布或替换 Release 资产。

## 配置

```sh
pebrel config init --language zh-CN
pebrel config check
```

生成的 Luau 配置使用 `require 'pebrel'` 与 `pebrel.config_builder()`。
重载失败时继续使用上一份有效配置。设置与示例见 [Luau 配置指南](docs/lua-configuration.md)。

在 **设置 → 终端 → 提醒** 中，**通知显示时长** 可选择 **保留原有时长**、
5、10、30、90 秒，或 **保持常驻**。默认保留已有行为：短提示显示 5 秒，消息
提醒显示 90 秒，更新通知保持常驻。该选项独立于是否显示 AI 提醒的开关，保存后
对所有新显示或刷新的应用内卡片生效。包括常驻模式在内，仅保留最新三条卡片；
新卡片替换更早的卡片时不会执行其操作。隐藏卡片不会同意或拒绝请求，也不会改变
任务状态；请求仍可在对应终端中处理，更新仍可在设置中查看。系统通知不受影响。
持久化键为 `notification_duration`，可取 `default`、`5`、`10`、`30`、`90`
或 `persistent`。
可查看[通知显示时长菜单示例](docs/screenshots/notification-duration.png)。

## 构建

安装项目固定的 Rust 工具链与对应平台依赖后运行：

```sh
cargo build --release --locked -p pebrel --bin pebrel --features gpui-shell
```

内部 Cargo 包名仍为 `nebula`，应用与命令名为 `pebrel`。GPUI 是正式产品界面，
旧渲染器仅在显式启用 `legacy-shell` 时使用。

## 联系方式

Discord：[discord.gg/VFn4rcxmhn](https://discord.gg/VFn4rcxmhn)

## 致谢

Pebrel 使用了第三方终端、界面和字体组件。组件来源、版权与许可证声明统一保留在
[THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES) 和 [licenses/](licenses/) 中。

<p>感谢 <a href="https://molchuan.com/"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="extra/logo/acknowledgement_1molchuan_dark.png">
  <img alt="1molchuan" src="extra/logo/acknowledgement_1molchuan_light.png" width="120">
</picture></a> 为 Pebrel 的开发提供额外支持。</p>

## 友情链接

- **[linux.do](https://linux.do)** - 新的理想型社区。

## ⭐ Star History

<a href="https://star-history.com/#Kuddev/pebrel&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Kuddev/pebrel&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=Kuddev/pebrel&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=Kuddev/pebrel&type=Date" />
  </picture>
</a>
