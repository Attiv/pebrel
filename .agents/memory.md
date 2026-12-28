# Release memory

## Verified release facts: 2026-10-02

- Release target: Attiv/pebrel. Upstream reference: Kuddev/pebrel.
- Branch: feat/codex-tool-emphasis-v2. Original fork HEAD: 2ab8ba7. Preservation checkpoint: b0283c6. Latest upstream source: 96a7c6b, including stable v2.1.1 at d574856.
- Upstream latest stable v2.1.1 was published at 2026-10-01T19:22:46Z, verified on 2026-10-02.
- The fork has no GitHub Releases. Its existing v2.0.0 tag points to 2122c627e097988b00ec2cc943ac35fa70940f7a and must not move.
- Current desktop version is 2.1.1; Android versionCode is 20 and versionName is 2.1.1-preview.
- The preservation merge is committed as b0283c6. The latest upstream merge is committed as 70ace198cb5d21a0c8dc4de513229b845332b7fc and verified on the fork feature branch. New fork v2.1.1 tag points to this exact commit; main and the existing v2.0.0 tag are unchanged. No product package or public Release has completed.
- Naming policy regression tests: 19 passed. Architecture and release regression tests: 94 passed. Cargo formatting check exited 0.
- Latest-source release helper suite ran 101 tests successfully with one skip at tmp/latest-release-preflight.DHiAC7/tests.log. Release-note, Changelog, architecture, platform-cfg, and Rust formatting gates passed; element.rs is 1990 lines.
- The earlier local locked offline GPUI check stopped before compilation because argon2 was not cached. An online locked native release build for 70ace19 is now fetching dependencies; log: tmp/gpui-release-2.1.1.cQQ56Z/build.log. Product compilation and native tests remain pending.
- Fork Actions are enabled and allow all actions. The active Pebrel stable release workflow is running as 36962610240 from the v2.1.1 tag at 70ace19. It builds all platforms and publishes only after aggregate validation passes; notification-bridge success is not build evidence.
- Upstream v2.0.0 package digests match its historical release notes; its historical contributor acknowledgments have not been independently verified. The v2.1.1 issue 420 and Kuddev authorship of merged PRs 426, 427, and 429 were verified. Fork notes use pending SHA256 values until fresh packages are built.

## Release procedure and approved output paths

- Read packaging/AGENTS.md, docs/release-notes/AGENTS.md and scripts/AGENTS.md before release work.
- The user explicitly approved target/, tmp/, tools/i18n-contract/target/ and standard Android build directories inside this repository. Preserve existing files.
- Build the GPUI product with its lockfile. Do not skip builds, reuse stale packages, weaken checks, or delete tests.
- Synchronize verified bilingual release notes and Changelog before building. Do not invent history or contributors.
- Stage explicit task paths and push normally. Do not overwrite existing tags.
- Verify actual packages, release title/body, branch/tag commits, asset names, empty labels, sizes and SHA256 before reporting completion.
- Compilation and state tests do not establish native installation or visual acceptance. The release entrypoint has been inspected; hosted execution and package verification remain pending.

## Verified recovery state: 2026-10-10

- Target remains Attiv/pebrel; current branch is develop. Release v2.2.1 run 37950883110 built and aggregated packages, but native tests failed on all five hosts and publication was skipped. The fork Releases API returned an empty list before recovery.
- Native validation repairs are committed as 5d35d2a7. Version metadata and bilingual notes for 2.2.2 are committed as 81ff32d3e19f57edc289db9570232dec7082c737 and pushed normally to develop.
- New annotated tag v2.2.2 is object d09ce8280eff607342fd2ebfc9d88cffb6e604b4 and peels to 81ff32d3. Existing v2.2.1 remains object 6f636612fe2d7555c70c6408a6b87809c138315c, peeling to d3a010b817c17119c58eaf09b7958e3f5d14953a. v2.0.0 remains 2122c627e097988b00ec2cc943ac35fa70940f7a.
- Local pinned Rust 1.97.1 native test build passed. Final focused tests: keyboard bindings 22, tab undo 7, window transfer/persistence 6, session persistence 15, parser/UI protocol recovery 1, and terminal badges 17 passed (one pre-existing ignored badge test). The new protocol regression was observed failing before the repair. Original Windows native CMD tests require hosted Windows validation.
- Python helper suite: 292 tests, 280 passed and 12 skipped; conformance helpers: 48 tests, 37 passed and 11 skipped. Final version/release helper group: 43 passed. Architecture ratchet against d3a010b8, platform-cfg budget, Rust formatting, locked/offline package metadata and diff checks passed. Local logs are in tmp/release-221-debug/.
- Avoid /opt/local/bin/cargo for this repository: it selects Rust 1.88. Use PATH="$HOME/.cargo/bin:$PATH" so rustup selects the pinned 1.97.1 toolchain.
- Stable release run 38028310952 is executing at the new tag. Public installation assets and final SHA256 verification remain pending; do not report publication complete based on local tests or an Actions artifact.
- GitHub maps source commit d3a010b8's author/committer to wlkhn123. New 2.2.2 acknowledgments use this verified login rather than inferring an account from the Git author display name.

## Verified recovery follow-up: 2026-10-10

- Run 38028310952 passed Linux, Windows x64/ARM64 and macOS Intel native jobs. macOS ARM failed the unsupported remote close test because real SSH completion woke GPUI outside its deterministic scheduler; aggregate status reporters consequently also failed. No publication was made.
- The test-only remote identity fixture now captures a scheduler-controlled local load before assigning genuine Remote identity; ownership and two undo assertions remain enabled, with added remote/non-local identity checks. Production remote loading is unchanged. The fresh 2.2.3 app binary passed all seven tab undo tests; 47 release helper tests, Rust formatting and architecture checks passed. Review found no blocking issues.
- Correction committed and pushed normally as ff66ad345b22110a63eb0a222e4c8e9dd5ecdd73. Existing tags preserved. Annotated v2.2.3 object b38d8e19318caa4a84be32fd8c6a79ce19e4313b peels to ff66ad34. Full release run 38030544295 is in progress; final public assets and SHA256 remain unverified.

