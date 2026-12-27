// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InJoinAndroidAnswer as FlatInJoinAndroidAnswer
import io.cortexkit.alfonso.bridge.flat.InJoinAndroidAnswerVariant as FlatInJoinAndroidAnswerVariant
import io.cortexkit.alfonso.bridge.flat.InJoinGivenNames as FlatInJoinGivenNames
import io.cortexkit.alfonso.bridge.flat.InJoinSignInWith as FlatInJoinSignInWith
import io.cortexkit.alfonso.bridge.flat.InJoinSignInWithVariant as FlatInJoinSignInWithVariant
import io.cortexkit.alfonso.bridge.join.AndroidAnswer as AndroidAnswerOfJoin
import io.cortexkit.alfonso.bridge.join.GivenNames as GivenNamesOfJoin
import io.cortexkit.alfonso.bridge.join.SignInWith as SignInWithOfJoin

/** Each function puts one value into the buffer and returns its place there. */
internal class JoinWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inJoinGivenNames(from: GivenNamesOfJoin): Int {
        val byPerson = from.byPerson?.let { text(it) } ?: 0
        val maker = text(from.maker)
        val model = text(from.model)
        FlatInJoinGivenNames.startInJoinGivenNames(to)
        FlatInJoinGivenNames.addByPerson(to, byPerson)
        FlatInJoinGivenNames.addMaker(to, maker)
        FlatInJoinGivenNames.addModel(to, model)
        return FlatInJoinGivenNames.endInJoinGivenNames(to)
    }

    fun inJoinSignInWith(from: SignInWithOfJoin): Int = when (from) {
        is SignInWithOfJoin.Email -> {
            val address = text(from.address.text)
            FlatInJoinSignInWith.startInJoinSignInWith(to)
            FlatInJoinSignInWith.addVariant(to, FlatInJoinSignInWithVariant.Email)
            FlatInJoinSignInWith.addAddress(to, address)
            FlatInJoinSignInWith.endInJoinSignInWith(to)
        }
        SignInWithOfJoin.Passkey -> {
            FlatInJoinSignInWith.startInJoinSignInWith(to)
            FlatInJoinSignInWith.addVariant(to, FlatInJoinSignInWithVariant.Passkey)
            FlatInJoinSignInWith.endInJoinSignInWith(to)
        }
        SignInWithOfJoin.GitHub -> {
            FlatInJoinSignInWith.startInJoinSignInWith(to)
            FlatInJoinSignInWith.addVariant(to, FlatInJoinSignInWithVariant.GitHub)
            FlatInJoinSignInWith.endInJoinSignInWith(to)
        }
        SignInWithOfJoin.Google -> {
            FlatInJoinSignInWith.startInJoinSignInWith(to)
            FlatInJoinSignInWith.addVariant(to, FlatInJoinSignInWithVariant.Google)
            FlatInJoinSignInWith.endInJoinSignInWith(to)
        }
        SignInWithOfJoin.Apple -> {
            FlatInJoinSignInWith.startInJoinSignInWith(to)
            FlatInJoinSignInWith.addVariant(to, FlatInJoinSignInWithVariant.Apple)
            FlatInJoinSignInWith.endInJoinSignInWith(to)
        }
    }

    fun inJoinAndroidAnswer(from: AndroidAnswerOfJoin): Int = when (from) {
        is AndroidAnswerOfJoin.Passkey -> {
            val json = text(from.json.text)
            FlatInJoinAndroidAnswer.startInJoinAndroidAnswer(to)
            FlatInJoinAndroidAnswer.addVariant(to, FlatInJoinAndroidAnswerVariant.Passkey)
            FlatInJoinAndroidAnswer.addJson(to, json)
            FlatInJoinAndroidAnswer.endInJoinAndroidAnswer(to)
        }
        is AndroidAnswerOfJoin.Google -> {
            val token = text(from.token.text)
            FlatInJoinAndroidAnswer.startInJoinAndroidAnswer(to)
            FlatInJoinAndroidAnswer.addVariant(to, FlatInJoinAndroidAnswerVariant.Google)
            FlatInJoinAndroidAnswer.addToken(to, token)
            FlatInJoinAndroidAnswer.endInJoinAndroidAnswer(to)
        }
        AndroidAnswerOfJoin.Cancelled -> {
            FlatInJoinAndroidAnswer.startInJoinAndroidAnswer(to)
            FlatInJoinAndroidAnswer.addVariant(to, FlatInJoinAndroidAnswerVariant.Cancelled)
            FlatInJoinAndroidAnswer.endInJoinAndroidAnswer(to)
        }
        AndroidAnswerOfJoin.NotAvailable -> {
            FlatInJoinAndroidAnswer.startInJoinAndroidAnswer(to)
            FlatInJoinAndroidAnswer.addVariant(to, FlatInJoinAndroidAnswerVariant.NotAvailable)
            FlatInJoinAndroidAnswer.endInJoinAndroidAnswer(to)
        }
    }
}
