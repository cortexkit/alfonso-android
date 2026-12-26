package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.bytes.write

/**
 * A command whose end wasn't delivered yet, and whoever waits for it.
 *
 * @property endsWithItsCore it opens something that only the core can open which has made the page below it.
 * @property write its bytes, for a core that is the first to get it or for a later one.
 * @property then is called exactly once.
 */
internal class Sent(
    val id: Long,
    val keep: Keep,
    val isSecret: Boolean,
    val endsWithItsCore: Boolean,
    val write: (again: Boolean) -> ByteArray,
    val then: (End) -> Unit,
) {
    constructor(command: Command, then: (End) -> Unit) :
        this(command.id, command.kind.keep, command.kind.isSecret, command.kind.opensInItsCore || command.kind.keep == Keep.WithItsCore, { again -> command.copy(again = again).write() }, then)

    /** The core that has got it. 0 while none has. */
    var core = 0

    /** The core has replied, and the reply is on its way to whoever waits for it. */
    var isAnswered = false
}

private val Kind.opensInItsCore get() = this is Kind.Open && page.endsWithItsCore

/**
 * All commands whose end nobody has heard yet, in their order. A core that ends takes its list along, so without this one
 * a command could disappear without anybody hearing of it.
 *
 * A command stays until its end was delivered, and not only until the core has replied: the process can end between the two.
 *
 * It has no lock of its own. [Core] holds its lock during every call.
 */
internal class KeptCommands {
    private val sent = LinkedHashMap<Long, Sent>()

    /** Those that the next process has to know. Its screens open their pages by themselves. */
    val all: List<Sent> get() = sent.values.filter { it.keep != Keep.ToldAnew && it.keep != Keep.WithItsCore }

    /** Those that the next core has to get. */
    val unanswered: List<Sent> get() = sent.values.filterNot { it.isAnswered }

    /**
     * Returns those that end now, because the new one says all that they said. Whether the core has got them makes no
     * difference: an answer that still comes for one of them finds nobody.
     */
    fun add(new: Sent): List<Sent> {
        val replaced = if (new.keep is Keep.Newest) sent.values.filter { it.keep == new.keep && !it.isAnswered } else emptyList()
        replaced.forEach { it.isAnswered = true }
        sent[new.id] = new
        return replaced
    }

    /** Those of an earlier process come before all others. */
    fun addFirst(older: List<Sent>) {
        val newer = sent.values.toList()
        sent.clear()
        for (one in older + newer) sent[one.id] = one
    }

    /** Those that no other core can do. They have their end from now on, and whoever waits for it has to hear of it. */
    fun endWithTheirCore(): List<Sent> = unanswered.filter { it.endsWithItsCore }.onEach { it.isAnswered = true }

    /** Those that the new core was told in other words. They're done, and whoever waits for their end has to hear of it. */
    fun endWhatIsToldAnew(): List<Sent> = unanswered.filter { it.keep == Keep.ToldAnew }.onEach { it.isAnswered = true }

    /** The core has replied. Null for a command that nobody waits for any more, or that has its answer already. */
    fun answered(id: Long): Sent? = sent[id]?.takeUnless { it.isAnswered }?.also { it.isAnswered = true }

    /** The commands of an account that the phone has left. Nobody hears of them any more. */
    fun forget() = sent.clear()

    /** Its end was delivered. */
    fun remove(id: Long) {
        sent.remove(id)
    }
}