## Verified public recovery release: 2026-10-10

- Stable run 38030544295 completed successfully: all five native hosts, all platform packaging, aggregate conformance and verified publication passed. Public Release: https://github.com/Attiv/pebrel/releases/tag/v2.2.3, title Pebrel 2.2.3, draft=false, prerelease=false. Earlier pending-publication observations above are now historical.
- Downloaded every public asset to tmp/verify-release-223.y4FObF. Eleven product assets plus SHA256SUMS are uploaded with empty labels. stable_release.py verified exact asset names, metadata sizes, every API SHA256 digest (including SHA256SUMS), title/tag/source identity and body; shasum -a 256 -c SHA256SUMS passed all eleven products. macOS Intel DMG is 44,028,352 bytes; ARM DMG is 41,527,489 bytes. Windows x64 installer is 34,949,384 bytes; ARM64 installer is 33,484,828 bytes.
- Release body and checked-in v2.2.3 notes/Changelog are synchronized with actual final hashes. Docs-only commit d25c601dcaceef78e0a9d2dd059cfe3e616a1b00 is on origin/develop; binary tag v2.2.3 remains unchanged at ff66ad345b22110a63eb0a222e4c8e9dd5ecdd73. Final release helper suite: 47 passed; worktree clean. Native installation/visual acceptance beyond CI package conformance was not claimed.

## Verified 2.2.4 release trigger: 2026-10-12

- User approved2.2.4 release on Attiv/pebrel. Feature commit76b247bce4f6d1ea4ef3e16da2caaf9ef5d758df and release preparation commitfc1d6da3ee3d4a6cf0e730bbe605b06cce9fd05f were pushed normally to develop. Preexisting root AGENTS/.gitattributes/Trellis initialization changes were not included.
- New annotated v2.2.4 tag objecta4b16f80cb8585b97cfcd10bc65041aa166590fd peels tofc1d6da3ee3d4a6cf0e730bbe605b06cce9fd05f. Existing v2.0.0 and v2.2.3 tags verified unchanged.
- Stable release run38213334657 is in_progress athttps://github.com/Attiv/pebrel/actions/runs/38213334657, event=push, exact source/ref verified. Full platform/native/aggregate checks and publication remain pending; this is verified trigger evidence, not public asset verification.
- Local release preparation:47 helper tests passed; independent i18n24 passed/1 existing ignored benchmark; pinned locked/offline host product check, format, architecture and platform-cfg passed. Final main preflight35 focused helper tests and the same host checks passed. Full cross-platform offline metadata resolution remains unverified due uncached non-host dependencies.
- Release2.2.4 notes/Changelog are synchronized with pending final hashes; public title/body/assets/labels/sizes/SHA256 must be verified after hosted completion, and final docs hashes committed without moving the binary tag.

## Verified 2.2.5 recovery release trigger: 2026-10-12

- v2.2.4 stable run 38213334657 failed only `native-tests / Native tests (ubuntu-24.04)`: two
  cursor trajectory cases. The four other native hosts passed the same cases, every platform
  package built, and the verified-publication job was skipped by its dependency gate. The fork's
  Releases API returned only v2.2.3, so v2.2.4 never published an installable Release.
- Cause: `open()` installs `Settings::load()` from the real settings path and `visual_cursor`
  gates on `Settings::animations`. The settings switch fixture persists `animations=0` into that
  file for the lifetime of its byte guard, and `.config/nextest.toml` only serializes the fixture
  group against itself. The trajectory cases pinned `cursor_motion` but not `animations`.
- Reproduced deterministically with `PEBREL_CONFIG_DIR` at a directory holding `animations=0`:
  6 trajectory cases plus `details_panel::tests::switching_to_instant_removes_closed_panel_geometry`
  failed with the same panic locations as CI; the same command with `animations=1` passed.
  After the repair the whole `--workspace` suite passed under the hostile input.
- Repair committed as cf88cad7fa60deea589ae07459d43636858327af (shared `smooth_motion` helper, details panel pin, and
  architecture/notes/nebula_app/gpui_shell/settings_fixture/2026-10-12-trajectory-motion-declares-its-own-animation-gate.md).
  Release preparation committed as a20d3cf5e9cb8818980964966f4dc977750c4eb0. Both pushed normally to develop.
