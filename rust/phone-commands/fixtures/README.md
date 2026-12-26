# Recorded commands

Unchanged copies, each with its own README and checksums. `tests/behaviour/recorded.rs` reads every answer in them, and
`tests/behaviour/recorded.txt` says what the phone makes of each. An answer without a line there fails the test.

| Folder | Repository | Folder there |
|---|---|---|
| `phone-commands-v4` | `occipital`, taken **before its tag** | `crates/occipital-app-reader/test-vectors/` |
| `mc-user-commands-samples-v8` | the repository of Magic Context (`ck-mc`), the tag of the same name | made by the test that its README names |
| `mc-app-read-samples-v42` | the same | made by the same kind of test |

The first one also lies in `phone-changes/fixtures`, where it stands for the change alone. Here it's the way from the chat's details
to the end of a run.

`mc-user-commands-samples-v8` holds what the service itself says to Chat Views, for commands about chats, projects, computers and more. A
phone offers only those about a chat. The tests read the previews and the ends of the others, too, because the kinds of their values,
facts and tables are the same.

Of `mc-app-read-samples-v42` only the samples of the section `summarizer` are here, and the hint of its watch. So its `SHA256SUMS` has
fewer lines than the original. The lines themselves are unchanged. The original folder has no word about where the names come from; they
are single letters.

When a service records new ones, copy its folder anew. The test then names each answer that has no line yet.
