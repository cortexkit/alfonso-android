# Recorded answers

Each entry of a file has a request and what the service `entorhinal` (Fonsos and Projects) has answered, recorded by its own tests. The
computers, Fonsos and projects in them are invented there. The files are byte for byte those of the repository `entorhinal`, folder
`test-vectors/`, at the commit `37064a1fc4caf68e05a6f5dc4494b0d84ab403a5`. The README of each folder is a part of the contract, with
`docs/agent-move-contract.md` and `docs/module-surface.md` there.

| Folder | What it's for here |
|---|---|
| `agent-move-v1` | a move from the first step to each of its ends: the refusals, the steps, the losses, what gets stuck, and a stop |
| `agent-move-v1.4-pretag` | a phone's own calls, the list of the computers, and a project or workspace without a folder. It's from before that version had its tag, and only the files that are new in it are here |
| `paired-app-actions-v1` | the same calls of a paired app. Its other files are about calls that this crate doesn't make |

`SHA256SUMS` has the checksums of all of them: `shasum -a 256 -c SHA256SUMS` in this folder. The lists that came with the folders were
compared before they were put together here.

Don't edit a file to make a test pass; copy a newer one, and change the commit here and `SHA256SUMS`. `tests/behaviour/recorded.rs`
reads every file, and `tests/behaviour/pages.txt` has what the page makes of each.
