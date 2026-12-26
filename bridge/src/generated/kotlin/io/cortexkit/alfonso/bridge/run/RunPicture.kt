// Made by rust/phone-mirror from rust/phone-run/src/picture.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.run

import io.cortexkit.alfonso.bridge.OwnWords

/** The picture of a run. It never changes: a new answer makes a new one. */
data class Picture(
    /** The cards in the order in which they are read out: row by row, and each from left to right. */
    val cards: List<Card>,
    /** The lines between them. They are drawn below the cards. */
    val lines: List<Line>,
    /** The grounds on which some of them stand. They are drawn below the lines. */
    val grounds: List<Ground>,
    /** How wide it is. */
    val width: Float,
    /** How high it is. */
    val height: Float,
    /** Where a page opens that hasn't shown this run yet. */
    val opens: Opens,
    /**
     * The middle of each card that runs or waits for an answer, from the top. **"What's running" is offered as long as
     * there's one and none of them is in sight at a size at which its words are drawn,** which is from a third on. A
     * tap on it leads where [Picture.opens] says.
     */
    val whatsRunning: List<Point>,
)

/** Where a page opens. */
sealed interface Opens {
    /** At this card, the topmost one that runs or waits for an answer. "What's running" leads there, too. */
    data class Card(
        /** Its place in the list of the cards. */
        val card: Long,
    ) : Opens

    /** At the top, because nothing runs, with this place from left to right in the middle. */
    data class Top(
        /** The middle of the first row. */
        val middle: Float,
    ) : Opens
}

/** A line from a step to one that needed it. */
data class Line(
    /** The card from which it leads. */
    val from: Long,
    /** The card to which it leads. */
    val to: Long,
    /** The four points of a cubic curve. */
    val points: List<Point>,
    /** It's drawn dashed: the steps wait for each other in a circle, and here it was cut. No computer sends that. */
    val isDashed: Boolean,
)

/** The common ground of the steps of one round or one slice. */
data class Ground(
    /** Its name, that of the round or the slice. */
    val name: OwnWords,
    /** Where it is. */
    val place: Rect,
)
