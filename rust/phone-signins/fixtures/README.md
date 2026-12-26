# Recorded sign-ins, keys and plans

Unchanged copies of what the real services answer. Their names, ids and times are invented, and none has a key or a
password in it.

The vault's are from the repository `claustrum`, commit `b81d0ee59beb5a44ee2245bc1311f24a6b05bee2`. The names of the folders are
those of its tags, and its own folders have a README that says how each file is recorded. `manage-phone-v1` and
`manage-this-computer-only-v1` are newer: `manage-phone-v1.2` and `manage-this-computer-only-v1.1` there, taken **before their tags**.

| Folder | What is in it |
|---|---|
| `login-move-v1` | the next vault's `connectors.list` row for a sign-in on its way to another computer |
| `manage-phone-v1` | the list as a phone gets it, and each of eight changes with every answer that there is |
| `manage-this-computer-only-v1` | keeping a key on one computer and sharing it again, with every answer that there is. The other half of the file is the same for a secret, and `phone-secrets` has it |
| `connectors-v2.1` | two lists: all kinds of keys and accounts, and keys in several groups |
| `this-computer-only-desktop-v1.2` | a list with keys that are for one computer only. The other cases in the file are calls that only the desktop app makes |
| `sync-change-sets-v1.2` | the desktop's changes of a synced key, refused because of its versions |
| `sync-conflict-listing-v1.3` | two versions of one key with the same value |
| `manage-resolve-after-v1` | a key before and after one of its versions was kept, and the same request once more. The tag of the same name |

The Model Catalog's are from the repository `fusiform`, where `test-vectors/plan-prices-trust-v1` has them with a README.

| Folder | What is in it |
|---|---|
| `plan-prices-trust-v1` | the plans of a provider before, during and after the time in which the catalog wasn't trusted |
| `plan-prices-phone-v1` | every plan as a phone gets it, an empty list and the refusals |

Only the files that the tests read are here. `SHA256SUMS` has their checksums, as they stand in the source:
`shasum -a 256 -c SHA256SUMS` in this folder. When a service records new ones, copy the files anew, make the sums anew and change
the commit here. Don't edit a file to make a test pass.
