# Quota wire v6: two stored keys, and neither is read

Synthetic identities only, and a fixed clock. The file is the exact `usage.get` reply of
the module's handler, driven by stub providers through the real Registry and the real
list of stored sign-ins.

Some providers don't say whose key it is. When the vault holds two keys or two web logins
of such a provider, insula can't tell which figures belong to whom, so it reads neither.

`usage-get-two-keys.json` has two entries. The first is that case, for the provider
`openrouter`: one entry for both keys, with `errorClass` `credential_unusable` and an
`error` written for people. It has no `account`, no `credentialRef` and no `usage`. The
second is an ordinary reading of another provider.

`openrouter` isn't in `completeProviders`: a reader that already shows an account of it
keeps that account. The entry goes away once only one key is stored.

Regenerate with:
`INSULA_WRITE_VECTORS=1 cargo test -p quota-module --bin ck-insula committed_quota_wire_v6_vectors_match`

v1 to v5 remain as they are. Consumers may verify SHA256SUMS with `shasum -a 256 -c SHA256SUMS`.
