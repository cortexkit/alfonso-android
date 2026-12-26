# Recorded answers of the account service

`replies.json` and `phone-replies.json` are unchanged copies from CortexKit's account service, recorded with made-up accounts (its tag
`account-login-vectors-v4`).
There they are made by the real routes of the account service in its test pool. All identities in them are invented, and
every secret is a placeholder such as `<login_handle>`. The tests put invented values in the places of the placeholders.

| File | SHA-256 |
|---|---|
| `phone-replies.json` | `31836589953a165c89f5e08e7c474a4e5acc8a6d1012523aad36aa5e9b315950` |
| `replies.json` | `3d4115bfcd459958a29f485aee49503dbf763042f771193a0098f53b15ee55bc` |

`address-has-account.json` is `test-vectors/account-login/address-has-account.json` of the same service, the same
tag, SHA-256 `c2da4a8ff6781aadef27cc0e32c38b4eb5f860ab8d44c27782626a63fa4dbc46`. It has the answer to a sign-in that would open another
account although the address has one, for each call that can finish a sign-in. This app makes only two of those calls, `verify` and Google's.
`tests/behaviour/second.rs` reads them.

The files also have answers that this app never gets: those for the command line, for pages in the browser, for Apple's
way on the iPhone, for signing in to delete an account, and for joining two accounts. `tests/behaviour/answers.rs` leaves them out by a rule, and
has one line for each of the others. When the service records new answers, copy the files anew, change the checksums here,
and the test names each new answer that has no line yet.
