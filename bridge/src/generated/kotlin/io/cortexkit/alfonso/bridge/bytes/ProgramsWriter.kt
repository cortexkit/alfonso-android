// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InProgramsProgram as FlatInProgramsProgram
import io.cortexkit.alfonso.bridge.flat.InProgramsProgramVariant as FlatInProgramsProgramVariant
import io.cortexkit.alfonso.bridge.flat.InProgramsShown as FlatInProgramsShown
import io.cortexkit.alfonso.bridge.flat.InProgramsShownVariant as FlatInProgramsShownVariant
import io.cortexkit.alfonso.bridge.programs.Program as ProgramOfPrograms
import io.cortexkit.alfonso.bridge.programs.Shown as ShownOfPrograms

/** Each function puts one value into the buffer and returns its place there. */
internal class ProgramsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inProgramsProgram(from: ProgramOfPrograms): Int = when (from) {
        ProgramOfPrograms.ClaudeCode -> {
            FlatInProgramsProgram.startInProgramsProgram(to)
            FlatInProgramsProgram.addVariant(to, FlatInProgramsProgramVariant.ClaudeCode)
            FlatInProgramsProgram.endInProgramsProgram(to)
        }
        ProgramOfPrograms.Antigravity -> {
            FlatInProgramsProgram.startInProgramsProgram(to)
            FlatInProgramsProgram.addVariant(to, FlatInProgramsProgramVariant.Antigravity)
            FlatInProgramsProgram.endInProgramsProgram(to)
        }
        ProgramOfPrograms.OpenCode -> {
            FlatInProgramsProgram.startInProgramsProgram(to)
            FlatInProgramsProgram.addVariant(to, FlatInProgramsProgramVariant.OpenCode)
            FlatInProgramsProgram.endInProgramsProgram(to)
        }
        ProgramOfPrograms.Pi -> {
            FlatInProgramsProgram.startInProgramsProgram(to)
            FlatInProgramsProgram.addVariant(to, FlatInProgramsProgramVariant.Pi)
            FlatInProgramsProgram.endInProgramsProgram(to)
        }
        ProgramOfPrograms.ModelRunner -> {
            FlatInProgramsProgram.startInProgramsProgram(to)
            FlatInProgramsProgram.addVariant(to, FlatInProgramsProgramVariant.ModelRunner)
            FlatInProgramsProgram.endInProgramsProgram(to)
        }
        is ProgramOfPrograms.Other -> {
            val word = text(from.word)
            FlatInProgramsProgram.startInProgramsProgram(to)
            FlatInProgramsProgram.addVariant(to, FlatInProgramsProgramVariant.Other)
            FlatInProgramsProgram.addWord(to, word)
            FlatInProgramsProgram.endInProgramsProgram(to)
        }
    }

    fun inProgramsShown(from: ShownOfPrograms): Int = when (from) {
        is ShownOfPrograms.Card -> {
            val card = text(from.card.text)
            FlatInProgramsShown.startInProgramsShown(to)
            FlatInProgramsShown.addVariant(to, FlatInProgramsShownVariant.Card)
            FlatInProgramsShown.addCard(to, card)
            FlatInProgramsShown.endInProgramsShown(to)
        }
        is ShownOfPrograms.SignIn -> {
            val computer = text(from.computer.text)
            val signIn = text(from.signIn)
            FlatInProgramsShown.startInProgramsShown(to)
            FlatInProgramsShown.addVariant(to, FlatInProgramsShownVariant.SignIn)
            FlatInProgramsShown.addComputer(to, computer)
            FlatInProgramsShown.addSignIn(to, signIn)
            FlatInProgramsShown.endInProgramsShown(to)
        }
    }
}
