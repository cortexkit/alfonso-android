// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InJoinAndroidAnswer as FlatInJoinAndroidAnswer
import io.cortexkit.alfonso.bridge.flat.InJoinAndroidAnswerVariant as FlatInJoinAndroidAnswerVariant
import io.cortexkit.alfonso.bridge.flat.InJoinGivenNames as FlatInJoinGivenNames
import io.cortexkit.alfonso.bridge.flat.InJoinSignInWith as FlatInJoinSignInWith
import io.cortexkit.alfonso.bridge.flat.InJoinSignInWithVariant as FlatInJoinSignInWithVariant
import io.cortexkit.alfonso.bridge.join.Address as AddressOfJoin
import io.cortexkit.alfonso.bridge.join.AndroidAnswer as AndroidAnswerOfJoin
import io.cortexkit.alfonso.bridge.join.GivenNames as GivenNamesOfJoin
import io.cortexkit.alfonso.bridge.join.Secret as SecretOfJoin
import io.cortexkit.alfonso.bridge.join.SignInWith as SignInWithOfJoin

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class JoinUpReader(private val all: UpReader) {

    fun inJoinGivenNames(from: FlatInJoinGivenNames): GivenNamesOfJoin = GivenNamesOfJoin(
        byPerson = from.byPerson(),
        maker = from.maker(),
        model = from.model(),
    )

    fun inJoinSignInWith(from: FlatInJoinSignInWith): SignInWithOfJoin = when (val variant = from.variant()) {
        FlatInJoinSignInWithVariant.Email -> SignInWithOfJoin.Email(address = AddressOfJoin(from.address()))
        FlatInJoinSignInWithVariant.Passkey -> SignInWithOfJoin.Passkey
        FlatInJoinSignInWithVariant.GitHub -> SignInWithOfJoin.GitHub
        FlatInJoinSignInWithVariant.Google -> SignInWithOfJoin.Google
        FlatInJoinSignInWithVariant.Apple -> SignInWithOfJoin.Apple
        else -> throw BadBytes("SignInWithOfJoin $variant")
    }

    fun inJoinAndroidAnswer(from: FlatInJoinAndroidAnswer): AndroidAnswerOfJoin = when (val variant = from.variant()) {
        FlatInJoinAndroidAnswerVariant.Passkey -> AndroidAnswerOfJoin.Passkey(json = SecretOfJoin(from.json()))
        FlatInJoinAndroidAnswerVariant.Google -> AndroidAnswerOfJoin.Google(token = SecretOfJoin(from.token()))
        FlatInJoinAndroidAnswerVariant.Cancelled -> AndroidAnswerOfJoin.Cancelled
        FlatInJoinAndroidAnswerVariant.NotAvailable -> AndroidAnswerOfJoin.NotAvailable
        else -> throw BadBytes("AndroidAnswerOfJoin $variant")
    }
}
