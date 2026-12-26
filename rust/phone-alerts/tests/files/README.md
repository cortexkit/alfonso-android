# The file of this version

`alerts-1.db` is an `alerts.db` of version 1, written by the app itself, with at least one line in each table. Version 1 is the only one so
far. A later version has to open this file with everything in it, and the tests in `versions.rs` say what that is. The keys, names and
texts are those of the tests, so they belong to nobody.

No app is released yet, so version 1 may still change. Then make the file anew: delete it, and run

    cargo test -p phone-alerts -- --ignored make_the_file_of_this_version

**This ends with the first release.** From then on files like this one are on people's phones. This one stays as it is, and each later
version gets a file of its own.