- v2.2.4 was not moved, per
  architecture/notes/packaging/2026-10-10-source-only-tag-recovery.md ("Moving the old tag to the
  repair commit ... breaks reproducibility"). v2.2.1/2.2.2/2.2.3/2.2.4 tag objects verified
  unchanged; v2.0.0 remains 2122c627e097988b00ec2cc943ac35fa70940f7a.
- New annotated v2.2.5 tag object bf5831b1641d70d10c249d6679efa8ce155be77b peels to a20d3cf5e9cb8818980964966f4dc977750c4eb0.
  Stable release run 38240318155 is in_progress at
  https://github.com/Attiv/pebrel/actions/runs/38240318155, event=push, exact source/ref verified.
- Local preflight passed: validate_version/validate_notes/validate_changelog for 2.2.5,
  `cargo metadata --locked` for the workspace and tools/i18n-contract, all seven workspace crates
  reported 2.2.5, rustfmt, architecture and platform-cfg gates. Three `test_android_release`
  cases error only under the local agent sandbox's Python mkdir broker, not on a plain host.
- Run 38240318155 attempt 1 failed on ONE job only: `native-tests / Native tests (macos-26-intel)`.
  Every validation step in it passed (`Test complete workspace and native harness`,
  `Check macOS release workspace`, release `cargo check`); only the final step
  `Upload native compilation timings` failed with
  `Failed to CreateArtifact: Failed to make request after 5 attempts: Request timeout:
  /twirp/github.actions.results.api.v1.ArtifactService/CreateArtifact` — a transient GitHub
  artifact-service outage, not a code or test defect. All five native matrices (including
  ubuntu-24.04, whose log reads `2847 tests run: 2847 passed, 28 skipped`), all five platform
  packages, all three Android jobs and `Verify stable assets and upload complete set` passed.
  The `native-checks` report jobs and `publish` were skipped as downstream consequences.
- Recovery: `gh run rerun 38240318155 --failed`. Attempt 2 reused the 16 successful jobs without
  re-uploading artifacts (so no `upload-artifact@v4` name collision) and re-ran only
  macos-26-intel. GitHub materialises downstream jobs lazily once `needs` resolve, so the
  `native-checks` report jobs and `publish` only appeared after that job turned green.
- Attempt 2 succeeded end to end: `Publish verified GitHub Release` passed in 27s including
  `Create public stable Release`. Run `conclusion=success`, `run_attempt=2`,
  `head_sha=a20d3cf5e9cb8818980964966f4dc977750c4eb0`.
- Published: `Pebrel 2.2.5`, Latest, not draft, not prerelease,
  `publishedAt 2026-10-12T12:37:25Z`, https://github.com/Attiv/pebrel/releases/tag/v2.2.5 —
  12 assets (11 binaries plus `SHA256SUMS`), every label empty and every state `uploaded`.
- Independent post-publication verification PASSED (packaging/AGENTS.md item on title, tag, body,
  real asset names, empty labels, sizes, SHA256, branch and tag targets): title `Pebrel 2.2.5`,
  tag `v2.2.5`, draft/prerelease false, tag object bf5831b1641d70d10c249d6679efa8ce155be77b peels
  to a20d3cf5e9cb8818980964966f4dc977750c4eb0, asset set exactly
  `expected_asset_names("2.2.5")` plus `SHA256SUMS`, every asset's server digest equals its
  locally recomputed SHA256, `SHA256SUMS` lists exactly the 11 binaries and all match, the Release
  body's SHA256 block lists exactly the 11 binaries and all match, no unresolved
  `PENDING FINAL BUILD` or `STABLE_SHA256` placeholder remains, and the remote body is byte-equal
  to `release-dist/RELEASE_NOTES.md` with `## English`, `## 中文` and `## Contributors` present.
- Correction to an earlier recorded plan: the real SHA256 digests must NOT be back-filled into
  `docs/release-notes/v2.2.5.md` or `CHANGELOG.md`. `PENDING FINAL BUILD` is a supported
  placeholder (`stable_release.py` line 23 `PENDING_SHA256`, accepted by `validate_notes`), and
  `render_notes()` substitutes the real digests into `release-dist/RELEASE_NOTES.md`, which
  `release.yml` passes to `gh release create --notes-file`. The published body therefore carries
  real hashes while the repository file keeps the placeholder — the intended shape, and the state
  of the already-published v2.2.2 and v2.2.3 notes. Back-filling risks a hard failure on the next
  release because the no-placeholder branch of `render_notes()` requires each
  `f"{digest}  {name}"` line to appear verbatim.
- No tag was moved: v2.0.0 2122c627e097988b00ec2cc943ac35fa70940f7a, v2.1.1 70ace198cb5d21a0c8dc4de513229b845332b7fc,
  v2.2.1 6f636612fe2d7555c70c6408a6b87809c138315c, v2.2.2 d09ce8280eff607342fd2ebfc9d88cffb6e604b4,
  v2.2.3 b38d8e19318caa4a84be32fd8c6a79ce19e4313b, v2.2.4 a4b16f80cb8585b97cfcd10bc65041aa166590fd
  (still peeling to fc1d6da3ee3d4a6cf0e730bbe605b06cce9fd05f). develop matches origin/develop at a20d3cf5.
- Do NOT add `continue-on-error` to the `Upload native compilation timings` step in
  `.github/workflows/linux-lua.yml` as a "telemetry should not gate the release" fix. `if: always()`
  there means "run even when earlier steps failed" (to keep cargo-timing diagnostics on failure),
  not "non-blocking", so the current gating behaviour is the reviewed design. Three contracts
  forbid the change: `scripts/tests/test_stable_release.py` line 116 asserts the absence of
  `continue-on-error` across the whole of `linux-lua.yml` (and line 137 proves the assertion via a
  negative mutation), `scripts/AGENTS.md` states failures must not be removed via
  `continue-on-error` and that a wrong rule requires a narrow-scope policy revision plus
  regression, and `architecture/notes/packaging/2026-10-07-tag-native-publication-gate.md` records
  "disable the call or ignore errors" as rejected. Making it non-gating is a deliberate policy
  revision with an updated regression test, not a one-line edit.
- `release.yml` triggers only on `tags: ["v*.*.*"]` or `workflow_dispatch`, so pushing to develop
  cannot start a release.

## Verified 2.2.6 upstream-merge release trigger: 2026-10-16

- Merged upstream 2.2.1 (2bd95f36fec895e4e7a6bbf0928e3a51a97819cc) into develop per user
  approval. Merge commit f5671afd4a94f03c290e6f91d982e59ac53320ea (parents
  cd81574c01e7b4f38de67b30d848ba244ad770b0 + 2bd95f36..., message
  "Merge latest upstream 2.2.1 preserving fork modifications") pushed normally to develop
  (cd81574c..f5671afd, fast-forward). Preexisting root AGENTS/.gitattributes/Trellis
  initialization changes and the local README macOS-Intel section were not included.
- Conflict resolutions preserved the fork: Cargo versions stay 2.2.6 (nebula.rc 2,2,6,0,
  versionCode 28); i18n keeps the fork's `animations` object and `quick_terminal_unavailable`;
  command-group deletion keeps the fork's composite built-in guard with upstream's id-based
  Button (`delete-command-group-{id}`); ssh_dialog uses the fork's `PortForward` type;
  `ssh_session.rs` split a 90-line `probe.rs` module (ssh_config_probe_target/args and
  parse_host_port*) to stay under the 2000-line cap with the same pub(crate) contract;
  `keymap.rs` mac line-edit check moved from `cfg!(target_os = "macos")` to runtime
  `crate::platform::Platform::current()` so the platform-cfg gate lands at exactly 460/460.
  `scripts/platform_cfg_budget.txt` was not raised (upstream already carries 460).
- Local preflight: `cargo test --config .github/ci-profile.toml --profile ci --locked --workspace
  --features nebula/gpui-test-support` 3014 passed / 0 failed / 33 ignored; i18n-contract 24/0;
  release.yml unittest set 108 passed; linux-lua lint unittest set 50 passed; architecture
  governance 44 passed; `check_architecture.py` exit 0; `check_platform_cfg.py` 460 (budget 460);
  prohibited-names range --base cd81574c --head f5671afd exit 0; rustfmt clean;
  validate_version/validate_notes/validate_changelog for 2.2.6 and `cargo metadata --locked`
  (workspace and tools/i18n-contract) pass.
- New annotated v2.2.6 tag object fba9915cda9cc869dae6708c084e443526166431 peels to f5671afd.
  Stable release run 38872510714 completed success on attempt 1 at
  https://github.com/Attiv/pebrel/actions/runs/38872510714, event=push, headBranch=v2.2.6,
  headSha=f5671afd; every job green including `Validate stable release inputs`, `native-tests / lint`,
  all five package jobs, all five native matrices, Android and
  `Publish verified GitHub Release` (`Create public stable Release`).
- Published and independently verified: `Pebrel 2.2.6`, Latest, not draft, not prerelease,
  publishedAt 2026-10-16T09:02:02Z, https://github.com/Attiv/pebrel/releases/tag/v2.2.6, target
  f5671afd4a94f03c290e6f91d982e59ac53320ea. 12 assets (11 binaries plus `SHA256SUMS`), every label
  empty and every state uploaded. Downloaded all assets to `tmp/verify-release-226/` (375 MB);
  `shasum -a 256 -c SHA256SUMS` passed all eleven; locally regenerated checksums are byte-identical
  to the published `SHA256SUMS`; `stable_release.py verify_release` against live API metadata
  matched title/tag/state/tag commit/body and every asset name, label, size and SHA256; the
  remote body is byte-equal to the locally rendered `RELEASE_NOTES.md`; no `PENDING FINAL BUILD`
  or `STABLE_SHA256` remains and `## English`/`## 中文`/`## Contributors` are present.
- No tag was moved: v2.0.0 2122c627, v2.1.1 70ace198, v2.2.1 6f636612, v2.2.2 d09ce828,
  v2.2.3 b38d8e19, v2.2.4 a4b16f80, v2.2.5 bf5831b1 all verified unchanged on origin.
  (v2.2.0 exists only in the local/upstream tag list, not on the fork remote — preexisting state.)
- Corrected policy reminder (matches the 2.2.5 correction above): do NOT back-fill real digests
  into `docs/release-notes/v2.2.6.md` or `CHANGELOG.md`. `PENDING FINAL BUILD` is the supported
  placeholder; `render_notes()` substitutes real digests into `release-dist/RELEASE_NOTES.md` at
  publish time, so the published body carries real hashes while the repository keeps the
  placeholder. Back-filling risks a hard failure on the next release because the no-placeholder
  branch of `render_notes()` requires each `f"{digest}  {name}"` line to appear verbatim.
- Trial worktree `.../T/opencode/sync-merge-test` was force-removed and the stale
  `/private/tmp/pebrel-ssh-forward-package` registration pruned; only the main worktree remains.

## Verified upstream-2.2.2 sync merge: 2026-10-18

- Sync only, no release was prepared or triggered. Upstream reference: `f0441e6dd2041d4763e2a9ad6d079bb61715efa6`
  (Merge PR #667 from `release/2.2.2-20261016`); upstream tag `v2.2.2` is `9db57b6e794ebed88431e9e4aaef519b58986a0e`
  and its release branch carried one extra docs commit `df7e7ed6` (checksums) not on `main`.
- Merge commit `423262524fd83e5d0e6f163e768e9c5852d752fe` (parents `f5671afd` + `f0441e6d`, message
  "Merge latest upstream 2.2.2 preserving fork modifications") pushed normally to `develop`
  (`f5671afd..42326252`, fast-forward). `develop` == `origin/develop` == `42326252`. No tag was
  created or moved; v2.0.0–v2.2.6 unchanged.
- Preexisting uncommitted root `.gitattributes`/`AGENTS.md` Trellis block and the local README
  macOS-Intel sections were stashed at the start and restored after the merge; they remain
  uncommitted and are not part of the merge commit.
- 18 conflicted files resolved preserving the fork:
  - Version files keep fork `2.2.6` (`Cargo.toml` consumers, `Cargo.lock`, `tools/i18n-contract/Cargo.lock`,
    `nebula_app/windows/nebula.rc`). Verified upstream's 2.2.1→2.2.2 delta to those files was
    version strings only.
  - `display/keymap.rs`: kept upstream's `ShortcutPolicy` refactor and ported the fork's
    ReopenClosedTab macOS alias display into `ShortcutPolicy::effective_combo` after the
    `shadowed` closure, using `self.same_binding_key` (placement inside the fn body matters:
    a first attempt after the closing brace failed `cargo check` with "expected item after attributes").
  - `workspace/keyboard_bindings/tests.rs`: kept both fork tests (`command_z_reopens…`,
    `clearing_custom_reopen…`) and upstream's `control_character_dispatch_reaches_the_terminal_receiver`.
  - `workspace/top_tabs.rs` / `workspace/sidebar.rs`: fork motion gating (`tab_reveal_instant` +
    `last_input_was_keyboard` → `instant_motion`) combined with upstream typography
    (`chrome_family = theme.font_family`, `metadata_family = theme.mono_font_family`).
  - `settings_pane.rs`: fork `section_fade` opacity line kept with upstream's typography comment.
  - `widgets/segmented.rs`: combined condition — instant when dimensions equal/reduced (upstream)
    or `!pointer_motion_enabled` (fork).
  - `CHANGELOG.md`: kept fork `## 2.2.6` section; inserted upstream's `## 2.2.2 - 2026-10-16`
    section verbatim before `## 2.2.5`; dropped upstream's `## 2.2.1` header because its body is
    the shared text already folded into the fork 2.2.6 section (fork 2.2.0 section verified
    byte-identical to upstream's, so upstream release sections are carried verbatim by convention).
  - `docs/release-notes/v2.2.2.md` (add/add): kept the fork's own 2.2.2 recovery notes; upstream's
    2.2.2 note content is recorded in the CHANGELOG section above.
- No files were deleted by the merge relative to develop; additions are exactly upstream's new
  files (Geist font, answer-reader notes/tests, typography.rs, sticky.rs, avatars.rs, notes, licenses).
  i18n JSON: no key lost from either side (en/zh merged 1489 leaves; 39 upstream additions).
- Local preflight: workspace suite 3039 passed / 0 failed / 34 ignored across 31 binaries
  (`tmp/verify-sync-upstream-222/workspace-tests.log`); i18n-contract 24 passed / 1 ignored;
  release.yml unittest set 112 OK (1 skipped); linux-lua lint set 95 OK (1 skipped);
  `check_architecture.py` exit 0 both default and `--base f5671afd`; platform cfg 460/460;
  prohibited names `range --base f5671afd --head 42326252` exit 0; rustfmt clean;
  `cargo metadata --locked` OK (workspace and tools/i18n-contract);
  validate_version/validate_notes/validate_changelog for 2.2.6 OK; shared-settings rustc contract
  102 passed; line-budget adapter 2 passed; `bash -n` + `py_compile` OK.
- Not verified locally: Windows/Linux/Android native builds and hosted CI. `expected_asset_names`
  keeps Android APK + relay-manual for the next fork version (only `2.2.2` is desktop-scoped), so a
  future 2.2.7 release still publishes the Android set.

## Verified local Intel 2.2.6 build: 2026-10-18

- Local-only packaging, no release triggered: `scripts/package-macos-intel.sh --channel stable` on
  the Intel host at HEAD `42326252` built `nebula v2.2.6` natively (`x86_64`) and produced
  `dist/Pebrel-v2.2.6-macos-x64.dmg` (44,599,783 bytes; SHA256
  `69913cdab2e75aa4ba41965b11fbff38a8cb6b05bd4a12cb6c273500212f230f`). Log:
  `tmp/package-intel-2.2.6/build.log`.
- DMG checked after packaging: hdiutil checksum VALID; CFBundleIdentifier `io.github.kuddev.pebrel`
  (matches the installed stable `/Applications/Pebrel.app`), CFBundleShortVersionString `2.2.6`,
  CFBundleVersion 1614 (commit count at `42326252`); `pebrel` and `pebrel-hook` are both `x86_64`;
  `codesign --verify --deep --strict` passes (ad-hoc signature, no notarization — intended for
  manual replacement, not public distribution).
- The stable channel was chosen on purpose so the replacement keeps the same bundle id and the
  installed app's settings. The merge bumps the zed/GPUI revision, so this build required a large
  dependency recompile (~7 min on this host).
- Not verified: anything arm64, Gatekeeper behavior for a quarantined copy of the DMG (the local
  build carries no quarantine bit).

## Verified 2.4.0 Windows/macOS synchronization and release trigger: 2026-11-04

- Target remains Attiv/pebrel, integration branch develop. Latest own source before integration was 670254f5446a913f14f75d3ce35ef978f764f465; original user-owned untracked tools/Trellis files were not staged or discarded.
- Upstream main advanced during the session to 937b7ae660af5426c7a88898c53ac470653a27f7 (documentation/acknowledgement only, still package 2.3.2). Latest public upstream release remained 2.4.0 at 40ec26b5; its released-code branch head was dfefe7f417158029076a067323c37821cd4aec34.
- Normal merge bd049596 integrates upstream 2.4.0 plus retained fork behavior, version metadata and Windows/macOS release scope. A second normal merge includes the newly advanced upstream main. Final develop/origin/develop are exactly 7c27f49ae9bdb1e9da5dea8203201c69da9e5a5e; all three original/latest source refs were verified ancestors. Main was not changed and no shared history was rewritten.
- Desktop metadata is 2.4.0. Current-release manifest contains exactly Windows x64/ARM64 ZIPs/installers and macOS ARM64/x64 Preview DMGs, plus SHA256SUMS at publication. Historical/other manifests and ordinary full native CI retain their prior contracts.
- Local final isolated ARM native workspace: 3520 passed, zero failed, 42 existing ignored, one explicitly filtered local keychain interaction test that blocked on OS authorization. That test was not deleted/changed and hosted CI still runs its full suites. Python helpers 350 OK/34 platform skips, conformance helpers 48 OK/11 skips, independent i18n 24 passed/1 existing ignored. Production GPUI feature check, architecture/base ratchet, platform-cfg459/459, formatting, naming range/staged and document contracts passed.
- Actual integration repairs retained ForwardWarning/probe exports, motion/init, input leases, undo, geometry and fork catalogues; split complete settings line persistence into a private module without changing root API; restored Luau pre-yield/sticky permission rejection; synchronized stale fixtures/completion descriptions. The last Git negative fixture needed its own empty repository because approved tmp roots are inside the checkout, where Git otherwise legitimately discovers parent-repository branches.
- Standard release.yml was manually dispatched with version=2.4.0, publish=true, macos_signing=adhoc on develop. Run 41756104642, event workflow_dispatch, exact headSha 7c27f49a, is in_progress. Source and lint prepare passed; four native hosts and four Windows/macOS packaging jobs are running, Linux/Android product jobs are skipped. Publisher creates the new immutable tag only after same-source native/conformance/package gates succeed; no pre-tag or upstream one-off waiver was used.
- Every 54 preexisting remote tag/ref/peeled-target entries was verified unchanged. Public 2.4.0 assets/body/hashes have NOT yet been verified; do not call publication complete from trigger evidence. Checked-in pending hashes remain supported and must not be back-filled with upstream binaries or moved tags.
- No application was installed/replaced. Existing automatic-update API/download ownership still points to upstream, outside this scope; use the fork Release download entry to avoid replacing customized binaries. The current host is ARM64 with pinned Rust1.97.1; Python3.14 was used for helpers because default Xcode Python3.9 lacks tomllib. Official Metal Toolchain27B47 was installed for native compilation.

## Verified 2.4.0 native-fixture repair and fresh release trigger: 2026-11-04

- The previous standard release run 41756104642 completed failure: only Windows x64 native tests failed (3689/3690 passed); the failed ConPTY keyboard fixture called blocking write_all on the existing Pending-to-zero adapter. Other three native hosts and all packages/asset aggregation passed; downstream policy reports propagated the x64 failure. Publication was skipped and no v2.4.0 tag/Release was created. This is not proof that every historical release failure had the same cause.
- Real locked piper 0.2.4 reproduced exact WriteZero on an open/nonfull/empty pipe. The old hosted output lacks closure/child context, so its particular zero is not conclusively attributed to fairness. Narrow repair preserves production writer semantics and all four input assertions, adds read-only closure evidence and finite suffix-only progress with existing 10-second bounds, real-error/child-exit/error-receipt rejection and stdout draining.
- Ordinary repair commit 717c79e26ab7ef9499817b2d12b30df63021fc80 contains only two existing Rust files, a private progress module, mirrored causal note and tracked release-validation code-spec. It was pushed normally to develop; develop/origin/develop match. Original user-owned untracked tools/Trellis files were not staged, deleted or installed. Main and all 54 existing remote tag/ref/peeled entries were verified unchanged before dispatch.
- Independent reviewer and root each verified actual-source seams, compiled with pinned Rust1.97.1/locked piper and passed 9/9 portable checks (including 1000 exact deliveries). Root also reran the original one-byte red probe, 86 release helpers, workspace formatting, architecture/base ratchet and platform459/459. Portable checks are not Windows hardware acceptance; actual ConPTY assertions remain in both native suites.
- Fresh standard release.yml dispatch 41766154068 uses develop/717c79e2, workflow_dispatch, version2.4.0/publish=true/macos_signing=adhoc. Observed four Windows/macOS packages and complete asset aggregation succeeded; full native suites are still running. Linux/Android product jobs are skipped. Public metadata/assets/hashes remain unverified; task remains active. No old tag was moved or stale artifact reused.

- Fresh-run attempt1 later completed failure on macOS Intel only. Check annotation (126365128132) explicitly says "The hosted runner lost communication with the server"; it does not identify whether resource starvation or network/runner infrastructure caused the loss. No Rust compiler diagnostic establishes a product defect. Failed log is incomplete after runner loss, so do not treat its lack of later messages as proof of a complete Intel release check. Other hosts/packages remain success. Actual logs prove repaired keyboard + adapter tests PASS on both Windows hosts: x64 3696/3696, ARM64 3694/3694; macOS ARM64 3520/3520.
- Recovery was gh run rerun 41766154068 --failed, with unchanged develop/source 717c79e2. Attempt2 is verified in_progress and reruns only macOS Intel plus downstream policy/publication. No source, tags, published binaries, successful artifact names or gates were changed. Publication/asset verification is still pending.

## Verified final 2.4.0 Windows/macOS publication: 2026-11-04

- Release run 41766154068 attempt2 completed success, event workflow_dispatch, develop/source 717c79e26ab7ef9499817b2d12b30df63021fc80. Failed-only recovery changed no source or gates; the rerun Intel native suite reports 3520/3520 passed (42 existing skipped), and its release workspace check succeeded. Windows x64 3696/3696, ARM64 3694/3694 and macOS ARM64 3520/3520 remain verified on the same source. The exact four-scenario keyboard test and real-piper regression PASS on both Windows hosts. All four packages, aggregate, downstream policy reports and public publisher succeeded. Linux/Android product jobs are skipped as requested.
- Public Latest is Pebrel 2.4.0, v2.4.0, not draft/prerelease, publishedAt2026-11-04T05:47:07Z (13:47:07 Asia/Shanghai). Independently downloaded all seven assets under approved tmp/release240-smnfa07_/verify-release-240. Actual product set is exactly Windows x64/ARM64 ZIP+installer, macOS x64/ARM64 Preview DMG, plus SHA256SUMS. Title/tag/source/body, exact names, empty labels, uploaded states, byte sizes, server SHA256 and downloaded SHA256SUMS all passed standard verify_release plus independent exact checksum/body/ref/ancestry checks. No public pending hash remains.
- Public v2.4.0 tag and develop/origin/develop point to 717c79e2. Main is unchanged at360613aa; all54 old remote tag/ref/peeled-target entries are unchanged. Latest upstream main937b7ae6 and release branchdfefe7f4 were rechecked after publication; latest upstream public release remains2.4.0/40ec26b5. All three original fork/latest upstream references are ancestors of final source.
- Keep supported pending hashes in checked-in notes/Changelog; the standard renderer supplies public hashes. Do not move this published tag or swap in stale/upstream binaries. Verification evidence: release240-public-verification.json and release240-public-metadata.json, final run/source/scope JSON, Windows first-attempt summaries and Intel second-attempt logs in approved tmp.
- No installed application or user data was replaced. Mac packages remain ad-hoc signed Preview, not notarized; local install/Gatekeeper/interactive GUI acceptance was not done. Automatic update API/download ownership still targets upstream and remains outside scope; use the fork Release for customized binaries. Original untracked tools/Trellis scaffolding remains uncommitted, and finish bookkeeping must use --no-commit.


## Verified 2.5.1 coexistence CI trigger: 2026-11-08

- User approved simultaneous native zsh-history/AI suggestions with per-key defaults/manual choice, then explicitly requested CI2.5.1. Live prior Latest was2.5.0 at c22580b104fa0a9ea064755eeda6b8e0e811ec09; this observation is not a fresh full verification of its public assets.
- Feature b6af1f2093789e0242ede38f7d8a700cd6b99708 and release-preparation0f1a20693f181ec37cc423b8412e3163ff02b630 were normally pushed to develop. Only31+16 explicit owned paths were committed; pre-existing local scaffold/tools untouched. Main and all56 old remote tag/ref entries were verified unchanged after push; no pre-tag or moved published tag.
- Final2.5.1 independent focused check74passed/1ignored plus production GPUI/fmt/architecture/diff passed. Implementation native GPUI+zsh5.9+pinned zsh-autosuggestions3-scenario result Ok proves coexistence/no-submit/exact1POST, but is not claimed as a native retest of the checker's subsequent draft-vs-decoration helper fix. Independent widget-return/undo, other platforms/plugins and full visual/OS-IME matrices remain unrun.
- Standard release.yml workflow_dispatch run42451419751: https://github.com/Attiv/pebrel/actions/runs/42451419751, develop/source0f1a20693f181ec37cc423b8412e3163ff02b630, version2.5.1/publish=true/macos_signing=adhoc, verified queued at trigger. Scope retains exactly six Windows/macOS products plus publicationSHA256SUMS; Linux/Android/relay products excluded only for this explicit version.
- This is trigger evidence only. Hosted native/package/conformance/publication outcomes and public title/tag/body/assets/labels/sizes/hashes are pending. Keep checked-in PENDING FINAL BUILD hashes; do not move published tags, reuse old binaries or weaken gates. Evidence under tmp/ai-command-assistance-validation/{coexistence,release251}/.

## Verified 2.6.5 upstream-sync release: 2026-12-03

- develop was merged with upstream/main bbba1e1c (144 commits after the previous merge point d41783f2) while keeping the fork features: AI completion off by default, tab titles that keep the local directory or SSH host, the element module split (codex emphasis, label badges, completion layout), persistence-backed keybind storage and login-shell agent discovery. Twelve files conflicted; settings keep the fork persistence module, terminal keeps the shell input-mode lease plus upstream's scrollback restore, and element adopts upstream cell_text.
- Version metadata was aligned with upstream 2.6.5: seven Cargo.toml packages, Cargo.lock workspace entries, nebula.rc numeric and string fields, Android versionCode 44 / 2.6.5-preview, and the (2, 6, 5) asset scope that still ships only Windows x64/ARM64 plus the Apple Silicon Preview DMG.
- First dispatch 47021283351 failed on compile errors: the new activity-evidence input lease argument and the AgentSession codex_profile/launch_options fields. After the compile fix, dispatch 470212846... (47027832331) passed Windows x64/ARM64 native suites but its macOS jobs queued 15 minutes with no runner assigned and were cancelled; gh run rerun --failed on the same source recovered them.
- Final run 47027832331 attempt 2 completed success from develop/source 8dabee08e93b797c2d15aaebe275ebdde3500015. Public Latest is Pebrel 2.6.5, tag v2.6.5 not draft/prerelease, publishedAt 2026-12-03T04:43:50Z. Assets are exactly the macOS arm64 Preview DMG, Windows x64 ZIP+installer, Windows ARM64 ZIP+installer and SHA256SUMS; the renderer replaced every PENDING FINAL BUILD hash. The local upstream v2.6.5 tag object was deleted and refetched so the tag points at the fork source.
- No local Rust build, package or target directory was produced; verification used formatting, architecture/platform gates and the 135 release helper tests only.

## Verified 2.6.6 upstream-sync release: 2026-12-03

- develop merged upstream/main ec50a8af0 (11 upstream commits after bbba1e1c) with only two conflicts, both additive settings-pane fields: the fork section fade stays beside upstream's nav/content scroll handles and drag state. Fork behavior is otherwise untouched.
- Version metadata moved to 2.6.6 across seven Cargo packages, Cargo.lock, nebula.rc, Android versionCode 45 / 2.6.6-preview, and the asset scope tuple now includes (2, 6, 6) with the same Windows x64/ARM64 plus Apple Silicon range.
- Release run 47046836044 completed success on the first attempt from develop/source 46e43eaa6a53d94b45b6dfecbf128e49fc9853f8: macOS and both Windows packages, all three native suites, asset verification and publication all passed. Public Latest is Pebrel 2.6.6, tag v2.6.6, publishedAt 2026-12-03T06:47:33Z, with the five expected assets plus SHA256SUMS and rendered hashes.
- The local upstream v2.6.6 tag object (pointing at the old-named release branch) was deleted and refetched so the tag resolves to the fork source. No local build, package or target directory was produced.

## Verified 2.6.82 upstream-sync release: 2026-12-15

- develop merged upstream/main da7284f6 (upstream 2.6.81, 207 commits after 1acc28ea) while keeping the two SSH reconnect fixes (IME-owned R still reconnects; a reconnected pane returns to the directory its shell was in) and the Attiv download entry. Thirty-one conflicts; the notable ones are ssh_session (ClientHandler keeps remote_forward_routes beside upstream's disconnect_reason, OpenedTransport gets four fields, authentication moved to the new auth module), settings_pane following upstream nav_group(NavChild) while keeping the terminal label badge switch, workspace close ownership living only in the fork's tab_undo.rs, pebrel_settings keeping the fork persistence module while porting upstream's last-value-wins apply_updates and the unreadable-file protection for keybind saves, and release.yml dropping upstream's verified-batch main pin because the fork releases from develop.
- Upstream 2.6.81 is the published upstream number, so the fork released 2.6.82 (2.6.8 was the previous fork release). Version metadata covers seven Cargo packages, Cargo.lock, tools/i18n-contract/Cargo.lock, nebula.rc, Android versionCode 52 / 2.6.82-preview and the (2, 6, 82) asset scope.
- Four dispatches were needed: 49441790160 failed to compile 19 errors (duplicate close_tab/finish_close_tab/close_active left in workspace.rs, private on_bell after the bell module split, reveal_active_tab needing cx, missing Sleeping arm in tab_undo) and 49442899012 failed in test targets (insert_new_tab gone, gpui_platform headless renderer now behind test-support). 49450531360 built all three packages but cancelled both macOS jobs on runner capacity and failed three native tests: the reconnect button test looked for a nebula-btn- prefixed selector, the sidebar focus test broke because the keyboard-instant fold check ran every frame (the pointer press flipped the input source mid-gesture), and the tab undo fixture lost insert_new_tab's "new tab becomes active" behaviour. After those fixes gh run rerun --failed on the same run recovered the macOS jobs.
- Final state: run 49450531360 completed success from develop 15b44db5. Public Latest is Pebrel 2.6.82, publishedAt 2026-12-15T04:08:31Z, assets are the macOS arm64 Preview DMG, Windows x64 ZIP+installer, Windows ARM64 ZIP+installer and SHA256SUMS, with the renderer replacing every PENDING FINAL BUILD hash.
- pebrel_app/src/gpui_shell/terminal/view.rs crossed the 2000 line ceiling during the merge, so the bell handling moved to view/bell.rs. No local Rust build, package or target directory was produced; verification used cargo fmt, the architecture/platform gates and the full scripts test suite (421 tests).

## Verified 2.7.2 upstream-sync release: 2026-12-28

- Merged `upstream/main` `6345e5ef8` (upstream 2.7.1, 183 commits) into fork `develop`; resolved 10 conflicts preserving fork SSH reconnect/directory probes, per-pane AI output rate/chips paint, and remote-forward/source-binding fields. Kept fork `TabTooltip` semantics by applying `with_output_rate` inside tooltip text, moved `swap_alt` prompt hook into upstream's new `term/screen.rs`.
- Bumped fork version to `2.7.2` (upstream already published 2.7.1): 7 Cargo manifests, both lockfiles, `nebula.rc`, `installer.iss`, Android versionCode 55 / `2.7.2-preview`, `arm_mac_only` tuple, `docs/release-notes/v2.7.2.md`, `CHANGELOG.md`, README 2.7.1 notes. Release scope: Windows x64/ARM64 installer+ZIP and macOS ARM64 preview DMG (5 assets + SHA256SUMS).
- Split overlength files: moved `TerminalView::open_answer` to `view/answer.rs`, extracted `event_loop` inline tests to `event_loop/tests.rs`, removed now-unneeded `workspace.rs` exception. Updated fork's Windows `UnblockedWriter` test expectation from `WriteZero` to upstream's `BrokenPipe` on closed pipe.
- Triggered `release.yml` run `52209190810` on `develop` (`version=2.7.2`, `publish=true`, `macos=adhoc`): Windows x64/x64 native passed first attempt after a transient Inno Setup translation 503; macOS runners were queued/cancelled at 15 min repeatedly and succeeded via `gh run rerun --failed` retries. Result: run success; published `v2.7.2` (Latest, 2026-12-28T04:17:27Z) at https://github.com/Attiv/pebrel/releases/tag/v2.7.2.

## Verified 2.7.3 upstream-sync release: 2026-12-28

- Merged `upstream/main` `d51b8c394` (upstream 2.7.2 release metadata/changelog only; 3 commits after `6345e5ef8`) into fork `develop`; conflicts in `CHANGELOG.md` and `docs/release-notes/v2.7.2.md` kept the fork's published 2.7.2 docs; `packaging/release-batch.json` follows upstream 2.7.2. Fork `develop` commit `4527c8f7f`.
- Bumped fork version to `2.7.3`: 7 Cargo manifests, both lockfiles (only the 7 workspace packages), `nebula.rc` 2.7.3.0, `installer.iss` 2.7.3, Android versionCode 56 / `2.7.3-preview`, `arm_mac_only` tuple `(2, 7, 3)`, new `docs/release-notes/v2.7.3.md`, `CHANGELOG.md` entry (`### English` / `#### Added` heading depth required by branding test), README/README.zh-CN notes for Hive/HBase prompt blue background and repeated WARN/INFO collapse badges. Added `test_273_release_validation_matches_the_scoped_package_manifest`.
- Local gates passed: cargo fmt, check_architecture, check_platform_cfg, 97 release helper tests, notes/changelog validators. Release scope unchanged: 5 assets + SHA256SUMS.
- Triggered `release.yml` run `52226385241` on `develop` (`version=2.7.3`, `publish=true`, `macos=adhoc`). Packages, lint, Windows x64/Windows-11-ARM native tests all passed; `native-tests / Native tests (macos-26)` stayed queued and was auto-cancelled at 15 min due to GitHub hosted macOS arm64 capacity constraints (`The job was not acquired by Runner`). `gh run rerun --failed` retried 10 times with the same cancellation (attempts 1-10), then attempt 11 acquired a `macos-26` runner at 08:04Z, passed, and the run completed success. Published `v2.7.3` (Latest, 2026-12-28T08:34:44Z) at https://github.com/Attiv/pebrel/releases/tag/v2.7.3 with the five expected assets plus SHA256SUMS.
