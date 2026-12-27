# Recorded answers about programs

Unchanged copies of five sets of Third-Party Harnesses (the repository `thalamus` at `8eeef9cb5e`, folder
`crates/thalamus-harness-module/test-vectors/`), under the same names. The service has made them with its real handlers. The
programs, paths and sign-ins in them are the recorder's own, and no real person's computer is in them. The README in each folder
says what every file is about, and is a part of the contract.

| Folder | What is in it |
|---|---|
| `thalamus-harness-install-v1.6` | status, installs and refusals, including the person's own Pi or OpenCode 2, a computer with only OpenCode 1, and what stops a download |
| `thalamus-harness-switched-off-v1` | the rows of a program that the person has switched off in the computer's settings |
| `thalamus-harness-install-phone-v1.1` | the same as a paired phone gets it, with the person's no and a check that couldn't be done |
| `thalamus-harness-not-installed-v1.1` | what is refused while a program is missing or broken, and which name the refusal has for it |
| `thalamus-causes-health-v1` | rows and refusals that also name their exact cause, from before the service's release has them. Only those that a phone reads; the bodies about the service's own health stay out |

Three things to know when reading them:

- The status and install handlers call OpenCode 2 `opencode`; a chat or import refusal calls it `opencode2`.
- The phone never calls `harness.remove`. Its files are here because their answer is a row like the others, and because `busy` was
  only recorded there.
- `serves-*.json` and `settings-describe.json` in the last set aren't answers that this crate asks for. The tests make sure
  that nothing is read into them.

`SHA256SUMS` has the checksums of all of them: `shasum -a 256 -c SHA256SUMS` in this folder. When the service records new ones,
copy the whole folder anew and make the sums anew. Don't edit a file to make a test pass.
