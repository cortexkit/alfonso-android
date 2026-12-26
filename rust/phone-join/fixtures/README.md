# Recorded answers of the account service

`replies.json` and `phone-replies.json` are unchanged copies from CortexKit's account service, recorded with made-up accounts (its tag
`account-phone-login-vectors-v2`).
There they are made by the real routes of the account service in its test pool. All identities in them are invented, and
every secret is a placeholder such as `<login_handle>`. The tests put invented values in the places of the placeholders.

| File | SHA-256 |
|---|---|
| `phone-replies.json` | `2614b1a2a52d7f93858ce0aeb59109d01bdc4fb113bb614cf6683a8b07f4275f` |
| `replies.json` | `5f70367e422902f0eb61c537899b767cfd0e89834b469a423e773e94acc3c8a0` |

`address-has-account.json` is `test-vectors/account-login/address-has-account.json` of the same service, tag
`account-login-vectors-v3`, SHA-256 `c99f00d0edc0f6a3cc48c9c8fea0b6d437385c1b2fb743fa30405e95879e469d`. It has the answer to a sign-in that would open another
account although the address has one, for each call that can finish a sign-in. This app makes only two of those calls, `verify` and Google's.
`tests/behaviour/second.rs` reads them.

The files also have answers that this app never gets: those for the command line, for pages in the browser, for Apple's
way on the iPhone, for signing in to delete an account, and for joining two accounts. `tests/behaviour/answers.rs` leaves them out by a rule, and
has one line for each of the others. When the service records new answers, copy the files anew, change the checksums here,
and the test names each new answer that has no line yet.
