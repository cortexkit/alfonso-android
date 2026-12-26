# Recorded runs

`work-graph-v1`: a question `work.graph` and its answer in each file, recorded by the tests of the service that owns the call.
`app-read-watch-v1`: the notices of `work.graph_watch`, with the answer of `work.graph` that they stand for. The runs, texts and
ids in them are invented there. The files are byte for byte those of the repository `prefrontal`, folder `test-vectors/`, under
the same paths. The README of each folder there says what each file is about, and it's a part of the contract.

Those of `work-graph-v1` are the ones of the commit `e4355ad1bd` there (version 0.1.1, not under a tag yet).

`SHA256SUMS` has the checksums of the files here, and they are the same as in the two folders of `prefrontal`:
`shasum -a 256 -c SHA256SUMS` in this folder.

Don't edit a file to make a test pass; copy a newer one, and change `SHA256SUMS`. `tests/behaviour/recorded.rs` looks at every
file here, and `tests/behaviour/pages.txt` has the page that comes out of each.

Not here: the samples of `app-read-watch-v1` for artifacts and reviews, which are about other calls.
