// Made by rust/phone-mirror from rust/phone-store/src/sent.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** Why a `sent.db` was put aside. */
enum class Reason {
    /** It can't be read any more, or not all of it. */
    Damaged,

    /** It is a good file, but not one of this app. */
    Foreign,

    /** Android doesn't have the key any more that its secrets are sealed with. See `Sent::put_aside_without_key`. */
    KeyGone,

    /**
     * The account in it, or the phone's own keys, can't be opened any more, although the key for the secrets is the
     * right one. See `Sent::put_aside_without_account`.
     */
    AccountUnreadable,
}
