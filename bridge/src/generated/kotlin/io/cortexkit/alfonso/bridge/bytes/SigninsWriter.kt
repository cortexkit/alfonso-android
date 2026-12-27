// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InSigninsAction as FlatInSigninsAction
import io.cortexkit.alfonso.bridge.flat.InSigninsActionVariant as FlatInSigninsActionVariant
import io.cortexkit.alfonso.bridge.flat.InSigninsPlace as FlatInSigninsPlace
import io.cortexkit.alfonso.bridge.flat.InSigninsSeen as FlatInSigninsSeen
import io.cortexkit.alfonso.bridge.signins.Action as ActionOfSignins
import io.cortexkit.alfonso.bridge.signins.Place as PlaceOfSignins
import io.cortexkit.alfonso.bridge.signins.Seen as SeenOfSignins

/** Each function puts one value into the buffer and returns its place there. */
internal class SigninsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inSigninsPlace(from: PlaceOfSignins): Int {
        val computer = text(from.computer.text)
        val id = text(from.id)
        FlatInSigninsPlace.startInSigninsPlace(to)
        FlatInSigninsPlace.addComputer(to, computer)
        FlatInSigninsPlace.addId(to, id)
        FlatInSigninsPlace.addNth(to, from.nth)
        return FlatInSigninsPlace.endInSigninsPlace(to)
    }

    fun inSigninsSeen(from: SeenOfSignins): Int {
        val place = inSigninsPlace(from.place)
        FlatInSigninsSeen.startInSigninsSeen(to)
        FlatInSigninsSeen.addPlace(to, place)
        FlatInSigninsSeen.addRevision(to, from.revision)
        return FlatInSigninsSeen.endInSigninsSeen(to)
    }

    fun inSigninsAction(from: ActionOfSignins): Int = when (from) {
        is ActionOfSignins.ClearCondition -> {
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.ClearCondition)
            FlatInSigninsAction.addConfirmed(to, from.confirmed)
            FlatInSigninsAction.endInSigninsAction(to)
        }
        ActionOfSignins.TurnBackOn -> {
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.TurnBackOn)
            FlatInSigninsAction.endInSigninsAction(to)
        }
        ActionOfSignins.SignOut -> {
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.SignOut)
            FlatInSigninsAction.endInSigninsAction(to)
        }
        ActionOfSignins.KeepOnlyHere -> {
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.KeepOnlyHere)
            FlatInSigninsAction.endInSigninsAction(to)
        }
        ActionOfSignins.ShareAgain -> {
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.ShareAgain)
            FlatInSigninsAction.endInSigninsAction(to)
        }
        ActionOfSignins.Delete -> {
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.Delete)
            FlatInSigninsAction.endInSigninsAction(to)
        }
        is ActionOfSignins.RemoveAccess -> {
            val text = text(from.text)
            FlatInSigninsAction.startInSigninsAction(to)
            FlatInSigninsAction.addVariant(to, FlatInSigninsActionVariant.RemoveAccess)
            FlatInSigninsAction.addText(to, text)
            FlatInSigninsAction.endInSigninsAction(to)
        }
    }
}
