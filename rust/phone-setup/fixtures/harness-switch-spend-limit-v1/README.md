# Stopped harness move: spending limit

Agent Coordination supplied `status-aborted-spend-limit.json` as a synthetic
desktop and phone fixture for `agent.switch_status` in version 0.1.10. It uses
fixed test identifiers and times. The recorded reply adds `stopped.causes`
alongside the unchanged `wrap_up_failed` code.

Verify the unmodified recording with `shasum -a 256 -c SHA256SUMS` from this
directory.
