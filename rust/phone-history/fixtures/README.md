# Recorded answers of the history

`answer-history-v1` is an unchanged copy of the folder `test-vectors/answer-history-v1` at the tag `answer-history-v1.1` of the
service Approvals (repository `cingulate`, version 0.79.0). The service has made the files with its real handlers.
All names, addresses and ids in them are invented there. Its README says what each step is about.

`answer-history-v1/SHA256SUMS` has the checksums, as they stand in the source: `shasum -a 256 -c SHA256SUMS` in that folder. The sum of
that file is `ab32f9756ee155d16137060d19f6ed39f4b0b13542c023e56cecf3c99a6128d3`. When the service records new ones, copy the
folder anew and change the version and this sum here. Don't edit a file to make a test pass.

`tests/behaviour/pages.txt` has what the page makes of each step. Not recorded are a paired computer (`deviceKind: "computer"`), a
lasting yes for somebody who didn't ask, a device that is gone without a name, and a kind that nobody knows. The tests make those up
themselves.

`approvals-history-removals-v1` has five of the service's recordings of what a press in a module took away, from before the release that has
them. Only the part `history` of each file is for an app; `reports` is what the module told the service. New about them is only that
one entry can be about several permissions and several Fonsos.
