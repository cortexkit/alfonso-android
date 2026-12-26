package io.cortexkit.alfonso.words

/** The question before a link opens whose words name another site than its address leads to. The wording comes from `link-words`. */
object LinkWords {
    /** "This link says …, but it leads to ….", with what the link's words say and where it leads. */
    fun saysButLeads(says: String, leads: String): Sentence = say(
        R.string.link_says_leads,
        nameOf(says) ?: Filling.Reported(says),
        nameOf(leads) ?: Filling.Reported(leads),
    )

    /** "Open …" on the button that opens the address after all. */
    fun open(leads: String): Sentence = say(R.string.link_open_leads, nameOf(leads) ?: Filling.Reported(leads))
}
