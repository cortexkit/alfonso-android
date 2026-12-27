// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.flat.InProgramsProgram as FlatInProgramsProgram
import io.cortexkit.alfonso.bridge.flat.InProgramsProgramVariant as FlatInProgramsProgramVariant
import io.cortexkit.alfonso.bridge.flat.InProgramsShown as FlatInProgramsShown
import io.cortexkit.alfonso.bridge.flat.InProgramsShownVariant as FlatInProgramsShownVariant
import io.cortexkit.alfonso.bridge.programs.Button as ButtonOfPrograms
import io.cortexkit.alfonso.bridge.programs.CardId as CardIdOfPrograms
import io.cortexkit.alfonso.bridge.programs.Program as ProgramOfPrograms
import io.cortexkit.alfonso.bridge.programs.Shown as ShownOfPrograms

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ProgramsUpReader(private val all: UpReader) {

    fun inProgramsProgram(from: FlatInProgramsProgram): ProgramOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsProgramVariant.ClaudeCode -> ProgramOfPrograms.ClaudeCode
        FlatInProgramsProgramVariant.Antigravity -> ProgramOfPrograms.Antigravity
        FlatInProgramsProgramVariant.OpenCode -> ProgramOfPrograms.OpenCode
        FlatInProgramsProgramVariant.Pi -> ProgramOfPrograms.Pi
        FlatInProgramsProgramVariant.ModelRunner -> ProgramOfPrograms.ModelRunner
        FlatInProgramsProgramVariant.Other -> ProgramOfPrograms.Other(word = from.word())
        else -> throw BadBytes("ProgramOfPrograms $variant")
    }

    fun inProgramsButton(number: Int): ButtonOfPrograms = ButtonOfPrograms.entries[number]

    fun inProgramsShown(from: FlatInProgramsShown): ShownOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsShownVariant.Card -> ShownOfPrograms.Card(card = CardIdOfPrograms(from.card()))
        FlatInProgramsShownVariant.SignIn -> ShownOfPrograms.SignIn(computer = ComputerKey(from.computer()), signIn = from.signIn())
        else -> throw BadBytes("ShownOfPrograms $variant")
    }
}
