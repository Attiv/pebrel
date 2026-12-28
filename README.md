<p align="center">
  <img src="extra/logo/nebula.png" alt="Pebrel Titanium icon" width="148" height="148" />
</p>

<h1 align="center">Pebrel</h1>

<p align="center">
  <strong>A GPU-accelerated terminal, SSH workspace, and home for your AI CLI sessions.</strong>
</p>

<p align="center">
  Built with Rust and GPUI for Windows, macOS, and Linux.<br />
  Split terminals · SSH &amp; SFTP · Claude Code &amp; Codex workflows · Native document reader
</p>

<p align="center">
  <a href="https://trendshift.io/repositories/127463?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-127463" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/127463/daily?language=Rust" alt="Kuddev/pebrel | Trendshift" width="250" height="55" /></a>
</p>

<p align="center">
  <a href="https://pebrel.com"><img src="https://img.shields.io/badge/Website-pebrel.com-2f81f7?style=flat-square&logo=googlechrome&logoColor=white" alt="Website: pebrel.com" /></a>
  <img src="https://img.shields.io/github/stars/Kuddev/pebrel?style=flat-square&color=ffd33d&logo=github" alt="Stars" />
  <a href="https://atomgit.com/kettys/pebrel"><img src="https://atomgit.com/kettys/pebrel/star/badge.svg" alt="AtomGitStars" /></a>
  <a href="https://hub.xerj.org/contributors/Kuddev"><img src="https://hub.xerj.org/contributors/Kuddev/badge.svg" alt="XERJ Corpus Hub contributor" /></a>
  <img src="https://img.shields.io/github/forks/Kuddev/pebrel?style=flat-square&color=8957e5&logo=github" alt="Forks" />
  <img src="https://img.shields.io/github/last-commit/Kuddev/pebrel?style=flat-square&color=3fb950" alt="Last commit" />
  <a href="https://discord.gg/VFn4rcxmhn"><img src="https://img.shields.io/badge/Discord-join-5865F2?style=flat-square&logo=discord&logoColor=white" alt="Discord" /></a>
  <a href="https://linux.do"><img src="https://img.shields.io/badge/%E5%8F%8B%E9%93%BE-linux.do-ffb003?style=flat-square&logo=discourse&logoColor=white" alt="linux.do" /></a>
</p>

<p align="center">
  <strong>English</strong> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a>
</p>

---

<p align="center">
  <img src="docs/screenshots/nebula-top-tabs.png" alt="Terminal tabs in Pebrel" width="1040" />
</p>

<p align="center">
  <img src="docs/screenshots/nebula-claude-session.png" alt="Claude Code running in Pebrel" width="1040" />
</p>

<p align="center">
  <img src="docs/screenshots/split-ai-workflows.png" alt="OpenCode, Claude Code, and Codex in split panes" width="1040" />
</p>

## 💖 Sponsors

<table>
  <tr>
    <td align="center" width="240">
      <a href="https://cn.aiapi.bot/invite?code=MCYLZ5H6FR"><img src="extra/logo/sponsor_aiapi.png" alt="AIAPI" width="200" /></a><br />
      <a href="https://cn.aiapi.bot/invite?code=MCYLZ5H6FR"><strong>AIAPI</strong></a>
    </td>
    <td>
      <p><strong>Special thanks to AIAPI for sponsoring this project!</strong></p>
      <p>AIAPI is dedicated to building the most stable AI model relay on the web, providing a unified API for solo developers, tech teams, and enterprises. We deliver full-power, unthrottled Claude and GPT models—zero lobotomization, zero dilution, and 100% pure native performance. Backed by dynamic multi-route scheduling for high availability, complete transparency in latency and billing, and top-tier after-sales support that always has your back, AIAPI cuts API costs by 40%–98% compared to official rates.</p>
      <p><a href="https://cn.aiapi.bot/invite?code=MCYLZ5H6FR">Visit AIAPI</a></p>
    </td>
  </tr>
</table>

For business cooperation or sponsorship, contact: [fickleheartedkeys@163.com](mailto:fickleheartedkeys@163.com)

