# Recorded requests and answers

Every folder here is an unchanged copy, with its own README and, where it came with one, its list of checksums.

| Folder | Repository | Commit | Folder there |
|---|---|---|---|
| `agent-dnd-v1` | `prefrontal` | `33d0b7c77afe5455d72416996e06467e50ae1a9d` | `test-vectors/` |
| `ask-attachments-v1` | `prefrontal` | the same | `test-vectors/` |
| `ask-dismiss-checked-v1` | `prefrontal` | the same | `test-vectors/` |
| `ask-form-v1` | `prefrontal` | the same | `test-vectors/` |
| `ask-keep-for-later-v1` | `prefrontal` | the same | `test-vectors/` |
| `desktop-operator-v1` | `prefrontal` | the same | `test-vectors/` |
| `fed-app-reads-v1` | `prefrontal` | the same | `test-vectors/` |
| `notice-app-v1` | `prefrontal` | the same | `test-vectors/` |
| `push-auth-v1` | `prefrontal` | the same | `test-vectors/` |
| `rooms-operator-v1` | `prefrontal` | the same | `test-vectors/` |
| `runner-head-flush-v1` | `prefrontal` | `14ade0ec1313e0e1ea1044bdd6f34563c0ecef2a` | `test-vectors/` |
| `plan-change-view-v1` | `prefrontal` | the same | `test-vectors/` |
| `harness-switch-app-v1` | `prefrontal` | the same | `test-vectors/` |
| `harness-switch-app-v2` | `prefrontal` | the same | `test-vectors/` |
| `phone-commands-v1` | `occipital` | `f243e478dc7214c0636106e3dca0c268704ad309` | `crates/occipital-app-reader/test-vectors/` |
| `phone-commands-v2` | `occipital` | the same | `crates/occipital-app-reader/test-vectors/` |
| `phone-commands-v3` | `occipital` | the same | `crates/occipital-app-reader/test-vectors/` |
| `phone-reader-stop-v1`, the same samples with neutral texts and ids | `alfonso-desktop` | `3a3b486bf7615559427b40a8d3df5639e7f9e899` | `fixtures/` |
| `phone-reader-stop-held-v1` | `occipital` | the same | `crates/occipital-app-reader/test-vectors/` |
| `cingulate-presence-v1` | `cingulate` | none told, Cingulate 0.15.0 | `crates/cingulate-vectors/presence-v2` |

`desktop-operator-v1` and `fed-app-reads-v1` hold only a part of the original folder.

`tests/behaviour/samples.rs` finds every recorded answer of an operation that this crate calls, and
`tests/behaviour/answers.rs` has one line for each. When a service records new answers, copy its folder anew and change
the commit here. The tests then name each new answer that has no line yet.

`vault-wire-contract-v1` has two blocks marked `golden:` of the vault's contract, taken out like those in
`phone-wire/fixtures`. Its README names the contract and its checksum.
