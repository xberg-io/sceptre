---
status: accepted
date: 2026-12-24
decision-makers: ["Na'aman Hirschfeld"]
amends: ["0046"]
---

# Adopt a host-built ONNX Runtime environment

## Context and Problem Statement

ADR 0046 retains one environment that Sceptre builds itself. ONNX Runtime allows one per
process, so a host that also runs other `ort` consumers, or wants one global thread pool for
all of them, cannot make Sceptre join an environment it already built: whichever side builds
second fails.

## Considered Options

* Keep requiring hosts to take Sceptre's environment through `ort_environment()`.
* Let the host hand Sceptre its environment before Sceptre's first ORT use.
* Let Sceptre configure a global thread pool itself.

## Decision Outcome

Chosen option: "let the host hand Sceptre its environment", through
`adopt_ort_environment`, because `ort` exposes no public way to discover an existing
environment and the thread pool's size and configuration belong to the host. Sceptre keeps
a clone in the same cell ADR 0046 introduced. The first environment retained wins and a
later adoption returns `false`. Without a call the behavior is that of ADR 0046, which this
amends only by adding the hand-over.

Sceptre's sessions ignore the environment's default execution providers. ONNX Runtime would
otherwise add them to every session, and a session reported as CPU could run on another device.

No separate shared-pool entry point is needed: `ort` 2.0.0-rc.15 disables per-session threads
when the session's environment has a global thread pool.

### Consequences

* Good, because Sceptre and other `ort` consumers can share one environment and thread pool
  regardless of which of them the host initializes first.
* Good, because `model.accelerator` alone still selects where Sceptre runs.
* Bad, because the adopted environment's global thread pool replaces Sceptre's per-session
  thread budget.
* Bad, because a host that calls after Sceptre's first ORT use must use `ort_environment()`
  instead.

### Confirmation

`crates/sceptre/tests/ort_environment.rs` covers, each in a fresh process, adoption before
first use, adoption after a failed environment request, refusal once an environment is
retained, and a CPU model load that ignores the environment's execution provider.
