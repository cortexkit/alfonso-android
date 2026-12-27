# Recorded permissions

Unchanged copies from the repository `cingulate`, commit `6c58a5d93fa40c850cb13e37ba9bab26d7160644`, folder
`test-vectors/`. Three are newer and come from the tags `permissions-fleet-v1.7`, `permissions-last-read-v1.1` and
`permissions-secret-fleet-served-v1.2` there. All that is new in them is `fleet.revoke_all`, which this crate reads over. Each folder
here has the name that it has there, where a README says what each file is about. Approvals, the
service that owns the calls, has made them with its real handlers. All names, addresses and ids in them are invented there.

| Folder | What is in it |
|---|---|
| `secret-sign-in-release-v1` | the vault's `permissions.list` scope labels for signing in and for only filling a login |
| `permissions-v1` | the lists of all kinds of holders, modules that can't be read, and every outcome of a revoke |
| `permissions-fleet-v1` | permissions that count on several computers, and how far their removal is |
| `permissions-secret-fleet-served-v1` | the same for keys, with and without the workers of a Fonso |
| `permissions-last-read-v1` | the last rows of a module that is off |
| `permissions-incomplete-v1` | modules that couldn't read all of their own, and sentences after a revoke |
| `permissions-save-unconfirmed-v1` | a revoke that waits for work to end |
| `permissions-entry-row-v1` | a key of an automation |
| `permissions-email-scope-v1` | rules about mail, also broken ones |
| `permissions-deny-revoke-v1` | refusals, and what their removal asks for. It's the same in the tag `permissions-deny-revoke-v1.3` |
| `permissions-deny-revoke-plexus-v1` | the same from Service Connections itself, with a refusal about mail |
| `permissions-installed-module-v1` | a module that the person has installed as the holder, with and without a name |
| `module-hooks-permission-v1` | from `prefrontal`: what the person allows a module to do in chats, also while the module has a problem |
| `person-action-rules-v1` | the rules of Service Connections as rows, and that a rule has the same id on the page of its connection |
| `permissions-sign-v1` | permissions that wait for the person, refusals of several computers, and what is prepared and signed for them |
| `causes-cingulate-v1` | from `cingulate`, taken before its tag: a module that says why it refuses a removal or its list (`causes`), which the page doesn't show yet |
| `made-up-stopped-v1` | **not recorded:** see below |
| `permissions-no-bus-v1` | a computer that can't keep a revoke |

Some folders have come later. `permissions-installed-module-v1` is from the tag
`permissions-installed-module-v1-pretag` of `cingulate`. Two are from `plexus`: `permissions-deny-revoke-plexus-v1` from
the tag `permissions-deny-revoke-plexus-v1.1`, and `person-action-rules-v1` from the tag `person-action-rules-v1.12`.

`permissions-sign-v1` is from the tag `permissions-sign-v1.4` of `cingulate` (`bcfc7d15`), without the README there. Its `refusals.json` is
newer, from the commit `3d8b7e7c`: it also has a refusal that is dated ahead.

`module-hooks-permission-v1` is from the tag of that name of `prefrontal` (`ad7e0ca293506ed418803b1e40f4cda92b46473d`). Only its two
lists are here: the rest is between Prefrontal and Approvals.

`made-up-stopped-v1` is made up, because no service has recorded `stopped_by` in a list of permissions yet. Its
rows are those of `person-action-rules-v1/permissions-list.json` and `permissions-installed-module-v1/list-all.json`. Changed are only
the three `stopped_by`, the `removal_note`, and the sentence of the refusal, so that it covers what it stops. Replace it as soon as there
are recorded ones.

Only the files that the tests read are here: what a phone hears, and not what the apps on the computers do. `SHA256SUMS` has
their checksums, as they stand in the source: `shasum -a 256 -c SHA256SUMS` in this folder. When the service records new ones,
copy the files anew, make the sums anew and change the commit here. Don't edit a file to make a test pass.
`tests/behaviour/pages.txt` has what the page makes of each of them.
