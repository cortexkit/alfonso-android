# Recorded profiles of a person

Unchanged copies from the service `entorhinal`, folder `user-profile-v1` of its test vectors, tag `user-profile-v1.2`, which it has made
with its real handler. The person, the projects and all ids in them are invented there. Its own README is part of the contract; what a
phone needs of it:

- Each file is one call with its answer. They belong together, in the order that `tests/behaviour/recorded.rs` has.
- A field that isn't set isn't in the answer. There is no default, and `null` clears.
- A token names a state of the whole profile, and means nothing else. It isn't a position in a journal.
- `user.set` writes one field, and for each field the last one wins.

`SHA256SUMS` in the folder is the source's own: `shasum -a 256 -c SHA256SUMS` there. When the service records new ones, copy the files
anew and change the name of the folder. Don't edit a file to make a test pass.
