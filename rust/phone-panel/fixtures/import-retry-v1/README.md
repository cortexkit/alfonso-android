# "Try again" for a stopped import takes another model (Agent Coordination 0.1.18)

Case: a chat was imported with a model or effort that its program can't use. The Fonso exists,
its program never starts.

- `status-model-not-usable.json`: the stopped row. New: `stopped.retryWith: ["model"]` and
  `stopped.detail.model {provider, model, variant?}`; the cause `import_model_not_usable`. `retryable`
  stays `true`, because the same model works again once a key is put back.
- `retry-model-accepted.json`: `import.retry` with `model {provider, model, variant?}`.
- `retry-model-not-allowed.json`: the refusal for a row that stopped elsewhere.

`retryWith` also stands on a row that stopped at the program's start for another reason; then
without `detail.model`. It is absent everywhere else.

`agent.details` of that Fonso, `status` (it was `null` in this case until now):

    {"state": "failed", "code": "invalid_params", "retrying": false,
     "text": "The chat's program can't use the chat's model here.",
     "causes": [{"code": "import_model_not_usable", "group": "limit",
                 "values": {"model": {"id": "claude"}}}],
     "import": {"importId": "import-…", "rowId": "row-…"}}

`status.import` leads to the row; the model is chosen there. It stands on every Fonso whose
import stopped before its chat was taken over, whatever the reason.

While a "Try again" runs, the same place says so:

    {"state": "waiting", "code": "import_starting",
     "text": "Its imported chat is being started again.",
     "import": {"importId": "import-…", "rowId": "row-…"}}

A Fonso's row in `fleet.status` has the same `status` as its details. After the chat has
started, both are `null`.

The phone and the paired computer may call `import.status` and `import.retry` from 0.1.18 on
(`phone_operations`). Starting an import stays at the computer that has the chats.
