# Recorded requests and answers

Each folder is a copy, byte for byte, of samples that the service itself has made. All names and texts in them are
invented. Don't edit a file to make a test pass: copy a newer one, and give it its line in `tests/behaviour/answers.rs`.
A file without a line fails a test there.

| Folder | Repository | Commit | Path there |
|---|---|---|---|
| `phone-message-idempotency-v1`, `phone-reader-…`, `phone-uploads-prompt-v4` | `occipital` | `f243e478dc7214c0636106e3dca0c268704ad309` | `crates/occipital-app-reader/test-vectors/<folder>` |
| `phone-reader-queued-sends-v1`, the same samples with neutral texts and ids | `alfonso-desktop` | `3a3b486bf7615559427b40a8d3df5639e7f9e899` | `fixtures/<folder>` |
| `phone-reader-harness-not-installed-v1` | `occipital` | `0c8e6496ceb7d0cddd31abfadee8542f77ec17c4` | the same |
| `phone-reader-send-runner-moving-v2` | `occipital` | `e8c75ced65139560f3a4d11313de971b0439e1b5` | the same |
| `chat-list-queued-refusals-v1` | `occipital` | `bbdb2302f2a5489bd273d55af45284ed759a26de` | `crates/occipital-app-reader/test-vectors/<folder>` |
| `phone-chat-take-back-v1` | `occipital` | before its release, so without a commit | the same |
| `desktop-operator-v1` | `prefrontal` | `33d0b7c77afe5455d72416996e06467e50ae1a9d` | `test-vectors/desktop-operator-v1` |
| `rooms-operator-v1`, `rooms-operator-hub-v1` | `prefrontal` | `33d0b7c77afe5455d72416996e06467e50ae1a9d` | `test-vectors/<folder>` |

Occipital's folders and `rooms-operator-hub-v1` are whole. The other two have only the files that say something about
posts. Many files are answers that this crate never gets, such as those about uploads. `answers.rs` leaves them out by a
rule.

`records-1.jsonl` isn't recorded by a service. Its lines are what version 1 of a record looks like without its first
byte. Records hold somebody's words, so every later version of the crate has to read them.

`record-with-files-1.json` is what version 1 of a record looks like for a message with files, also without its first byte: one that the model got, one in the project, and an
earlier upload that the computer had lost.
