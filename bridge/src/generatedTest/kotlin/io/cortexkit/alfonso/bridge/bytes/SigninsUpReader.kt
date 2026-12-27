// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.flat.InSigninsAction as FlatInSigninsAction
import io.cortexkit.alfonso.bridge.flat.InSigninsActionVariant as FlatInSigninsActionVariant
import io.cortexkit.alfonso.bridge.flat.InSigninsPlace as FlatInSigninsPlace
import io.cortexkit.alfonso.bridge.flat.InSigninsSeen as FlatInSigninsSeen
import io.cortexkit.alfonso.bridge.signins.Action as ActionOfSignins
import io.cortexkit.alfonso.bridge.signins.Cost as CostOfSignins
import io.cortexkit.alfonso.bridge.signins.Place as PlaceOfSignins
import io.cortexkit.alfonso.bridge.signins.Seen as SeenOfSignins

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class SigninsUpReader(private val all: UpReader) {
    private val inSigninsSeenPlace = FlatInSigninsPlace()

    fun inSigninsPlace(from: FlatInSigninsPlace): PlaceOfSignins = PlaceOfSignins(
        computer = ComputerKey(from.computer()),
        id = from.id(),
        nth = from.nth(),
    )

    fun inSigninsSeen(from: FlatInSigninsSeen): SeenOfSignins = SeenOfSignins(
        place = inSigninsPlace(from.place(inSigninsSeenPlace)),
        revision = from.revision(),
    )

    fun inSigninsAction(from: FlatInSigninsAction): ActionOfSignins = when (val variant = from.variant()) {
        FlatInSigninsActionVariant.ClearCondition -> ActionOfSignins.ClearCondition(confirmed = from.confirmed())
        FlatInSigninsActionVariant.TurnBackOn -> ActionOfSignins.TurnBackOn
        FlatInSigninsActionVariant.SignOut -> ActionOfSignins.SignOut
        FlatInSigninsActionVariant.KeepOnlyHere -> ActionOfSignins.KeepOnlyHere
        FlatInSigninsActionVariant.ShareAgain -> ActionOfSignins.ShareAgain
        FlatInSigninsActionVariant.Delete -> ActionOfSignins.Delete
        FlatInSigninsActionVariant.RemoveAccess -> ActionOfSignins.RemoveAccess(text = from.text())
        else -> throw BadBytes("ActionOfSignins $variant")
    }

    fun inSigninsCost(number: Int): CostOfSignins = CostOfSignins.entries[number]
}
