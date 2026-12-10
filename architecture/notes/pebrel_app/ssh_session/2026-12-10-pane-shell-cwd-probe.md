# A disconnected pane remembers its shell's own working directory

## Status

Proposed for review.

## Context

Reconnect already applied a remembered directory inside the startup wrapper, but
the only source of that directory was the remote shell integration's own report.
On servers where the integration is absent, disabled or unsupported, the pane
never learned a directory, so reconnect started in the server's default home.

## Evidence

The retry path passed the pane's current directory verbatim and the startup
wrapper rejected anything that is not one absolute path, which silently dropped
the destination-shaped placeholder a pane keeps before any report arrives. The
recovery monitor already runs read-only probes on a private exec channel every
two seconds and already knows the pane shell's pid and tty from the startup
marker, so the directory was observable without asking the shell to cooperate.

## Decision

The monitor reads the pane shell's working directory on the same read-only exec
channel and reports it as a reconnect fact. Linux answers through
`/proc/<pid>/cwd`; macOS and BSD answer through `lsof`. Only one absolute path is
accepted, and only while a plain shell owns the pane, because an attached
multiplexer keeps its own pane state and is re-attached instead. Reconnect
prefers the shell's own report and falls back to the probed directory.

## Rejected alternatives

- Requiring a multiplexer or an installed integration on the server turns a
  client-side gap into a server-side prerequisite.
- Injecting `pwd` into the interactive shell changes remote output and is refused
  by the failed-pane input contract.
- Probing while a multiplexer client owns the pane would record the outer shell's
  directory, which is not what the user sees.

## Consequences

Reconnect returns to the previous directory on servers whose shell never reports
one. The probe is one more read-only command on a channel the session already
uses, with the same budget and no installation, daemon or server-side change.
Servers that refuse exec channels, directories that no longer exist and panes
that dropped before the first probe keep the previous behaviour.

## Validation

Unit tests cover the generated probe command and the acceptance of exactly one
absolute path, including multi-line, relative and control-character output.
Local Rust builds are prohibited by the repository contract, so verification runs
in GitHub Actions.

## Supersedes

None.

## Revisit when

Restoring running processes, not only the directory, becomes a requirement.
