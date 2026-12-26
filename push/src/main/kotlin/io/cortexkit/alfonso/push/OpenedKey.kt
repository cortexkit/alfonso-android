package io.cortexkit.alfonso.push

/**
 * The key of the alerts' file as Android has opened it, for as long as the process lives. Android needs up to 300 ms for a key on a cheap
 * phone, and several alerts often come one after the other.
 *
 * @param unwrap has Android open a wrapped key. Null when it can't.
 */
internal class OpenedKey(private val unwrap: (ByteArray) -> ByteArray?) {
    private var wrapped: ByteArray? = null
    private var opened: ByteArray? = null

    /** The opened one of this. It's only to be read, and wiped by [forget]. */
    @Synchronized
    fun of(wrapped: ByteArray?): ByteArray? {
        if (wrapped == null) return null
        if (opened == null || !wrapped.contentEquals(this.wrapped)) {
            forget()
            opened = unwrap(wrapped)
            this.wrapped = wrapped
        }
        // A copy, because Android can ask for memory while an alert is being opened.
        return opened?.copyOf()
    }

    /** Leaves nothing of it in memory. */
    @Synchronized
    fun forget() {
        opened?.fill(0)
        opened = null
        wrapped = null
    }
}
