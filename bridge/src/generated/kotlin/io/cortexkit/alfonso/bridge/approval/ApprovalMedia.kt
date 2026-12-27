// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/media.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

/** The media kinds that the Spending Tracker can name. */
enum class MediaKind {
    /** A still image. */
    Image,

    /** A video. */
    Video,

    /** Text spoken aloud. */
    Speech,

    /** Speech written as text. */
    Transcription,

    /** Music. */
    Music,
}

/** Why the Spending Tracker asked on a media card. */
enum class MediaReason {
    /** No allowance matches the request: it asks every time (`"default_ask"`). */
    DefaultAsk,

    /** The deciding rule asks every time (`"rule_ask"`). */
    RuleAsk,

    /** The deciding media allowance would be exceeded (`"allowance"`). */
    Allowance,

    /** Only an ordinary spending limit would be exceeded (`"limit"`). */
    Limit,
}

/**
 * The typed facts of a media spending card, read from `scope` exactly as the tracker filed them.
 *
 * The card's own title, prompt, fact list and option labels are not on the page beside these: the app builds its
 * sentences from these facts and its own display names. An id (`agent_id`, `project_id`, `workspace_id`, `rule_id`, a
 * rule or limit's `id`) is only a lookup key and is never shown raw; a name the app doesn't know gets a neutral word
 * instead.
 */
data class Media(
    /** The Fonso whose spending it is (`scope.agent_id`). A lookup key for its display name. */
    val agentId: String,
    /** The project it belongs to, if any. A lookup key for its display name. */
    val projectId: String?,
    /** The workspace it belongs to, if any. A lookup key for its display name. */
    val workspaceId: String?,
    /** The tracker's id for this request. Never shown. */
    val requestId: String?,
    /** The kind of media it makes. */
    val kind: MediaKind,
    /** The output in the tracker's words, such as "one 10-second video". Draw as plain text, never Markdown. */
    val output: CardText,
    /** The provider as filed. Draw as plain text (or under a display name the app knows for it). */
    val provider: CardText,
    /** The model as filed. Draw as plain text. */
    val model: CardText,
    /** The estimated cost in US dollar billionths (nanodollars). */
    val estimateNanos: Long,
    /**
     * The filed maximum (`max_cost_nanos`), if filed. When absent the estimate is what is set aside. Neither this nor
     * `reservation_nanos` is a cap on what the provider charges.
     */
    val maximumNanos: Long?,
    /** Why the tracker asked. */
    val reason: MediaReason,
    /**
     * The rule that decided to ask: `Some` exactly for [MediaReason.RuleAsk] and [MediaReason.Allowance]. Its
     * [MediaRule.ruleId] is `scope.media.rule_id`.
     */
    val rule: MediaRule?,
    /** The media allowances that this request would cross, as filed. */
    val allowances: List<MediaRule>,
    /** The ordinary spending limits that this request would cross, as filed. */
    val limits: List<MediaLimit>,
)

/** A media rule as filed: the deciding rule ([Media.rule]) or one crossed allowance ([Media.allowances]). */
data class MediaRule(
    /**
     * The rule's id: the tracker's `rule_id` of the deciding rule, or the allowance's own `rule_id`. Never shown raw.
     */
    val ruleId: String,
    /** Whom it covers: `"alfonso"`, `"project"`, `"workspace"` or `"overall"`. */
    val scope: String,
    /** The id of whom it covers: `null` only for `"overall"`. A lookup key, never shown raw. */
    val id: String?,
    /** The media kind it covers: one of the five kind words or `"media"` for all generated media. */
    val covers: String,
    /** `"ask"` (only on [Media.rule]) or `"limit"` (every entry in [Media.allowances]). */
    val mode: String,
    /** `"day"`, `"month"` or `"once"` for a limit rule; `null` for an `"ask"` rule. */
    val period: String?,
    /** The allowance in US dollar billionths: `null` on an `"ask"` rule, `Some` otherwise. */
    val limitNanos: Long?,
    /** What was spent when it was filed, in US dollar billionths, if filed. */
    val spentNanos: Long?,
    /** What was left when it was filed, in US dollar billionths, if filed. */
    val remainingNanos: Long?,
)

/** An ordinary spending limit that the request would cross, as filed. */
data class MediaLimit(
    /** Whose limit it is: `"alfonso"`, `"project"`, `"sign_in"` or `"overall"`. */
    val scope: String,
    /**
     * The id of whom it belongs to: `null` only for `"overall"`. A sign-in's id is never shown, and no id is shown raw.
     */
    val id: String?,
    /** `"day"` or `"month"`. */
    val period: String,
    /** The limit in US dollar billionths. */
    val limitNanos: Long,
    /** What was spent when it was filed, in US dollar billionths, if filed. */
    val spentNanos: Long?,
    /** What was left when it was filed, in US dollar billionths. */
    val remainingNanos: Long,
    /** When the limit window resets, in Unix milliseconds, if filed. */
    val resetsAtMs: Long?,
    /**
     * Members a newer tracker added to this limit that this version doesn't know, as JSON text with every object's keys
     * sorted (`null` if there are none). Never shown, but part of the facts, so a change to one makes a changed card.
     * Another spelling of a known limit member is refused instead of kept here.
     */
    val extensions: String?,
)
