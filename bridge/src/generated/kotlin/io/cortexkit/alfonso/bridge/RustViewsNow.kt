// Made by rust/phone-mirror from rust/phone-views/src/now.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** Where a Fonso is by the computers that answer at this moment. */
data class WhereNow(
    /**
     * The computer that has it, by the id with which the computers speak about each other. It can be one that this
     * phone isn't paired with. **`null` as soon as anything speaks against it:** no computer that answers is sure, two
     * of them disagree, or a silent one has said last that the Fonso has moved on.
     */
    val on: String?,
    /** The move to another computer that is under way, by the word of one that answers. */
    val moves: OnTheWay?,
)

/** A move of a Fonso from one computer to another. */
data class OnTheWay(
    /** What both computers call it. */
    val cut: String,
    /**
     * The computer that it leaves, by the id as in [WhereNow.on]. `null` when nobody has said yet what that computer
     * calls itself.
     */
    val from: String?,
    /** The one that it goes to. `null` for the same reason. */
    val to: String?,
    /** What the person calls that one, or what it calls itself if this phone isn't paired with it. */
    val toName: ComputerName?,
)
