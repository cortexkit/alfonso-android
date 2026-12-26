// Made by rust/phone-mirror from rust/phone-chat/src/step/beside.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

/** How the detail stands that the maker's page of a call shows. */
enum class DetailState {
    /** The page has none, or needs none. */
    None,

    /** It's on its way. The page shows what is there. */
    Reading,

    /** It's here. */
    Here,

    /**
     * It couldn't be read. `StepAct::Again` tries it once more, and so does the page itself when the computer is back.
     */
    Failed,
}