<p align="center">
  <strong>Pebrel WeChat Community</strong>
</p>

<p align="center">
  <a href="extra/community/wechat-group-2026-12-29.jpg"><img src="extra/community/wechat-group-2026-12-29.jpg" alt="QR code for the Pebrel WeChat group, valid before December 29, 2026" width="300" /></a>
</p>

<p align="center">
  Scan with WeChat to join. Valid before December 29, 2026. Click the image to view full size.
</p>

## One Workspace

Pebrel (formerly Nebula) brings local shells, remote hosts, files, and AI command-line
tools into a native desktop workspace. Arrange terminals in tabs and splits, follow
each agent's activity, and read its output without leaving the application.

### Terminals and Sessions

- Sidebar or top tabs, draggable split panes, and per-pane working directories.
- Swap a pane with a neighbor using `Ctrl+Alt+Shift+Arrow`. The session, scrollback and focus move together.
- Reorder custom command groups and the commands within each group. Pebrel remembers the order after restart.
- Optional tab titles keep the local directory or SSH host instead of the AI task
  name; hovering a tab still reveals the current task.
- Automatic command output views can be switched off. Matched output then keeps the
  terminal's own colors and layout, and views opened by hand still work.
- Recognized Hive and HBase prompts get a blue background without moving commands or the cursor. Four or more consecutive identical `WARN` or `INFO` records show a right-aligned count; click the count to expand or collapse all of them. Search and copy keep the original text.
- Saved workspace layouts and optional AI conversation restoration. On WSL and
  Linux, Codex session metadata can supply an ID when its hook has not reported one.
- Native Windows Codex identity refreshes share a background helper with startup
  cursor feedback disabled. Each refresh reads current metadata and remains bounded;
  a stalled helper is stopped before a later refresh creates its replacement.
- On Windows, optional background residency keeps running sessions alive when you
  close the window. Restoring a conversation after the process exits is a separate
  feature and requires a supported CLI and a usable session identity.
- Context-aware and history completions, configurable keybindings, and integrated shell prompts.
- On macOS, Command-arrow moves to the start or end of the shell input line. Full-screen
  applications keep their own arrow keys.
- Long Git clone progress phases and details stay on their own rows at large terminal
  font sizes.
- Click to move the cursor and drag to select input for deletion in supported
  Bash/Readline, Zsh/ZLE and PowerShell/PSReadLine prompts. Native shell editing and
  undo are preserved; unsupported keymaps and uncertain layouts keep terminal selection.
- Display directly transmitted RGB/RGBA and PNG images using the Kitty graphics protocol,
  alongside existing OSC 1337 images. Storage, transfers and decoded PNG payloads are
  bounded; file/shared-memory transport, Unicode placeholders and animation are not supported.
- Saved-command management supports checkbox selection and one confirmation for a
  batch, replacing repeated single-command deletion. Selection mode never runs a
  command; changing the search or folder clears the selection. **Select results**
  selects commands in the current filtered list, including rows below the viewport.
  **Manage → Delete all commands** clears custom commands and all current built-in
  recipes across platforms, regardless of the current search or folder; folders stay.
  Clearing built-ins also includes recipes moved to other folders. Empty built-in
  folders disappear, and **Manage → Restore built-in commands** restores deleted
  recipes to their default folder. Custom deletions are not undoable here. Deleting
  a custom folder requires confirmation and keeps its commands in Ungrouped.
  Batch changes reuse the existing locked, refreshed, atomic store transaction;
  the saved file format is unchanged and stale selections preserve unrelated edits.
- Remapping or disabling terminal shortcuts preserves text fields' native paste keys.
  Restoring defaults updates existing windows without restarting. Runtime overrides
  replace their previous rules, avoiding the stale disabled bindings from the append-only
  path; the saved configuration format is unchanged. See the
  [shortcut ownership decision](architecture/notes/pebrel_app/gpui_shell/workspace/2026-10-07-keyboard-override-sources.md).
