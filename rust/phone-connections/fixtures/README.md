# Recorded answers about connections

Unchanged copies from the repository `plexus`, folder `crates/plexus-module/tests/fixtures/`. Service Connections, the service
that owns the calls, has made them with its real handlers. All names, addresses and ids in them are invented there. Each folder
here has the name and the version that it has there, where a README says what each file is about and is a part of the contract.

| Folder | What is in it |
|---|---|
| `connections-app-v1.24` | the list of connections in all its states, also those that don't work because the computer's proxy or a certificate is in the way, the tools of a server, approving and switching them, what a phone is refused, and the list on a computer that is connected to CortexKit's GitHub app, which the page doesn't show yet |
| `connections-local-mcp-v1.5` | servers that run on the computer itself: one that nobody has added, one that doesn't start, one whose program has changed, and how the person accepts the changed one there: before, while its tools are read, and after it, and every refusal. The phone doesn't accept one, so it only shows the rows |
| `connections-missing-scopes-v1` | a sign-in without all permissions of its plugin, and the notice after the person has added them |
| `person-action-rules-v1.11` | settings, rules, uses, every refusal, a rule that another one stops, actions that are switched off, and how a rule is removed under its own id. Requests that ran out or were withdrawn stand in the history, too |
| `plugin-more-access-v1.2` | a sign-in that lacks a permission while its request is open and when it isn't, and the switch for being asked |
| `reasons-v1-pretag` | taken before its tag: answers and refusals of a newer version that also say why (`causes`), which the app doesn't read yet. Only the files that have them |

Only the files that this crate reads are here, and not those about adding and removing servers, limits for searching, cards, the
watch of the desktop app, and the list of the permissions, which `phone-permissions` reads. **Nothing is here of
`plugin-access-v1.12`:** it's about which Fonso has a plugin at all, and none of the calls of this crate is in it.

`SHA256SUMS` has their checksums, as they stand in the source: `shasum -a 256 -c SHA256SUMS` in this folder. When the service
records new ones, copy the files anew, make the sums anew and change the versions here. Don't edit a file to make a test pass.
`tests/behaviour/pages.txt` has what the pages make of each of them.

**Not recorded, and made up in the tests:**

- `connectors.list`, the sandbox of a server on the computer, after the description of the module `mcp-stdio-adapter`
  (`tests/behaviour/page.rs`);
- `email_send` of an action, and "unchanged" for a setting, after the program of the service.
