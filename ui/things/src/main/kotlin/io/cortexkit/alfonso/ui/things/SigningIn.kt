package io.cortexkit.alfonso.ui.things

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.join.Address
import io.cortexkit.alfonso.bridge.join.AgainPage
import io.cortexkit.alfonso.bridge.join.Page
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.bridge.join.SignInWith
import io.cortexkit.alfonso.bridge.join.Trouble
import io.cortexkit.alfonso.bridge.join.Way
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.DigitsField
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.Field
import io.cortexkit.alfonso.ui.Logo
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Typed
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.JoinWords
import io.cortexkit.alfonso.words.R

// Signing in happens in two places: when the phone joins an account, and once more before the account is deleted. Both have these parts. The
// title, the words above them and what stands around them belong to each page.

/** The ways to sign in, the likeliest first: most people with an Android phone have a Google account. */
val ALL_WAYS = listOf(Way.Google, Way.GitHub, Way.Passkey, Way.Apple, Way.Email)

/** How many digits the code in the mail has. */
private const val DIGITS = 8

/**
 * A button for each way to sign in, and below them why the last try came to nothing, so that no button moves.
 *
 * For the way by mail the page opens an [AddressSheet] over itself.
 *
 * @param isAtAddress the sheet is open. It says by itself what has failed.
 * @param opensAddress the person wants the way by mail.
 * @param signsIn every other way.
 */
@Composable
fun WaysToSignIn(page: AgainPage.SignIn, isAtAddress: Boolean, opensAddress: () -> Unit, signsIn: (SignInWith) -> Unit, ways: List<Way> = ALL_WAYS) = Column {
    for (way in ways) {
        // Another way can be chosen while one is under way: somebody may have closed the browser that it waits for.
        val press = if (page.underWay == way) Press.UnderWay else Press.Yes
        val chooses = {
            when (way) {
                Way.Email -> opensAddress()
                Way.Google -> signsIn(SignInWith.Google)
                Way.GitHub -> signsIn(SignInWith.GitHub)
                Way.Passkey -> signsIn(SignInWith.Passkey)
                Way.Apple -> signsIn(SignInWith.Apple)
            }
        }
        MainButton(say(JoinWords.way(way)), chooses, press, ButtonLook.Plain, signOf(way), logoOf(way))
    }
    Failure(page.trouble?.takeUnless { isAtAddress }?.let { why(it) })
}

private fun logoOf(way: Way): Logo? = when (way) {
    Way.Google -> Logo.Google
    Way.GitHub -> Logo.GitHub
    Way.Apple -> Logo.Apple
    Way.Passkey, Way.Email -> null
}

private fun signOf(way: Way): Sign? = when (way) {
    Way.Passkey -> Sign.Key
    Way.Email -> Sign.Mail
    Way.Google, Way.GitHub, Way.Apple -> null
}

/** The sheet for the address to which the code goes. To be called behind the page, with an `if`. */
@Composable
fun AddressSheet(page: AgainPage.SignIn, closes: () -> Unit, signsIn: (SignInWith) -> Unit) {
    var typed by rememberSaveable { mutableStateOf(page.address?.text.orEmpty()) }
    val isUnderWay = page.underWay == Way.Email
    val sends = { if (typed.isNotBlank()) signsIn(SignInWith.Email(Address(typed.trim()))) }
    Sheet(
        closes, say(R.string.sign_in_email),
        foot = { MainButton(say(R.string.sign_in_email_send), sends, if (isUnderWay) Press.UnderWay else Press.Yes) },
    ) {
        // This address is a step of signing in, and can be typed again in a moment.
        Field(
            say(R.string.sign_in_way_email), typed, { typed = it }, wrong = page.trouble?.takeUnless { isUnderWay }?.let { why(it) },
            typed = Typed.Email, press = if (isUnderWay) Press.UnderWay else Press.Yes, isKept = true, onDone = sends, isFirst = true,
        )
    }
}

/**
 * The field for the digits from the mail, with what has failed below it, its button, and the ways out: another mail, or another address.
 *
 * @param begun what stands in the field at first, for a picture of the page.
 */
@Composable
fun CodeFromMail(page: AgainPage.EmailCode, enters: (Secret) -> Unit, sendsAgain: () -> Unit, changesAddress: () -> Unit, begun: String = "") = Column {
    var typed by rememberSaveable(page.address) { mutableStateOf(begun) }
    val missing = DIGITS - typed.length
    val press = when {
        page.checking -> Press.UnderWay
        page.sending -> Press.Not(say(R.string.code_sending))
        missing > 0 -> Press.Not(say(JoinWords.digitsMissing(missing)))
        else -> Press.Yes
    }
    val signsIn = { if (press == Press.Yes) enters(Secret(typed)) }
    DigitsField(say(R.string.code_title), DIGITS, typed, { typed = it }, page.trouble?.let { why(it) }, onDone = signsIn, isFirst = true)
    MainButton(say(R.string.code_sign_in), signsIn, press)
    val wait = timed(isSteady = true) { now -> JoinWords.code(page.first(), now) }
    val again = when {
        page.sending -> Press.UnderWay
        wait != null -> Press.Not(wait)
        else -> Press.Yes
    }
    RowsCard {
        ActionRow(say(R.string.code_no_email), Action.Button(say(R.string.code_send_again), again, onPress = sendsAgain))
        ActionRow(say(R.string.code_wrong_address), Action.Button(say(R.string.code_change), onPress = changesAddress))
    }
}

/** Why the last try came to nothing. It can name the moment from which the next one works, and "on Saturday at 16:05" becomes "at 16:05" after midnight. */
@Composable
private fun why(trouble: Trouble): Words? {
    val clock = clock()
    return timed { now -> JoinWords.trouble(trouble, now, clock) }
}

/** The page of the first sign-in, for its words. */
private fun AgainPage.EmailCode.first() = Page.EmailCode(address, sendAgainAt, sending, checking, trouble)

/** What the first sign-in has in common with every later one. */
fun Page.SignIn.again() = AgainPage.SignIn(underWay, address, trouble)
fun Page.EmailCode.again() = AgainPage.EmailCode(address, sendAgainAt, sending, checking, trouble)
