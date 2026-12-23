# Remote forwarding across pooled and dedicated shells

## Status
Implemented for the 2.7.0 integration.

## Context
The client receiving forwarded channels needs the same route table as the pane requesting the listener. An agent-enabled shell has its own transport, while ordinary panes can share a transport and may move to a new one when the server limits shell channels.

## Evidence
[`pool.rs`](../../../../pebrel_app/src/ssh_session/pool.rs) leases shell capacity. [`ownership.rs`](../../../../pebrel_app/src/ssh_session/remote_forward/ownership.rs) shares a fixed listener between dedicated panes without sharing the shell's agent grant.

## Decision
Install forwards on the selected transport after shell negotiation and before reporting readiness. Keep one address-and-port table per transport, with pending reservations distinct from active destinations. Pooled owners use the complete rule as their key. Dedicated panes retain listener leases until the last user closes. A bounded request task completes even if its startup future is dropped, so an unclaimed listener cancels its remote binding. Only optional refusals and conflicts become warnings.

## Rejected alternatives
Two route tables could disagree about which local service receives a channel. Retaining the whole dedicated shell would extend its agent grant. Reserving a port solely inside the opening pane's future would leak a pending route on cancellation.

## Consequences
The raw config fallback retains the fork's fixed loopback limits. Expanded OpenSSH TCP rules can specify IPv6 and dynamic ports. A failed strict startup leaves other panes' working listeners intact.

## Validation
The [loopback startup tests](../../../../pebrel_app/src/ssh_session/lifecycle/tests/forwarding.rs) cover cancellation, refusals, conflicts, retries, route corruption and byte delivery. [Ownership tests](../../../../pebrel_app/src/ssh_session/remote_forward/ownership/tests.rs) cover last-release cleanup and dedicated transport replacement.

## Supersedes
The timing, address scope and ownership decisions in [configured remote forwarding](2026-10-08-configured-remote-forward-lifecycle.md).

## Revisit when
The transport can transfer active bindings between connections or OpenSSH expansion becomes available in the fallback parser.
