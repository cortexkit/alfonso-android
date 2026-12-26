# chat-list-queued-refusals

A message that the computer had accepted, and that then found no model, no sign-in or a switched-off program when its turn began. Each
file is the entry alone, as `session.chat_read` has it in `entries`, before the list has given it its `rev`.

| File | `runnerCode`, `cause` | What happened |
|---|---|---|
| `model-unknown.json` | `model_unknown` | The computer doesn't offer the model any more. |
| `provider-not-signed-in.json` | `provider_not_signed_in` | No key or sign-in for it is left. |
| `off.json` | `provider_error`, `switched_off` | The person has switched the program off meanwhile. |
