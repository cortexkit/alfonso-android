# Recorded requests and answers

Unless noted below, each folder is an unchanged copy of the folder `test-vectors/` of its repository, with its own README and its own list of
checksums. The services have made them with their real handlers. All names, addresses and ids in them are invented there.

| Folder | Repository | Commit | What is in it |
|---|---|---|---|
| `agent-persona-v1` | `prefrontal` | `e4355ad1bd` (0.1.1, not under a tag yet) | the persona that works now beside the one that waits |
| `agent-configuration-v1` | `prefrontal` | after 0.1.2, before its tag: refusals say their `causes` | tools and flows of a Fonso, changing them, and every refusal |
| `agent-configuration-skills-v1` | `prefrontal` | the same | the list of the skills, choices, and a list that changes meanwhile |
| `worker-roles-v1` | `prefrontal` | `e4355ad1bd` (0.1.1, not under a tag yet) | whose roles the workers have |
| `plugin-access-v1` | `plexus`, there in `crates/plexus-module/tests/fixtures` | `plugin-access-v1.16` (`3a5cb63c5a344a8b8f5f22c998b46e87f2449737`) | which plugins a Fonso may use, and turning one on; `check.json` comes from the `plugin-access-v1.7` folder |
| `shared-permissions-writing-v1` | `plexus`, there in `crates/plexus-module/tests/fixtures` | the tag `shared-permissions-writing-v1.2` | a plugin that is turned on for all computers of a person |
| `ability-access-v1` | `cerebellum` | `ee00a3404af256385f93d231e3dcd7e449dc85a3` | abilities, what each may reach, and every refusal |
| `ability-access-grant-items-v1` | `cerebellum` | `44b969ca9bca80b2c8fcad4a87be9679195f47f3` | several abilities in one request; only the files read by the phone tests are copied |
| `ability-access-grant-items-v1-d7868ecf` | `cerebellum` | `d7868ecf52576040630a31986fdea19b7f50ea9f` | the older refusal when the confirmation cannot list the titles; the request is unchanged |
| `causes-cerebellum-v1-pretag` | `cerebellum` | not under a tag yet | answers about abilities that also say their reasons as `causes`; the page stays the same with and without them |
| `project-pack-v1` | `entorhinal` | `7d7a41504c8e017d854b5210feebddafd9cfe09b` | the memory pack of a project |
| `memory-pack-v1` | `entorhinal` | the same | the same in an older form |

`SHA256SUMS` has the checksums of all files in the folders: `shasum -a 256 -c SHA256SUMS`. When a service records new answers, copy
its folder anew, make the sums anew and change the commit here. Don't edit a file to make a test pass.

`tests/behaviour/pages.txt` has what the page makes of each answer to a question. What a save makes of the answers to changes stands
in `tests/behaviour/answers.rs`.

No answer of `session_data.read` with the section `meta` is recorded. The one in the tests is made up and says so.

`permissions-last-read-v1/revoke-shared-all-computers.json` is copied from the same path under `fixtures/` in `phone-permissions`,
located by `scripts/crate-folder.sh phone-permissions`. The Android makeup and core tests use the same copy. Its SHA-256 is
`e356fb77674ca10591494621eaeb88cdc3ad97d18c3af33968bea21a488e444e`.
