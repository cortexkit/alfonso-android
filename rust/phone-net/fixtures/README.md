# Samples of the account's service

Recorded from the real service, and copied unchanged. `tests/net/routes.rs` sends the requests to the fake service of this crate and
compares each answer, so that the fake can't drift away from the real one.

| Folder | What |
|---|---|
| `push-fcm-v1` | `routes.json`: giving and taking off Google's address of an app |
| `push-route-key-mismatch-v1` | `steps.json`: a phone that has named a wrong key for alerts once, and how that is repaired |
