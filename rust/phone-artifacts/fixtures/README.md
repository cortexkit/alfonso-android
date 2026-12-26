# Recorded lists of artifacts

Unchanged copies from the repository `prefrontal`, commit `e4ee18534d187b1026b91b130d1001535bd27032`, folder `test-vectors/`, under the
same paths. There they are made by the real handlers of the service. All Fonsos, titles and paths in them are invented, and what differs
in each run is a placeholder such as `<owner-agent>`.

| Folder | What is here |
|---|---|
| `artifacts-list-v1` | `artifact.list_for_user` with the copies of each file and where it comes from, whole and page by page. Also three answers to `page.bundle`, which `phone-documents` asks |
| `content-list-for-user-v1` | the same call with each of its filters, and `review.list_for_user`, whose rows are those of `review.list` with the project beside them |

Each folder's own README is the contract, and the copies agree with its `SHA256SUMS`: `shasum -a 256 -c SHA256SUMS` in that folder.
`tests/behaviour/recorded.rs` reads every list. The recorded `review.list` itself is in `phone-notes/fixtures/review-list-v1`, and that
test reads it there.

When the service records new ones, copy the files anew and change the commit here. Don't edit a file to make a test pass.
