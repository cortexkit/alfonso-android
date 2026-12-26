# The app's signing certificate

`alfonso-android.cert.pem` is the public certificate that every released Alfonso for Android is signed with. Its SHA-256 digest is:

```
342c61275f6bfae53c8572014b2259beebffb135003cece9f274ac6a1c673c0d
```

A person's computers accept a phone only when its secure hardware confirms an app with the package name `io.cortexkit.alfonso` and this digest. The private key is not in this repository. Test builds use another package name and a throwaway key, and are never accepted as the released app.

## The private key

- **Where it is:** in CortexKit's credential vault on the release computer, and in that vault's encrypted backup. Google Play holds the only other copy, because Google signs what the store delivers.
- **Who uses it:** only the release step, for the package `io.cortexkit.alfonso`. It reads the key through a pipe. The key is never written to a file, printed, or given to a CI service.
- **What it may sign:** only a build that could go to everybody as it is. Never a debuggable one, and none with a test switch or a development address. Every package signed with this key counts as genuine on every phone, for good. So it's built on two machines that share nothing, both results are compared byte by byte (`scripts/compare-builds.py`), and the finished package is looked at (`scripts/check-app.py --release <number>`).
- **The key that uploads builds to Google Play is another one.** Google can replace that one when it is lost or leaked.

## If something happens to it

- **It is lost here:** restore it from the vault's backup. If that fails too, Google Play can still sign what the store delivers, but no build outside the store can be made any more.
- **Somebody else has it:** he can build an app that the computers accept as genuine. Make a new key, add its digest to the computers' list and to the website files, and move the app to it. Remove the old digest when the phones have updated.
- **Changing the key:** the computers and the website files get the new digest first, the app follows. Test the change on a real phone before a release, because Android may go on reporting the first certificate of an installed app.
