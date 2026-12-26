# Recorded packages

Unchanged copies of three folders of samples that the makers of Fonsos and Projects (the service `entorhinal`) publish for the
apps, as they were on 24 December 2026. The number at the end of a name is the version of the folder. Each has its README, which
is a part of the contract, and its checksums: `shasum -a 256 -c SHA256SUMS` in the folder. Names, titles, addresses and ids in
them are invented there.

| Folder | What is in it | Made by |
|---|---|---|
| `catalog-browse-icon-v1` | answers of the public list, `GET /v1/browse`, with every refusal, and two pictures | the registry itself |
| `catalog-installed-v1.11` | answers of `catalog.installed`, and what its watch says | the real handlers of a computer |
| `catalog-auto-updates-v1.1` | the switch for automatic updates, `catalog.auto_updates_set`, and why an update waits | the real handlers of a computer |

`tests/behaviour/recorded.rs` reads every one, and `tests/behaviour/pages.txt` has what the pages make of each. In
`catalog-installed-v1.11/update-check.json` are also answers of `catalog.check_updates`, and in
`catalog-auto-updates-v1.1/memory-profile-package-asks.json` calls between two services of a computer. This crate makes neither.
The pictures are for whoever fetches them.

When there are newer samples, copy the folder anew. Don't edit a file to make a test pass.
