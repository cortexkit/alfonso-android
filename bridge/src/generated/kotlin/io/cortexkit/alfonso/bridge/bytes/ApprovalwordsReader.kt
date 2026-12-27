// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.approval.CardText as CardTextOfApproval
import io.cortexkit.alfonso.bridge.approvalwords.AuthorWords as AuthorWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.ChangeWords as ChangeWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.ChangedByWords as ChangedByWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.CheckTitle as CheckTitleOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.CheckWords as CheckWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.ComparisonWords as ComparisonWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Covers as CoversOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.CrossedRow as CrossedRowOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.DestinationWords as DestinationWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Details as DetailsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.EntryWords as EntryWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.FieldWords as FieldWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.GlanceWords as GlanceWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Head as HeadOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Heading as HeadingOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Headline as HeadlineOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.InstallRequestWords as InstallRequestWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.InstallWords as InstallWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.LabelledWords as LabelledWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.MediaWords as MediaWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Moment as MomentOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.OptionWords as OptionWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Part as PartOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.PermissionRow as PermissionRowOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.PermissionWords as PermissionWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.PolicyWords as PolicyWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.ProgramWords as ProgramWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.RequestWords as RequestWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.RollbackWords as RollbackWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.RowWords as RowWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SectionWords as SectionWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Sentence as SentenceOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SettingValue as SettingValueOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SettingsWords as SettingsWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SettledWords as SettledWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Shown as ShownOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SignedPermission as SignedPermissionOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SignedWords as SignedWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SpendsFor as SpendsForOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.StartWords as StartWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.TextWords as TextWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.TicksWords as TicksWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.VaultWords as VaultWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Whose as WhoseOfApprovalwords
import io.cortexkit.alfonso.bridge.flat.ApprovalSentenceSlot as FlatApprovalSentenceSlot
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsAuthorWords as FlatInApprovalwordsAuthorWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsChangeWords as FlatInApprovalwordsChangeWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsChangedByWords as FlatInApprovalwordsChangedByWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsCheckTitle as FlatInApprovalwordsCheckTitle
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsCheckTitleVariant as FlatInApprovalwordsCheckTitleVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsCheckWords as FlatInApprovalwordsCheckWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsComparisonWords as FlatInApprovalwordsComparisonWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsCovers as FlatInApprovalwordsCovers
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsCoversVariant as FlatInApprovalwordsCoversVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsCrossedRow as FlatInApprovalwordsCrossedRow
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsDestinationWords as FlatInApprovalwordsDestinationWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsDetails as FlatInApprovalwordsDetails
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsEntryWords as FlatInApprovalwordsEntryWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsFieldWords as FlatInApprovalwordsFieldWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsGlanceWords as FlatInApprovalwordsGlanceWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsHead as FlatInApprovalwordsHead
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsHeading as FlatInApprovalwordsHeading
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsHeadline as FlatInApprovalwordsHeadline
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsHeadlineVariant as FlatInApprovalwordsHeadlineVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsInstallRequestWords as FlatInApprovalwordsInstallRequestWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsInstallWords as FlatInApprovalwordsInstallWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsLabelledWords as FlatInApprovalwordsLabelledWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsMediaWords as FlatInApprovalwordsMediaWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsMoment as FlatInApprovalwordsMoment
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsMomentVariant as FlatInApprovalwordsMomentVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsOptionWords as FlatInApprovalwordsOptionWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsPart as FlatInApprovalwordsPart
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsPartVariant as FlatInApprovalwordsPartVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsPermissionRow as FlatInApprovalwordsPermissionRow
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsPermissionWords as FlatInApprovalwordsPermissionWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsPolicyWords as FlatInApprovalwordsPolicyWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsProgramWords as FlatInApprovalwordsProgramWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsRequestWords as FlatInApprovalwordsRequestWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsRollbackWords as FlatInApprovalwordsRollbackWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsRowWords as FlatInApprovalwordsRowWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSectionWords as FlatInApprovalwordsSectionWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSentence as FlatInApprovalwordsSentence
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSettingValue as FlatInApprovalwordsSettingValue
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSettingValueVariant as FlatInApprovalwordsSettingValueVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSettingsWords as FlatInApprovalwordsSettingsWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSettledWords as FlatInApprovalwordsSettledWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsShown as FlatInApprovalwordsShown
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSignedPermission as FlatInApprovalwordsSignedPermission
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSignedWords as FlatInApprovalwordsSignedWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSpendsFor as FlatInApprovalwordsSpendsFor
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsStartWords as FlatInApprovalwordsStartWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsTextWords as FlatInApprovalwordsTextWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsTicksWords as FlatInApprovalwordsTicksWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsVaultWords as FlatInApprovalwordsVaultWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsWhose as FlatInApprovalwordsWhose
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsWhoseVariant as FlatInApprovalwordsWhoseVariant
import io.cortexkit.alfonso.bridge.flat.PairOfInApprovalwordsSentenceAndInApprovalwordsSentence as FlatPairOfInApprovalwordsSentenceAndInApprovalwordsSentence
import io.cortexkit.alfonso.bridge.flat.PairOfInApprovalwordsSentenceAndListNamed13InOrder as FlatPairOfInApprovalwordsSentenceAndListNamed13InOrder
import io.cortexkit.alfonso.bridge.flat.PairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue as FlatPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue
import io.cortexkit.alfonso.bridge.flat.PairOfListNamed518InOrderAndListNamed518InOrder as FlatPairOfListNamed518InOrderAndListNamed518InOrder
import io.cortexkit.alfonso.bridge.flat.PairOfListNamed519InOrderAndListNamed519InOrder as FlatPairOfListNamed519InOrderAndListNamed519InOrder

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ApprovalwordsReader(private val all: DownReader) {
    private val inApprovalwordsAuthorWordsLine = FlatInApprovalwordsSentence()
    private val inApprovalwordsAuthorWordsWrote = FlatInApprovalwordsSentence()
    private val inApprovalwordsChangeWordsApplies = FlatInApprovalwordsSentence()
    private val inApprovalwordsChangeWordsChangedBy = FlatInApprovalwordsChangedByWords()
    private val inApprovalwordsChangeWordsLoosens = FlatInApprovalwordsSentence()
    private val inApprovalwordsChangeWordsModule = FlatInApprovalwordsSentence()
    private val inApprovalwordsChangeWordsSources = FlatPairOfInApprovalwordsSentenceAndInApprovalwordsSentence()
    private val inApprovalwordsChangeWordsValues = FlatPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue()
    private val inApprovalwordsChangedByWordsAuthors = FlatInApprovalwordsAuthorWords()
    private val inApprovalwordsChangedByWordsOthers = FlatInApprovalwordsSentence()
    private val inApprovalwordsCheckTitleAppSentence = FlatInApprovalwordsSentence()
    private val inApprovalwordsCheckWordsLine = FlatInApprovalwordsSentence()
    private val inApprovalwordsCheckWordsTitle = FlatInApprovalwordsCheckTitle()
    private val inApprovalwordsComparisonWordsRest = FlatInApprovalwordsSentence()
    private val inApprovalwordsComparisonWordsRows = FlatApprovalSentenceSlot()
    private val inApprovalwordsComparisonWordsTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsCrossedRowAmounts = FlatInApprovalwordsSentence()
    private val inApprovalwordsCrossedRowCovers = FlatInApprovalwordsCovers()
    private val inApprovalwordsCrossedRowTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsDestinationWordsKeyPlace = FlatInApprovalwordsSentence()
    private val inApprovalwordsDestinationWordsTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsDetailsCapabilities = FlatInApprovalwordsSentence()
    private val inApprovalwordsDetailsComparison = FlatInApprovalwordsComparisonWords()
    private val inApprovalwordsDetailsInTheirWords = FlatInApprovalwordsSentence()
    private val inApprovalwordsDetailsKeepsRunning = FlatInApprovalwordsSentence()
    private val inApprovalwordsDetailsSignIn = FlatInApprovalwordsHeading()
    private val inApprovalwordsDetailsSource = FlatInApprovalwordsSentence()
    private val inApprovalwordsDetailsTrial = FlatInApprovalwordsSentence()
    private val inApprovalwordsEntryWordsAfter = FlatInApprovalwordsSettingValue()
    private val inApprovalwordsEntryWordsBefore = FlatInApprovalwordsSettingValue()
    private val inApprovalwordsEntryWordsTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsFieldWordsHint = FlatInApprovalwordsSentence()
    private val inApprovalwordsFieldWordsNote = FlatInApprovalwordsSentence()
    private val inApprovalwordsFieldWordsSealed = FlatInApprovalwordsSentence()
    private val inApprovalwordsGlanceWordsAbove = FlatInApprovalwordsSentence()
    private val inApprovalwordsGlanceWordsAskedOn = FlatInApprovalwordsSentence()
    private val inApprovalwordsGlanceWordsLine = FlatInApprovalwordsHeadline()
    private val inApprovalwordsGlanceWordsPlace = FlatInApprovalwordsSentence()
    private val inApprovalwordsHeadAskedOn = FlatInApprovalwordsSentence()
    private val inApprovalwordsHeadCallsItself = FlatInApprovalwordsSentence()
    private val inApprovalwordsHeadFiledBy = FlatInApprovalwordsSentence()
    private val inApprovalwordsHeadPlace = FlatInApprovalwordsSentence()
    private val inApprovalwordsHeadTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsHeadWork = FlatInApprovalwordsSentence()
    private val inApprovalwordsHeadingLine = FlatInApprovalwordsSentence()
    private val inApprovalwordsHeadingSpoken = FlatInApprovalwordsSentence()
    private val inApprovalwordsHeadingTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsHeadlineAppSentence = FlatInApprovalwordsSentence()
    private val inApprovalwordsInstallRequestWordsDestination = FlatInApprovalwordsDestinationWords()
    private val inApprovalwordsInstallRequestWordsLasts = FlatInApprovalwordsSentence()
    private val inApprovalwordsInstallRequestWordsMethods = FlatInApprovalwordsSentence()
    private val inApprovalwordsInstallRequestWordsSubject = FlatInApprovalwordsSentence()
    private val inApprovalwordsInstallWordsAllows = FlatInApprovalwordsSentence()
    private val inApprovalwordsInstallWordsCapabilities = FlatInApprovalwordsSentence()
    private val inApprovalwordsInstallWordsComparison = FlatInApprovalwordsComparisonWords()
    private val inApprovalwordsInstallWordsRequests = FlatInApprovalwordsInstallRequestWords()
    private val inApprovalwordsInstallWordsRunsOn = FlatInApprovalwordsSentence()
    private val inApprovalwordsInstallWordsSaysItself = FlatInApprovalwordsSentence()
    private val inApprovalwordsInstallWordsSource = FlatInApprovalwordsSentence()
    private val inApprovalwordsInstallWordsTrial = FlatInApprovalwordsSentence()
    private val inApprovalwordsInstallWordsVersion = FlatInApprovalwordsSentence()
    private val inApprovalwordsLabelledWordsLabel = FlatInApprovalwordsSentence()
    private val inApprovalwordsLabelledWordsValue = FlatInApprovalwordsSentence()
    private val inApprovalwordsMediaWordsAskedBy = FlatInApprovalwordsLabelledWords()
    private val inApprovalwordsMediaWordsCost = FlatInApprovalwordsLabelledWords()
    private val inApprovalwordsMediaWordsCrossed = FlatInApprovalwordsCrossedRow()
    private val inApprovalwordsMediaWordsCrossedTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsMediaWordsKind = FlatInApprovalwordsSentence()
    private val inApprovalwordsMediaWordsMayCostMore = FlatInApprovalwordsSentence()
    private val inApprovalwordsMediaWordsModel = FlatInApprovalwordsLabelledWords()
    private val inApprovalwordsMediaWordsOnlyThisOne = FlatInApprovalwordsSentence()
    private val inApprovalwordsMediaWordsProject = FlatInApprovalwordsLabelledWords()
    private val inApprovalwordsOptionWordsHint = FlatInApprovalwordsSentence()
    private val inApprovalwordsOptionWordsPale = FlatInApprovalwordsSentence()
    private val inApprovalwordsOptionWordsPermission = FlatInApprovalwordsPermissionWords()
    private val inApprovalwordsOptionWordsThenATap = FlatInApprovalwordsSentence()
    private val inApprovalwordsOptionWordsTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsOptionWordsWaits = FlatInApprovalwordsSentence()
    private val inApprovalwordsPartMomentMoment = FlatInApprovalwordsMoment()
    private val inApprovalwordsPartNameOf = FlatInApprovalwordsWhose()
    private val inApprovalwordsPermissionRowDestination = FlatInApprovalwordsDestinationWords()
    private val inApprovalwordsPermissionRowEffects = FlatInApprovalwordsSentence()
    private val inApprovalwordsPermissionRowHolder = FlatInApprovalwordsSentence()
    private val inApprovalwordsPermissionRowMethods = FlatInApprovalwordsSentence()
    private val inApprovalwordsPermissionRowResource = FlatInApprovalwordsSentence()
    private val inApprovalwordsPermissionRowSignsIn = FlatInApprovalwordsSentence()
    private val inApprovalwordsPermissionRowSubject = FlatInApprovalwordsSentence()
    private val inApprovalwordsPermissionRowUnnamed = FlatInApprovalwordsSentence()
    private val inApprovalwordsPermissionWordsComputers = FlatInApprovalwordsSentence()
    private val inApprovalwordsPermissionWordsReplaces = FlatInApprovalwordsSentence()
    private val inApprovalwordsPolicyWordsEntries = FlatInApprovalwordsEntryWords()
    private val inApprovalwordsPolicyWordsNote = FlatInApprovalwordsSentence()
    private val inApprovalwordsPolicyWordsPrograms = FlatPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue()
    private val inApprovalwordsPolicyWordsTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsProgramWordsNote = FlatInApprovalwordsSentence()
    private val inApprovalwordsProgramWordsPrograms = FlatInApprovalwordsSentence()
    private val inApprovalwordsProgramWordsProject = FlatInApprovalwordsSentence()
    private val inApprovalwordsProgramWordsTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsProgramWordsWorktrees = FlatInApprovalwordsSentence()
    private val inApprovalwordsRequestWordsAskedFrom = FlatInApprovalwordsSentence()
    private val inApprovalwordsRequestWordsDestination = FlatInApprovalwordsDestinationWords()
    private val inApprovalwordsRequestWordsExpects = FlatInApprovalwordsSentence()
    private val inApprovalwordsRequestWordsSignsIn = FlatInApprovalwordsSentence()
    private val inApprovalwordsRequestWordsSwitchIt = FlatInApprovalwordsSentence()
    private val inApprovalwordsRequestWordsUndoable = FlatInApprovalwordsSentence()
    private val inApprovalwordsRequestWordsUnreadable = FlatInApprovalwordsSentence()
    private val inApprovalwordsRequestWordsWhy = FlatInApprovalwordsSentence()
    private val inApprovalwordsRollbackWordsApprovedThen = FlatInApprovalwordsSettingValue()
    private val inApprovalwordsRollbackWordsOnDiskNow = FlatInApprovalwordsSettingValue()
    private val inApprovalwordsRollbackWordsTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsRowWordsMore = FlatInApprovalwordsSentence()
    private val inApprovalwordsRowWordsNoLongerFollows = FlatInApprovalwordsSentence()
    private val inApprovalwordsRowWordsStaysOut = FlatInApprovalwordsSentence()
    private val inApprovalwordsSectionWordsFull = FlatInApprovalwordsSentence()
    private val inApprovalwordsSectionWordsLimit = FlatInApprovalwordsSentence()
    private val inApprovalwordsSectionWordsMissing = FlatInApprovalwordsSentence()
    private val inApprovalwordsSectionWordsRows = FlatInApprovalwordsRowWords()
    private val inApprovalwordsSentenceParts = FlatInApprovalwordsPart()
    private val inApprovalwordsSettingValueAppSentence = FlatInApprovalwordsSentence()
    private val inApprovalwordsSettingsWordsChanges = FlatInApprovalwordsChangeWords()
    private val inApprovalwordsSettingsWordsEffects = FlatInApprovalwordsSentence()
    private val inApprovalwordsSettingsWordsEffectsTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsSettingsWordsExact = FlatInApprovalwordsSentence()
    private val inApprovalwordsSettingsWordsFiles = FlatPairOfInApprovalwordsSentenceAndInApprovalwordsSentence()
    private val inApprovalwordsSettingsWordsFilesTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsSettingsWordsModules = FlatPairOfInApprovalwordsSentenceAndListNamed13InOrder()
    private val inApprovalwordsSettingsWordsNoNote = FlatInApprovalwordsSentence()
    private val inApprovalwordsSettingsWordsNotShown = FlatInApprovalwordsSentence()
    private val inApprovalwordsSettingsWordsPolicies = FlatInApprovalwordsPolicyWords()
    private val inApprovalwordsSettingsWordsProgramsTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsSettingsWordsProjectsTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsSettingsWordsReplaces = FlatInApprovalwordsSentence()
    private val inApprovalwordsSettingsWordsRollback = FlatInApprovalwordsRollbackWords()
    private val inApprovalwordsSettingsWordsSafety = FlatPairOfInApprovalwordsSentenceAndInApprovalwordsSentence()
    private val inApprovalwordsSettingsWordsStarts = FlatInApprovalwordsStartWords()
    private val inApprovalwordsSettledWordsAlwaysAllowed = FlatInApprovalwordsSentence()
    private val inApprovalwordsSettledWordsAt = FlatInApprovalwordsSentence()
    private val inApprovalwordsSettledWordsOpenNewer = FlatInApprovalwordsSentence()
    private val inApprovalwordsSettledWordsReplaced = FlatInApprovalwordsSentence()
    private val inApprovalwordsShownContinueUntil = FlatInApprovalwordsSentence()
    private val inApprovalwordsShownDanger = FlatInApprovalwordsHeading()
    private val inApprovalwordsShownDetails = FlatInApprovalwordsDetails()
    private val inApprovalwordsShownEnd = FlatInApprovalwordsSentence()
    private val inApprovalwordsShownField = FlatInApprovalwordsFieldWords()
    private val inApprovalwordsShownHead = FlatInApprovalwordsHead()
    private val inApprovalwordsShownLine = FlatInApprovalwordsSentence()
    private val inApprovalwordsShownLookalikes = FlatInApprovalwordsSentence()
    private val inApprovalwordsShownMedia = FlatInApprovalwordsMediaWords()
    private val inApprovalwordsShownOnlyDecline = FlatInApprovalwordsSentence()
    private val inApprovalwordsShownOpenPermissions = FlatInApprovalwordsSentence()
    private val inApprovalwordsShownOptions = FlatInApprovalwordsOptionWords()
    private val inApprovalwordsShownPrograms = FlatInApprovalwordsProgramWords()
    private val inApprovalwordsShownQuestion = FlatInApprovalwordsHeading()
    private val inApprovalwordsShownSections = FlatInApprovalwordsSectionWords()
    private val inApprovalwordsShownSendAgain = FlatInApprovalwordsSentence()
    private val inApprovalwordsShownSettled = FlatInApprovalwordsSettledWords()
    private val inApprovalwordsShownSigned = FlatInApprovalwordsSignedWords()
    private val inApprovalwordsShownSilence = FlatInApprovalwordsSentence()
    private val inApprovalwordsShownSpendsFor = FlatInApprovalwordsSpendsFor()
    private val inApprovalwordsShownState = FlatInApprovalwordsHeading()
    private val inApprovalwordsShownTicks = FlatInApprovalwordsTicksWords()
    private val inApprovalwordsShownToRead = FlatInApprovalwordsTextWords()
    private val inApprovalwordsShownTryAgain = FlatInApprovalwordsSentence()
    private val inApprovalwordsSignedPermissionComputers = FlatInApprovalwordsSentence()
    private val inApprovalwordsSignedPermissionLasts = FlatInApprovalwordsSentence()
    private val inApprovalwordsSignedPermissionReplaces = FlatInApprovalwordsSentence()
    private val inApprovalwordsSignedPermissionRows = FlatInApprovalwordsPermissionRow()
    private val inApprovalwordsSignedWordsAskerNote = FlatInApprovalwordsSentence()
    private val inApprovalwordsSignedWordsCovers = FlatInApprovalwordsSentence()
    private val inApprovalwordsSignedWordsInstall = FlatInApprovalwordsInstallWords()
    private val inApprovalwordsSignedWordsLastsLong = FlatInApprovalwordsHeading()
    private val inApprovalwordsSignedWordsLengths = FlatApprovalSentenceSlot()
    private val inApprovalwordsSignedWordsLengthsTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsSignedWordsNoYes = FlatInApprovalwordsSentence()
    private val inApprovalwordsSignedWordsOpenSettings = FlatInApprovalwordsSentence()
    private val inApprovalwordsSignedWordsPermissions = FlatInApprovalwordsSignedPermission()
    private val inApprovalwordsSignedWordsQuestion = FlatInApprovalwordsHeading()
    private val inApprovalwordsSignedWordsReach = FlatInApprovalwordsSentence()
    private val inApprovalwordsSignedWordsRequests = FlatInApprovalwordsRequestWords()
    private val inApprovalwordsSignedWordsSettings = FlatInApprovalwordsSettingsWords()
    private val inApprovalwordsSignedWordsVault = FlatInApprovalwordsVaultWords()
    private val inApprovalwordsSignedWordsYes = FlatInApprovalwordsSentence()
    private val inApprovalwordsSpendsForCovers = FlatInApprovalwordsCovers()
    private val inApprovalwordsSpendsForTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsStartWordsNote = FlatInApprovalwordsSentence()
    private val inApprovalwordsStartWordsPrograms = FlatPairOfListNamed518InOrderAndListNamed518InOrder()
    private val inApprovalwordsStartWordsPrograms = FlatPairOfListNamed519InOrderAndListNamed519InOrder()
    private val inApprovalwordsStartWordsTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsTextWordsLabel = FlatInApprovalwordsSentence()
    private val inApprovalwordsTextWordsStatus = FlatInApprovalwordsSentence()
    private val inApprovalwordsTicksWordsPermissions = FlatInApprovalwordsPermissionWords()
    private val inApprovalwordsTicksWordsReason = FlatInApprovalwordsSentence()
    private val inApprovalwordsTicksWordsTitle = FlatInApprovalwordsSentence()
    private val inApprovalwordsVaultWordsAskedName = FlatInApprovalwordsSentence()
    private val inApprovalwordsVaultWordsGrants = FlatInApprovalwordsSentence()
    private val inApprovalwordsVaultWordsLasts = FlatInApprovalwordsSentence()
    private val pairOfInApprovalwordsSentenceAndInApprovalwordsSentenceFirst = FlatInApprovalwordsSentence()
    private val pairOfInApprovalwordsSentenceAndInApprovalwordsSentenceSecond = FlatInApprovalwordsSentence()
    private val pairOfInApprovalwordsSentenceAndListNamed13InOrderFirst = FlatInApprovalwordsSentence()
    private val pairOfInApprovalwordsSentenceAndListNamed13InOrderSecond = FlatInApprovalwordsSentence()
    private val pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValueFirst = FlatInApprovalwordsSettingValue()
    private val pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValueSecond = FlatInApprovalwordsSettingValue()
    private val pairOfListNamed518InOrderAndListNamed518InOrderFirst = FlatInApprovalwordsSettingValue()
    private val pairOfListNamed518InOrderAndListNamed518InOrderSecond = FlatInApprovalwordsSettingValue()
    private val pairOfListNamed519InOrderAndListNamed519InOrderFirst = FlatInApprovalwordsSettingValue()
    private val pairOfListNamed519InOrderAndListNamed519InOrderSecond = FlatInApprovalwordsSettingValue()

    fun inApprovalwordsCheckWords(from: FlatInApprovalwordsCheckWords): CheckWordsOfApprovalwords = CheckWordsOfApprovalwords(
        title = inApprovalwordsCheckTitle(from.title(inApprovalwordsCheckWordsTitle)),
        line = inApprovalwordsSentence(from.line(inApprovalwordsCheckWordsLine)),
    )

    fun inApprovalwordsCheckTitle(from: FlatInApprovalwordsCheckTitle): CheckTitleOfApprovalwords = when (val variant = from.variant()) {
        FlatInApprovalwordsCheckTitleVariant.Card -> CheckTitleOfApprovalwords.Card(title = CardTextOfApproval(from.title()))
        FlatInApprovalwordsCheckTitleVariant.App -> CheckTitleOfApprovalwords.App(
            sentence = inApprovalwordsSentence(from.sentence(inApprovalwordsCheckTitleAppSentence)),
        )
        else -> throw BadBytes("CheckTitleOfApprovalwords $variant")
    }

    fun inApprovalwordsSentence(from: FlatInApprovalwordsSentence): SentenceOfApprovalwords = SentenceOfApprovalwords(
        parts = list(from.partsLength()) { inApprovalwordsPart(from.parts(inApprovalwordsSentenceParts, it)) },
    )

    fun inApprovalwordsPart(from: FlatInApprovalwordsPart): PartOfApprovalwords = when (val variant = from.variant()) {
        FlatInApprovalwordsPartVariant.Words -> PartOfApprovalwords.Words(text = from.text())
        FlatInApprovalwordsPartVariant.Name -> PartOfApprovalwords.Name(
            text = from.text(),
            of = inApprovalwordsWhose(from.of(inApprovalwordsPartNameOf)),
        )
        FlatInApprovalwordsPartVariant.Quoted -> PartOfApprovalwords.Quoted(text = from.text())
        FlatInApprovalwordsPartVariant.Plain -> PartOfApprovalwords.Plain(text = from.text())
        FlatInApprovalwordsPartVariant.Moment -> PartOfApprovalwords.Moment(
            moment = inApprovalwordsMoment(from.moment(inApprovalwordsPartMomentMoment)),
        )
        FlatInApprovalwordsPartVariant.Number -> PartOfApprovalwords.Number(number = from.number())
        FlatInApprovalwordsPartVariant.Money -> PartOfApprovalwords.Money(text = from.text())
        else -> throw BadBytes("PartOfApprovalwords $variant")
    }

    fun inApprovalwordsWhose(from: FlatInApprovalwordsWhose): WhoseOfApprovalwords = when (val variant = from.variant()) {
        FlatInApprovalwordsWhoseVariant.Fonso -> WhoseOfApprovalwords.Fonso(id = from.id())
        FlatInApprovalwordsWhoseVariant.Computer -> WhoseOfApprovalwords.Computer(id = from.id())
        FlatInApprovalwordsWhoseVariant.Plugin -> WhoseOfApprovalwords.Plugin(id = from.pluginId())
        FlatInApprovalwordsWhoseVariant.Program -> WhoseOfApprovalwords.Program
        FlatInApprovalwordsWhoseVariant.Service -> WhoseOfApprovalwords.Service(id = from.serviceId())
        FlatInApprovalwordsWhoseVariant.Project -> WhoseOfApprovalwords.Project(id = from.id())
        FlatInApprovalwordsWhoseVariant.Workspace -> WhoseOfApprovalwords.Workspace(id = from.id())
        FlatInApprovalwordsWhoseVariant.Thing -> WhoseOfApprovalwords.Thing
        else -> throw BadBytes("WhoseOfApprovalwords $variant")
    }

    fun inApprovalwordsMoment(from: FlatInApprovalwordsMoment): MomentOfApprovalwords = when (val variant = from.variant()) {
        FlatInApprovalwordsMomentVariant.Left -> MomentOfApprovalwords.Left(until = from.until())
        FlatInApprovalwordsMomentVariant.At -> MomentOfApprovalwords.At(at = from.at())
        else -> throw BadBytes("MomentOfApprovalwords $variant")
    }

    fun inApprovalwordsGlanceWords(from: FlatInApprovalwordsGlanceWords): GlanceWordsOfApprovalwords = GlanceWordsOfApprovalwords(
        above = inApprovalwordsSentence(from.above(inApprovalwordsGlanceWordsAbove)),
        line = inApprovalwordsHeadline(from.line(inApprovalwordsGlanceWordsLine)),
        place = inApprovalwordsSentence(from.place(inApprovalwordsGlanceWordsPlace)),
        askedOn = from.askedOn(inApprovalwordsGlanceWordsAskedOn)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsHeadline(from: FlatInApprovalwordsHeadline): HeadlineOfApprovalwords = when (val variant = from.variant()) {
        FlatInApprovalwordsHeadlineVariant.Card -> HeadlineOfApprovalwords.Card(title = CardTextOfApproval(from.title()))
        FlatInApprovalwordsHeadlineVariant.App -> HeadlineOfApprovalwords.App(
            sentence = inApprovalwordsSentence(from.sentence(inApprovalwordsHeadlineAppSentence)),
        )
        else -> throw BadBytes("HeadlineOfApprovalwords $variant")
    }

    fun inApprovalwordsShown(from: FlatInApprovalwordsShown): ShownOfApprovalwords = ShownOfApprovalwords(
        head = inApprovalwordsHead(from.head(inApprovalwordsShownHead)),
        state = from.state(inApprovalwordsShownState)?.let { inApprovalwordsHeading(it) },
        settled = from.settled(inApprovalwordsShownSettled)?.let { inApprovalwordsSettledWords(it) },
        line = from.line(inApprovalwordsShownLine)?.let { inApprovalwordsSentence(it) },
        question = from.question(inApprovalwordsShownQuestion)?.let { inApprovalwordsHeading(it) },
        end = from.end(inApprovalwordsShownEnd)?.let { inApprovalwordsSentence(it) },
        continueUntil = from.continueUntil(inApprovalwordsShownContinueUntil)?.let { inApprovalwordsSentence(it) },
        silence = from.silence(inApprovalwordsShownSilence)?.let { inApprovalwordsSentence(it) },
        details = inApprovalwordsDetails(from.details(inApprovalwordsShownDetails)),
        media = from.media(inApprovalwordsShownMedia)?.let { inApprovalwordsMediaWords(it) },
        spendsFor = list(from.spendsForLength()) { inApprovalwordsSpendsFor(from.spendsFor(inApprovalwordsShownSpendsFor, it)) },
        lookalikes = from.lookalikes(inApprovalwordsShownLookalikes)?.let { inApprovalwordsSentence(it) },
        field = from.field(inApprovalwordsShownField)?.let { inApprovalwordsFieldWords(it) },
        sections = list(from.sectionsLength()) { inApprovalwordsSectionWords(from.sections(inApprovalwordsShownSections, it)) },
        ticks = from.ticks(inApprovalwordsShownTicks)?.let { inApprovalwordsTicksWords(it) },
        toRead = from.toRead(inApprovalwordsShownToRead)?.let { inApprovalwordsTextWords(it) },
        programs = from.programs(inApprovalwordsShownPrograms)?.let { inApprovalwordsProgramWords(it) },
        options = list(from.optionsLength()) { inApprovalwordsOptionWords(from.options(inApprovalwordsShownOptions, it)) },
        onlyDecline = from.onlyDecline(inApprovalwordsShownOnlyDecline)?.let { inApprovalwordsSentence(it) },
        danger = from.danger(inApprovalwordsShownDanger)?.let { inApprovalwordsHeading(it) },
        signed = from.signed(inApprovalwordsShownSigned)?.let { inApprovalwordsSignedWords(it) },
        tryAgain = from.tryAgain(inApprovalwordsShownTryAgain)?.let { inApprovalwordsSentence(it) },
        sendAgain = from.sendAgain(inApprovalwordsShownSendAgain)?.let { inApprovalwordsSentence(it) },
        openPermissions = from.openPermissions(inApprovalwordsShownOpenPermissions)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsHead(from: FlatInApprovalwordsHead): HeadOfApprovalwords = HeadOfApprovalwords(
        title = inApprovalwordsSentence(from.title(inApprovalwordsHeadTitle)),
        work = from.work(inApprovalwordsHeadWork)?.let { inApprovalwordsSentence(it) },
        place = inApprovalwordsSentence(from.place(inApprovalwordsHeadPlace)),
        askedOn = from.askedOn(inApprovalwordsHeadAskedOn)?.let { inApprovalwordsSentence(it) },
        callsItself = from.callsItself(inApprovalwordsHeadCallsItself)?.let { inApprovalwordsSentence(it) },
        filedBy = from.filedBy(inApprovalwordsHeadFiledBy)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsHeading(from: FlatInApprovalwordsHeading): HeadingOfApprovalwords = HeadingOfApprovalwords(
        title = inApprovalwordsSentence(from.title(inApprovalwordsHeadingTitle)),
        line = from.line(inApprovalwordsHeadingLine)?.let { inApprovalwordsSentence(it) },
        spoken = from.spoken(inApprovalwordsHeadingSpoken)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsSettledWords(from: FlatInApprovalwordsSettledWords): SettledWordsOfApprovalwords = SettledWordsOfApprovalwords(
        at = from.at(inApprovalwordsSettledWordsAt)?.let { inApprovalwordsSentence(it) },
        alwaysAllowed = from.alwaysAllowed(inApprovalwordsSettledWordsAlwaysAllowed)?.let { inApprovalwordsSentence(it) },
        replaced = from.replaced(inApprovalwordsSettledWordsReplaced)?.let { inApprovalwordsSentence(it) },
        openNewer = from.openNewer(inApprovalwordsSettledWordsOpenNewer)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsDetails(from: FlatInApprovalwordsDetails): DetailsOfApprovalwords = DetailsOfApprovalwords(
        inTheirWords = from.inTheirWords(inApprovalwordsDetailsInTheirWords)?.let { inApprovalwordsSentence(it) },
        keepsRunning = from.keepsRunning(inApprovalwordsDetailsKeepsRunning)?.let { inApprovalwordsSentence(it) },
        source = from.source(inApprovalwordsDetailsSource)?.let { inApprovalwordsSentence(it) },
        trial = from.trial(inApprovalwordsDetailsTrial)?.let { inApprovalwordsSentence(it) },
        signIn = from.signIn(inApprovalwordsDetailsSignIn)?.let { inApprovalwordsHeading(it) },
        comparison = from.comparison(inApprovalwordsDetailsComparison)?.let { inApprovalwordsComparisonWords(it) },
        capabilities = from.capabilities(inApprovalwordsDetailsCapabilities)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsComparisonWords(from: FlatInApprovalwordsComparisonWords): ComparisonWordsOfApprovalwords = ComparisonWordsOfApprovalwords(
        title = inApprovalwordsSentence(from.title(inApprovalwordsComparisonWordsTitle)),
        rows = list(from.rowsLength()) { all.bytes.approvalSentenceSlot(from.rows(inApprovalwordsComparisonWordsRows, it)) },
        rest = inApprovalwordsSentence(from.rest(inApprovalwordsComparisonWordsRest)),
    )

    fun inApprovalwordsMediaWords(from: FlatInApprovalwordsMediaWords): MediaWordsOfApprovalwords = MediaWordsOfApprovalwords(
        kind = inApprovalwordsSentence(from.kind(inApprovalwordsMediaWordsKind)),
        model = inApprovalwordsLabelledWords(from.model(inApprovalwordsMediaWordsModel)),
        cost = inApprovalwordsLabelledWords(from.cost(inApprovalwordsMediaWordsCost)),
        project = from.project(inApprovalwordsMediaWordsProject)?.let { inApprovalwordsLabelledWords(it) },
        askedBy = inApprovalwordsLabelledWords(from.askedBy(inApprovalwordsMediaWordsAskedBy)),
        crossedTitle = from.crossedTitle(inApprovalwordsMediaWordsCrossedTitle)?.let { inApprovalwordsSentence(it) },
        crossed = list(from.crossedLength()) { inApprovalwordsCrossedRow(from.crossed(inApprovalwordsMediaWordsCrossed, it)) },
        mayCostMore = from.mayCostMore(inApprovalwordsMediaWordsMayCostMore)?.let { inApprovalwordsSentence(it) },
        onlyThisOne = from.onlyThisOne(inApprovalwordsMediaWordsOnlyThisOne)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsLabelledWords(from: FlatInApprovalwordsLabelledWords): LabelledWordsOfApprovalwords = LabelledWordsOfApprovalwords(
        label = inApprovalwordsSentence(from.label(inApprovalwordsLabelledWordsLabel)),
        value = inApprovalwordsSentence(from.value(inApprovalwordsLabelledWordsValue)),
    )

    fun inApprovalwordsCrossedRow(from: FlatInApprovalwordsCrossedRow): CrossedRowOfApprovalwords = CrossedRowOfApprovalwords(
        covers = inApprovalwordsCovers(from.covers(inApprovalwordsCrossedRowCovers)),
        title = inApprovalwordsSentence(from.title(inApprovalwordsCrossedRowTitle)),
        amounts = inApprovalwordsSentence(from.amounts(inApprovalwordsCrossedRowAmounts)),
    )

    fun inApprovalwordsCovers(from: FlatInApprovalwordsCovers): CoversOfApprovalwords = when (val variant = from.variant()) {
        FlatInApprovalwordsCoversVariant.Fonso -> CoversOfApprovalwords.Fonso(id = from.id())
        FlatInApprovalwordsCoversVariant.Project -> CoversOfApprovalwords.Project(id = from.id())
        FlatInApprovalwordsCoversVariant.Workspace -> CoversOfApprovalwords.Workspace(id = from.id())
        FlatInApprovalwordsCoversVariant.SignIn -> CoversOfApprovalwords.SignIn
        FlatInApprovalwordsCoversVariant.Everyone -> CoversOfApprovalwords.Everyone
        else -> throw BadBytes("CoversOfApprovalwords $variant")
    }

    fun inApprovalwordsSpendsFor(from: FlatInApprovalwordsSpendsFor): SpendsForOfApprovalwords = SpendsForOfApprovalwords(
        covers = inApprovalwordsCovers(from.covers(inApprovalwordsSpendsForCovers)),
        title = inApprovalwordsSentence(from.title(inApprovalwordsSpendsForTitle)),
    )

    fun inApprovalwordsFieldWords(from: FlatInApprovalwordsFieldWords): FieldWordsOfApprovalwords = FieldWordsOfApprovalwords(
        hint = inApprovalwordsSentence(from.hint(inApprovalwordsFieldWordsHint)),
        sealed = inApprovalwordsSentence(from.sealed(inApprovalwordsFieldWordsSealed)),
        note = from.note(inApprovalwordsFieldWordsNote)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsSectionWords(from: FlatInApprovalwordsSectionWords): SectionWordsOfApprovalwords = SectionWordsOfApprovalwords(
        limit = inApprovalwordsSentence(from.limit(inApprovalwordsSectionWordsLimit)),
        missing = from.missing(inApprovalwordsSectionWordsMissing)?.let { inApprovalwordsSentence(it) },
        full = from.full(inApprovalwordsSectionWordsFull)?.let { inApprovalwordsSentence(it) },
        rows = list(from.rowsLength()) { inApprovalwordsRowWords(from.rows(inApprovalwordsSectionWordsRows, it)) },
    )

    fun inApprovalwordsRowWords(from: FlatInApprovalwordsRowWords): RowWordsOfApprovalwords = RowWordsOfApprovalwords(
        staysOut = from.staysOut(inApprovalwordsRowWordsStaysOut)?.let { inApprovalwordsSentence(it) },
        more = from.more(inApprovalwordsRowWordsMore)?.let { inApprovalwordsSentence(it) },
        noLongerFollows = from.noLongerFollows(inApprovalwordsRowWordsNoLongerFollows)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsTicksWords(from: FlatInApprovalwordsTicksWords): TicksWordsOfApprovalwords = TicksWordsOfApprovalwords(
        title = from.title(inApprovalwordsTicksWordsTitle)?.let { inApprovalwordsSentence(it) },
        reason = from.reason(inApprovalwordsTicksWordsReason)?.let { inApprovalwordsSentence(it) },
        permissions = list(from.permissionsLength()) { inApprovalwordsPermissionWords(from.permissions(inApprovalwordsTicksWordsPermissions, it)) },
    )

    fun inApprovalwordsPermissionWords(from: FlatInApprovalwordsPermissionWords): PermissionWordsOfApprovalwords = PermissionWordsOfApprovalwords(
        computers = from.computers(inApprovalwordsPermissionWordsComputers)?.let { inApprovalwordsSentence(it) },
        replaces = from.replaces(inApprovalwordsPermissionWordsReplaces)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsTextWords(from: FlatInApprovalwordsTextWords): TextWordsOfApprovalwords = TextWordsOfApprovalwords(
        label = inApprovalwordsSentence(from.label(inApprovalwordsTextWordsLabel)),
        status = from.status(inApprovalwordsTextWordsStatus)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsProgramWords(from: FlatInApprovalwordsProgramWords): ProgramWordsOfApprovalwords = ProgramWordsOfApprovalwords(
        title = inApprovalwordsSentence(from.title(inApprovalwordsProgramWordsTitle)),
        project = inApprovalwordsSentence(from.project(inApprovalwordsProgramWordsProject)),
        programs = inApprovalwordsSentence(from.programs(inApprovalwordsProgramWordsPrograms)),
        worktrees = from.worktrees(inApprovalwordsProgramWordsWorktrees)?.let { inApprovalwordsSentence(it) },
        note = from.note(inApprovalwordsProgramWordsNote)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsOptionWords(from: FlatInApprovalwordsOptionWords): OptionWordsOfApprovalwords = OptionWordsOfApprovalwords(
        title = from.title(inApprovalwordsOptionWordsTitle)?.let { inApprovalwordsSentence(it) },
        hint = from.hint(inApprovalwordsOptionWordsHint)?.let { inApprovalwordsSentence(it) },
        pale = from.pale(inApprovalwordsOptionWordsPale)?.let { inApprovalwordsSentence(it) },
        thenATap = from.thenATap(inApprovalwordsOptionWordsThenATap)?.let { inApprovalwordsSentence(it) },
        waits = from.waits(inApprovalwordsOptionWordsWaits)?.let { inApprovalwordsSentence(it) },
        permission = from.permission(inApprovalwordsOptionWordsPermission)?.let { inApprovalwordsPermissionWords(it) },
    )

    fun inApprovalwordsSignedWords(from: FlatInApprovalwordsSignedWords): SignedWordsOfApprovalwords = SignedWordsOfApprovalwords(
        question = inApprovalwordsHeading(from.question(inApprovalwordsSignedWordsQuestion)),
        askerNote = from.askerNote(inApprovalwordsSignedWordsAskerNote)?.let { inApprovalwordsSentence(it) },
        requests = list(from.requestsLength()) { inApprovalwordsRequestWords(from.requests(inApprovalwordsSignedWordsRequests, it)) },
        lengths = list(from.lengthsLength()) { all.bytes.approvalSentenceSlot(from.lengths(inApprovalwordsSignedWordsLengths, it)) },
        lengthsTitle = from.lengthsTitle(inApprovalwordsSignedWordsLengthsTitle)?.let { inApprovalwordsSentence(it) },
        reach = from.reach(inApprovalwordsSignedWordsReach)?.let { inApprovalwordsSentence(it) },
        covers = list(from.coversLength()) { inApprovalwordsSentence(from.covers(inApprovalwordsSignedWordsCovers, it)) },
        lastsLong = from.lastsLong(inApprovalwordsSignedWordsLastsLong)?.let { inApprovalwordsHeading(it) },
        yes = from.yes(inApprovalwordsSignedWordsYes)?.let { inApprovalwordsSentence(it) },
        noYes = list(from.noYesLength()) { inApprovalwordsSentence(from.noYes(inApprovalwordsSignedWordsNoYes, it)) },
        openSettings = from.openSettings(inApprovalwordsSignedWordsOpenSettings)?.let { inApprovalwordsSentence(it) },
        permissions = list(from.permissionsLength()) { inApprovalwordsSignedPermission(from.permissions(inApprovalwordsSignedWordsPermissions, it)) },
        settings = from.settings(inApprovalwordsSignedWordsSettings)?.let { inApprovalwordsSettingsWords(it) },
        install = from.install(inApprovalwordsSignedWordsInstall)?.let { inApprovalwordsInstallWords(it) },
        vault = from.vault(inApprovalwordsSignedWordsVault)?.let { inApprovalwordsVaultWords(it) },
    )

    fun inApprovalwordsRequestWords(from: FlatInApprovalwordsRequestWords): RequestWordsOfApprovalwords = RequestWordsOfApprovalwords(
        unreadable = from.unreadable(inApprovalwordsRequestWordsUnreadable)?.let { inApprovalwordsSentence(it) },
        switch = from.switchIt(inApprovalwordsRequestWordsSwitchIt)?.let { inApprovalwordsSentence(it) },
        destination = from.destination(inApprovalwordsRequestWordsDestination)?.let { inApprovalwordsDestinationWords(it) },
        undoable = from.undoable(inApprovalwordsRequestWordsUndoable)?.let { inApprovalwordsSentence(it) },
        why = from.why(inApprovalwordsRequestWordsWhy)?.let { inApprovalwordsSentence(it) },
        expects = from.expects(inApprovalwordsRequestWordsExpects)?.let { inApprovalwordsSentence(it) },
        askedFrom = from.askedFrom(inApprovalwordsRequestWordsAskedFrom)?.let { inApprovalwordsSentence(it) },
        signsIn = from.signsIn(inApprovalwordsRequestWordsSignsIn)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsDestinationWords(from: FlatInApprovalwordsDestinationWords): DestinationWordsOfApprovalwords = DestinationWordsOfApprovalwords(
        title = inApprovalwordsSentence(from.title(inApprovalwordsDestinationWordsTitle)),
        keyPlace = from.keyPlace(inApprovalwordsDestinationWordsKeyPlace)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsSignedPermission(from: FlatInApprovalwordsSignedPermission): SignedPermissionOfApprovalwords = SignedPermissionOfApprovalwords(
        rows = list(from.rowsLength()) { inApprovalwordsPermissionRow(from.rows(inApprovalwordsSignedPermissionRows, it)) },
        computers = from.computers(inApprovalwordsSignedPermissionComputers)?.let { inApprovalwordsSentence(it) },
        lasts = from.lasts(inApprovalwordsSignedPermissionLasts)?.let { inApprovalwordsSentence(it) },
        replaces = from.replaces(inApprovalwordsSignedPermissionReplaces)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsPermissionRow(from: FlatInApprovalwordsPermissionRow): PermissionRowOfApprovalwords = PermissionRowOfApprovalwords(
        holder = inApprovalwordsSentence(from.holder(inApprovalwordsPermissionRowHolder)),
        subject = inApprovalwordsSentence(from.subject(inApprovalwordsPermissionRowSubject)),
        unnamed = from.unnamed(inApprovalwordsPermissionRowUnnamed)?.let { inApprovalwordsSentence(it) },
        resource = from.resource(inApprovalwordsPermissionRowResource)?.let { inApprovalwordsSentence(it) },
        effects = list(from.effectsLength()) { inApprovalwordsSentence(from.effects(inApprovalwordsPermissionRowEffects, it)) },
        methods = from.methods(inApprovalwordsPermissionRowMethods)?.let { inApprovalwordsSentence(it) },
        destination = from.destination(inApprovalwordsPermissionRowDestination)?.let { inApprovalwordsDestinationWords(it) },
        signsIn = from.signsIn(inApprovalwordsPermissionRowSignsIn)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsSettingsWords(from: FlatInApprovalwordsSettingsWords): SettingsWordsOfApprovalwords = SettingsWordsOfApprovalwords(
        changes = list(from.changesLength()) { inApprovalwordsChangeWords(from.changes(inApprovalwordsSettingsWordsChanges, it)) },
        exact = from.exact(inApprovalwordsSettingsWordsExact)?.let { inApprovalwordsSentence(it) },
        safety = from.safety(inApprovalwordsSettingsWordsSafety)?.let { pairOfInApprovalwordsSentenceAndInApprovalwordsSentence(it) },
        replaces = from.replaces(inApprovalwordsSettingsWordsReplaces)?.let { inApprovalwordsSentence(it) },
        policies = list(from.policiesLength()) { inApprovalwordsPolicyWords(from.policies(inApprovalwordsSettingsWordsPolicies, it)) },
        programsTitle = from.programsTitle(inApprovalwordsSettingsWordsProgramsTitle)?.let { inApprovalwordsSentence(it) },
        starts = list(from.startsLength()) { inApprovalwordsStartWords(from.starts(inApprovalwordsSettingsWordsStarts, it)) },
        filesTitle = from.filesTitle(inApprovalwordsSettingsWordsFilesTitle)?.let { inApprovalwordsSentence(it) },
        files = list(from.filesLength()) { pairOfInApprovalwordsSentenceAndInApprovalwordsSentence(from.files(inApprovalwordsSettingsWordsFiles, it)) },
        projectsTitle = from.projectsTitle(inApprovalwordsSettingsWordsProjectsTitle)?.let { inApprovalwordsSentence(it) },
        effectsTitle = from.effectsTitle(inApprovalwordsSettingsWordsEffectsTitle)?.let { inApprovalwordsSentence(it) },
        effects = list(from.effectsLength()) { inApprovalwordsSentence(from.effects(inApprovalwordsSettingsWordsEffects, it)) },
        modules = list(from.modulesLength()) { pairOfInApprovalwordsSentenceAndListNamed13InOrder(from.modules(inApprovalwordsSettingsWordsModules, it)) },
        rollback = list(from.rollbackLength()) { inApprovalwordsRollbackWords(from.rollback(inApprovalwordsSettingsWordsRollback, it)) },
        notShown = from.notShown(inApprovalwordsSettingsWordsNotShown)?.let { inApprovalwordsSentence(it) },
        noNote = from.noNote(inApprovalwordsSettingsWordsNoNote)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsChangeWords(from: FlatInApprovalwordsChangeWords): ChangeWordsOfApprovalwords = ChangeWordsOfApprovalwords(
        module = from.module(inApprovalwordsChangeWordsModule)?.let { inApprovalwordsSentence(it) },
        values = from.values(inApprovalwordsChangeWordsValues)?.let { pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue(it) },
        sources = from.sources(inApprovalwordsChangeWordsSources)?.let { pairOfInApprovalwordsSentenceAndInApprovalwordsSentence(it) },
        applies = from.applies(inApprovalwordsChangeWordsApplies)?.let { inApprovalwordsSentence(it) },
        loosens = from.loosens(inApprovalwordsChangeWordsLoosens)?.let { inApprovalwordsSentence(it) },
        changedBy = from.changedBy(inApprovalwordsChangeWordsChangedBy)?.let { inApprovalwordsChangedByWords(it) },
    )

    fun inApprovalwordsSettingValue(from: FlatInApprovalwordsSettingValue): SettingValueOfApprovalwords = when (val variant = from.variant()) {
        FlatInApprovalwordsSettingValueVariant.App -> SettingValueOfApprovalwords.App(
            sentence = inApprovalwordsSentence(from.sentence(inApprovalwordsSettingValueAppSentence)),
        )
        FlatInApprovalwordsSettingValueVariant.Own -> SettingValueOfApprovalwords.Own(text = from.text())
        else -> throw BadBytes("SettingValueOfApprovalwords $variant")
    }

    fun inApprovalwordsChangedByWords(from: FlatInApprovalwordsChangedByWords): ChangedByWordsOfApprovalwords = ChangedByWordsOfApprovalwords(
        authors = list(from.authorsLength()) { inApprovalwordsAuthorWords(from.authors(inApprovalwordsChangedByWordsAuthors, it)) },
        others = from.others(inApprovalwordsChangedByWordsOthers)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsAuthorWords(from: FlatInApprovalwordsAuthorWords): AuthorWordsOfApprovalwords = AuthorWordsOfApprovalwords(
        line = inApprovalwordsSentence(from.line(inApprovalwordsAuthorWordsLine)),
        wrote = from.wrote(inApprovalwordsAuthorWordsWrote)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsPolicyWords(from: FlatInApprovalwordsPolicyWords): PolicyWordsOfApprovalwords = PolicyWordsOfApprovalwords(
        title = inApprovalwordsSentence(from.title(inApprovalwordsPolicyWordsTitle)),
        note = from.note(inApprovalwordsPolicyWordsNote)?.let { inApprovalwordsSentence(it) },
        entries = list(from.entriesLength()) { inApprovalwordsEntryWords(from.entries(inApprovalwordsPolicyWordsEntries, it)) },
        programs = from.programs(inApprovalwordsPolicyWordsPrograms)?.let { pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue(it) },
    )

    fun inApprovalwordsEntryWords(from: FlatInApprovalwordsEntryWords): EntryWordsOfApprovalwords = EntryWordsOfApprovalwords(
        title = from.title(inApprovalwordsEntryWordsTitle)?.let { inApprovalwordsSentence(it) },
        before = from.before(inApprovalwordsEntryWordsBefore)?.let { inApprovalwordsSettingValue(it) },
        after = from.after(inApprovalwordsEntryWordsAfter)?.let { inApprovalwordsSettingValue(it) },
    )

    fun inApprovalwordsStartWords(from: FlatInApprovalwordsStartWords): StartWordsOfApprovalwords = StartWordsOfApprovalwords(
        title = inApprovalwordsSentence(from.title(inApprovalwordsStartWordsTitle)),
        note = from.note(inApprovalwordsStartWordsNote)?.let { inApprovalwordsSentence(it) },
        programs = list(from.programsLength()) { pairOfListNamed518InOrderAndListNamed518InOrder(from.programs(inApprovalwordsStartWordsPrograms, it)) },
        programs = list(from.programsLength()) { pairOfListNamed519InOrderAndListNamed519InOrder(from.programs(inApprovalwordsStartWordsPrograms, it)) },
    )

    fun inApprovalwordsRollbackWords(from: FlatInApprovalwordsRollbackWords): RollbackWordsOfApprovalwords = RollbackWordsOfApprovalwords(
        title = inApprovalwordsSentence(from.title(inApprovalwordsRollbackWordsTitle)),
        approvedThen = inApprovalwordsSettingValue(from.approvedThen(inApprovalwordsRollbackWordsApprovedThen)),
        onDiskNow = inApprovalwordsSettingValue(from.onDiskNow(inApprovalwordsRollbackWordsOnDiskNow)),
    )

    fun inApprovalwordsInstallWords(from: FlatInApprovalwordsInstallWords): InstallWordsOfApprovalwords = InstallWordsOfApprovalwords(
        runsOn = inApprovalwordsSentence(from.runsOn(inApprovalwordsInstallWordsRunsOn)),
        version = inApprovalwordsSentence(from.version(inApprovalwordsInstallWordsVersion)),
        allows = from.allows(inApprovalwordsInstallWordsAllows)?.let { inApprovalwordsSentence(it) },
        requests = list(from.requestsLength()) { inApprovalwordsInstallRequestWords(from.requests(inApprovalwordsInstallWordsRequests, it)) },
        saysItself = from.saysItself(inApprovalwordsInstallWordsSaysItself)?.let { inApprovalwordsSentence(it) },
        source = from.source(inApprovalwordsInstallWordsSource)?.let { inApprovalwordsSentence(it) },
        trial = from.trial(inApprovalwordsInstallWordsTrial)?.let { inApprovalwordsSentence(it) },
        comparison = from.comparison(inApprovalwordsInstallWordsComparison)?.let { inApprovalwordsComparisonWords(it) },
        capabilities = from.capabilities(inApprovalwordsInstallWordsCapabilities)?.let { inApprovalwordsSentence(it) },
    )

    fun inApprovalwordsInstallRequestWords(from: FlatInApprovalwordsInstallRequestWords): InstallRequestWordsOfApprovalwords = InstallRequestWordsOfApprovalwords(
        subject = inApprovalwordsSentence(from.subject(inApprovalwordsInstallRequestWordsSubject)),
        destination = inApprovalwordsDestinationWords(from.destination(inApprovalwordsInstallRequestWordsDestination)),
        methods = from.methods(inApprovalwordsInstallRequestWordsMethods)?.let { inApprovalwordsSentence(it) },
        lasts = inApprovalwordsSentence(from.lasts(inApprovalwordsInstallRequestWordsLasts)),
    )

    fun inApprovalwordsVaultWords(from: FlatInApprovalwordsVaultWords): VaultWordsOfApprovalwords = VaultWordsOfApprovalwords(
        grants = list(from.grantsLength()) { inApprovalwordsSentence(from.grants(inApprovalwordsVaultWordsGrants, it)) },
        askedName = from.askedName(inApprovalwordsVaultWordsAskedName)?.let { inApprovalwordsSentence(it) },
        lasts = inApprovalwordsSentence(from.lasts(inApprovalwordsVaultWordsLasts)),
    )

    private fun pairOfInApprovalwordsSentenceAndInApprovalwordsSentence(from: FlatPairOfInApprovalwordsSentenceAndInApprovalwordsSentence) = Pair(inApprovalwordsSentence(from.first(pairOfInApprovalwordsSentenceAndInApprovalwordsSentenceFirst)), inApprovalwordsSentence(from.second(pairOfInApprovalwordsSentenceAndInApprovalwordsSentenceSecond)))

    private fun pairOfInApprovalwordsSentenceAndListNamed13InOrder(from: FlatPairOfInApprovalwordsSentenceAndListNamed13InOrder) = Pair(inApprovalwordsSentence(from.first(pairOfInApprovalwordsSentenceAndListNamed13InOrderFirst)), list(from.secondLength()) { inApprovalwordsSentence(from.second(pairOfInApprovalwordsSentenceAndListNamed13InOrderSecond, it)) })

    private fun pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue(from: FlatPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue) = Pair(inApprovalwordsSettingValue(from.first(pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValueFirst)), inApprovalwordsSettingValue(from.second(pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValueSecond)))

    private fun pairOfListNamed518InOrderAndListNamed518InOrder(from: FlatPairOfListNamed518InOrderAndListNamed518InOrder) = Pair(list(from.firstLength()) { inApprovalwordsSettingValue(from.first(pairOfListNamed518InOrderAndListNamed518InOrderFirst, it)) }, list(from.secondLength()) { inApprovalwordsSettingValue(from.second(pairOfListNamed518InOrderAndListNamed518InOrderSecond, it)) })
    private fun pairOfListNamed519InOrderAndListNamed519InOrder(from: FlatPairOfListNamed519InOrderAndListNamed519InOrder) = Pair(list(from.firstLength()) { inApprovalwordsSettingValue(from.first(pairOfListNamed519InOrderAndListNamed519InOrderFirst, it)) }, list(from.secondLength()) { inApprovalwordsSettingValue(from.second(pairOfListNamed519InOrderAndListNamed519InOrderSecond, it)) })
}
