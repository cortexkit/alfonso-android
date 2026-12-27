package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.VaultCode
import io.cortexkit.alfonso.bridge.approval.ForGood
import io.cortexkit.alfonso.bridge.approval.NoCheck
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.approval.SignedLine
import io.cortexkit.alfonso.bridge.signed.Computer
import io.cortexkit.alfonso.bridge.signed.Lasts
import io.cortexkit.alfonso.bridge.signed.OnlyNo
import io.cortexkit.alfonso.bridge.signed.Permission
import io.cortexkit.alfonso.bridge.signed.TimeState

/** Wording for permissions, signing and checks on screens that do not have an approval page. */
object OutsideApprovalWords {
    /** Why Android can't check that it's the person. */
    internal fun noCheck(why: NoCheck): Sentence = when (why) {
        NoCheck.NoScreenLock -> say(R.string.line_no_screen_lock)
        NoCheck.NoFinger -> say(R.string.approvals_no_finger)
        NoCheck.NoSensor -> say(R.string.approvals_no_sensor)
        NoCheck.KeyGone -> say(R.string.line_key_gone)
        NoCheck.Other -> say(R.string.line_no_check)
    }

    /** "On studio and home-pc". With more than three it's "On studio, home-pc and 2 more", and a tap shows all of them. Never "all". */
    fun computers(permission: ForGood, areAll: Boolean = false): Sentence? = on(permission.permission.computers, areAll)

    /** What stands on the main button when it has no words of the card. It names what this phone has. */
    fun allowWith(means: Means): Sentence = when (means) {
        Means.Fingerprint -> say(R.string.check_allow_fingerprint)
        Means.Face -> say(R.string.check_allow_face)
        Means.ScreenLock -> say(R.string.check_allow_screen_lock)
    }

    /** That earlier permissions end with this one. Null when none does. */
    fun replaces(permission: Permission): Sentence? =
        if (permission.replaces.isEmpty()) null else count(R.plurals.permission_replaces, permission.replaces.size.toLong())

    /** How long a yes lasts, as a choice and as a fact. */
    fun lasts(lasts: Lasts, now: Long, clock: Clock): Timed = when (lasts) {
        Lasts.Once -> say(R.string.lasts_once).always()
        Lasts.Day -> say(R.string.lasts_day).always()
        is Lasts.Hour, Lasts.HourFromNow -> say(R.string.lasts_hour).always()
        is Lasts.Until -> clock.near(lasts.endsAtMs, now).let { Timed(say(R.string.lasts_until, Filling.Time(it.text)), it.changesAt) }
        Lasts.UntilRevoked -> say(R.string.lasts_revoked).always()
        Lasts.WhileInstalled -> say(R.string.lasts_installed).always()
    }

    /** "Only GET and HEAD requests". Null when there's no such limit. */
    fun methods(methods: List<String>): Sentence? = listed(methods.mapNotNull(::nameOf))?.let { say(R.string.only_methods, it) }

    /**
     * "On studio and home-pc": where something counts that is signed for several computers. They are named and never only counted. Null
     * without any.
     *
     * @param areAll whether all of them are named. Otherwise it's "On studio, home-pc and 2 more" when there are more than three.
     */
    internal fun on(computers: List<Computer>, areAll: Boolean): Sentence? = where(computers, areAll)?.let { say(R.string.perm_sheet_on, it) }

    internal fun where(computers: List<Computer>, areAll: Boolean): Filling? {
        val names = computers.map { computer ->
            val name = nameOf(computer.name) ?: words(R.string.another_computer)
            if (computer.needsId) nameOf(computer.shortId)?.let { words(R.string.computer_marked, name, it) } ?: name else name
        }
        if (areAll || names.size <= MOST_NAMED) return listed(names)
        return words(R.string.perm_sheet_and_more, words(R.string.list_comma, names[0], names[1]), number((names.size - 2).toLong()))
    }

    private const val MOST_NAMED = 3

    /** Why this phone can't sign for a computer or its vault. */
    fun notHere(why: NotHere, vault: ComputerName?, computer: ComputerName?): Sentence = when (why) {
        NotHere.Preparing -> say(R.string.here_preparing, computer.inside())
        NotHere.NoScreenLock -> say(R.string.here_no_lock)
        NotHere.NoFinger -> say(R.string.approvals_no_finger)
        NotHere.NoSensor -> say(R.string.approvals_no_sensor)
        NotHere.NotAccepted -> say(R.string.here_not_accepted, computer.inside())
        NotHere.NotAcceptedAtTheVault -> say(R.string.here_not_accepted, vault.inside())
        NotHere.VaultTakesNoPhones -> say(R.string.here_no_phones, (vault ?: computer).inside())
        NotHere.VaultRefusesThisPhone -> say(R.string.here_refused)
        // The command for it stands below, with this phone's fingerprint.
        is NotHere.VaultWantsAWord -> say(R.string.here_confirm, (vault ?: computer).inside())
        NotHere.VaultIsElsewhere -> say(R.string.here_elsewhere)
        NotHere.VaultIsAway -> say(R.string.here_away, vault.first())
    }

