# Reconnect stays reachable when an input method owns the R key

## Status

Proposed for review. It narrows the input-surface sentence of
[disconnected session actions](2026-10-23-disconnected-session-actions.md).

## Context

The disconnect notice offered exactly one reconnect affordance: a plain R key
press. On macOS a third-party input method can own printable keys even in its
English mode, and the notice then never saw the shortcut. The pane stayed dead
until the user switched to the system English keyboard source.

## Evidence

`on_key_down` returns before any reconnect handling while `marked_text` is set,
so an input method that keeps a preedit swallows R completely. When the input
method instead reports the physical key through `key_char` while `key` differs,
comparing `key` alone missed it. The keyboard encoder already treats `key_char`
as the authoritative printable result on macOS, so the reconnect shortcut was the
only place that still required the logical key name. Paste and connected typing
use other paths and were never affected.

## Decision

Reconnect is reachable from three surfaces on a disconnected pane: the logical
key name, `key_char` for the same plain R, and a single committed `r` or `R` text
commit. Composition results, longer text, pasted text, modified keys, held
repeats and unfocused input still do nothing. The notice also renders a real
button, so reconnect no longer depends on which keyboard source is active.

## Rejected alternatives

- Accepting any text commit that contains `r` would reconnect on ordinary typing
  and on pasted content.
- Rebinding the shortcut does not help: the problem is which surface receives the
  key, not which key is bound.
- Writing a prompt into the terminal parser was already rejected; it changes
  remote output, selection and scrollback.

## Consequences

A disconnected pane reconnects from a third-party input method in English mode.
A bare single `r` commit on a disconnected pane starts a reconnect instead of
being dropped; connected panes keep writing R as terminal input. The pending flag
still deduplicates requests, and no new state machine, thread, dependency or
persistent format is introduced.

## Validation

Real GPUI tests cover the logical key, a key reported only through `key_char`, a
bare text commit, composed and longer commits that must not reconnect, the notice
button through a real click, duplicate requests, unchanged grid, scroll position
and selection, and button bounds at 360 and 900 pixel widths. Local Rust builds
are prohibited by the repository contract, so verification runs in GitHub Actions.

## Supersedes

The input-surface sentence of
[disconnected session actions](2026-10-23-disconnected-session-actions.md): IME
composition and text commits no longer exclude a bare single `r`.

## Revisit when

Automatic reconnection, or a per-pane shortcut binding, becomes a requirement.
