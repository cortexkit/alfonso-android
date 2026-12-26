package io.cortexkit.alfonso.ui.things

import io.cortexkit.alfonso.bridge.context.Part
import io.cortexkit.alfonso.bridge.context.Stretch
import io.cortexkit.alfonso.ui.Share
import io.cortexkit.alfonso.ui.Tone

/** One color of the bar that shows what fills a chat's context. */
fun Stretch.shown(): Share = shareOf(part).copy(share = share.toFloat())

/** The same colors as in the iPhone's app: ink for what is always there, amber for what is remembered, moss for the talk, brick for what tools have brought. */
fun shareOf(part: Part?): Share = when (part) {
    Part.SystemPrompt -> Share(0f, Tone.Ink, 0.78f)
    Part.ToolDefinitions -> Share(0f, Tone.Ink, 0.45f)
    Part.RunnerNotes -> Share(0f, Tone.Ink, 0.62f)
    Part.Memory -> Share(0f, Tone.Amber)
    Part.ProjectDocs -> Share(0f, Tone.Amber, 0.62f)
    Part.UserProfile -> Share(0f, Tone.Amber, 0.36f)
    Part.Summaries -> Share(0f, Tone.Moss, 0.55f)
    Part.Reasoning -> Share(0f, Tone.Moss, 0.78f)
    Part.RecentMessages -> Share(0f, Tone.Moss)
    Part.YourMessages -> Share(0f, Tone.Moss, 0.9f)
    Part.Notices -> Share(0f, Tone.Moss, 0.4f)
    Part.ToolCalls -> Share(0f, Tone.Brick, 0.8f)
    Part.LastMessage -> Share(0f, Tone.Brick, 0.42f)
    is Part.Other, null -> Share(0f, Tone.Ink, 0.28f)
}