    /** Why the permission can only be declined, whatever the person does. */
    fun onlyNo(why: OnlyNo): Sentence = when (why) {
        is OnlyNo.Unreadable, OnlyNo.Choices -> say(R.string.no_unreadable)
        is OnlyNo.Contradiction -> say(R.string.no_contradicts)
        OnlyNo.HiddenCharacters -> say(R.string.only_hidden)
        OnlyNo.HiddenValue -> say(R.string.no_hidden_value)
        is OnlyNo.UnknownWord, OnlyNo.NewerVersion -> say(R.string.no_newer)
        OnlyNo.MoreThanShown -> say(R.string.no_more_than_shown)
        OnlyNo.NeedsMore -> say(R.string.no_needs_more)
        is OnlyNo.TooManyThings -> say(R.string.no_too_many, number(why.number))
        OnlyNo.OtherComputer -> say(R.string.no_other_computer)
        OnlyNo.OtherVault -> say(R.string.no_other_vault)
        OnlyNo.NoFonso -> say(R.string.no_fonso)
    }

    /** What has just happened to the yes. */
    fun line(line: SignedLine, computer: ComputerName?, vault: ComputerName?): Sentence = when (line) {
        SignedLine.ChangedMeanwhile -> say(R.string.signed_changed)
        SignedLine.WrongSignature -> say(R.string.signed_wrong)
        SignedLine.CannotBeWritten -> say(R.string.signed_cannot)
        is SignedLine.Time -> time(line.timing.state)
        SignedLine.NotVerified -> say(R.string.signed_not_verified)
        is SignedLine.VaultNotAllowed -> say(if (line.granted.isEmpty()) R.string.signed_vault_refused else R.string.signed_vault_not_all)
        is SignedLine.VaultRefused -> say(R.string.nothing_allowed, Filling.Words(code(line.code, vault)))
        SignedLine.VaultNotReached -> say(R.string.signed_vault_away)
        SignedLine.TapNotSetUp -> say(R.string.signed_tap_not_set_up, computer.inside())
    }

    /** Why something can't be signed at this moment. */
    internal fun time(state: TimeState): Sentence = when (state) {
        TimeState.CheckClock -> say(R.string.signed_check_clock)
        TimeState.PermissionOver -> say(R.string.signed_permission_over)
        TimeState.DeliveryOver -> say(R.string.signed_delivery_over)
        // By the time that it's read, the time can be right again. Then nothing has happened, and the person tries once more.
        TimeState.Open -> say(R.string.line_not_answered)
        TimeState.RequestOver -> say(R.string.code_expired)
    }

    /** What a vault says when it refuses. The words of new codes never reach the screen. */
    fun code(code: VaultCode, vault: ComputerName?): Sentence = when (code) {
        VaultCode.ApprovalInvalid -> say(R.string.code_invalid)
        VaultCode.PhoneNotRegistered -> say(R.string.code_no_keys)
        VaultCode.PhoneNotAttested -> say(R.string.code_not_genuine)
        VaultCode.PhoneKeyConflict -> say(R.string.code_other_keys)
        VaultCode.ApprovalKeyUnproven -> say(R.string.code_key_unproven)
        VaultCode.PairingUnavailable -> say(R.string.code_no_pairing)
        VaultCode.StoreError -> say(R.string.code_store)
        VaultCode.NotFound -> say(R.string.code_not_found)
        VaultCode.PhoneAccessOff -> say(R.string.here_no_phones, vault.inside())
        VaultCode.SyncNotReady -> say(R.string.sign_in_why_sync, vault.first())
        VaultCode.LocalProgramsDisabled -> say(R.string.code_no_programs, vault.first())
        VaultCode.HomeElsewhere -> say(R.string.code_home_elsewhere)
        VaultCode.SetupIncomplete -> say(R.string.code_setup)
        VaultCode.RemoteSetupIncomplete -> say(R.string.code_remote_setup)
        VaultCode.AlreadyDecided -> say(R.string.code_decided)
        VaultCode.Expired -> say(R.string.code_expired)
        VaultCode.StatementChanged, VaultCode.PrincipalNotEnrolled -> say(R.string.code_changed)
        VaultCode.EnrollmentNameInUse, VaultCode.EnrollmentNameHasGrants -> say(R.string.code_name_used)
        VaultCode.GrantConflict -> say(R.string.code_grant_conflict)
        VaultCode.CredentialReplaced -> say(R.string.code_replaced)
        VaultCode.GrantRevocationsPending -> say(R.string.code_revoking)
        VaultCode.LimitExceeded -> say(R.string.code_too_large)
        VaultCode.InvalidParams, VaultCode.UnknownMethod -> say(R.string.code_not_understood)
        is VaultCode.Other -> say(R.string.code_other)
    }
}

/** With what this phone finds out whether it's the person. Only Android knows it. */
enum class Means { Fingerprint, Face, ScreenLock }
