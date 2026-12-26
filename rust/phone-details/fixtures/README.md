# Recorded histories

Each file is a question and its answer, `agent.details` or `work.row`, recorded by the tests of the service that owns the
calls. The Fonsos, texts and ids in them are invented there. The files are byte for byte those of the repository
`prefrontal`, folder `test-vectors/`, at the commit `33d0b7c77afe5455d72416996e06467e50ae1a9d`, under the same paths. The
README of each folder there says what each file is about. `work-row-v1`, `agent-details-v2` and `agent-persona-v1` are from the
commit `e4355ad1bd` (version 0.1.1, not under a tag yet).

`SHA256SUMS` has their checksums: `shasum -a 256 -c SHA256SUMS` in this folder.

Don't edit a file to make a test pass; copy a newer one, and change the commit here and `SHA256SUMS`.
`tests/behaviour/recorded.rs` looks at every file here, and `tests/behaviour/pages.txt` has the page that comes out of each.

Not here: `catalog-entry-roles.json` of the folder `agent-details-runner-harness-v1`, which is no answer to either call. And
nobody has recorded yet what a computer answers to a question with `"omit": ["prompt"]`, which leaves the whole text of each
request (`prompt`) out of the rows. The tests make such answers by taking that member away.