- Local Windows PowerShell prompts can keep multiline clipboard paste in
  PSReadLine for review: Enter submits it, and one Undo removes the whole paste.
  This requires active shell integration and no user binding on its managed paste shortcut.
  PSReadLine normalizes CRLF and expands tabs to four spaces; other editors retain
  their negotiated paste or existing confirmation behavior. See the
  [clipboard paste contract](architecture/notes/pebrel_app/gpui_shell/terminal/view/2026-10-23-powershell-clipboard-paste.md).
- Start a program in a new tab of a resident window from the command line: `pebrel tab new`
  and the `ctl new-tab` control command accept a program with literal arguments, so a
  script does not have to type into a shell first.
- Niu (niubash's `niu.exe`) profiles imported from the terminal directory appear in the
  default shell picker and launch with `--login -i`.
- Commands typed with a leading space stay out of Pebrel's command history. History
  records can stay in memory (`command_history_persist=0`), and instances that save at
  the same time no longer lose each other's records.

### Intelligent Completion

With Inline completion, enable `inline_shell_tab` to let the shell cycle filenames with Tab and Shift+Tab. Right Arrow still accepts a history suggestion.

Get suggestions from your current Git repository, project scripts, SSH config,
and filesystem—even when you have never run the command before. On Windows,
Pebrel also completes registered WSL distributions. These candidates come from
Pebrel's own completion engine, without a shell completion plugin or an AI request.

Five commands in a real Windows/PowerShell terminal: Git branches, npm scripts,
SSH aliases, WSL distributions, and a quoted filename with `cat`. Typed one
character at a time with the built-in Powerline prompt.

<p align="center">
  <img src="docs/screenshots/intelligent-completion.gif" alt="First-use completion for Git, npm, SSH, WSL, and cat in Pebrel" width="960" />
</p>

Choose **Inline** (Tab accepts the suggestion), **List** (Tab accepts the selected
candidate), or **Hybrid** (→ accepts the inline suggestion; Tab opens the list)
in Settings.

After choosing a command AI provider and model in Settings, press **Cmd+Shift+A**
on macOS or **Ctrl+Shift+A** on Windows/Linux at an integrated local zsh, Bash 4+
or PowerShell prompt to search for a command in natural language. Your current
line becomes the query; Enter generates, Tab adopts without running, and Esc
returns to the original draft. Only the current input, OS and shell type are sent
to the selected provider; WSL and SSH are not yet supported.

Automatic AI suffix completion is separately opt-in and off by default. With local
completion enabled, a verified local prompt may suggest the rest of a nonempty command
after 500 ms idle when local sources have no useful candidate. AI suggestions are marked;
Tab/→ follow your completion mode, Escape dismisses, and execution still needs Enter.
Only the current input, OS and Shell type are sent; WSL and SSH are not supported.

With integrated local zsh history suggestions, keep the native gray text and see history
and AI candidates together in a separate list. Command AI settings independently choose
what Tab and → accept (defaults: AI and history). Click or use ↑/↓ to select a candidate;
manual selection takes priority for both keys. Adoption never executes the command.
Native history suggestions stay local and are not sent to the model; this mode may
request AI even when native history is available.

When Pebrel can query the pane's filesystem, file arguments to `nvim`, `code`, and
`cat` use its current directory; history only ranks the discovered candidates.
To choose among several files, select **Hybrid**: Tab opens the
list, subsequent Tab presses cycle candidates, and Enter inserts the selection
without running the command. Right arrow accepts the inline suggestion directly.

<details>
<summary>How history completion differs</summary>

History completion recalls a command you have already executed. Here, `echo dep`
recalls `echo deployment finished` after its first run. The five examples above
discover candidates from the current environment without matching prior commands.

<p align="center">
  <img src="docs/screenshots/history-completion.gif" alt="Recalling a previously executed command with history completion" width="960" />
</p>

</details>

### SSH and Files

- Search SSH hosts by name, address, group, tags or notes in the host library,
  launcher, command palette and Quick Jump. Space-separated keywords must all match;
  searches are case-insensitive. The launchers now use the same metadata as the host library.
- Saved hosts, SSH config aliases, proxy and jump-host options, private-key and
  keyboard-interactive authentication, and host-key verification.
- For trusted hosts, `ForwardAgent yes` lets the remote shell request signatures from your system SSH agent. It is off by default.
- Direct SSH connections honor `BindAddress` or `BindInterface` from your OpenSSH configuration.
- TCP `RemoteForward` rules come from OpenSSH configuration. A rejected or conflicting rule shows a warning and leaves the shell usable unless you set `ExitOnForwardFailure yes`.
- Split an SSH pane to open the same host in its known remote directory. Press `F2` to rename an SFTP file or folder.
- SFTP browsing, uploads and downloads, folder transfers, progress, and cancellation.
  Ctrl/Shift selection enables batch downloads; hover actions, remote copy/paste and
  dragging files out are available. Upload/download shortcuts require file-list focus.
- Preview remote UTF-8 documents while loading; after complete validation, edit and
  save files up to 8 MiB while preserving BOM and line endings. Invalid or oversized
  text stays read-only, and server-side changes block conflicting saves.
- Double-click remote PNG, JPEG, WebP, BMP or GIF files for image previews with
  progress, cancellation and retry; GIF previews use the first frame. Source images
  are limited to 64 MiB and decoded frames to 128 MiB.
- Local file browsing and Git actions alongside your terminals.
- Duplicated WSL and SSH tabs retain their known working directory.
- Open a serial port as a desktop terminal pane. Save an address such as
  `serial:COM3,115200,8N1` or `serial:/dev/ttyUSB0,9600,7E2` in the host library,
  then open the saved entry.
- Local OSC 8 file links keep working when their identifier is corrupted by a UTF-8
  `0x9C` collision, and retain their explicit identity across hard wraps.
- A dropped SSH connection can be reconnected with R, with an input method's committed
  `r`, or with the Reconnect button in the disconnect notice; the button works whichever
  keyboard source is active.
- Reconnecting an SSH pane returns to the directory its shell was in before the drop, as
  long as that directory still exists; this also works on servers whose shell does not
  report its directory.

<p align="center">
  <img src="docs/screenshots/ssh.gif" alt="Native SSH session" width="1040" />
</p>

### AI CLI Workflows

- Turn on **Show AI output rate (TPS)** in Appearance to see average output tokens per second in the tab or pane title for local Codex, Claude Code and OpenCode sessions. Enable the corresponding hook and restart the CLI after updating. The rate includes tool waits and is hidden without usage data. Off by default.
- Claude Code, Codex, and other recognized CLIs have their own icons and activity
  states. Supported hook events provide more precise progress and attention signals.
- Task names omit duplicate CLI spinner/progress decoration. Explicit running,
  permission/input and completion events retain their corresponding indicators;
  complete hook lifecycles are not replaced by silence or screen guesses.
- Supported persistent SSH sessions reconnect agent hooks and follow the active pane's
  task identity. This requires installed Python integration and positively identified
  POSIX clients; nested service sessions and non-POSIX hosts are not covered.
- Optional next-message suggestions use recent conversation context when input is
  empty in supported local Claude Code, Pi and OpenCode sessions launched or resumed
  through Pebrel. Suggestions are off by default and can use a separate provider/model
  without changing the agent's main model; their adapters are bundled.
- Notifications follow their source pane; clicking one returns you to that terminal.
- Command Code is recognized alongside the other agent CLIs, including resume and fork.
- DeepSeek Harness (`dsh`) is recognized alongside the other agent CLIs with its own
  logo, and resumes a saved session by ID. Completion hooks require a separately
  installed DSH plugin: enable `ai_hooks_dsh=1` and let it call `pebrel-hook dsh`
  with a Claude-style JSON payload.
- Agents can raise a notification themselves through `pane.notify`: the configured bell
  plays and the message reaches the notification center, for example when an SSH key
  needs a touch.
- Captured Claude Code and Codex answers open in a reader with Markdown, formulas,
  source text, and local image previews. Reader controls and notices follow the
  selected language; Copy source preserves the complete original answer. See
  [reader language behavior](docs/answer-reader-language.md).
- Clipboard images are saved as PNG files and their paths inserted into local,
  WSL, or SSH sessions. Each pane can retain up to 128 MiB. After the receiving command
  or agent turn finishes, Pebrel keeps its files for at least two more minutes. Closing
  a pane removes its local temporary images. Inline terminal images require CLI output using OSC 1337,
  Kitty protocol (direct RGB/RGBA or PNG), or Sixel (7-bit DCS); storage, transfers and
  decoded PNG payloads are bounded, and image attachment previews depend on the CLI itself.

<p align="center">
  <img src="docs/screenshots/ai-sidebar.png" alt="AI activity sidebar" width="300" />
</p>

### A Native, Configurable Interface

- GPU-accelerated GPUI interface, light and dark themes, backgrounds, and opacity controls.
- Capture a Pebrel window with `pebrel ctl shot` on Windows, macOS and Linux X11. Use `--before` for a side-by-side comparison or `--highlight` for a release entry; screenshots are not redacted. Set live tab colors with `pebrel tab color` or the Runtime API.
- Application icon palettes and eleven UI language choices with English fallback
  for untranslated text.
- Workspace dialogs, command feedback, Git/SVN controls and default notifications
  follow the selected language. Switching languages preserves command search text
  and selection. See [internationalization](docs/internationalization.md).
- Searchable settings, a command palette, and Luau configuration with validation and
  live reload. Legacy `.lua` filenames are accepted using Luau syntax/libraries,
  not full Lua 5.4 compatibility; existing TOML configuration remains supported.
- Rename saved command groups from the pencil button on the group row. Built-in and
  ungrouped entries cannot be renamed, and duplicate or invalid names are rejected
  without moving the commands already inside the group.
- Configure native font, tab/sidebar, opacity and pane defaults in `pebrel.luau`.
  Saved Settings values take priority, and script changes require a restart.
- Use GLSL (`.glsl`/`.frag`) or WGSL background/terminal effects with configured
  animation speed, frame rate and numeric parameters. Effects must be enabled;
  terminal shaders run in their listed order.
- Markdown document tabs and native mathematical typesetting without a WebView.
- Custom key bindings can send fixed text or an exact control sequence instead of a
  named action only.
- Notices raised while Pebrel is in the foreground also reach Notification Center on
  macOS, instead of only the in-app toast.
- Start a separate desktop process with `pebrel --new-instance`. It shares your
  settings and leaves the resident instance and the saved session untouched.
- Appearance settings collapse under one settings entry: the parent reopens its
  children, and each child shows only its own page. With a wallpaper set, the sidebar
  and content blur the same cached image, and Settings uses its own Mica texture.
- A configurable global shortcut shows or hides the window; record it in the key
  binding settings. Animations follow the system Reduce Motion preference on macOS
  and Linux, and background video pauses while its window loses focus on macOS.
- Settings scrollbars show a slim thumb only at the edge or while dragging, and an
  optional switch lets Settings follow the window opacity while text and controls
  stay visible.

<p align="center">
  <img src="docs/screenshots/native-math-rendering.png" alt="Native formula rendering" width="1040" />
</p>

<p align="center">
  <img src="docs/screenshots/themes.png" alt="Application themes" width="1040" />
</p>

## Download

Choose a package from the **[latest release](https://github.com/Attiv/pebrel/releases/latest)**. This fork ships Windows x64 and ARM64 packages and a macOS Preview for Apple Silicon.

| System | Architecture | Packages |
| --- | --- | --- |
| Windows 10 1809+ / 11 | x64 | Installer `.exe`, portable `.zip` |
| Windows 11 | ARM64 | Installer `.exe`, portable `.zip` |
| macOS Preview, deployment target 14+ | Apple Silicon / arm64 | `.dmg` |

Package names follow `Pebrel-v<version>-<system>-<architecture>`. Windows offers
stable installers ending in `-setup.exe` and portable ZIPs. The macOS Preview
has `-preview` before the extension. Historical releases before
1.7.0 also included a legacy-named Windows installer for automatic-update compatibility.

On Windows, run the installer or extract the ZIP and launch `pebrel.exe`, keeping
the bundled directories together. On macOS, open the DMG and drag Pebrel into Applications.
Ad-hoc-signed macOS builds may require **Open Anyway** in **System Settings >
Privacy & Security** on first launch. Native macOS CI uses macOS 26 runners; the
deployment target alone does not establish validation on every older OS version.

Pebrel 2.1 connects native tray actions, quick-terminal shortcuts, login startup,
and local AI-hook setup on Windows, macOS, and Linux. Linux tray integration uses
a status notifier, and Wayland shortcuts use the desktop portal. Windows and
macOS provide native update installation; Linux upgrades use its package manager
or a new package. See [installation details](INSTALL.md) for platform requirements
and upgrading an existing Nebula installation.

## Self-hosted relay

On your phone, save an SSH host with password or private-key authentication, then
select that host in relay setup. For key authentication, the credential field is
the private-key passphrase; leave it empty for an unencrypted key. It is not a
relay password. After installation, select the SSH host under desktop
**Settings → Phone connection → Relay**, then generate the phone pairing QR code.

See [offline relay installation](mobile/relay-native/INSTALL.md) for server
requirements, verification and management. The original v2.1.1 Release assets
did not include an offline relay kit. A source checkout containing that installer
can use `mobile/tools/package_manual_relay.py` to generate a two-architecture Linux
kit and SHA256 sidecar from a verified APK. The tool does not download executables
or publish or replace Release assets.
Older APKs also need Cargo dependency notices collected from their matching source;
the installation guide includes those commands.

## Configure

```sh
pebrel config init --language en-US
pebrel config check
```

The generated Luau configuration uses `require 'pebrel'` and
`pebrel.config_builder()`. Invalid reloads retain the last valid configuration.
See the [Luau configuration guide](docs/lua-configuration.md) for settings and examples.

In **Settings → Terminal → Alerts**, **Notification duration** selects **Use defaults**,
5, 10, 30, or 90 seconds, or **Until dismissed**. The default preserves existing
lifetimes: short toasts last 5 seconds, message banners 90 seconds, and update
notices remain until dismissed. The saved preference applies to all newly shown
or refreshed in-app cards, independently of the AI-toast visibility switch.
Only the latest three cards are retained; newer cards replace older ones without
performing their actions, including in persistent mode.
Hiding a card never approves or rejects a request or changes task state; requests
remain available in their terminals and updates in Settings. System notifications
are unchanged. The persisted key is `notification_duration`, with values `default`,
`5`, `10`, `30`, `90`, or `persistent`.
See the [notification duration menu](docs/screenshots/notification-duration.png).

## Build

With the pinned Rust toolchain and the platform dependencies installed:

```sh
cargo build --release --locked -p pebrel --bin pebrel --features gpui-shell
```

The internal Cargo package is still named `nebula`; the application and command
are `pebrel`. GPUI is the product interface. The older renderer is available only
through the explicit `legacy-shell` feature.

## Contact

Discord: [discord.gg/VFn4rcxmhn](https://discord.gg/VFn4rcxmhn)

## Acknowledgements

Pebrel includes third-party terminal, interface and font components. Their
provenance, copyright and license notices are preserved in
[THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES) and [licenses/](licenses/).

<p>Thanks to <a href="https://molchuan.com/"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="extra/logo/acknowledgement_1molchuan_dark.png">
  <img alt="1molchuan" src="extra/logo/acknowledgement_1molchuan_light.png" width="120">
</picture></a> for providing extra support for Pebrel's development.</p>

## Community

- **[linux.do](https://linux.do)** - A thriving developer community.

## ⭐ Star History

<a href="https://star-history.com/#Kuddev/pebrel&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Kuddev/pebrel&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=Kuddev/pebrel&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=Kuddev/pebrel&type=Date" />
  </picture>
</a>
