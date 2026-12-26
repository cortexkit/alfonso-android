# What is in WebRTC's native file

`io.github.webrtc-sdk:android` brings one native file and no license text. `parts.json` lists what the file is made of, with the texts beside it, and `scripts/licenses.py` puts all of it on the app's page with the licenses as soon as the app has the library. Each text is an unchanged copy of the part's license file at the version that `source` names. Where only single files have other terms (`libc++-ryu`, `libc++-unicode`), it's the comment at their top.

The list is for **one version**. With any other version, or another file under the same version, `licenses.py` and its test refuse, and somebody has to look again.

## How it was made, for 150.7871.10

1. **The commit.** The release page of `webrtc-sdk/android` names it: `webrtc-sdk/webrtc` 45da21b2e48019b9b7c4ef158e73aad7cfb7793e. The native files of that release are the same as those in Maven's package, byte by byte. (Only `classes.jar` differs.)
2. **The parts.** On a Linux server: `gclient sync` at that commit with `target_os = ['android']`, then `gn gen` with the arguments of the release. They stand in `scripts/build.py` of `webrtc-sdk/webrtc-build` at the tag `m150.7871.10` and in `tools_webrtc/android/build_aar.py`. Once each for arm64, arm and x64. `gn desc <folder> '*' --format=json`, followed from `//sdk/android:libjingle_peerconnection_so` through everything that is linked and not through the tools of the build, gives the source files.
3. **The headers.** The compiler, asked only which files it reads (`clang -M`) for each of those sources, showed no further part.
4. **Single files with other terms.** The first 90 lines of all these files were searched for copyright lines and for the words of the known licenses.
5. **The texts.** Compared with the list that Alfonso for iPhone has for its own WebRTC (`licenses/components.json` in the repository `alfonso-ios`). Where the part and its text are the same, that text was taken.

`tools_webrtc/libs/generate_licenses.py` in WebRTC makes a similar list. It leaves out `libaom-vector`, `libaom-fastfeat`, `libc++-ryu`, `libc++-unicode`, `chromium`, and the work of LiveKit and Shiguredo in this edition of WebRTC (`webrtc-notice.txt`).

## How sure it is

- The commit and the arguments are those of the release. The library wasn't built again and compared.
- The list names what the linker is given. It throws away what nobody calls, so the file can hold **less** than the list says, and `perfetto` has left no trace in it. More than the list it can't hold, apart from a mistake in step 4.
- **`libjpeg-turbo` is left out on purpose.** The linker is given it, too, but whoever uses it also gets its table of error messages, and none of those words is in the file for any processor.
- `bionic` stands for the few lines of Android's NDK with which every native library begins and ends.
- The iPhone's list has Protocol Buffers, utf8_range, SFrame, CXX and Rust's libraries. None of them is linked here.

## When the version changes

1. Do the five steps for the new release. Compare the parts with `parts.json`, and each text with the file at the new commit.
2. Write version, `sha256` (of the package, as in `gradle/verification-metadata.xml`), `source` and texts anew.
3. A license that isn't in `app/allowed-licenses.txt` is a decision: read it first.
4. `scripts/tests/test_licenses.py`, and `scripts/licenses.py write` on a build server if the app has the library.
