# Security

## Reporting a vulnerability

Report vulnerabilities privately through GitHub. On this repository's **Security** tab, choose [Report a vulnerability](https://github.com/cortexkit/alfonso-android/security/advisories/new). Do not open a public issue for a suspected vulnerability.

Say what you found, in which version of the app, on which phone and Android version, and how to reproduce it. A test, or the app's own demo, is enough. Leave out chats, files, keys and addresses, and please don't test against somebody else's computer or account.

## What the app is trusted to do

Alfonso for Android shows what a person's own computers say, and sends what the person decides. The computers run CortexKit; the app reaches them over encrypted connections, through CortexKit's relay when there is no direct way. The rules it keeps:

- **It decides nothing by itself.** Every fact on the screen is a computer's answer, and every change goes to a computer, which checks who asks and whether it's allowed. The app isn't that boundary.
- **A yes covers exactly what is on the screen.** Where the phone signs an approval, the app draws it from the bytes that it signs, not from a text that the computer sent beside them. What it can't read whole can only be declined. While a yes is on the screen, touches that come through another app's window don't count, and from Android 12 on, other apps can't lay a window over it.
- **The key for approvals stays in the phone's secure hardware.** It signs only after the person's fingerprint, face or screen lock, and Android's key store enforces that, not the app.
- **What a Fonso made can't reach the app.** A web page is shown in a process of its own, without a way to chats, the account or the phone's files. PDFs are read by a process that may do nothing else, and videos by Android's own player.
- **Notifications are sealed for the phone.** Google delivers them and can't read them.
- **Data stay on the phone.** They lie in the app's own folder, take part in no backup, and don't move to a new phone. The keys and the sign-in are also encrypted with a key of Android's key store.

## What it doesn't defend against

- **A phone that somebody else controls:** a rooted phone, a changed Android, or somebody who has the unlocked phone in their hand. They can read chats and write messages. Approvals that ask for the check still need it.
- **Accessibility services and keyboards** that the person has allowed. They see what is on the screen and what is typed.
- **A computer of one's own that was taken over.** It can show the app anything, and it already has what runs on it.

## Where to report what

Report a flaw in the connection in [Connected Devices](https://github.com/cortexkit/callosum/security), in approvals in [Approvals](https://github.com/cortexkit/cingulate/security), and in saved keys in the [Credential Vault](https://github.com/cortexkit/claustrum/security). If the app mishandles what it gets from them, report it here.
