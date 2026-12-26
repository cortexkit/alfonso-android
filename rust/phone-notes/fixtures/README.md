# Recorded reviews

Unchanged copies from the repository `prefrontal`, commit `4932b9ae166cfa287625c9f1906719f7a6fd8648`, folder
`test-vectors/`, under the same paths. There they are made by the real handlers of the service. All people, reviews, paths
and texts in them are invented, and what differs in each run is a placeholder such as `<review-1>` or `<served-at>`.

`reviews-v1` is newer: a copy of 24 December that was given out before its tag, `reviews-vectors-v1.5`. Its own `SHA256SUMS`
has a checksum that begins with `60fc2b72`, so that it can be compared with the tag. Six files are new in it: two events of
the watch, three refusals around a move, and one that names the note that is too long.

| Folder | What is here |
|---|---|
| `reviews-v1` | a review from its first set to a question's answer, of a file, an attachment and a change of code, and every refusal |
| `reviews-round-send-v1` | sets with notes, answers and marks, a repeated one, and two that were refused |
| `review-list-v1` | the list in pages |
| `review-snapshots-v1` | what is kept of each version of a document |

Each folder's own README says more. `SHA256SUMS` here has the checksums of all of them: `shasum -a 256 -c SHA256SUMS` in this
folder. `tests/behaviour/recorded.rs` reads each file. When the service records new ones, copy the files anew, make
`SHA256SUMS` anew and change the commit here. Don't edit a file to make a test pass.
