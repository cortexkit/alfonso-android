# Recorded replies of the Spending Tracker

Unchanged copies from the repository `astrocyte`, commit `5d80d016d3f051766fadeda92f7b5d19b91d7974`. The Spending Tracker has
made them with its real handlers. All names, amounts and ids in them are invented there. Each folder has the name that it has
there, with its own README, which says what the members of a reply mean, and its own `SHA256SUMS`: `shasum -a 256 -c SHA256SUMS` in the
folder.

| Folder | What is in it |
|---|---|
| `budget-fleet-v1.4` | what each computer reports, and what is set differently there |
| `budget-owner-v1.5` | limits, limits reached, the watch, and the calls of the services that spend |
| `budget-media-v1.7` | the rules for generated media, and which of them decides for one Fonso |
| `budget-unknown-payer-v1` | keys that no limit counts |
| `budget-screen-v1` | the smaller questions for this page beside the whole answer. Before its tag, so without a commit |

The folders are here whole, also with the calls that a phone never makes: a test holds that none of those can be taken for an
answer to this page. `tests/behaviour/pages.txt` has what the page makes of each file. When the service records new ones, copy
the folder anew and change the commit here. Don't edit a file to make a test pass.
