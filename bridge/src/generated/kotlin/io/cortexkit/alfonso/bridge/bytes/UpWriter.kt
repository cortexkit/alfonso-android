// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.AlertsAre
import io.cortexkit.alfonso.bridge.AndroidEnd
import io.cortexkit.alfonso.bridge.Answer
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.ApprovalKeyIs
import io.cortexkit.alfonso.bridge.Arrived
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallReport
import io.cortexkit.alfonso.bridge.Came
import io.cortexkit.alfonso.bridge.Command
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Config
import io.cortexkit.alfonso.bridge.DockCommand
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FileField
import io.cortexkit.alfonso.bridge.FilterValue
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Layout
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnApproval
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.OnCard
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.OnCommands
import io.cortexkit.alfonso.bridge.OnDeleting
import io.cortexkit.alfonso.bridge.OnDetails
import io.cortexkit.alfonso.bridge.OnDocument
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.OnNotes
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.OnQuestion
import io.cortexkit.alfonso.bridge.OnRecord
import io.cortexkit.alfonso.bridge.OnRoom
import io.cortexkit.alfonso.bridge.OnSearch
import io.cortexkit.alfonso.bridge.OnStep
import io.cortexkit.alfonso.bridge.OnVoice
import io.cortexkit.alfonso.bridge.OpenChat
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.OpenNotes
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.OpenStep
import io.cortexkit.alfonso.bridge.OpenTranscript
import io.cortexkit.alfonso.bridge.Opening
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.PasskeyGave
import io.cortexkit.alfonso.bridge.PermissionsForm
import io.cortexkit.alfonso.bridge.PersonIs
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.PersonaSource
import io.cortexkit.alfonso.bridge.PhoneAddress
import io.cortexkit.alfonso.bridge.PhoneNetwork
import io.cortexkit.alfonso.bridge.PhoneProxy
import io.cortexkit.alfonso.bridge.Post
import io.cortexkit.alfonso.bridge.ProofAnswer
import io.cortexkit.alfonso.bridge.RowsFrom
import io.cortexkit.alfonso.bridge.Selected
import io.cortexkit.alfonso.bridge.ShareTo
import io.cortexkit.alfonso.bridge.Shared
import io.cortexkit.alfonso.bridge.Signal
import io.cortexkit.alfonso.bridge.Sizes
import io.cortexkit.alfonso.bridge.ToFonso
import io.cortexkit.alfonso.bridge.ToShare
import io.cortexkit.alfonso.bridge.VaultCode
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.WaitsKey
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.approval.Allow as AllowOfApproval
import io.cortexkit.alfonso.bridge.approval.Checked as CheckedOfApproval
import io.cortexkit.alfonso.bridge.approval.Tap as TapOfApproval
import io.cortexkit.alfonso.bridge.automations.AutomationKey as AutomationKeyOfAutomations
import io.cortexkit.alfonso.bridge.automations.Filter as FilterOfAutomations
import io.cortexkit.alfonso.bridge.automations.GroupKey as GroupKeyOfAutomations
import io.cortexkit.alfonso.bridge.automations.View as ViewOfAutomations
import io.cortexkit.alfonso.bridge.catalog.PackageId as PackageIdOfCatalog
import io.cortexkit.alfonso.bridge.catalog.View as ViewOfCatalog
import io.cortexkit.alfonso.bridge.changes.AgreeToPost as AgreeToPostOfChanges
import io.cortexkit.alfonso.bridge.changes.AnswerQuestion as AnswerQuestionOfChanges
import io.cortexkit.alfonso.bridge.changes.Answers as AnswersOfChanges
import io.cortexkit.alfonso.bridge.changes.Approve as ApproveOfChanges
import io.cortexkit.alfonso.bridge.changes.Choice as ChoiceOfChanges
import io.cortexkit.alfonso.bridge.changes.Clarify as ClarifyOfChanges
import io.cortexkit.alfonso.bridge.changes.ClearDnd as ClearDndOfChanges
import io.cortexkit.alfonso.bridge.changes.CreateRoom as CreateRoomOfChanges
import io.cortexkit.alfonso.bridge.changes.Dismiss as DismissOfChanges
import io.cortexkit.alfonso.bridge.changes.EndRoom as EndRoomOfChanges
import io.cortexkit.alfonso.bridge.changes.FormAnswer as FormAnswerOfChanges
import io.cortexkit.alfonso.bridge.changes.Invite as InviteOfChanges
import io.cortexkit.alfonso.bridge.changes.Keep as KeepOfChanges
import io.cortexkit.alfonso.bridge.changes.KeepForLater as KeepForLaterOfChanges
import io.cortexkit.alfonso.bridge.changes.Leave as LeaveOfChanges
import io.cortexkit.alfonso.bridge.changes.Member as MemberOfChanges
import io.cortexkit.alfonso.bridge.changes.NotGranted as NotGrantedOfChanges
import io.cortexkit.alfonso.bridge.changes.Owed as OwedOfChanges
import io.cortexkit.alfonso.bridge.changes.Photo as PhotoOfChanges
import io.cortexkit.alfonso.bridge.changes.Remove as RemoveOfChanges
import io.cortexkit.alfonso.bridge.changes.Revoke as RevokeOfChanges
import io.cortexkit.alfonso.bridge.changes.RunCommand as RunCommandOfChanges
import io.cortexkit.alfonso.bridge.changes.SetDnd as SetDndOfChanges
import io.cortexkit.alfonso.bridge.changes.Stop as StopOfChanges
import io.cortexkit.alfonso.bridge.changes.Tap as TapOfChanges
import io.cortexkit.alfonso.bridge.changes.Unmute as UnmuteOfChanges
import io.cortexkit.alfonso.bridge.changes.Whom as WhomOfChanges
import io.cortexkit.alfonso.bridge.chat.Aim as AimOfChat
import io.cortexkit.alfonso.bridge.chat.AllOf as AllOfOfChat
import io.cortexkit.alfonso.bridge.chat.FileKey as FileKeyOfChat
import io.cortexkit.alfonso.bridge.chat.FileOpens as FileOpensOfChat
import io.cortexkit.alfonso.bridge.chat.Goal as GoalOfChat
import io.cortexkit.alfonso.bridge.chat.Window as WindowOfChat
import io.cortexkit.alfonso.bridge.commands.CommandKey as CommandKeyOfCommands
import io.cortexkit.alfonso.bridge.commands.Given as GivenOfCommands
import io.cortexkit.alfonso.bridge.connections.ConnectionKey as ConnectionKeyOfConnections
import io.cortexkit.alfonso.bridge.connections.Edit as EditOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolKey as ToolKeyOfConnections
import io.cortexkit.alfonso.bridge.details.WorkKey as WorkKeyOfDetails
import io.cortexkit.alfonso.bridge.details.WorkKind as WorkKindOfDetails
import io.cortexkit.alfonso.bridge.devices.CardId as CardIdOfDevices
import io.cortexkit.alfonso.bridge.devices.Tap as TapOfDevices
import io.cortexkit.alfonso.bridge.documents.Chat as ChatOfDocuments
import io.cortexkit.alfonso.bridge.documents.Opening as OpeningOfDocuments
import io.cortexkit.alfonso.bridge.documents.Opens as OpensOfDocuments
import io.cortexkit.alfonso.bridge.documents.Piece as PieceOfDocuments
import io.cortexkit.alfonso.bridge.documents.Source as SourceOfDocuments
import io.cortexkit.alfonso.bridge.documents.Spot as SpotOfDocuments
import io.cortexkit.alfonso.bridge.documents.Within as WithinOfDocuments
import io.cortexkit.alfonso.bridge.features.ConnectionsAt as ConnectionsAtOfFeatures
import io.cortexkit.alfonso.bridge.features.Drawn as DrawnOfFeatures
import io.cortexkit.alfonso.bridge.features.Input as InputOfFeatures
import io.cortexkit.alfonso.bridge.features.OnArtifacts as OnArtifactsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnAutomations as OnAutomationsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnBudgets as OnBudgetsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnCatalog as OnCatalogOfFeatures
import io.cortexkit.alfonso.bridge.features.OnConnections as OnConnectionsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnFolders as OnFoldersOfFeatures
import io.cortexkit.alfonso.bridge.features.OnHiring as OnHiringOfFeatures
import io.cortexkit.alfonso.bridge.features.OnHistory as OnHistoryOfFeatures
import io.cortexkit.alfonso.bridge.features.OnJourney as OnJourneyOfFeatures
import io.cortexkit.alfonso.bridge.features.OnMakeup as OnMakeupOfFeatures
import io.cortexkit.alfonso.bridge.features.OnMakeupPreview as OnMakeupPreviewOfFeatures
import io.cortexkit.alfonso.bridge.features.OnProfile as OnProfileOfFeatures
import io.cortexkit.alfonso.bridge.features.OnPrograms as OnProgramsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnProject as OnProjectOfFeatures
import io.cortexkit.alfonso.bridge.features.OnQuotas as OnQuotasOfFeatures
import io.cortexkit.alfonso.bridge.features.OnReach as OnReachOfFeatures
import io.cortexkit.alfonso.bridge.features.OnRecovery as OnRecoveryOfFeatures
import io.cortexkit.alfonso.bridge.features.OnRun as OnRunOfFeatures
import io.cortexkit.alfonso.bridge.features.OnSecrets as OnSecretsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnSetup as OnSetupOfFeatures
import io.cortexkit.alfonso.bridge.features.OnShells as OnShellsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnSignIns as OnSignInsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnVerify as OnVerifyOfFeatures
import io.cortexkit.alfonso.bridge.features.OnWorker as OnWorkerOfFeatures
import io.cortexkit.alfonso.bridge.features.Open as OpenOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenArtifacts as OpenArtifactsOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenCatalog as OpenCatalogOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenConnection as OpenConnectionOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenContext as OpenContextOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenHiring as OpenHiringOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenHistory as OpenHistoryOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenJourney as OpenJourneyOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenMakeup as OpenMakeupOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenMakeupPreview as OpenMakeupPreviewOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenNotices as OpenNoticesOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenPanel as OpenPanelOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenProfile as OpenProfileOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenPrograms as OpenProgramsOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenProject as OpenProjectOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenQuotas as OpenQuotasOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenReach as OpenReachOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenRecovery as OpenRecoveryOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenRun as OpenRunOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenSecrets as OpenSecretsOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenSetup as OpenSetupOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenShells as OpenShellsOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenThread as OpenThreadOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenVerify as OpenVerifyOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenWorker as OpenWorkerOfFeatures
import io.cortexkit.alfonso.bridge.features.Part as PartOfFeatures
import io.cortexkit.alfonso.bridge.features.ReachAt as ReachAtOfFeatures
import io.cortexkit.alfonso.bridge.features.RefusedMessage as RefusedMessageOfFeatures
import io.cortexkit.alfonso.bridge.features.SignInsAt as SignInsAtOfFeatures
import io.cortexkit.alfonso.bridge.files.File as FileOfFiles
import io.cortexkit.alfonso.bridge.flat.AlertsAre as FlatAlertsAre
import io.cortexkit.alfonso.bridge.flat.AlertsAreVariant as FlatAlertsAreVariant
import io.cortexkit.alfonso.bridge.flat.AndroidEnd as FlatAndroidEnd
import io.cortexkit.alfonso.bridge.flat.AndroidEndVariant as FlatAndroidEndVariant
import io.cortexkit.alfonso.bridge.flat.Answer as FlatAnswer
import io.cortexkit.alfonso.bridge.flat.AnswerVariant as FlatAnswerVariant
import io.cortexkit.alfonso.bridge.flat.ApprovalKey as FlatApprovalKey
import io.cortexkit.alfonso.bridge.flat.ApprovalKeyIs as FlatApprovalKeyIs
import io.cortexkit.alfonso.bridge.flat.ApprovalKeyIsVariant as FlatApprovalKeyIsVariant
import io.cortexkit.alfonso.bridge.flat.Arrived as FlatArrived
import io.cortexkit.alfonso.bridge.flat.CallNumber as FlatCallNumber
import io.cortexkit.alfonso.bridge.flat.CallReport as FlatCallReport
import io.cortexkit.alfonso.bridge.flat.CallReportVariant as FlatCallReportVariant
import io.cortexkit.alfonso.bridge.flat.Came as FlatCame
import io.cortexkit.alfonso.bridge.flat.CameVariant as FlatCameVariant
import io.cortexkit.alfonso.bridge.flat.Command as FlatCommand
import io.cortexkit.alfonso.bridge.flat.Config as FlatConfig
import io.cortexkit.alfonso.bridge.flat.DockCommand as FlatDockCommand
import io.cortexkit.alfonso.bridge.flat.DockCommandVariant as FlatDockCommandVariant
import io.cortexkit.alfonso.bridge.flat.Field as FlatField
import io.cortexkit.alfonso.bridge.flat.FieldVariant as FlatFieldVariant
import io.cortexkit.alfonso.bridge.flat.FileField as FlatFileField
import io.cortexkit.alfonso.bridge.flat.FileFieldVariant as FlatFileFieldVariant
import io.cortexkit.alfonso.bridge.flat.FilterValue as FlatFilterValue
import io.cortexkit.alfonso.bridge.flat.FilterValueVariant as FlatFilterValueVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalAllow as FlatInApprovalAllow
import io.cortexkit.alfonso.bridge.flat.InApprovalChecked as FlatInApprovalChecked
import io.cortexkit.alfonso.bridge.flat.InApprovalCheckedVariant as FlatInApprovalCheckedVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalTap as FlatInApprovalTap
import io.cortexkit.alfonso.bridge.flat.InAutomationsAutomationKey as FlatInAutomationsAutomationKey
import io.cortexkit.alfonso.bridge.flat.InAutomationsFilter as FlatInAutomationsFilter
import io.cortexkit.alfonso.bridge.flat.InAutomationsGroupKey as FlatInAutomationsGroupKey
import io.cortexkit.alfonso.bridge.flat.InAutomationsGroupKeyVariant as FlatInAutomationsGroupKeyVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsView as FlatInAutomationsView
import io.cortexkit.alfonso.bridge.flat.InAutomationsViewVariant as FlatInAutomationsViewVariant
import io.cortexkit.alfonso.bridge.flat.InCatalogPackageId as FlatInCatalogPackageId
import io.cortexkit.alfonso.bridge.flat.InCatalogView as FlatInCatalogView
import io.cortexkit.alfonso.bridge.flat.InChangesAgreeToPost as FlatInChangesAgreeToPost
import io.cortexkit.alfonso.bridge.flat.InChangesAnswerQuestion as FlatInChangesAnswerQuestion
import io.cortexkit.alfonso.bridge.flat.InChangesAnswers as FlatInChangesAnswers
import io.cortexkit.alfonso.bridge.flat.InChangesAnswersVariant as FlatInChangesAnswersVariant
import io.cortexkit.alfonso.bridge.flat.InChangesApprove as FlatInChangesApprove
import io.cortexkit.alfonso.bridge.flat.InChangesChoice as FlatInChangesChoice
import io.cortexkit.alfonso.bridge.flat.InChangesChoiceVariant as FlatInChangesChoiceVariant
import io.cortexkit.alfonso.bridge.flat.InChangesClarify as FlatInChangesClarify
import io.cortexkit.alfonso.bridge.flat.InChangesClearDnd as FlatInChangesClearDnd
import io.cortexkit.alfonso.bridge.flat.InChangesCreateRoom as FlatInChangesCreateRoom
import io.cortexkit.alfonso.bridge.flat.InChangesDismiss as FlatInChangesDismiss
import io.cortexkit.alfonso.bridge.flat.InChangesEndRoom as FlatInChangesEndRoom
import io.cortexkit.alfonso.bridge.flat.InChangesFormAnswer as FlatInChangesFormAnswer
import io.cortexkit.alfonso.bridge.flat.InChangesFormAnswerVariant as FlatInChangesFormAnswerVariant
import io.cortexkit.alfonso.bridge.flat.InChangesInvite as FlatInChangesInvite
import io.cortexkit.alfonso.bridge.flat.InChangesKeep as FlatInChangesKeep
import io.cortexkit.alfonso.bridge.flat.InChangesKeepForLater as FlatInChangesKeepForLater
import io.cortexkit.alfonso.bridge.flat.InChangesKeepVariant as FlatInChangesKeepVariant
import io.cortexkit.alfonso.bridge.flat.InChangesLeave as FlatInChangesLeave
import io.cortexkit.alfonso.bridge.flat.InChangesMember as FlatInChangesMember
import io.cortexkit.alfonso.bridge.flat.InChangesMemberVariant as FlatInChangesMemberVariant
import io.cortexkit.alfonso.bridge.flat.InChangesNotGranted as FlatInChangesNotGranted
import io.cortexkit.alfonso.bridge.flat.InChangesOwed as FlatInChangesOwed
import io.cortexkit.alfonso.bridge.flat.InChangesOwedVariant as FlatInChangesOwedVariant
import io.cortexkit.alfonso.bridge.flat.InChangesPhoto as FlatInChangesPhoto
import io.cortexkit.alfonso.bridge.flat.InChangesRemove as FlatInChangesRemove
import io.cortexkit.alfonso.bridge.flat.InChangesRevoke as FlatInChangesRevoke
import io.cortexkit.alfonso.bridge.flat.InChangesRunCommand as FlatInChangesRunCommand
import io.cortexkit.alfonso.bridge.flat.InChangesSetDnd as FlatInChangesSetDnd
import io.cortexkit.alfonso.bridge.flat.InChangesStop as FlatInChangesStop
import io.cortexkit.alfonso.bridge.flat.InChangesTap as FlatInChangesTap
import io.cortexkit.alfonso.bridge.flat.InChangesTapVariant as FlatInChangesTapVariant
import io.cortexkit.alfonso.bridge.flat.InChangesUnmute as FlatInChangesUnmute
import io.cortexkit.alfonso.bridge.flat.InChangesWhom as FlatInChangesWhom
import io.cortexkit.alfonso.bridge.flat.InChangesWhomVariant as FlatInChangesWhomVariant
import io.cortexkit.alfonso.bridge.flat.InChatAim as FlatInChatAim
import io.cortexkit.alfonso.bridge.flat.InChatAimVariant as FlatInChatAimVariant
import io.cortexkit.alfonso.bridge.flat.InChatAllOf as FlatInChatAllOf
import io.cortexkit.alfonso.bridge.flat.InChatAllOfVariant as FlatInChatAllOfVariant
import io.cortexkit.alfonso.bridge.flat.InChatFileKey as FlatInChatFileKey
import io.cortexkit.alfonso.bridge.flat.InChatFileKeyVariant as FlatInChatFileKeyVariant
import io.cortexkit.alfonso.bridge.flat.InChatFileOpens as FlatInChatFileOpens
import io.cortexkit.alfonso.bridge.flat.InChatGoal as FlatInChatGoal
import io.cortexkit.alfonso.bridge.flat.InChatGoalVariant as FlatInChatGoalVariant
import io.cortexkit.alfonso.bridge.flat.InChatWindow as FlatInChatWindow
import io.cortexkit.alfonso.bridge.flat.InCommandsCommandKey as FlatInCommandsCommandKey
import io.cortexkit.alfonso.bridge.flat.InCommandsGiven as FlatInCommandsGiven
import io.cortexkit.alfonso.bridge.flat.InCommandsGivenVariant as FlatInCommandsGivenVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsConnectionKey as FlatInConnectionsConnectionKey
import io.cortexkit.alfonso.bridge.flat.InConnectionsEdit as FlatInConnectionsEdit
import io.cortexkit.alfonso.bridge.flat.InConnectionsEditVariant as FlatInConnectionsEditVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolKey as FlatInConnectionsToolKey
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKey as FlatInDetailsWorkKey
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKind as FlatInDetailsWorkKind
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKindVariant as FlatInDetailsWorkKindVariant
import io.cortexkit.alfonso.bridge.flat.InDevicesCardId as FlatInDevicesCardId
import io.cortexkit.alfonso.bridge.flat.InDevicesTap as FlatInDevicesTap
import io.cortexkit.alfonso.bridge.flat.InDocumentsChat as FlatInDocumentsChat
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpening as FlatInDocumentsOpening
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpens as FlatInDocumentsOpens
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpensVariant as FlatInDocumentsOpensVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsPiece as FlatInDocumentsPiece
import io.cortexkit.alfonso.bridge.flat.InDocumentsSource as FlatInDocumentsSource
import io.cortexkit.alfonso.bridge.flat.InDocumentsSourceVariant as FlatInDocumentsSourceVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsSpot as FlatInDocumentsSpot
import io.cortexkit.alfonso.bridge.flat.InDocumentsWithin as FlatInDocumentsWithin
import io.cortexkit.alfonso.bridge.flat.InDocumentsWithinVariant as FlatInDocumentsWithinVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesConnectionsAt as FlatInFeaturesConnectionsAt
import io.cortexkit.alfonso.bridge.flat.InFeaturesConnectionsAtVariant as FlatInFeaturesConnectionsAtVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesDrawn as FlatInFeaturesDrawn
import io.cortexkit.alfonso.bridge.flat.InFeaturesInput as FlatInFeaturesInput
import io.cortexkit.alfonso.bridge.flat.InFeaturesInputVariant as FlatInFeaturesInputVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnArtifacts as FlatInFeaturesOnArtifacts
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnArtifactsVariant as FlatInFeaturesOnArtifactsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnAutomations as FlatInFeaturesOnAutomations
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnAutomationsVariant as FlatInFeaturesOnAutomationsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnBudgets as FlatInFeaturesOnBudgets
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnBudgetsVariant as FlatInFeaturesOnBudgetsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnCatalog as FlatInFeaturesOnCatalog
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnCatalogVariant as FlatInFeaturesOnCatalogVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnConnections as FlatInFeaturesOnConnections
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnConnectionsVariant as FlatInFeaturesOnConnectionsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnFolders as FlatInFeaturesOnFolders
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnFoldersVariant as FlatInFeaturesOnFoldersVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnHiring as FlatInFeaturesOnHiring
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnHiringVariant as FlatInFeaturesOnHiringVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnHistory as FlatInFeaturesOnHistory
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnHistoryVariant as FlatInFeaturesOnHistoryVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnJourney as FlatInFeaturesOnJourney
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnJourneyVariant as FlatInFeaturesOnJourneyVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnMakeup as FlatInFeaturesOnMakeup
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnMakeupPreview as FlatInFeaturesOnMakeupPreview
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnMakeupPreviewVariant as FlatInFeaturesOnMakeupPreviewVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnMakeupVariant as FlatInFeaturesOnMakeupVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnProfile as FlatInFeaturesOnProfile
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnProfileVariant as FlatInFeaturesOnProfileVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnPrograms as FlatInFeaturesOnPrograms
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnProgramsVariant as FlatInFeaturesOnProgramsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnProject as FlatInFeaturesOnProject
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnProjectVariant as FlatInFeaturesOnProjectVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnQuotas as FlatInFeaturesOnQuotas
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnQuotasVariant as FlatInFeaturesOnQuotasVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnReach as FlatInFeaturesOnReach
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnReachVariant as FlatInFeaturesOnReachVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnRecovery as FlatInFeaturesOnRecovery
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnRecoveryVariant as FlatInFeaturesOnRecoveryVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnRun as FlatInFeaturesOnRun
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnRunVariant as FlatInFeaturesOnRunVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnSecrets as FlatInFeaturesOnSecrets
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnSecretsVariant as FlatInFeaturesOnSecretsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnSetup as FlatInFeaturesOnSetup
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnSetupVariant as FlatInFeaturesOnSetupVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnShells as FlatInFeaturesOnShells
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnShellsVariant as FlatInFeaturesOnShellsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnSignIns as FlatInFeaturesOnSignIns
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnSignInsVariant as FlatInFeaturesOnSignInsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnVerify as FlatInFeaturesOnVerify
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnVerifyVariant as FlatInFeaturesOnVerifyVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnWorker as FlatInFeaturesOnWorker
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnWorkerVariant as FlatInFeaturesOnWorkerVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpen as FlatInFeaturesOpen
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenArtifacts as FlatInFeaturesOpenArtifacts
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenCatalog as FlatInFeaturesOpenCatalog
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenConnection as FlatInFeaturesOpenConnection
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenContext as FlatInFeaturesOpenContext
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenHiring as FlatInFeaturesOpenHiring
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenHiringVariant as FlatInFeaturesOpenHiringVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenHistory as FlatInFeaturesOpenHistory
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenJourney as FlatInFeaturesOpenJourney
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenMakeup as FlatInFeaturesOpenMakeup
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenMakeupPreview as FlatInFeaturesOpenMakeupPreview
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenNotices as FlatInFeaturesOpenNotices
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenNoticesVariant as FlatInFeaturesOpenNoticesVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenPanel as FlatInFeaturesOpenPanel
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenProfile as FlatInFeaturesOpenProfile
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenPrograms as FlatInFeaturesOpenPrograms
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenProject as FlatInFeaturesOpenProject
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenQuotas as FlatInFeaturesOpenQuotas
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenReach as FlatInFeaturesOpenReach
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenRecovery as FlatInFeaturesOpenRecovery
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenRecoveryVariant as FlatInFeaturesOpenRecoveryVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenRun as FlatInFeaturesOpenRun
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenSecrets as FlatInFeaturesOpenSecrets
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenSecretsVariant as FlatInFeaturesOpenSecretsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenSetup as FlatInFeaturesOpenSetup
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenShells as FlatInFeaturesOpenShells
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenThread as FlatInFeaturesOpenThread
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenVariant as FlatInFeaturesOpenVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenVerify as FlatInFeaturesOpenVerify
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenVerifyVariant as FlatInFeaturesOpenVerifyVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenWorker as FlatInFeaturesOpenWorker
import io.cortexkit.alfonso.bridge.flat.InFeaturesPart as FlatInFeaturesPart
import io.cortexkit.alfonso.bridge.flat.InFeaturesPartVariant as FlatInFeaturesPartVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesReachAt as FlatInFeaturesReachAt
import io.cortexkit.alfonso.bridge.flat.InFeaturesReachAtVariant as FlatInFeaturesReachAtVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesRefusedMessage as FlatInFeaturesRefusedMessage
import io.cortexkit.alfonso.bridge.flat.InFeaturesSignInsAt as FlatInFeaturesSignInsAt
import io.cortexkit.alfonso.bridge.flat.InFeaturesSignInsAtVariant as FlatInFeaturesSignInsAtVariant
import io.cortexkit.alfonso.bridge.flat.InFilesFile as FlatInFilesFile
import io.cortexkit.alfonso.bridge.flat.InHiringPersonaPreview as FlatInHiringPersonaPreview
import io.cortexkit.alfonso.bridge.flat.InInstallAsked as FlatInInstallAsked
import io.cortexkit.alfonso.bridge.flat.InInstallPackageKind as FlatInInstallPackageKind
import io.cortexkit.alfonso.bridge.flat.InInstallPackageKindVariant as FlatInInstallPackageKindVariant
import io.cortexkit.alfonso.bridge.flat.InInstallWhat as FlatInInstallWhat
import io.cortexkit.alfonso.bridge.flat.InInstallWhatVariant as FlatInInstallWhatVariant
import io.cortexkit.alfonso.bridge.flat.InJoinAndroidAnswer as FlatInJoinAndroidAnswer
import io.cortexkit.alfonso.bridge.flat.InJoinAndroidAnswerVariant as FlatInJoinAndroidAnswerVariant
import io.cortexkit.alfonso.bridge.flat.InJoinGivenNames as FlatInJoinGivenNames
import io.cortexkit.alfonso.bridge.flat.InJoinSignInWith as FlatInJoinSignInWith
import io.cortexkit.alfonso.bridge.flat.InJoinSignInWithVariant as FlatInJoinSignInWithVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupSkillWish as FlatInMakeupSkillWish
import io.cortexkit.alfonso.bridge.flat.InMakeupSkillWishVariant as FlatInMakeupSkillWishVariant
import io.cortexkit.alfonso.bridge.flat.InMakeupTap as FlatInMakeupTap
import io.cortexkit.alfonso.bridge.flat.InMakeupTapVariant as FlatInMakeupTapVariant
import io.cortexkit.alfonso.bridge.flat.InMembersDid as FlatInMembersDid
import io.cortexkit.alfonso.bridge.flat.InMembersDidVariant as FlatInMembersDidVariant
import io.cortexkit.alfonso.bridge.flat.InMembersDraft as FlatInMembersDraft
import io.cortexkit.alfonso.bridge.flat.InMembersNamed as FlatInMembersNamed
import io.cortexkit.alfonso.bridge.flat.InMembersOpen as FlatInMembersOpen
import io.cortexkit.alfonso.bridge.flat.InMembersOpenVariant as FlatInMembersOpenVariant
import io.cortexkit.alfonso.bridge.flat.InNotesDocument as FlatInNotesDocument
import io.cortexkit.alfonso.bridge.flat.InNotesDocumentVariant as FlatInNotesDocumentVariant
import io.cortexkit.alfonso.bridge.flat.InNotesDraft as FlatInNotesDraft
import io.cortexkit.alfonso.bridge.flat.InNotesDraftVariant as FlatInNotesDraftVariant
import io.cortexkit.alfonso.bridge.flat.InNotesField as FlatInNotesField
import io.cortexkit.alfonso.bridge.flat.InNotesFieldVariant as FlatInNotesFieldVariant
import io.cortexkit.alfonso.bridge.flat.InNoticesDoes as FlatInNoticesDoes
import io.cortexkit.alfonso.bridge.flat.InNoticesDoesVariant as FlatInNoticesDoesVariant
import io.cortexkit.alfonso.bridge.flat.InNoticesMuteKey as FlatInNoticesMuteKey
import io.cortexkit.alfonso.bridge.flat.InNoticesNoticeKey as FlatInNoticesNoticeKey
import io.cortexkit.alfonso.bridge.flat.InPanelOnPanel as FlatInPanelOnPanel
import io.cortexkit.alfonso.bridge.flat.InPanelOnPanelVariant as FlatInPanelOnPanelVariant
import io.cortexkit.alfonso.bridge.flat.InPanelSpeed as FlatInPanelSpeed
import io.cortexkit.alfonso.bridge.flat.InPanelSpeedVariant as FlatInPanelSpeedVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderKey as FlatInPermissionsHolderKey
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderKeyVariant as FlatInPermissionsHolderKeyVariant
import io.cortexkit.alfonso.bridge.flat.InProfileChange as FlatInProfileChange
import io.cortexkit.alfonso.bridge.flat.InProfileChangeVariant as FlatInProfileChangeVariant
import io.cortexkit.alfonso.bridge.flat.InProfileScope as FlatInProfileScope
import io.cortexkit.alfonso.bridge.flat.InProgramsProgram as FlatInProgramsProgram
import io.cortexkit.alfonso.bridge.flat.InProgramsProgramVariant as FlatInProgramsProgramVariant
import io.cortexkit.alfonso.bridge.flat.InProgramsShown as FlatInProgramsShown
import io.cortexkit.alfonso.bridge.flat.InProgramsShownVariant as FlatInProgramsShownVariant
import io.cortexkit.alfonso.bridge.flat.InProjectKind as FlatInProjectKind
import io.cortexkit.alfonso.bridge.flat.InProjectPack as FlatInProjectPack
import io.cortexkit.alfonso.bridge.flat.InProjectPackId as FlatInProjectPackId
import io.cortexkit.alfonso.bridge.flat.InProjectSubject as FlatInProjectSubject
import io.cortexkit.alfonso.bridge.flat.InProjectSubjectVariant as FlatInProjectSubjectVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionAttachment as FlatInQuestionAttachment
import io.cortexkit.alfonso.bridge.flat.InQuestionAttachmentKind as FlatInQuestionAttachmentKind
import io.cortexkit.alfonso.bridge.flat.InQuestionAttachmentKindVariant as FlatInQuestionAttachmentKindVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionField as FlatInQuestionField
import io.cortexkit.alfonso.bridge.flat.InQuestionFieldVariant as FlatInQuestionFieldVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionOpens as FlatInQuestionOpens
import io.cortexkit.alfonso.bridge.flat.InQuestionOpensVariant as FlatInQuestionOpensVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionQuestionText as FlatInQuestionQuestionText
import io.cortexkit.alfonso.bridge.flat.InQuestionQuestionTextVariant as FlatInQuestionQuestionTextVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasAccountKey as FlatInQuotasAccountKey
import io.cortexkit.alfonso.bridge.flat.InQuotasAccountKeyVariant as FlatInQuotasAccountKeyVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasResetKind as FlatInQuotasResetKind
import io.cortexkit.alfonso.bridge.flat.InQuotasResetKindVariant as FlatInQuotasResetKindVariant
import io.cortexkit.alfonso.bridge.flat.InRoomsRowKey as FlatInRoomsRowKey
import io.cortexkit.alfonso.bridge.flat.InRoomsRowKeyVariant as FlatInRoomsRowKeyVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsCardKey as FlatInSecretsCardKey
import io.cortexkit.alfonso.bridge.flat.InSecretsEdit as FlatInSecretsEdit
import io.cortexkit.alfonso.bridge.flat.InSecretsEditVariant as FlatInSecretsEditVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsField as FlatInSecretsField
import io.cortexkit.alfonso.bridge.flat.InSecretsFieldName as FlatInSecretsFieldName
import io.cortexkit.alfonso.bridge.flat.InSecretsFieldVariant as FlatInSecretsFieldVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsRowKey as FlatInSecretsRowKey
import io.cortexkit.alfonso.bridge.flat.InSetupModel as FlatInSetupModel
import io.cortexkit.alfonso.bridge.flat.InSetupZone as FlatInSetupZone
import io.cortexkit.alfonso.bridge.flat.InSetupZoneChange as FlatInSetupZoneChange
import io.cortexkit.alfonso.bridge.flat.InSigninsAction as FlatInSigninsAction
import io.cortexkit.alfonso.bridge.flat.InSigninsActionVariant as FlatInSigninsActionVariant
import io.cortexkit.alfonso.bridge.flat.InSigninsPlace as FlatInSigninsPlace
import io.cortexkit.alfonso.bridge.flat.InSigninsSeen as FlatInSigninsSeen
import io.cortexkit.alfonso.bridge.flat.InThreadsOnThread as FlatInThreadsOnThread
import io.cortexkit.alfonso.bridge.flat.InThreadsOnThreadVariant as FlatInThreadsOnThreadVariant
import io.cortexkit.alfonso.bridge.flat.InWordsMisled as FlatInWordsMisled
import io.cortexkit.alfonso.bridge.flat.InWordsTarget as FlatInWordsTarget
import io.cortexkit.alfonso.bridge.flat.InWordsTargetVariant as FlatInWordsTargetVariant
import io.cortexkit.alfonso.bridge.flat.InWorkerLoss as FlatInWorkerLoss
import io.cortexkit.alfonso.bridge.flat.Kind as FlatKind
import io.cortexkit.alfonso.bridge.flat.KindVariant as FlatKindVariant
import io.cortexkit.alfonso.bridge.flat.Layout as FlatLayout
import io.cortexkit.alfonso.bridge.flat.LayoutVariant as FlatLayoutVariant
import io.cortexkit.alfonso.bridge.flat.LinkIn as FlatLinkIn
import io.cortexkit.alfonso.bridge.flat.LinkInVariant as FlatLinkInVariant
import io.cortexkit.alfonso.bridge.flat.OnAccount as FlatOnAccount
import io.cortexkit.alfonso.bridge.flat.OnAccountVariant as FlatOnAccountVariant
import io.cortexkit.alfonso.bridge.flat.OnApproval as FlatOnApproval
import io.cortexkit.alfonso.bridge.flat.OnApprovalVariant as FlatOnApprovalVariant
import io.cortexkit.alfonso.bridge.flat.OnCall as FlatOnCall
import io.cortexkit.alfonso.bridge.flat.OnCallVariant as FlatOnCallVariant
import io.cortexkit.alfonso.bridge.flat.OnCard as FlatOnCard
import io.cortexkit.alfonso.bridge.flat.OnCardVariant as FlatOnCardVariant
import io.cortexkit.alfonso.bridge.flat.OnChat as FlatOnChat
import io.cortexkit.alfonso.bridge.flat.OnChatVariant as FlatOnChatVariant
import io.cortexkit.alfonso.bridge.flat.OnCommands as FlatOnCommands
import io.cortexkit.alfonso.bridge.flat.OnCommandsVariant as FlatOnCommandsVariant
import io.cortexkit.alfonso.bridge.flat.OnDeleting as FlatOnDeleting
import io.cortexkit.alfonso.bridge.flat.OnDeletingVariant as FlatOnDeletingVariant
import io.cortexkit.alfonso.bridge.flat.OnDetails as FlatOnDetails
import io.cortexkit.alfonso.bridge.flat.OnDetailsVariant as FlatOnDetailsVariant
import io.cortexkit.alfonso.bridge.flat.OnDocument as FlatOnDocument
import io.cortexkit.alfonso.bridge.flat.OnDocumentVariant as FlatOnDocumentVariant
import io.cortexkit.alfonso.bridge.flat.OnFeature as FlatOnFeature
import io.cortexkit.alfonso.bridge.flat.OnFeatureVariant as FlatOnFeatureVariant
import io.cortexkit.alfonso.bridge.flat.OnJoining as FlatOnJoining
import io.cortexkit.alfonso.bridge.flat.OnJoiningVariant as FlatOnJoiningVariant
import io.cortexkit.alfonso.bridge.flat.OnNotes as FlatOnNotes
import io.cortexkit.alfonso.bridge.flat.OnNotesVariant as FlatOnNotesVariant
import io.cortexkit.alfonso.bridge.flat.OnPermissions as FlatOnPermissions
import io.cortexkit.alfonso.bridge.flat.OnPermissionsVariant as FlatOnPermissionsVariant
import io.cortexkit.alfonso.bridge.flat.OnQuestion as FlatOnQuestion
import io.cortexkit.alfonso.bridge.flat.OnQuestionVariant as FlatOnQuestionVariant
import io.cortexkit.alfonso.bridge.flat.OnRecord as FlatOnRecord
import io.cortexkit.alfonso.bridge.flat.OnRecordVariant as FlatOnRecordVariant
import io.cortexkit.alfonso.bridge.flat.OnRoom as FlatOnRoom
import io.cortexkit.alfonso.bridge.flat.OnRoomVariant as FlatOnRoomVariant
import io.cortexkit.alfonso.bridge.flat.OnSearch as FlatOnSearch
import io.cortexkit.alfonso.bridge.flat.OnSearchVariant as FlatOnSearchVariant
import io.cortexkit.alfonso.bridge.flat.OnStep as FlatOnStep
import io.cortexkit.alfonso.bridge.flat.OnStepVariant as FlatOnStepVariant
import io.cortexkit.alfonso.bridge.flat.OnVoice as FlatOnVoice
import io.cortexkit.alfonso.bridge.flat.OnVoiceVariant as FlatOnVoiceVariant
import io.cortexkit.alfonso.bridge.flat.OpenChat as FlatOpenChat
import io.cortexkit.alfonso.bridge.flat.OpenDocument as FlatOpenDocument
import io.cortexkit.alfonso.bridge.flat.OpenDocumentVariant as FlatOpenDocumentVariant
import io.cortexkit.alfonso.bridge.flat.OpenNotes as FlatOpenNotes
import io.cortexkit.alfonso.bridge.flat.OpenNotesVariant as FlatOpenNotesVariant
import io.cortexkit.alfonso.bridge.flat.OpenPage as FlatOpenPage
import io.cortexkit.alfonso.bridge.flat.OpenPageVariant as FlatOpenPageVariant
import io.cortexkit.alfonso.bridge.flat.OpenStep as FlatOpenStep
import io.cortexkit.alfonso.bridge.flat.OpenTranscript as FlatOpenTranscript
import io.cortexkit.alfonso.bridge.flat.Opening as FlatOpening
import io.cortexkit.alfonso.bridge.flat.PageInput as FlatPageInput
import io.cortexkit.alfonso.bridge.flat.PageInputVariant as FlatPageInputVariant
import io.cortexkit.alfonso.bridge.flat.PairOfComputerKeyAndInProgramsProgram as FlatPairOfComputerKeyAndInProgramsProgram
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndInChangesFormAnswer as FlatPairOfTextAndInChangesFormAnswer
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndText as FlatPairOfTextAndText
import io.cortexkit.alfonso.bridge.flat.PairOfU32AndU32 as FlatPairOfU32AndU32
import io.cortexkit.alfonso.bridge.flat.PasskeyGave as FlatPasskeyGave
import io.cortexkit.alfonso.bridge.flat.PasskeyGaveVariant as FlatPasskeyGaveVariant
import io.cortexkit.alfonso.bridge.flat.PermissionsForm as FlatPermissionsForm
import io.cortexkit.alfonso.bridge.flat.PermissionsFormVariant as FlatPermissionsFormVariant
import io.cortexkit.alfonso.bridge.flat.PersonIs as FlatPersonIs
import io.cortexkit.alfonso.bridge.flat.PersonIsVariant as FlatPersonIsVariant
import io.cortexkit.alfonso.bridge.flat.PersonaInfo as FlatPersonaInfo
import io.cortexkit.alfonso.bridge.flat.PersonaSource as FlatPersonaSource
import io.cortexkit.alfonso.bridge.flat.PersonaSourceVariant as FlatPersonaSourceVariant
import io.cortexkit.alfonso.bridge.flat.PhoneAddress as FlatPhoneAddress
import io.cortexkit.alfonso.bridge.flat.PhoneNetwork as FlatPhoneNetwork
import io.cortexkit.alfonso.bridge.flat.PhoneProxy as FlatPhoneProxy
import io.cortexkit.alfonso.bridge.flat.Post as FlatPost
import io.cortexkit.alfonso.bridge.flat.ProofAnswer as FlatProofAnswer
import io.cortexkit.alfonso.bridge.flat.ProofAnswerVariant as FlatProofAnswerVariant
import io.cortexkit.alfonso.bridge.flat.RowsFrom as FlatRowsFrom
import io.cortexkit.alfonso.bridge.flat.RowsFromVariant as FlatRowsFromVariant
import io.cortexkit.alfonso.bridge.flat.Selected as FlatSelected
import io.cortexkit.alfonso.bridge.flat.SelectedVariant as FlatSelectedVariant
import io.cortexkit.alfonso.bridge.flat.ShareTo as FlatShareTo
import io.cortexkit.alfonso.bridge.flat.ShareToVariant as FlatShareToVariant
import io.cortexkit.alfonso.bridge.flat.Shared as FlatShared
import io.cortexkit.alfonso.bridge.flat.Signal as FlatSignal
import io.cortexkit.alfonso.bridge.flat.SignalVariant as FlatSignalVariant
import io.cortexkit.alfonso.bridge.flat.Sizes as FlatSizes
import io.cortexkit.alfonso.bridge.flat.ToFonso as FlatToFonso
import io.cortexkit.alfonso.bridge.flat.ToShare as FlatToShare
import io.cortexkit.alfonso.bridge.flat.VaultCode as FlatVaultCode
import io.cortexkit.alfonso.bridge.flat.VaultCodeVariant as FlatVaultCodeVariant
import io.cortexkit.alfonso.bridge.flat.View as FlatView
import io.cortexkit.alfonso.bridge.flat.ViewVariant as FlatViewVariant
import io.cortexkit.alfonso.bridge.flat.WaitsKey as FlatWaitsKey
import io.cortexkit.alfonso.bridge.flat.WritingField as FlatWritingField
import io.cortexkit.alfonso.bridge.flat.WritingFieldVariant as FlatWritingFieldVariant
import io.cortexkit.alfonso.bridge.hiring.PersonaPreview as PersonaPreviewOfHiring
import io.cortexkit.alfonso.bridge.install.Asked as AskedOfInstall
import io.cortexkit.alfonso.bridge.install.PackageKind as PackageKindOfInstall
import io.cortexkit.alfonso.bridge.install.What as WhatOfInstall
import io.cortexkit.alfonso.bridge.join.AndroidAnswer as AndroidAnswerOfJoin
import io.cortexkit.alfonso.bridge.join.GivenNames as GivenNamesOfJoin
import io.cortexkit.alfonso.bridge.join.SignInWith as SignInWithOfJoin
import io.cortexkit.alfonso.bridge.makeup.SkillWish as SkillWishOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Tap as TapOfMakeup
import io.cortexkit.alfonso.bridge.members.Did as DidOfMembers
import io.cortexkit.alfonso.bridge.members.Draft as DraftOfMembers
import io.cortexkit.alfonso.bridge.members.Named as NamedOfMembers
import io.cortexkit.alfonso.bridge.members.Open as OpenOfMembers
import io.cortexkit.alfonso.bridge.notes.Document as DocumentOfNotes
import io.cortexkit.alfonso.bridge.notes.Draft as DraftOfNotes
import io.cortexkit.alfonso.bridge.notes.Field as FieldOfNotes
import io.cortexkit.alfonso.bridge.notices.Does as DoesOfNotices
import io.cortexkit.alfonso.bridge.notices.MuteKey as MuteKeyOfNotices
import io.cortexkit.alfonso.bridge.notices.NoticeKey as NoticeKeyOfNotices
import io.cortexkit.alfonso.bridge.panel.OnPanel as OnPanelOfPanel
import io.cortexkit.alfonso.bridge.panel.Speed as SpeedOfPanel
import io.cortexkit.alfonso.bridge.permissions.HolderKey as HolderKeyOfPermissions
import io.cortexkit.alfonso.bridge.profile.Change as ChangeOfProfile
import io.cortexkit.alfonso.bridge.profile.Scope as ScopeOfProfile
import io.cortexkit.alfonso.bridge.programs.Program as ProgramOfPrograms
import io.cortexkit.alfonso.bridge.programs.Shown as ShownOfPrograms
import io.cortexkit.alfonso.bridge.project.Kind as KindOfProject
import io.cortexkit.alfonso.bridge.project.Pack as PackOfProject
import io.cortexkit.alfonso.bridge.project.PackId as PackIdOfProject
import io.cortexkit.alfonso.bridge.project.Subject as SubjectOfProject
import io.cortexkit.alfonso.bridge.question.Attachment as AttachmentOfQuestion
import io.cortexkit.alfonso.bridge.question.AttachmentKind as AttachmentKindOfQuestion
import io.cortexkit.alfonso.bridge.question.Field as FieldOfQuestion
import io.cortexkit.alfonso.bridge.question.Opens as OpensOfQuestion
import io.cortexkit.alfonso.bridge.question.QuestionText as QuestionTextOfQuestion
import io.cortexkit.alfonso.bridge.quotas.AccountKey as AccountKeyOfQuotas
import io.cortexkit.alfonso.bridge.quotas.ResetKind as ResetKindOfQuotas
import io.cortexkit.alfonso.bridge.rooms.RowKey as RowKeyOfRooms
import io.cortexkit.alfonso.bridge.secrets.CardKey as CardKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Edit as EditOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Field as FieldOfSecrets
import io.cortexkit.alfonso.bridge.secrets.FieldName as FieldNameOfSecrets
import io.cortexkit.alfonso.bridge.secrets.RowKey as RowKeyOfSecrets
import io.cortexkit.alfonso.bridge.setup.Model as ModelOfSetup
import io.cortexkit.alfonso.bridge.setup.Zone as ZoneOfSetup
import io.cortexkit.alfonso.bridge.setup.ZoneChange as ZoneChangeOfSetup
import io.cortexkit.alfonso.bridge.signins.Action as ActionOfSignins
import io.cortexkit.alfonso.bridge.signins.Place as PlaceOfSignins
import io.cortexkit.alfonso.bridge.signins.Seen as SeenOfSignins
import io.cortexkit.alfonso.bridge.threads.OnThread as OnThreadOfThreads
import io.cortexkit.alfonso.bridge.words.Misled as MisledOfWords
import io.cortexkit.alfonso.bridge.words.Target as TargetOfWords
import io.cortexkit.alfonso.bridge.worker.Loss as LossOfWorker

/** Writes what goes to the core. Each function puts one value into the buffer and returns its place there. */
internal class UpWriter(to: FlatBufferBuilder) : Writing(to) {
    fun inFilesFile(from: FileOfFiles): Int {
        val id = text(from.id.text)
        val storedAs = text(from.storedAs)
        val name = text(from.name)
        val mime = text(from.mime)
        val sha256 = text(from.sha256)
        FlatInFilesFile.startInFilesFile(to)
        FlatInFilesFile.addId(to, id)
        FlatInFilesFile.addStoredAs(to, storedAs)
        FlatInFilesFile.addName(to, name)
        FlatInFilesFile.addMime(to, mime)
        FlatInFilesFile.addSize(to, from.size)
        FlatInFilesFile.addSha256(to, sha256)
        from.longSide?.let { present { FlatInFilesFile.addLongSide(to, it) } }
        return FlatInFilesFile.endInFilesFile(to)
    }

    fun view(from: View): Int = when (from) {
        View.App -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.App)
            FlatView.endView(to)
        }
        View.Home -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Home)
            FlatView.endView(to)
        }
        View.Bell -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Bell)
            FlatView.endView(to)
        }
        View.Filter -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Filter)
            FlatView.endView(to)
        }
        View.Rooms -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Rooms)
            FlatView.endView(to)
        }
        is View.Room -> {
            val room = text(from.room.text)
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Room)
            FlatView.addRoom(to, room)
            FlatView.endView(to)
        }
        is View.Fonso -> {
            val fonso = text(from.fonso.text)
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Fonso)
            FlatView.addFonso(to, fonso)
            FlatView.endView(to)
        }
        is View.Details -> {
            val fonso = text(from.fonso.text)
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Details)
            FlatView.addFonso(to, fonso)
            FlatView.endView(to)
        }
        View.Question -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Question)
            FlatView.endView(to)
        }
        View.Approval -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Approval)
            FlatView.endView(to)
        }
        View.Notes -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Notes)
            FlatView.endView(to)
        }
        View.Version -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Version)
            FlatView.endView(to)
        }
        View.Document -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Document)
            FlatView.endView(to)
        }
        View.Account -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Account)
            FlatView.endView(to)
        }
        View.Chat -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Chat)
            FlatView.endView(to)
        }
        View.Commands -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Commands)
            FlatView.endView(to)
        }
        View.Step -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Step)
            FlatView.endView(to)
        }
        View.Search -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Search)
            FlatView.endView(to)
        }
        View.Permissions -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Permissions)
            FlatView.endView(to)
        }
        is View.Share -> {
            val query = text(from.query)
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Share)
            FlatView.addQuery(to, query)
            FlatView.endView(to)
        }
        View.Fields -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Fields)
            FlatView.endView(to)
        }
        View.Calls -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Calls)
            FlatView.endView(to)
        }
        View.Shortcuts -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Shortcuts)
            FlatView.endView(to)
        }
        View.Record -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Record)
            FlatView.endView(to)
        }
        View.Storage -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Storage)
            FlatView.endView(to)
        }
        is View.Feature -> {
            val feature = text(from.feature)
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Feature)
            FlatView.addFeature(to, feature)
            FlatView.endView(to)
        }
    }

    fun field(from: Field): Int = when (from) {
        is Field.Fonso -> {
            val fonso = text(from.fonso.text)
            FlatField.startField(to)
            FlatField.addVariant(to, FlatFieldVariant.Fonso)
            FlatField.addFonso(to, fonso)
            FlatField.endField(to)
        }
        is Field.Room -> {
            val room = text(from.room.text)
            FlatField.startField(to)
            FlatField.addVariant(to, FlatFieldVariant.Room)
            FlatField.addRoom(to, room)
            FlatField.endField(to)
        }
    }

    fun inNotesDocument(from: DocumentOfNotes): Int = when (from) {
        is DocumentOfNotes.File -> {
            val fonso = text(from.fonso.text)
            val path = text(from.path)
            FlatInNotesDocument.startInNotesDocument(to)
            FlatInNotesDocument.addVariant(to, FlatInNotesDocumentVariant.File)
            FlatInNotesDocument.addFonso(to, fonso)
            FlatInNotesDocument.addPath(to, path)
            FlatInNotesDocument.endInNotesDocument(to)
        }
        is DocumentOfNotes.Attachment -> {
            val question = text(from.question.text)
            val artifact = text(from.artifact)
            FlatInNotesDocument.startInNotesDocument(to)
            FlatInNotesDocument.addVariant(to, FlatInNotesDocumentVariant.Attachment)
            FlatInNotesDocument.addQuestion(to, question)
            FlatInNotesDocument.addArtifact(to, artifact)
            FlatInNotesDocument.endInNotesDocument(to)
        }
    }

    fun approvalKey(from: ApprovalKey): Int {
        val computer = text(from.computer.text)
        val id = text(from.id.text)
        FlatApprovalKey.startApprovalKey(to)
        FlatApprovalKey.addComputer(to, computer)
        FlatApprovalKey.addId(to, id)
        return FlatApprovalKey.endApprovalKey(to)
    }

    fun waitsKey(from: WaitsKey): Int {
        val feature = text(from.feature)
        val code = text(from.code)
        val computer = text(from.computer.text)
        FlatWaitsKey.startWaitsKey(to)
        FlatWaitsKey.addFeature(to, feature)
        FlatWaitsKey.addCode(to, code)
        FlatWaitsKey.addComputer(to, computer)
        FlatWaitsKey.addSince(to, from.since)
        return FlatWaitsKey.endWaitsKey(to)
    }

    fun inChangesOwed(from: OwedOfChanges): Int = when (from) {
        is OwedOfChanges.NoticeRead -> {
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.NoticeRead)
            FlatInChangesOwed.addNotice(to, from.notice)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.NoticeDismissed -> {
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.NoticeDismissed)
            FlatInChangesOwed.addNotice(to, from.notice)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.NoticeMuted -> {
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.NoticeMuted)
            FlatInChangesOwed.addNotice(to, from.notice)
            FlatInChangesOwed.addScope(to, from.scope.ordinal)
            FlatInChangesOwed.addTime(to, from.time.ordinal)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.RoomRead -> {
            val room = text(from.room)
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.RoomRead)
            FlatInChangesOwed.addRoom(to, room)
            FlatInChangesOwed.addThrough(to, from.through)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.PostSettled -> {
            val room = text(from.room)
            val post = text(from.post)
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.PostSettled)
            FlatInChangesOwed.addRoom(to, room)
            FlatInChangesOwed.addPost(to, post)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.CardAllowed -> {
            val card = text(from.card)
            val answer = text(from.answer.text)
            val leftOut = places(from.leftOut) { inChangesNotGranted(it) }
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.CardAllowed)
            FlatInChangesOwed.addCard(to, card)
            FlatInChangesOwed.addRound(to, from.round)
            FlatInChangesOwed.addCommand(to, from.command)
            FlatInChangesOwed.addAnswer(to, answer)
            FlatInChangesOwed.addUntil(to, from.until)
            FlatInChangesOwed.addLeftOut(to, leftOut)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.SenderKeys -> {
            val ids = places(from.ids) { text(it) }
            val sealKey = from.sealKey?.let { text(it) } ?: 0
            val secretIds = places(from.secretIds) { pairOfTextAndText(it) }
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.SenderKeys)
            FlatInChangesOwed.addIds(to, ids)
            FlatInChangesOwed.addSealKey(to, sealKey)
            FlatInChangesOwed.addSecretIds(to, secretIds)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.Here -> {
            val person = personIs(from.person)
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.Here)
            FlatInChangesOwed.addPerson(to, person)
            FlatInChangesOwed.endInChangesOwed(to)
        }
    }

    fun inChangesNotGranted(from: NotGrantedOfChanges): Int {
        val request = text(from.request)
        val code = vaultCode(from.code)
        FlatInChangesNotGranted.startInChangesNotGranted(to)
        FlatInChangesNotGranted.addRequest(to, request)
        FlatInChangesNotGranted.addCode(to, code)
        return FlatInChangesNotGranted.endInChangesNotGranted(to)
    }

    fun vaultCode(from: VaultCode): Int = when (from) {
        VaultCode.ApprovalInvalid -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.ApprovalInvalid)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PhoneNotRegistered -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PhoneNotRegistered)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PhoneNotAttested -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PhoneNotAttested)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PhoneKeyConflict -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PhoneKeyConflict)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.ApprovalKeyUnproven -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.ApprovalKeyUnproven)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PairingUnavailable -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PairingUnavailable)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.StoreError -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.StoreError)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.NotFound -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.NotFound)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PhoneAccessOff -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PhoneAccessOff)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.SyncNotReady -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.SyncNotReady)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.LocalProgramsDisabled -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.LocalProgramsDisabled)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.HomeElsewhere -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.HomeElsewhere)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.SetupIncomplete -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.SetupIncomplete)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.RemoteSetupIncomplete -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.RemoteSetupIncomplete)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.AlreadyDecided -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.AlreadyDecided)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.Expired -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.Expired)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.StatementChanged -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.StatementChanged)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PrincipalNotEnrolled -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PrincipalNotEnrolled)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.EnrollmentNameInUse -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.EnrollmentNameInUse)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.EnrollmentNameHasGrants -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.EnrollmentNameHasGrants)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.GrantConflict -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.GrantConflict)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.CredentialReplaced -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.CredentialReplaced)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.GrantRevocationsPending -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.GrantRevocationsPending)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.LimitExceeded -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.LimitExceeded)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.InvalidParams -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.InvalidParams)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.UnknownMethod -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.UnknownMethod)
            FlatVaultCode.endVaultCode(to)
        }
        is VaultCode.Other -> {
            val word = text(from.word)
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.Other)
            FlatVaultCode.addWord(to, word)
            FlatVaultCode.endVaultCode(to)
        }
    }

    fun personIs(from: PersonIs): Int = when (from) {
        is PersonIs.InFront -> {
            val chatOf = from.chatOf?.let { text(it) } ?: 0
            FlatPersonIs.startPersonIs(to)
            FlatPersonIs.addVariant(to, FlatPersonIsVariant.InFront)
            FlatPersonIs.addChatOf(to, chatOf)
            FlatPersonIs.endPersonIs(to)
        }
        PersonIs.InBack -> {
            FlatPersonIs.startPersonIs(to)
            FlatPersonIs.addVariant(to, FlatPersonIsVariant.InBack)
            FlatPersonIs.endPersonIs(to)
        }
        PersonIs.Locked -> {
            FlatPersonIs.startPersonIs(to)
            FlatPersonIs.addVariant(to, FlatPersonIsVariant.Locked)
            FlatPersonIs.endPersonIs(to)
        }
    }

    fun inWordsTarget(from: TargetOfWords): Int = when (from) {
        is TargetOfWords.Web -> {
            val address = text(from.address)
            val misled = from.misled?.let { inWordsMisled(it) } ?: 0
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.Web)
            FlatInWordsTarget.addAddress(to, address)
            FlatInWordsTarget.addMisled(to, misled)
            FlatInWordsTarget.endInWordsTarget(to)
        }
        is TargetOfWords.File -> {
            val path = text(from.path)
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.File)
            FlatInWordsTarget.addPath(to, path)
            from.line?.let { present { FlatInWordsTarget.addLine(to, it) } }
            FlatInWordsTarget.endInWordsTarget(to)
        }
        is TargetOfWords.Artifact -> {
            val id = text(from.id)
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.Artifact)
            FlatInWordsTarget.addId(to, id)
            FlatInWordsTarget.endInWordsTarget(to)
        }
        is TargetOfWords.Question -> {
            val id = text(from.id)
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.Question)
            FlatInWordsTarget.addId(to, id)
            FlatInWordsTarget.endInWordsTarget(to)
        }
        TargetOfWords.Nothing -> {
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.Nothing)
            FlatInWordsTarget.endInWordsTarget(to)
        }
    }

    fun inWordsMisled(from: MisledOfWords): Int {
        val says = text(from.says)
        val leads = text(from.leads)
        val address = text(from.address)
        FlatInWordsMisled.startInWordsMisled(to)
        FlatInWordsMisled.addSays(to, says)
        FlatInWordsMisled.addLeads(to, leads)
        FlatInWordsMisled.addAddress(to, address)
        return FlatInWordsMisled.endInWordsMisled(to)
    }

    fun filterValue(from: FilterValue): Int = when (from) {
        is FilterValue.Workspace -> {
            val id = text(from.id)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Workspace)
            FlatFilterValue.addId(to, id)
            FlatFilterValue.endFilterValue(to)
        }
        is FilterValue.Program -> {
            val word = text(from.word)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Program)
            FlatFilterValue.addWord(to, word)
            FlatFilterValue.endFilterValue(to)
        }
        is FilterValue.Label -> {
            val label = text(from.label)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Label)
            FlatFilterValue.addLabel(to, label)
            FlatFilterValue.endFilterValue(to)
        }
        is FilterValue.Computer -> {
            val computer = text(from.computer.text)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Computer)
            FlatFilterValue.addComputer(to, computer)
            FlatFilterValue.endFilterValue(to)
        }
        is FilterValue.Project -> {
            val id = text(from.id)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Project)
            FlatFilterValue.addId(to, id)
            FlatFilterValue.endFilterValue(to)
        }
    }

    fun inDetailsWorkKey(from: WorkKeyOfDetails): Int {
        val kind = inDetailsWorkKind(from.kind)
        val id = text(from.id)
        FlatInDetailsWorkKey.startInDetailsWorkKey(to)
        FlatInDetailsWorkKey.addKind(to, kind)
        FlatInDetailsWorkKey.addId(to, id)
        return FlatInDetailsWorkKey.endInDetailsWorkKey(to)
    }

    fun inDetailsWorkKind(from: WorkKindOfDetails): Int = when (from) {
        WorkKindOfDetails.Mason -> {
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Mason)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
        WorkKindOfDetails.Sidekick -> {
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Sidekick)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
        WorkKindOfDetails.Consult -> {
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Consult)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
        WorkKindOfDetails.Campaign -> {
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Campaign)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
        is WorkKindOfDetails.Other -> {
            val word = text(from.word)
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Other)
            FlatInDetailsWorkKind.addWord(to, word)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
    }

    fun inRoomsRowKey(from: RowKeyOfRooms): Int = when (from) {
        is RowKeyOfRooms.Event -> {
            FlatInRoomsRowKey.startInRoomsRowKey(to)
            FlatInRoomsRowKey.addVariant(to, FlatInRoomsRowKeyVariant.Event)
            FlatInRoomsRowKey.addSeq(to, from.seq)
            FlatInRoomsRowKey.endInRoomsRowKey(to)
        }
        is RowKeyOfRooms.Sent -> {
            val command = text(from.command)
            FlatInRoomsRowKey.startInRoomsRowKey(to)
            FlatInRoomsRowKey.addVariant(to, FlatInRoomsRowKeyVariant.Sent)
            FlatInRoomsRowKey.addCommand(to, command)
            FlatInRoomsRowKey.endInRoomsRowKey(to)
        }
        is RowKeyOfRooms.Gap -> {
            FlatInRoomsRowKey.startInRoomsRowKey(to)
            FlatInRoomsRowKey.addVariant(to, FlatInRoomsRowKeyVariant.Gap)
            FlatInRoomsRowKey.addAfter(to, from.after)
            FlatInRoomsRowKey.endInRoomsRowKey(to)
        }
        RowKeyOfRooms.New -> {
            FlatInRoomsRowKey.startInRoomsRowKey(to)
            FlatInRoomsRowKey.addVariant(to, FlatInRoomsRowKeyVariant.New)
            FlatInRoomsRowKey.endInRoomsRowKey(to)
        }
    }

    fun linkIn(from: LinkIn): Int = when (from) {
        is LinkIn.Chat -> {
            val chat = inDocumentsChat(from.chat)
            FlatLinkIn.startLinkIn(to)
            FlatLinkIn.addVariant(to, FlatLinkInVariant.Chat)
            FlatLinkIn.addChat(to, chat)
            FlatLinkIn.endLinkIn(to)
        }
        is LinkIn.Board -> {
            val fonso = text(from.fonso.text)
            FlatLinkIn.startLinkIn(to)
            FlatLinkIn.addVariant(to, FlatLinkInVariant.Board)
            FlatLinkIn.addFonso(to, fonso)
            FlatLinkIn.endLinkIn(to)
        }
        LinkIn.Elsewhere -> {
            FlatLinkIn.startLinkIn(to)
            FlatLinkIn.addVariant(to, FlatLinkInVariant.Elsewhere)
            FlatLinkIn.endLinkIn(to)
        }
    }

    fun inDocumentsChat(from: ChatOfDocuments): Int {
        val computer = text(from.computer.text)
        val harness = text(from.harness)
        val session = text(from.session)
        FlatInDocumentsChat.startInDocumentsChat(to)
        FlatInDocumentsChat.addComputer(to, computer)
        FlatInDocumentsChat.addHarness(to, harness)
        FlatInDocumentsChat.addSession(to, session)
        return FlatInDocumentsChat.endInDocumentsChat(to)
    }

    fun inDocumentsOpens(from: OpensOfDocuments): Int = when (from) {
        OpensOfDocuments.Not -> {
            FlatInDocumentsOpens.startInDocumentsOpens(to)
            FlatInDocumentsOpens.addVariant(to, FlatInDocumentsOpensVariant.Not)
            FlatInDocumentsOpens.endInDocumentsOpens(to)
        }
        is OpensOfDocuments.Web -> {
            val address = text(from.address)
            FlatInDocumentsOpens.startInDocumentsOpens(to)
            FlatInDocumentsOpens.addVariant(to, FlatInDocumentsOpensVariant.Web)
            FlatInDocumentsOpens.addAddress(to, address)
            FlatInDocumentsOpens.endInDocumentsOpens(to)
        }
        is OpensOfDocuments.Question -> {
            val question = text(from.question)
            FlatInDocumentsOpens.startInDocumentsOpens(to)
            FlatInDocumentsOpens.addVariant(to, FlatInDocumentsOpensVariant.Question)
            FlatInDocumentsOpens.addQuestion(to, question)
            FlatInDocumentsOpens.endInDocumentsOpens(to)
        }
        is OpensOfDocuments.Document -> {
            val source = inDocumentsSource(from.source)
            val name = from.name?.let { text(it) } ?: 0
            FlatInDocumentsOpens.startInDocumentsOpens(to)
            FlatInDocumentsOpens.addVariant(to, FlatInDocumentsOpensVariant.Document)
            FlatInDocumentsOpens.addSource(to, source)
            from.line?.let { present { FlatInDocumentsOpens.addLine(to, it) } }
            from.size?.let { present { FlatInDocumentsOpens.addSize(to, it) } }
            FlatInDocumentsOpens.addName(to, name)
            FlatInDocumentsOpens.endInDocumentsOpens(to)
        }
    }

    fun inDocumentsSource(from: SourceOfDocuments): Int = when (from) {
        is SourceOfDocuments.File -> {
            val computer = text(from.computer.text)
            val path = text(from.path)
            FlatInDocumentsSource.startInDocumentsSource(to)
            FlatInDocumentsSource.addVariant(to, FlatInDocumentsSourceVariant.File)
            FlatInDocumentsSource.addComputer(to, computer)
            FlatInDocumentsSource.addPath(to, path)
            FlatInDocumentsSource.endInDocumentsSource(to)
        }
        is SourceOfDocuments.Artifact -> {
            val computer = text(from.computer.text)
            val id = text(from.id)
            FlatInDocumentsSource.startInDocumentsSource(to)
            FlatInDocumentsSource.addVariant(to, FlatInDocumentsSourceVariant.Artifact)
            FlatInDocumentsSource.addComputer(to, computer)
            FlatInDocumentsSource.addId(to, id)
            FlatInDocumentsSource.endInDocumentsSource(to)
        }
        is SourceOfDocuments.Attachment -> {
            val computer = text(from.computer.text)
            val question = text(from.question)
            FlatInDocumentsSource.startInDocumentsSource(to)
            FlatInDocumentsSource.addVariant(to, FlatInDocumentsSourceVariant.Attachment)
            FlatInDocumentsSource.addComputer(to, computer)
            FlatInDocumentsSource.addQuestion(to, question)
            FlatInDocumentsSource.addIndex(to, from.index)
            FlatInDocumentsSource.endInDocumentsSource(to)
        }
        is SourceOfDocuments.Media -> {
            val chat = inDocumentsChat(from.chat)
            val sha256 = text(from.sha256)
            FlatInDocumentsSource.startInDocumentsSource(to)
            FlatInDocumentsSource.addVariant(to, FlatInDocumentsSourceVariant.Media)
            FlatInDocumentsSource.addChat(to, chat)
            FlatInDocumentsSource.addSha256(to, sha256)
            FlatInDocumentsSource.endInDocumentsSource(to)
        }
    }

    fun inQuestionAttachment(from: AttachmentOfQuestion): Int {
        val title = from.title?.let { text(it) } ?: 0
        val kind = inQuestionAttachmentKind(from.kind)
        val mime = from.mime?.let { text(it) } ?: 0
        val pixels = from.pixels?.let { pairOfU32AndU32(it) } ?: 0
        val opens = from.opens?.let { inQuestionOpens(it) } ?: 0
        FlatInQuestionAttachment.startInQuestionAttachment(to)
        FlatInQuestionAttachment.addTitle(to, title)
        FlatInQuestionAttachment.addKind(to, kind)
        FlatInQuestionAttachment.addMime(to, mime)
        from.bytes?.let { present { FlatInQuestionAttachment.addBytes(to, it) } }
        FlatInQuestionAttachment.addPixels(to, pixels)
        FlatInQuestionAttachment.addOpens(to, opens)
        return FlatInQuestionAttachment.endInQuestionAttachment(to)
    }

    fun inQuestionAttachmentKind(from: AttachmentKindOfQuestion): Int = when (from) {
        AttachmentKindOfQuestion.File -> {
            FlatInQuestionAttachmentKind.startInQuestionAttachmentKind(to)
            FlatInQuestionAttachmentKind.addVariant(to, FlatInQuestionAttachmentKindVariant.File)
            FlatInQuestionAttachmentKind.endInQuestionAttachmentKind(to)
        }
        AttachmentKindOfQuestion.Artifact -> {
            FlatInQuestionAttachmentKind.startInQuestionAttachmentKind(to)
            FlatInQuestionAttachmentKind.addVariant(to, FlatInQuestionAttachmentKindVariant.Artifact)
            FlatInQuestionAttachmentKind.endInQuestionAttachmentKind(to)
        }
        AttachmentKindOfQuestion.Link -> {
            FlatInQuestionAttachmentKind.startInQuestionAttachmentKind(to)
            FlatInQuestionAttachmentKind.addVariant(to, FlatInQuestionAttachmentKindVariant.Link)
            FlatInQuestionAttachmentKind.endInQuestionAttachmentKind(to)
        }
        is AttachmentKindOfQuestion.Other -> {
            val word = text(from.word)
            FlatInQuestionAttachmentKind.startInQuestionAttachmentKind(to)
            FlatInQuestionAttachmentKind.addVariant(to, FlatInQuestionAttachmentKindVariant.Other)
            FlatInQuestionAttachmentKind.addWord(to, word)
            FlatInQuestionAttachmentKind.endInQuestionAttachmentKind(to)
        }
    }

    fun inQuestionOpens(from: OpensOfQuestion): Int = when (from) {
        is OpensOfQuestion.Artifact -> {
            val text = text(from.text)
            FlatInQuestionOpens.startInQuestionOpens(to)
            FlatInQuestionOpens.addVariant(to, FlatInQuestionOpensVariant.Artifact)
            FlatInQuestionOpens.addText(to, text)
            FlatInQuestionOpens.endInQuestionOpens(to)
        }
        is OpensOfQuestion.Inline -> {
            FlatInQuestionOpens.startInQuestionOpens(to)
            FlatInQuestionOpens.addVariant(to, FlatInQuestionOpensVariant.Inline)
            FlatInQuestionOpens.addNumber(to, from.number)
            FlatInQuestionOpens.endInQuestionOpens(to)
        }
        is OpensOfQuestion.Web -> {
            val text = text(from.text)
            FlatInQuestionOpens.startInQuestionOpens(to)
            FlatInQuestionOpens.addVariant(to, FlatInQuestionOpensVariant.Web)
            FlatInQuestionOpens.addText(to, text)
            FlatInQuestionOpens.endInQuestionOpens(to)
        }
    }

    fun inDocumentsPiece(from: PieceOfDocuments): Int {
        FlatInDocumentsPiece.startInDocumentsPiece(to)
        FlatInDocumentsPiece.addBlock(to, from.block)
        FlatInDocumentsPiece.addText(to, from.text)
        return FlatInDocumentsPiece.endInDocumentsPiece(to)
    }

    fun inDevicesCardId(from: CardIdOfDevices): Int {
        val id = text(from.id)
        FlatInDevicesCardId.startInDevicesCardId(to)
        FlatInDevicesCardId.addKind(to, from.kind.ordinal)
        FlatInDevicesCardId.addId(to, id)
        return FlatInDevicesCardId.endInDevicesCardId(to)
    }

    fun inChatFileOpens(from: FileOpensOfChat): Int {
        val by = inChatFileKey(from.by)
        val name = from.name?.let { text(it) } ?: 0
        val mime = from.mime?.let { text(it) } ?: 0
        FlatInChatFileOpens.startInChatFileOpens(to)
        FlatInChatFileOpens.addBy(to, by)
        FlatInChatFileOpens.addName(to, name)
        FlatInChatFileOpens.addMime(to, mime)
        return FlatInChatFileOpens.endInChatFileOpens(to)
    }

    fun inChatFileKey(from: FileKeyOfChat): Int = when (from) {
        is FileKeyOfChat.Checksum -> {
            val text = text(from.text)
            FlatInChatFileKey.startInChatFileKey(to)
            FlatInChatFileKey.addVariant(to, FlatInChatFileKeyVariant.Checksum)
            FlatInChatFileKey.addText(to, text)
            FlatInChatFileKey.endInChatFileKey(to)
        }
        is FileKeyOfChat.Artifact -> {
            val id = text(from.id)
            val message = from.message?.let { text(it) } ?: 0
            FlatInChatFileKey.startInChatFileKey(to)
            FlatInChatFileKey.addVariant(to, FlatInChatFileKeyVariant.Artifact)
            FlatInChatFileKey.addId(to, id)
            FlatInChatFileKey.addMessage(to, message)
            FlatInChatFileKey.endInChatFileKey(to)
        }
    }

    fun inDocumentsOpening(from: OpeningOfDocuments): Int {
        val source = inDocumentsSource(from.source)
        val name = from.name?.let { text(it) } ?: 0
        val mime = from.mime?.let { text(it) } ?: 0
        val within = inDocumentsWithin(from.within)
        FlatInDocumentsOpening.startInDocumentsOpening(to)
        FlatInDocumentsOpening.addSource(to, source)
        FlatInDocumentsOpening.addName(to, name)
        FlatInDocumentsOpening.addMime(to, mime)
        from.line?.let { present { FlatInDocumentsOpening.addLine(to, it) } }
        FlatInDocumentsOpening.addWithin(to, within)
        from.artifactIsPage?.let { present { FlatInDocumentsOpening.addArtifactIsPage(to, it) } }
        return FlatInDocumentsOpening.endInDocumentsOpening(to)
    }

    fun inDocumentsWithin(from: WithinOfDocuments): Int = when (from) {
        is WithinOfDocuments.Chat -> {
            val chat = inDocumentsChat(from.chat)
            FlatInDocumentsWithin.startInDocumentsWithin(to)
            FlatInDocumentsWithin.addVariant(to, FlatInDocumentsWithinVariant.Chat)
            FlatInDocumentsWithin.addChat(to, chat)
            FlatInDocumentsWithin.endInDocumentsWithin(to)
        }
        is WithinOfDocuments.Question -> {
            val question = text(from.question)
            FlatInDocumentsWithin.startInDocumentsWithin(to)
            FlatInDocumentsWithin.addVariant(to, FlatInDocumentsWithinVariant.Question)
            FlatInDocumentsWithin.addQuestion(to, question)
            FlatInDocumentsWithin.endInDocumentsWithin(to)
        }
        WithinOfDocuments.Elsewhere -> {
            FlatInDocumentsWithin.startInDocumentsWithin(to)
            FlatInDocumentsWithin.addVariant(to, FlatInDocumentsWithinVariant.Elsewhere)
            FlatInDocumentsWithin.endInDocumentsWithin(to)
        }
    }

    fun inCommandsCommandKey(from: CommandKeyOfCommands): Int {
        val service = text(from.service)
        val id = text(from.id)
        FlatInCommandsCommandKey.startInCommandsCommandKey(to)
        FlatInCommandsCommandKey.addService(to, service)
        FlatInCommandsCommandKey.addId(to, id)
        return FlatInCommandsCommandKey.endInCommandsCommandKey(to)
    }

    fun inPermissionsHolderKey(from: HolderKeyOfPermissions): Int = when (from) {
        is HolderKeyOfPermissions.Fonso -> {
            val fonso = text(from.fonso.text)
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Fonso)
            FlatInPermissionsHolderKey.addFonso(to, fonso)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        is HolderKeyOfPermissions.FonsoAndWorkers -> {
            val fonso = text(from.fonso.text)
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.FonsoAndWorkers)
            FlatInPermissionsHolderKey.addFonso(to, fonso)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.AnyFonso -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.AnyFonso)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        is HolderKeyOfPermissions.Project -> {
            val folder = text(from.folder)
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Project)
            FlatInPermissionsHolderKey.addFolder(to, folder)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Modules -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Modules)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        is HolderKeyOfPermissions.Installed -> {
            val text = text(from.text)
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Installed)
            FlatInPermissionsHolderKey.addText(to, text)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Programs -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Programs)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Flows -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Flows)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Yours -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Yours)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Others -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Others)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
    }

    fun shareTo(from: ShareTo): Int = when (from) {
        is ShareTo.Fonso -> {
            val fonso = text(from.fonso.text)
            FlatShareTo.startShareTo(to)
            FlatShareTo.addVariant(to, FlatShareToVariant.Fonso)
            FlatShareTo.addFonso(to, fonso)
            FlatShareTo.endShareTo(to)
        }
        is ShareTo.Room -> {
            val room = text(from.room.text)
            val on = text(from.on.text)
            FlatShareTo.startShareTo(to)
            FlatShareTo.addVariant(to, FlatShareToVariant.Room)
            FlatShareTo.addRoom(to, room)
            FlatShareTo.addOn(to, on)
            FlatShareTo.endShareTo(to)
        }
    }

    fun writingField(from: WritingField): Int = when (from) {
        is WritingField.Message -> {
            val field = field(from.field)
            FlatWritingField.startWritingField(to)
            FlatWritingField.addVariant(to, FlatWritingFieldVariant.Message)
            FlatWritingField.addField(to, field)
            FlatWritingField.endWritingField(to)
        }
        is WritingField.Question -> {
            val question = text(from.question.text)
            val questionField = inQuestionField(from.field)
            FlatWritingField.startWritingField(to)
            FlatWritingField.addVariant(to, FlatWritingFieldVariant.Question)
            FlatWritingField.addQuestion(to, question)
            FlatWritingField.addQuestionField(to, questionField)
            FlatWritingField.endWritingField(to)
        }
        is WritingField.Note -> {
            val document = inNotesDocument(from.document)
            val noteField = inNotesField(from.field)
            FlatWritingField.startWritingField(to)
            FlatWritingField.addVariant(to, FlatWritingFieldVariant.Note)
            FlatWritingField.addDocument(to, document)
            FlatWritingField.addNoteField(to, noteField)
            FlatWritingField.endWritingField(to)
        }
    }

    fun inQuestionField(from: FieldOfQuestion): Int = when (from) {
        FieldOfQuestion.Words -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Words)
            FlatInQuestionField.endInQuestionField(to)
        }
        is FieldOfQuestion.Question -> {
            val question = text(from.question)
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Question)
            FlatInQuestionField.addQuestion(to, question)
            FlatInQuestionField.endInQuestionField(to)
        }
        is FieldOfQuestion.Own -> {
            val question = text(from.question)
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Own)
            FlatInQuestionField.addQuestion(to, question)
            FlatInQuestionField.endInQuestionField(to)
        }
        FieldOfQuestion.Reply -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Reply)
            FlatInQuestionField.endInQuestionField(to)
        }
        FieldOfQuestion.Back -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Back)
            FlatInQuestionField.endInQuestionField(to)
        }
        FieldOfQuestion.Note -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Note)
            FlatInQuestionField.endInQuestionField(to)
        }
    }

    fun inNotesField(from: FieldOfNotes): Int = when (from) {
        is FieldOfNotes.Words -> {
            val note = text(from.note.text)
            FlatInNotesField.startInNotesField(to)
            FlatInNotesField.addVariant(to, FlatInNotesFieldVariant.Words)
            FlatInNotesField.addNote(to, note)
            FlatInNotesField.endInNotesField(to)
        }
        is FieldOfNotes.Wording -> {
            val note = text(from.note.text)
            FlatInNotesField.startInNotesField(to)
            FlatInNotesField.addVariant(to, FlatInNotesFieldVariant.Wording)
            FlatInNotesField.addNote(to, note)
            FlatInNotesField.endInNotesField(to)
        }
        is FieldOfNotes.Answer -> {
            val draft = text(from.draft.text)
            FlatInNotesField.startInNotesField(to)
            FlatInNotesField.addVariant(to, FlatInNotesFieldVariant.Answer)
            FlatInNotesField.addDraft(to, draft)
            FlatInNotesField.endInNotesField(to)
        }
    }

    fun callNumber(from: CallNumber): Int {
        FlatCallNumber.startCallNumber(to)
        FlatCallNumber.addHigh(to, from.high)
        FlatCallNumber.addLow(to, from.low)
        return FlatCallNumber.endCallNumber(to)
    }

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
        is ProgramOfPrograms.Other -> {
            val word = text(from.word)
            FlatInProgramsProgram.startInProgramsProgram(to)
            FlatInProgramsProgram.addVariant(to, FlatInProgramsProgramVariant.Other)
            FlatInProgramsProgram.addWord(to, word)
            FlatInProgramsProgram.endInProgramsProgram(to)
        }
    }

    fun inFeaturesSignInsAt(from: SignInsAtOfFeatures): Int = when (from) {
        SignInsAtOfFeatures.List -> {
            FlatInFeaturesSignInsAt.startInFeaturesSignInsAt(to)
            FlatInFeaturesSignInsAt.addVariant(to, FlatInFeaturesSignInsAtVariant.List)
            FlatInFeaturesSignInsAt.endInFeaturesSignInsAt(to)
        }
        is SignInsAtOfFeatures.Computers -> {
            val place = inSigninsPlace(from.place)
            FlatInFeaturesSignInsAt.startInFeaturesSignInsAt(to)
            FlatInFeaturesSignInsAt.addVariant(to, FlatInFeaturesSignInsAtVariant.Computers)
            FlatInFeaturesSignInsAt.addPlace(to, place)
            FlatInFeaturesSignInsAt.endInFeaturesSignInsAt(to)
        }
        is SignInsAtOfFeatures.One -> {
            val place = inSigninsPlace(from.place)
            FlatInFeaturesSignInsAt.startInFeaturesSignInsAt(to)
            FlatInFeaturesSignInsAt.addVariant(to, FlatInFeaturesSignInsAtVariant.One)
            FlatInFeaturesSignInsAt.addPlace(to, place)
            FlatInFeaturesSignInsAt.endInFeaturesSignInsAt(to)
        }
        is SignInsAtOfFeatures.Access -> {
            val place = inSigninsPlace(from.place)
            val grant = text(from.grant)
            FlatInFeaturesSignInsAt.startInFeaturesSignInsAt(to)
            FlatInFeaturesSignInsAt.addVariant(to, FlatInFeaturesSignInsAtVariant.Access)
            FlatInFeaturesSignInsAt.addPlace(to, place)
            FlatInFeaturesSignInsAt.addGrant(to, grant)
            FlatInFeaturesSignInsAt.endInFeaturesSignInsAt(to)
        }
        is SignInsAtOfFeatures.Credential -> {
            val computer = text(from.computer.text)
            val id = text(from.id)
            FlatInFeaturesSignInsAt.startInFeaturesSignInsAt(to)
            FlatInFeaturesSignInsAt.addVariant(to, FlatInFeaturesSignInsAtVariant.Credential)
            FlatInFeaturesSignInsAt.addComputer(to, computer)
            FlatInFeaturesSignInsAt.addId(to, id)
            FlatInFeaturesSignInsAt.endInFeaturesSignInsAt(to)
        }
    }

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

    fun inConnectionsConnectionKey(from: ConnectionKeyOfConnections): Int {
        val computer = text(from.computer.text)
        val id = text(from.id)
        FlatInConnectionsConnectionKey.startInConnectionsConnectionKey(to)
        FlatInConnectionsConnectionKey.addComputer(to, computer)
        FlatInConnectionsConnectionKey.addId(to, id)
        return FlatInConnectionsConnectionKey.endInConnectionsConnectionKey(to)
    }

    fun inSecretsCardKey(from: CardKeyOfSecrets): Int {
        val name = text(from.name)
        val incarnation = text(from.incarnation)
        val vault = text(from.vault.text)
        FlatInSecretsCardKey.startInSecretsCardKey(to)
        FlatInSecretsCardKey.addName(to, name)
        FlatInSecretsCardKey.addIncarnation(to, incarnation)
        FlatInSecretsCardKey.addVault(to, vault)
        return FlatInSecretsCardKey.endInSecretsCardKey(to)
    }

    fun inSecretsRowKey(from: RowKeyOfSecrets): Int {
        val id = text(from.id)
        val digest = from.digest?.let { text(it) } ?: 0
        val on = text(from.on)
        val vault = text(from.vault.text)
        FlatInSecretsRowKey.startInSecretsRowKey(to)
        FlatInSecretsRowKey.addId(to, id)
        FlatInSecretsRowKey.addDigest(to, digest)
        FlatInSecretsRowKey.addOn(to, on)
        FlatInSecretsRowKey.addVault(to, vault)
        return FlatInSecretsRowKey.endInSecretsRowKey(to)
    }

    fun inSecretsField(from: FieldOfSecrets): Int = when (from) {
        FieldOfSecrets.Key -> {
            FlatInSecretsField.startInSecretsField(to)
            FlatInSecretsField.addVariant(to, FlatInSecretsFieldVariant.Key)
            FlatInSecretsField.endInSecretsField(to)
        }
        FieldOfSecrets.User -> {
            FlatInSecretsField.startInSecretsField(to)
            FlatInSecretsField.addVariant(to, FlatInSecretsFieldVariant.User)
            FlatInSecretsField.endInSecretsField(to)
        }
        FieldOfSecrets.Password -> {
            FlatInSecretsField.startInSecretsField(to)
            FlatInSecretsField.addVariant(to, FlatInSecretsFieldVariant.Password)
            FlatInSecretsField.endInSecretsField(to)
        }
        FieldOfSecrets.Link -> {
            FlatInSecretsField.startInSecretsField(to)
            FlatInSecretsField.addVariant(to, FlatInSecretsFieldVariant.Link)
            FlatInSecretsField.endInSecretsField(to)
        }
        FieldOfSecrets.Sudo -> {
            FlatInSecretsField.startInSecretsField(to)
            FlatInSecretsField.addVariant(to, FlatInSecretsFieldVariant.Sudo)
            FlatInSecretsField.endInSecretsField(to)
        }
        is FieldOfSecrets.Part -> {
            val fieldName = inSecretsFieldName(from.fieldName)
            FlatInSecretsField.startInSecretsField(to)
            FlatInSecretsField.addVariant(to, FlatInSecretsFieldVariant.Part)
            FlatInSecretsField.addFieldName(to, fieldName)
            FlatInSecretsField.endInSecretsField(to)
        }
    }

    fun inSecretsFieldName(from: FieldNameOfSecrets): Int {
        val name = text(from.name)
        FlatInSecretsFieldName.startInSecretsFieldName(to)
        FlatInSecretsFieldName.addName(to, name)
        FlatInSecretsFieldName.addMost(to, from.most)
        return FlatInSecretsFieldName.endInSecretsFieldName(to)
    }

    fun inFeaturesPart(from: PartOfFeatures): Int = when (from) {
        PartOfFeatures.End -> {
            FlatInFeaturesPart.startInFeaturesPart(to)
            FlatInFeaturesPart.addVariant(to, FlatInFeaturesPartVariant.End)
            FlatInFeaturesPart.endInFeaturesPart(to)
        }
        is PartOfFeatures.From -> {
            FlatInFeaturesPart.startInFeaturesPart(to)
            FlatInFeaturesPart.addVariant(to, FlatInFeaturesPartVariant.From)
            FlatInFeaturesPart.addNumber(to, from.number)
            FlatInFeaturesPart.endInFeaturesPart(to)
        }
        is PartOfFeatures.Before -> {
            FlatInFeaturesPart.startInFeaturesPart(to)
            FlatInFeaturesPart.addVariant(to, FlatInFeaturesPartVariant.Before)
            FlatInFeaturesPart.addNumber(to, from.number)
            FlatInFeaturesPart.endInFeaturesPart(to)
        }
    }

    fun inProfileScope(from: ScopeOfProfile): Int {
        val id = text(from.id)
        FlatInProfileScope.startInProfileScope(to)
        FlatInProfileScope.addKind(to, from.kind.ordinal)
        FlatInProfileScope.addId(to, id)
        return FlatInProfileScope.endInProfileScope(to)
    }

    fun inFeaturesReachAt(from: ReachAtOfFeatures): Int = when (from) {
        ReachAtOfFeatures.Services -> {
            FlatInFeaturesReachAt.startInFeaturesReachAt(to)
            FlatInFeaturesReachAt.addVariant(to, FlatInFeaturesReachAtVariant.Services)
            FlatInFeaturesReachAt.endInFeaturesReachAt(to)
        }
        is ReachAtOfFeatures.Service -> {
            val service = text(from.service)
            FlatInFeaturesReachAt.startInFeaturesReachAt(to)
            FlatInFeaturesReachAt.addVariant(to, FlatInFeaturesReachAtVariant.Service)
            FlatInFeaturesReachAt.addService(to, service)
            FlatInFeaturesReachAt.endInFeaturesReachAt(to)
        }
        is ReachAtOfFeatures.Group -> {
            val service = text(from.service)
            val group = text(from.group)
            FlatInFeaturesReachAt.startInFeaturesReachAt(to)
            FlatInFeaturesReachAt.addVariant(to, FlatInFeaturesReachAtVariant.Group)
            FlatInFeaturesReachAt.addService(to, service)
            FlatInFeaturesReachAt.addGroup(to, group)
            FlatInFeaturesReachAt.endInFeaturesReachAt(to)
        }
    }

    fun personaInfo(from: PersonaInfo): Int {
        val title = from.title?.let { text(it) } ?: 0
        val source = from.source?.let { personaSource(it) } ?: 0
        FlatPersonaInfo.startPersonaInfo(to)
        FlatPersonaInfo.addTitle(to, title)
        FlatPersonaInfo.addSource(to, source)
        return FlatPersonaInfo.endPersonaInfo(to)
    }

    fun personaSource(from: PersonaSource): Int = when (from) {
        PersonaSource.BuiltIn -> {
            FlatPersonaSource.startPersonaSource(to)
            FlatPersonaSource.addVariant(to, FlatPersonaSourceVariant.BuiltIn)
            FlatPersonaSource.endPersonaSource(to)
        }
        is PersonaSource.Package -> {
            val name = text(from.name)
            val version = from.version?.let { text(it) } ?: 0
            FlatPersonaSource.startPersonaSource(to)
            FlatPersonaSource.addVariant(to, FlatPersonaSourceVariant.Package)
            FlatPersonaSource.addName(to, name)
            FlatPersonaSource.addVersion(to, version)
            FlatPersonaSource.endPersonaSource(to)
        }
        PersonaSource.Workspace -> {
            FlatPersonaSource.startPersonaSource(to)
            FlatPersonaSource.addVariant(to, FlatPersonaSourceVariant.Workspace)
            FlatPersonaSource.endPersonaSource(to)
        }
    }

    fun inHiringPersonaPreview(from: PersonaPreviewOfHiring): Int {
        val selector = text(from.selector)
        val info = from.info?.let { personaInfo(it) } ?: 0
        FlatInHiringPersonaPreview.startInHiringPersonaPreview(to)
        FlatInHiringPersonaPreview.addSelector(to, selector)
        FlatInHiringPersonaPreview.addInfo(to, info)
        return FlatInHiringPersonaPreview.endInHiringPersonaPreview(to)
    }

    fun inSetupModel(from: ModelOfSetup): Int {
        val provider = text(from.provider)
        val model = text(from.model)
        val variantIt = from.variant?.let { text(it) } ?: 0
        val serviceTier = from.serviceTier?.let { text(it) } ?: 0
        FlatInSetupModel.startInSetupModel(to)
        FlatInSetupModel.addProvider(to, provider)
        FlatInSetupModel.addModel(to, model)
        FlatInSetupModel.addVariantIt(to, variantIt)
        FlatInSetupModel.addServiceTier(to, serviceTier)
        return FlatInSetupModel.endInSetupModel(to)
    }

    fun inAutomationsView(from: ViewOfAutomations): Int = when (from) {
        is ViewOfAutomations.Groups -> {
            val search = text(from.search)
            val filter = inAutomationsFilter(from.filter)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Groups)
            FlatInAutomationsView.addSearch(to, search)
            FlatInAutomationsView.addFilter(to, filter)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Group -> {
            val group = inAutomationsGroupKey(from.group)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Group)
            FlatInAutomationsView.addGroup(to, group)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Templates -> {
            val search = text(from.search)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Templates)
            FlatInAutomationsView.addSearch(to, search)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Template -> {
            val text = text(from.text)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Template)
            FlatInAutomationsView.addText(to, text)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        ViewOfAutomations.Removed -> {
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Removed)
            FlatInAutomationsView.endInAutomationsView(to)
        }
    }

    fun inAutomationsFilter(from: FilterOfAutomations): Int {
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        FlatInAutomationsFilter.startInAutomationsFilter(to)
        FlatInAutomationsFilter.addWhich(to, from.which.ordinal)
        FlatInAutomationsFilter.addFonso(to, fonso)
        return FlatInAutomationsFilter.endInAutomationsFilter(to)
    }

    fun inAutomationsGroupKey(from: GroupKeyOfAutomations): Int = when (from) {
        is GroupKeyOfAutomations.Persona -> {
            val id = text(from.id)
            val packageIt = text(from.`package`)
            FlatInAutomationsGroupKey.startInAutomationsGroupKey(to)
            FlatInAutomationsGroupKey.addVariant(to, FlatInAutomationsGroupKeyVariant.Persona)
            FlatInAutomationsGroupKey.addId(to, id)
            FlatInAutomationsGroupKey.addPackageIt(to, packageIt)
            FlatInAutomationsGroupKey.endInAutomationsGroupKey(to)
        }
        is GroupKeyOfAutomations.Template -> {
            val template = text(from.template)
            FlatInAutomationsGroupKey.startInAutomationsGroupKey(to)
            FlatInAutomationsGroupKey.addVariant(to, FlatInAutomationsGroupKeyVariant.Template)
            FlatInAutomationsGroupKey.addTemplate(to, template)
            FlatInAutomationsGroupKey.endInAutomationsGroupKey(to)
        }
        is GroupKeyOfAutomations.Single -> {
            val automation = inAutomationsAutomationKey(from.automation)
            FlatInAutomationsGroupKey.startInAutomationsGroupKey(to)
            FlatInAutomationsGroupKey.addVariant(to, FlatInAutomationsGroupKeyVariant.Single)
            FlatInAutomationsGroupKey.addAutomation(to, automation)
            FlatInAutomationsGroupKey.endInAutomationsGroupKey(to)
        }
    }

    fun inAutomationsAutomationKey(from: AutomationKeyOfAutomations): Int {
        val computer = text(from.computer.text)
        val id = text(from.id)
        FlatInAutomationsAutomationKey.startInAutomationsAutomationKey(to)
        FlatInAutomationsAutomationKey.addComputer(to, computer)
        FlatInAutomationsAutomationKey.addId(to, id)
        return FlatInAutomationsAutomationKey.endInAutomationsAutomationKey(to)
    }

    fun inProjectKind(from: KindOfProject): Int {
        val id = text(from.id)
        val title = from.title?.let { text(it) } ?: 0
        val summary = from.summary?.let { text(it) } ?: 0
        FlatInProjectKind.startInProjectKind(to)
        FlatInProjectKind.addId(to, id)
        FlatInProjectKind.addTitle(to, title)
        FlatInProjectKind.addSummary(to, summary)
        return FlatInProjectKind.endInProjectKind(to)
    }

    fun inProjectPack(from: PackOfProject): Int {
        val id = inProjectPackId(from.id)
        val title = from.title?.let { text(it) } ?: 0
        val publisher = from.publisher?.let { text(it) } ?: 0
        FlatInProjectPack.startInProjectPack(to)
        FlatInProjectPack.addId(to, id)
        FlatInProjectPack.addTitle(to, title)
        FlatInProjectPack.addPublisher(to, publisher)
        FlatInProjectPack.addMark(to, from.mark.ordinal)
        return FlatInProjectPack.endInProjectPack(to)
    }

    fun inProjectPackId(from: PackIdOfProject): Int {
        val name = text(from.name)
        val version = text(from.version)
        FlatInProjectPackId.startInProjectPackId(to)
        FlatInProjectPackId.addName(to, name)
        FlatInProjectPackId.addVersion(to, version)
        return FlatInProjectPackId.endInProjectPackId(to)
    }

    fun inProjectSubject(from: SubjectOfProject): Int = when (from) {
        is SubjectOfProject.Kind -> {
            val kind = from.kind?.let { inProjectKind(it) } ?: 0
            FlatInProjectSubject.startInProjectSubject(to)
            FlatInProjectSubject.addVariant(to, FlatInProjectSubjectVariant.Kind)
            FlatInProjectSubject.addKind(to, kind)
            FlatInProjectSubject.endInProjectSubject(to)
        }
        is SubjectOfProject.Pack -> {
            val pack = inProjectPack(from.pack)
            FlatInProjectSubject.startInProjectSubject(to)
            FlatInProjectSubject.addVariant(to, FlatInProjectSubjectVariant.Pack)
            FlatInProjectSubject.addPack(to, pack)
            FlatInProjectSubject.endInProjectSubject(to)
        }
        SubjectOfProject.DefaultPack -> {
            FlatInProjectSubject.startInProjectSubject(to)
            FlatInProjectSubject.addVariant(to, FlatInProjectSubjectVariant.DefaultPack)
            FlatInProjectSubject.endInProjectSubject(to)
        }
    }

    fun inNoticesNoticeKey(from: NoticeKeyOfNotices): Int {
        val computer = text(from.computer.text)
        FlatInNoticesNoticeKey.startInNoticesNoticeKey(to)
        FlatInNoticesNoticeKey.addComputer(to, computer)
        FlatInNoticesNoticeKey.addId(to, from.id)
        return FlatInNoticesNoticeKey.endInNoticesNoticeKey(to)
    }

    fun inNoticesMuteKey(from: MuteKeyOfNotices): Int {
        val computer = text(from.computer.text)
        FlatInNoticesMuteKey.startInNoticesMuteKey(to)
        FlatInNoticesMuteKey.addComputer(to, computer)
        FlatInNoticesMuteKey.addId(to, from.id)
        return FlatInNoticesMuteKey.endInNoticesMuteKey(to)
    }

    fun inQuotasAccountKey(from: AccountKeyOfQuotas): Int = when (from) {
        is AccountKeyOfQuotas.Shared -> {
            val provider = text(from.provider)
            val account = text(from.account)
            val person = from.person?.let { text(it) } ?: 0
            FlatInQuotasAccountKey.startInQuotasAccountKey(to)
            FlatInQuotasAccountKey.addVariant(to, FlatInQuotasAccountKeyVariant.Shared)
            FlatInQuotasAccountKey.addProvider(to, provider)
            FlatInQuotasAccountKey.addAccount(to, account)
            FlatInQuotasAccountKey.addPerson(to, person)
            FlatInQuotasAccountKey.endInQuotasAccountKey(to)
        }
        is AccountKeyOfQuotas.SameKey -> {
            val provider = text(from.provider)
            val key = text(from.key)
            FlatInQuotasAccountKey.startInQuotasAccountKey(to)
            FlatInQuotasAccountKey.addVariant(to, FlatInQuotasAccountKeyVariant.SameKey)
            FlatInQuotasAccountKey.addProvider(to, provider)
            FlatInQuotasAccountKey.addKey(to, key)
            FlatInQuotasAccountKey.endInQuotasAccountKey(to)
        }
        is AccountKeyOfQuotas.Own -> {
            val computer = text(from.computer.text)
            val provider = text(from.provider)
            val ownAccount = from.account?.let { text(it) } ?: 0
            val person = from.person?.let { text(it) } ?: 0
            val signIn = from.signIn?.let { text(it) } ?: 0
            FlatInQuotasAccountKey.startInQuotasAccountKey(to)
            FlatInQuotasAccountKey.addVariant(to, FlatInQuotasAccountKeyVariant.Own)
            FlatInQuotasAccountKey.addComputer(to, computer)
            FlatInQuotasAccountKey.addProvider(to, provider)
            FlatInQuotasAccountKey.addOwnAccount(to, ownAccount)
            FlatInQuotasAccountKey.addPerson(to, person)
            FlatInQuotasAccountKey.addSignIn(to, signIn)
            FlatInQuotasAccountKey.addNumber(to, from.number)
            FlatInQuotasAccountKey.endInQuotasAccountKey(to)
        }
    }

    fun inQuotasResetKind(from: ResetKindOfQuotas): Int = when (from) {
        ResetKindOfQuotas.Session -> {
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.Session)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
        ResetKindOfQuotas.Weekly -> {
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.Weekly)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
        ResetKindOfQuotas.Full -> {
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.Full)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
        ResetKindOfQuotas.ModelWeekly -> {
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.ModelWeekly)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
        is ResetKindOfQuotas.Other -> {
            val word = text(from.word)
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.Other)
            FlatInQuotasResetKind.addWord(to, word)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
    }

    fun inPanelSpeed(from: SpeedOfPanel): Int = when (from) {
        SpeedOfPanel.Standard -> {
            FlatInPanelSpeed.startInPanelSpeed(to)
            FlatInPanelSpeed.addVariant(to, FlatInPanelSpeedVariant.Standard)
            FlatInPanelSpeed.endInPanelSpeed(to)
        }
        SpeedOfPanel.Fast -> {
            FlatInPanelSpeed.startInPanelSpeed(to)
            FlatInPanelSpeed.addVariant(to, FlatInPanelSpeedVariant.Fast)
            FlatInPanelSpeed.endInPanelSpeed(to)
        }
        SpeedOfPanel.Ultrafast -> {
            FlatInPanelSpeed.startInPanelSpeed(to)
            FlatInPanelSpeed.addVariant(to, FlatInPanelSpeedVariant.Ultrafast)
            FlatInPanelSpeed.endInPanelSpeed(to)
        }
        is SpeedOfPanel.Other -> {
            val word = text(from.word)
            val name = text(from.name)
            FlatInPanelSpeed.startInPanelSpeed(to)
            FlatInPanelSpeed.addVariant(to, FlatInPanelSpeedVariant.Other)
            FlatInPanelSpeed.addWord(to, word)
            FlatInPanelSpeed.addName(to, name)
            FlatInPanelSpeed.endInPanelSpeed(to)
        }
    }

    fun inCatalogPackageId(from: PackageIdOfCatalog): Int {
        val kind = text(from.kind)
        val name = text(from.name)
        FlatInCatalogPackageId.startInCatalogPackageId(to)
        FlatInCatalogPackageId.addKind(to, kind)
        FlatInCatalogPackageId.addName(to, name)
        return FlatInCatalogPackageId.endInCatalogPackageId(to)
    }

    fun inInstallAsked(from: AskedOfInstall): Int {
        val computer = text(from.computer)
        val what = inInstallWhat(from.what)
        val kind = inInstallPackageKind(from.kind)
        val name = text(from.name)
        val version = text(from.version)
        val content = from.content?.let { text(it) } ?: 0
        val title = from.title?.let { text(it) } ?: 0
        FlatInInstallAsked.startInInstallAsked(to)
        FlatInInstallAsked.addComputer(to, computer)
        FlatInInstallAsked.addWhat(to, what)
        FlatInInstallAsked.addKind(to, kind)
        FlatInInstallAsked.addName(to, name)
        FlatInInstallAsked.addVersion(to, version)
        FlatInInstallAsked.addContent(to, content)
        FlatInInstallAsked.addTitle(to, title)
        return FlatInInstallAsked.endInInstallAsked(to)
    }

    fun inInstallWhat(from: WhatOfInstall): Int = when (from) {
        WhatOfInstall.Add -> {
            FlatInInstallWhat.startInInstallWhat(to)
            FlatInInstallWhat.addVariant(to, FlatInInstallWhatVariant.Add)
            FlatInInstallWhat.endInInstallWhat(to)
        }
        is WhatOfInstall.Update -> {
            val itsFrom = from.from?.let { text(it) } ?: 0
            FlatInInstallWhat.startInInstallWhat(to)
            FlatInInstallWhat.addVariant(to, FlatInInstallWhatVariant.Update)
            FlatInInstallWhat.addFrom(to, itsFrom)
            FlatInInstallWhat.endInInstallWhat(to)
        }
        WhatOfInstall.ApproveHere -> {
            FlatInInstallWhat.startInInstallWhat(to)
            FlatInInstallWhat.addVariant(to, FlatInInstallWhatVariant.ApproveHere)
            FlatInInstallWhat.endInInstallWhat(to)
        }
    }

    fun inInstallPackageKind(from: PackageKindOfInstall): Int = when (from) {
        PackageKindOfInstall.Skill -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Skill)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.Persona -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Persona)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.Ability -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Ability)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.Flow -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Flow)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.Plugin -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Plugin)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.MemoryPack -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.MemoryPack)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        is PackageKindOfInstall.Other -> {
            val word = text(from.word)
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Other)
            FlatInInstallPackageKind.addWord(to, word)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
    }

    fun inFeaturesConnectionsAt(from: ConnectionsAtOfFeatures): Int = when (from) {
        ConnectionsAtOfFeatures.List -> {
            FlatInFeaturesConnectionsAt.startInFeaturesConnectionsAt(to)
            FlatInFeaturesConnectionsAt.addVariant(to, FlatInFeaturesConnectionsAtVariant.List)
            FlatInFeaturesConnectionsAt.endInFeaturesConnectionsAt(to)
        }
        is ConnectionsAtOfFeatures.One -> {
            val openConnection = inFeaturesOpenConnection(from.openConnection)
            FlatInFeaturesConnectionsAt.startInFeaturesConnectionsAt(to)
            FlatInFeaturesConnectionsAt.addVariant(to, FlatInFeaturesConnectionsAtVariant.One)
            FlatInFeaturesConnectionsAt.addOpenConnection(to, openConnection)
            FlatInFeaturesConnectionsAt.endInFeaturesConnectionsAt(to)
        }
        is ConnectionsAtOfFeatures.Tools -> {
            val openConnection = inFeaturesOpenConnection(from.openConnection)
            FlatInFeaturesConnectionsAt.startInFeaturesConnectionsAt(to)
            FlatInFeaturesConnectionsAt.addVariant(to, FlatInFeaturesConnectionsAtVariant.Tools)
            FlatInFeaturesConnectionsAt.addOpenConnection(to, openConnection)
            FlatInFeaturesConnectionsAt.endInFeaturesConnectionsAt(to)
        }
        is ConnectionsAtOfFeatures.History -> {
            val openConnection = inFeaturesOpenConnection(from.openConnection)
            FlatInFeaturesConnectionsAt.startInFeaturesConnectionsAt(to)
            FlatInFeaturesConnectionsAt.addVariant(to, FlatInFeaturesConnectionsAtVariant.History)
            FlatInFeaturesConnectionsAt.addOpenConnection(to, openConnection)
            FlatInFeaturesConnectionsAt.endInFeaturesConnectionsAt(to)
        }
    }

    fun inFeaturesOpenConnection(from: OpenConnectionOfFeatures): Int {
        val key = inConnectionsConnectionKey(from.key)
        val seen = from.seen?.let { bytes(it.bytes) } ?: 0
        FlatInFeaturesOpenConnection.startInFeaturesOpenConnection(to)
        FlatInFeaturesOpenConnection.addKey(to, key)
        FlatInFeaturesOpenConnection.addSeen(to, seen)
        return FlatInFeaturesOpenConnection.endInFeaturesOpenConnection(to)
    }

    fun inConnectionsToolKey(from: ToolKeyOfConnections): Int {
        val name = text(from.name)
        val revision = text(from.revision)
        FlatInConnectionsToolKey.startInConnectionsToolKey(to)
        FlatInConnectionsToolKey.addName(to, name)
        FlatInConnectionsToolKey.addRevision(to, revision)
        return FlatInConnectionsToolKey.endInConnectionsToolKey(to)
    }

    fun inFeaturesOpenThread(from: OpenThreadOfFeatures): Int {
        val fonso = text(from.fonso.text)
        val other = text(from.other.text)
        val computer = text(from.computer.text)
        val message = from.message?.let { text(it) } ?: 0
        FlatInFeaturesOpenThread.startInFeaturesOpenThread(to)
        FlatInFeaturesOpenThread.addFonso(to, fonso)
        FlatInFeaturesOpenThread.addOther(to, other)
        FlatInFeaturesOpenThread.addComputer(to, computer)
        FlatInFeaturesOpenThread.addMessage(to, message)
        return FlatInFeaturesOpenThread.endInFeaturesOpenThread(to)
    }

    fun inMembersDraft(from: DraftOfMembers): Int {
        val title = from.title?.let { text(it.text) } ?: 0
        val fonsos = places(from.fonsos) { inMembersNamed(it) }
        val computer = from.computer?.let { text(it.text) } ?: 0
        FlatInMembersDraft.startInMembersDraft(to)
        FlatInMembersDraft.addTitle(to, title)
        FlatInMembersDraft.addJoins(to, from.joins.ordinal)
        FlatInMembersDraft.addFonsos(to, fonsos)
        FlatInMembersDraft.addComputer(to, computer)
        return FlatInMembersDraft.endInMembersDraft(to)
    }

    fun inMembersNamed(from: NamedOfMembers): Int {
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        val name = from.name?.let { text(it) } ?: 0
        FlatInMembersNamed.startInMembersNamed(to)
        FlatInMembersNamed.addFonso(to, fonso)
        FlatInMembersNamed.addName(to, name)
        return FlatInMembersNamed.endInMembersNamed(to)
    }

    fun inFeaturesOpenWorker(from: OpenWorkerOfFeatures): Int {
        val fonso = text(from.fonso.text)
        val work = inDetailsWorkKey(from.work)
        FlatInFeaturesOpenWorker.startInFeaturesOpenWorker(to)
        FlatInFeaturesOpenWorker.addFonso(to, fonso)
        FlatInFeaturesOpenWorker.addWork(to, work)
        return FlatInFeaturesOpenWorker.endInFeaturesOpenWorker(to)
    }

    fun inWorkerLoss(from: LossOfWorker): Int {
        FlatInWorkerLoss.startInWorkerLoss(to)
        FlatInWorkerLoss.addCommits(to, from.commits)
        FlatInWorkerLoss.addUncommitted(to, from.uncommitted)
        return FlatInWorkerLoss.endInWorkerLoss(to)
    }

    fun inFeaturesOpen(from: OpenOfFeatures): Int = when (from) {
        is OpenOfFeatures.Programs -> {
            val openPrograms = inFeaturesOpenPrograms(from.openPrograms)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Programs)
            FlatInFeaturesOpen.addOpenPrograms(to, openPrograms)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Run -> {
            val openRun = inFeaturesOpenRun(from.openRun)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Run)
            FlatInFeaturesOpen.addOpenRun(to, openRun)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        OpenOfFeatures.Budgets -> {
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Budgets)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.SignIns -> {
            val signInsAt = inFeaturesSignInsAt(from.signInsAt)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.SignIns)
            FlatInFeaturesOpen.addSignInsAt(to, signInsAt)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Secrets -> {
            val openSecrets = inFeaturesOpenSecrets(from.openSecrets)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Secrets)
            FlatInFeaturesOpen.addOpenSecrets(to, openSecrets)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Shells -> {
            val openShells = inFeaturesOpenShells(from.openShells)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Shells)
            FlatInFeaturesOpen.addOpenShells(to, openShells)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Verify -> {
            val openVerify = inFeaturesOpenVerify(from.openVerify)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Verify)
            FlatInFeaturesOpen.addOpenVerify(to, openVerify)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Folders -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Folders)
            FlatInFeaturesOpen.addComputer(to, computer)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.History -> {
            val openHistory = inFeaturesOpenHistory(from.openHistory)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.History)
            FlatInFeaturesOpen.addOpenHistory(to, openHistory)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Profile -> {
            val openProfile = inFeaturesOpenProfile(from.openProfile)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Profile)
            FlatInFeaturesOpen.addOpenProfile(to, openProfile)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Reach -> {
            val openReach = inFeaturesOpenReach(from.openReach)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Reach)
            FlatInFeaturesOpen.addOpenReach(to, openReach)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Hiring -> {
            val openHiring = inFeaturesOpenHiring(from.openHiring)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Hiring)
            FlatInFeaturesOpen.addOpenHiring(to, openHiring)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Setup -> {
            val openSetup = inFeaturesOpenSetup(from.openSetup)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Setup)
            FlatInFeaturesOpen.addOpenSetup(to, openSetup)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Journey -> {
            val openJourney = inFeaturesOpenJourney(from.openJourney)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Journey)
            FlatInFeaturesOpen.addOpenJourney(to, openJourney)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Automations -> {
            val view = inAutomationsView(from.view)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Automations)
            FlatInFeaturesOpen.addView(to, view)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Project -> {
            val openProject = inFeaturesOpenProject(from.openProject)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Project)
            FlatInFeaturesOpen.addOpenProject(to, openProject)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Makeup -> {
            val openMakeup = inFeaturesOpenMakeup(from.openMakeup)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Makeup)
            FlatInFeaturesOpen.addOpenMakeup(to, openMakeup)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.MakeupPreview -> {
            val openMakeupPreview = inFeaturesOpenMakeupPreview(from.openMakeupPreview)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.MakeupPreview)
            FlatInFeaturesOpen.addOpenMakeupPreview(to, openMakeupPreview)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Context -> {
            val openContext = inFeaturesOpenContext(from.openContext)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Context)
            FlatInFeaturesOpen.addOpenContext(to, openContext)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Notices -> {
            val openNotices = inFeaturesOpenNotices(from.openNotices)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Notices)
            FlatInFeaturesOpen.addOpenNotices(to, openNotices)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Quotas -> {
            val openQuotas = inFeaturesOpenQuotas(from.openQuotas)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Quotas)
            FlatInFeaturesOpen.addOpenQuotas(to, openQuotas)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Panel -> {
            val openPanel = inFeaturesOpenPanel(from.openPanel)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Panel)
            FlatInFeaturesOpen.addOpenPanel(to, openPanel)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Catalog -> {
            val openCatalog = inFeaturesOpenCatalog(from.openCatalog)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Catalog)
            FlatInFeaturesOpen.addOpenCatalog(to, openCatalog)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Connections -> {
            val connectionsAt = inFeaturesConnectionsAt(from.connectionsAt)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Connections)
            FlatInFeaturesOpen.addConnectionsAt(to, connectionsAt)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Recovery -> {
            val openRecovery = inFeaturesOpenRecovery(from.openRecovery)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Recovery)
            FlatInFeaturesOpen.addOpenRecovery(to, openRecovery)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Threads -> {
            val openThread = inFeaturesOpenThread(from.openThread)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Threads)
            FlatInFeaturesOpen.addOpenThread(to, openThread)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Artifacts -> {
            val openArtifacts = inFeaturesOpenArtifacts(from.openArtifacts)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Artifacts)
            FlatInFeaturesOpen.addOpenArtifacts(to, openArtifacts)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Members -> {
            val open = inMembersOpen(from.open)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Members)
            FlatInFeaturesOpen.addOpen(to, open)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Worker -> {
            val openWorker = inFeaturesOpenWorker(from.openWorker)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Worker)
            FlatInFeaturesOpen.addOpenWorker(to, openWorker)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
    }

    fun inFeaturesOpenPrograms(from: OpenProgramsOfFeatures): Int {
        val refused = places(from.refused) { inFeaturesRefusedMessage(it) }
        val inSight = places(from.inSight) { inProgramsShown(it) }
        val sheet = from.sheet?.let { pairOfComputerKeyAndInProgramsProgram(it) } ?: 0
        FlatInFeaturesOpenPrograms.startInFeaturesOpenPrograms(to)
        FlatInFeaturesOpenPrograms.addRefused(to, refused)
        FlatInFeaturesOpenPrograms.addInSight(to, inSight)
        FlatInFeaturesOpenPrograms.addSheet(to, sheet)
        return FlatInFeaturesOpenPrograms.endInFeaturesOpenPrograms(to)
    }

    fun inFeaturesRefusedMessage(from: RefusedMessageOfFeatures): Int {
        val card = text(from.card.text)
        val computer = text(from.computer.text)
        val harness = text(from.harness)
        FlatInFeaturesRefusedMessage.startInFeaturesRefusedMessage(to)
        FlatInFeaturesRefusedMessage.addCard(to, card)
        FlatInFeaturesRefusedMessage.addComputer(to, computer)
        FlatInFeaturesRefusedMessage.addHarness(to, harness)
        FlatInFeaturesRefusedMessage.addIsBroken(to, from.isBroken)
        return FlatInFeaturesRefusedMessage.endInFeaturesRefusedMessage(to)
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

    fun inFeaturesOpenRun(from: OpenRunOfFeatures): Int {
        val computer = text(from.computer.text)
        val run = text(from.run)
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        FlatInFeaturesOpenRun.startInFeaturesOpenRun(to)
        FlatInFeaturesOpenRun.addComputer(to, computer)
        FlatInFeaturesOpenRun.addRun(to, run)
        FlatInFeaturesOpenRun.addFonso(to, fonso)
        FlatInFeaturesOpenRun.addText(to, from.text)
        return FlatInFeaturesOpenRun.endInFeaturesOpenRun(to)
    }

    fun inFeaturesOpenSecrets(from: OpenSecretsOfFeatures): Int = when (from) {
        OpenSecretsOfFeatures.List -> {
            FlatInFeaturesOpenSecrets.startInFeaturesOpenSecrets(to)
            FlatInFeaturesOpenSecrets.addVariant(to, FlatInFeaturesOpenSecretsVariant.List)
            FlatInFeaturesOpenSecrets.endInFeaturesOpenSecrets(to)
        }
        is OpenSecretsOfFeatures.Service -> {
            val computer = text(from.computer.text)
            val provider = text(from.provider)
            val connection = text(from.connection)
            FlatInFeaturesOpenSecrets.startInFeaturesOpenSecrets(to)
            FlatInFeaturesOpenSecrets.addVariant(to, FlatInFeaturesOpenSecretsVariant.Service)
            FlatInFeaturesOpenSecrets.addComputer(to, computer)
            FlatInFeaturesOpenSecrets.addProvider(to, provider)
            FlatInFeaturesOpenSecrets.addConnection(to, connection)
            FlatInFeaturesOpenSecrets.endInFeaturesOpenSecrets(to)
        }
    }

    fun inFeaturesOpenShells(from: OpenShellsOfFeatures): Int {
        val fonso = text(from.fonso.text)
        FlatInFeaturesOpenShells.startInFeaturesOpenShells(to)
        FlatInFeaturesOpenShells.addFonso(to, fonso)
        return FlatInFeaturesOpenShells.endInFeaturesOpenShells(to)
    }

    fun inFeaturesOpenVerify(from: OpenVerifyOfFeatures): Int = when (from) {
        OpenVerifyOfFeatures.ByItself -> {
            FlatInFeaturesOpenVerify.startInFeaturesOpenVerify(to)
            FlatInFeaturesOpenVerify.addVariant(to, FlatInFeaturesOpenVerifyVariant.ByItself)
            FlatInFeaturesOpenVerify.endInFeaturesOpenVerify(to)
        }
        is OpenVerifyOfFeatures.Alert -> {
            val computer = text(from.computer.text)
            val reference = text(from.reference)
            FlatInFeaturesOpenVerify.startInFeaturesOpenVerify(to)
            FlatInFeaturesOpenVerify.addVariant(to, FlatInFeaturesOpenVerifyVariant.Alert)
            FlatInFeaturesOpenVerify.addComputer(to, computer)
            FlatInFeaturesOpenVerify.addReference(to, reference)
            FlatInFeaturesOpenVerify.addExpiresAtMs(to, from.expiresAtMs)
            FlatInFeaturesOpenVerify.endInFeaturesOpenVerify(to)
        }
    }

    fun inFeaturesOpenHistory(from: OpenHistoryOfFeatures): Int {
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        FlatInFeaturesOpenHistory.startInFeaturesOpenHistory(to)
        FlatInFeaturesOpenHistory.addFonso(to, fonso)
        return FlatInFeaturesOpenHistory.endInFeaturesOpenHistory(to)
    }

    fun inFeaturesOpenProfile(from: OpenProfileOfFeatures): Int {
        FlatInFeaturesOpenProfile.startInFeaturesOpenProfile(to)
        FlatInFeaturesOpenProfile.addShowsKnown(to, from.showsKnown)
        return FlatInFeaturesOpenProfile.endInFeaturesOpenProfile(to)
    }

    fun inFeaturesOpenReach(from: OpenReachOfFeatures): Int {
        val computer = text(from.computer.text)
        val at = inFeaturesReachAt(from.at)
        FlatInFeaturesOpenReach.startInFeaturesOpenReach(to)
        FlatInFeaturesOpenReach.addComputer(to, computer)
        FlatInFeaturesOpenReach.addAt(to, at)
        return FlatInFeaturesOpenReach.endInFeaturesOpenReach(to)
    }

    fun inFeaturesOpenHiring(from: OpenHiringOfFeatures): Int = when (from) {
        is OpenHiringOfFeatures.Places -> {
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            FlatInFeaturesOpenHiring.startInFeaturesOpenHiring(to)
            FlatInFeaturesOpenHiring.addVariant(to, FlatInFeaturesOpenHiringVariant.Places)
            FlatInFeaturesOpenHiring.addFonso(to, fonso)
            FlatInFeaturesOpenHiring.endInFeaturesOpenHiring(to)
        }
        is OpenHiringOfFeatures.ChangeFirst -> {
            val computer = text(from.computer.text)
            val question = text(from.question.text)
            FlatInFeaturesOpenHiring.startInFeaturesOpenHiring(to)
            FlatInFeaturesOpenHiring.addVariant(to, FlatInFeaturesOpenHiringVariant.ChangeFirst)
            FlatInFeaturesOpenHiring.addComputer(to, computer)
            FlatInFeaturesOpenHiring.addQuestion(to, question)
            FlatInFeaturesOpenHiring.endInFeaturesOpenHiring(to)
        }
        is OpenHiringOfFeatures.Hire -> {
            val key = text(from.key)
            FlatInFeaturesOpenHiring.startInFeaturesOpenHiring(to)
            FlatInFeaturesOpenHiring.addVariant(to, FlatInFeaturesOpenHiringVariant.Hire)
            FlatInFeaturesOpenHiring.addKey(to, key)
            FlatInFeaturesOpenHiring.endInFeaturesOpenHiring(to)
        }
        is OpenHiringOfFeatures.Again -> {
            val computer = text(from.computer.text)
            val saved = bytes(from.saved.bytes)
            FlatInFeaturesOpenHiring.startInFeaturesOpenHiring(to)
            FlatInFeaturesOpenHiring.addVariant(to, FlatInFeaturesOpenHiringVariant.Again)
            FlatInFeaturesOpenHiring.addComputer(to, computer)
            FlatInFeaturesOpenHiring.addSaved(to, saved)
            FlatInFeaturesOpenHiring.endInFeaturesOpenHiring(to)
        }
    }

    fun inFeaturesOpenSetup(from: OpenSetupOfFeatures): Int {
        val fonso = text(from.fonso.text)
        val zone = inSetupZone(from.zone)
        FlatInFeaturesOpenSetup.startInFeaturesOpenSetup(to)
        FlatInFeaturesOpenSetup.addFonso(to, fonso)
        FlatInFeaturesOpenSetup.addPlace(to, from.place.ordinal)
        FlatInFeaturesOpenSetup.addZone(to, zone)
        return FlatInFeaturesOpenSetup.endInFeaturesOpenSetup(to)
    }

    fun inSetupZone(from: ZoneOfSetup): Int {
        val changes = places(from.changes) { inSetupZoneChange(it) }
        FlatInSetupZone.startInSetupZone(to)
        FlatInSetupZone.addOffset(to, from.offset)
        FlatInSetupZone.addChanges(to, changes)
        return FlatInSetupZone.endInSetupZone(to)
    }

    fun inSetupZoneChange(from: ZoneChangeOfSetup): Int {
        FlatInSetupZoneChange.startInSetupZoneChange(to)
        FlatInSetupZoneChange.addAt(to, from.at)
        FlatInSetupZoneChange.addOffset(to, from.offset)
        return FlatInSetupZoneChange.endInSetupZoneChange(to)
    }

    fun inFeaturesOpenJourney(from: OpenJourneyOfFeatures): Int {
        val fonso = text(from.fonso.text)
        FlatInFeaturesOpenJourney.startInFeaturesOpenJourney(to)
        FlatInFeaturesOpenJourney.addFonso(to, fonso)
        return FlatInFeaturesOpenJourney.endInFeaturesOpenJourney(to)
    }

    fun inFeaturesOpenProject(from: OpenProjectOfFeatures): Int {
        val computer = text(from.computer.text)
        val project = text(from.project)
        FlatInFeaturesOpenProject.startInFeaturesOpenProject(to)
        FlatInFeaturesOpenProject.addComputer(to, computer)
        FlatInFeaturesOpenProject.addProject(to, project)
        return FlatInFeaturesOpenProject.endInFeaturesOpenProject(to)
    }

    fun inFeaturesOpenMakeup(from: OpenMakeupOfFeatures): Int {
        val fonso = text(from.fonso.text)
        val draft = from.draft?.let { bytes(it) } ?: 0
        FlatInFeaturesOpenMakeup.startInFeaturesOpenMakeup(to)
        FlatInFeaturesOpenMakeup.addFonso(to, fonso)
        from.tab?.let { present { FlatInFeaturesOpenMakeup.addTab(to, it.ordinal) } }
        FlatInFeaturesOpenMakeup.addDraft(to, draft)
        return FlatInFeaturesOpenMakeup.endInFeaturesOpenMakeup(to)
    }

    fun inFeaturesOpenMakeupPreview(from: OpenMakeupPreviewOfFeatures): Int {
        val computer = text(from.computer.text)
        val persona = inHiringPersonaPreview(from.persona)
        FlatInFeaturesOpenMakeupPreview.startInFeaturesOpenMakeupPreview(to)
        FlatInFeaturesOpenMakeupPreview.addComputer(to, computer)
        FlatInFeaturesOpenMakeupPreview.addPersona(to, persona)
        FlatInFeaturesOpenMakeupPreview.addTab(to, from.tab.ordinal)
        return FlatInFeaturesOpenMakeupPreview.endInFeaturesOpenMakeupPreview(to)
    }

    fun inFeaturesOpenContext(from: OpenContextOfFeatures): Int {
        val fonso = text(from.fonso.text)
        FlatInFeaturesOpenContext.startInFeaturesOpenContext(to)
        FlatInFeaturesOpenContext.addFonso(to, fonso)
        FlatInFeaturesOpenContext.addView(to, from.view.ordinal)
        return FlatInFeaturesOpenContext.endInFeaturesOpenContext(to)
    }

    fun inFeaturesOpenNotices(from: OpenNoticesOfFeatures): Int = when (from) {
        OpenNoticesOfFeatures.List -> {
            FlatInFeaturesOpenNotices.startInFeaturesOpenNotices(to)
            FlatInFeaturesOpenNotices.addVariant(to, FlatInFeaturesOpenNoticesVariant.List)
            FlatInFeaturesOpenNotices.endInFeaturesOpenNotices(to)
        }
        is OpenNoticesOfFeatures.One -> {
            val notice = inNoticesNoticeKey(from.notice)
            FlatInFeaturesOpenNotices.startInFeaturesOpenNotices(to)
            FlatInFeaturesOpenNotices.addVariant(to, FlatInFeaturesOpenNoticesVariant.One)
            FlatInFeaturesOpenNotices.addNotice(to, notice)
            FlatInFeaturesOpenNotices.endInFeaturesOpenNotices(to)
        }
    }

    fun inFeaturesOpenQuotas(from: OpenQuotasOfFeatures): Int {
        val account = from.account?.let { inQuotasAccountKey(it) } ?: 0
        FlatInFeaturesOpenQuotas.startInFeaturesOpenQuotas(to)
        FlatInFeaturesOpenQuotas.addAccount(to, account)
        return FlatInFeaturesOpenQuotas.endInFeaturesOpenQuotas(to)
    }

    fun inFeaturesOpenPanel(from: OpenPanelOfFeatures): Int {
        val fonso = text(from.fonso.text)
        FlatInFeaturesOpenPanel.startInFeaturesOpenPanel(to)
        FlatInFeaturesOpenPanel.addFonso(to, fonso)
        return FlatInFeaturesOpenPanel.endInFeaturesOpenPanel(to)
    }

    fun inFeaturesOpenCatalog(from: OpenCatalogOfFeatures): Int {
        val view = inCatalogView(from.view)
        val packageIt = from.`package`?.let { inCatalogPackageId(it) } ?: 0
        val sheet = from.sheet?.let { inInstallAsked(it) } ?: 0
        FlatInFeaturesOpenCatalog.startInFeaturesOpenCatalog(to)
        FlatInFeaturesOpenCatalog.addView(to, view)
        FlatInFeaturesOpenCatalog.addPackageIt(to, packageIt)
        FlatInFeaturesOpenCatalog.addSheet(to, sheet)
        return FlatInFeaturesOpenCatalog.endInFeaturesOpenCatalog(to)
    }

    fun inCatalogView(from: ViewOfCatalog): Int {
        val search = text(from.search)
        val top = from.top?.let { inCatalogPackageId(it) } ?: 0
        FlatInCatalogView.startInCatalogView(to)
        FlatInCatalogView.addFilter(to, from.filter.ordinal)
        FlatInCatalogView.addSearch(to, search)
        FlatInCatalogView.addTop(to, top)
        return FlatInCatalogView.endInCatalogView(to)
    }

    fun inFeaturesOpenRecovery(from: OpenRecoveryOfFeatures): Int = when (from) {
        is OpenRecoveryOfFeatures.Card -> {
            val computer = text(from.computer.text)
            val card = text(from.card)
            FlatInFeaturesOpenRecovery.startInFeaturesOpenRecovery(to)
            FlatInFeaturesOpenRecovery.addVariant(to, FlatInFeaturesOpenRecoveryVariant.Card)
            FlatInFeaturesOpenRecovery.addComputer(to, computer)
            FlatInFeaturesOpenRecovery.addCard(to, card)
            FlatInFeaturesOpenRecovery.endInFeaturesOpenRecovery(to)
        }
        OpenRecoveryOfFeatures.File -> {
            FlatInFeaturesOpenRecovery.startInFeaturesOpenRecovery(to)
            FlatInFeaturesOpenRecovery.addVariant(to, FlatInFeaturesOpenRecoveryVariant.File)
            FlatInFeaturesOpenRecovery.endInFeaturesOpenRecovery(to)
        }
    }

    fun inFeaturesOpenArtifacts(from: OpenArtifactsOfFeatures): Int {
        val fonso = text(from.fonso.text)
        FlatInFeaturesOpenArtifacts.startInFeaturesOpenArtifacts(to)
        FlatInFeaturesOpenArtifacts.addFonso(to, fonso)
        FlatInFeaturesOpenArtifacts.addIsInFront(to, from.isInFront)
        return FlatInFeaturesOpenArtifacts.endInFeaturesOpenArtifacts(to)
    }

    fun inMembersOpen(from: OpenOfMembers): Int = when (from) {
        is OpenOfMembers.NewRoom -> {
            val draft = inMembersDraft(from.draft)
            FlatInMembersOpen.startInMembersOpen(to)
            FlatInMembersOpen.addVariant(to, FlatInMembersOpenVariant.NewRoom)
            FlatInMembersOpen.addDraft(to, draft)
            FlatInMembersOpen.endInMembersOpen(to)
        }
        is OpenOfMembers.Room -> {
            val room = text(from.room.text)
            FlatInMembersOpen.startInMembersOpen(to)
            FlatInMembersOpen.addVariant(to, FlatInMembersOpenVariant.Room)
            FlatInMembersOpen.addRoom(to, room)
            FlatInMembersOpen.endInMembersOpen(to)
        }
    }

    fun opening(from: Opening): Int {
        val config = config(from.config)
        val alertsFolder = text(from.alertsFolder)
        val world = from.world?.let { text(it) } ?: 0
        FlatOpening.startOpening(to)
        FlatOpening.addConfig(to, config)
        FlatOpening.addAlertsFolder(to, alertsFolder)
        FlatOpening.addWorld(to, world)
        return FlatOpening.endOpening(to)
    }

    fun config(from: Config): Int {
        val phone = inJoinGivenNames(from.phone)
        val folder = text(from.folder)
        val cacheFolder = text(from.cacheFolder)
        val sizes = sizes(from.sizes)
        val appVersion = text(from.appVersion)
        val filesFolder = text(from.filesFolder)
        val voiceFolder = text(from.voiceFolder)
        val view = view(from.view)
        val open = from.open?.let { openPage(it) } ?: 0
        val network = from.network?.let { phoneNetwork(it) } ?: 0
        val onScreen = places(from.onScreen) { text(it) }
        FlatConfig.startConfig(to)
        FlatConfig.addComputers(to, from.computers.ordinal)
        FlatConfig.addPhone(to, phone)
        FlatConfig.addFolder(to, folder)
        FlatConfig.addCacheFolder(to, cacheFolder)
        FlatConfig.addSizes(to, sizes)
        FlatConfig.addAppVersion(to, appVersion)
        FlatConfig.addFreshCache(to, from.freshCache)
        FlatConfig.addFront(to, from.front)
        FlatConfig.addFilesFolder(to, filesFolder)
        FlatConfig.addVoiceFolder(to, voiceFolder)
        FlatConfig.addView(to, view)
        FlatConfig.addOpen(to, open)
        FlatConfig.addDecimalMark(to, from.decimalMark.ordinal)
        FlatConfig.addHasMicrophone(to, from.hasMicrophone)
        FlatConfig.addNetwork(to, network)
        FlatConfig.addSeed(to, from.seed)
        FlatConfig.addOnScreen(to, onScreen)
        return FlatConfig.endConfig(to)
    }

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

    fun sizes(from: Sizes): Int {
        FlatSizes.startSizes(to)
        FlatSizes.addDock(to, from.dock)
        FlatSizes.addSheet(to, from.sheet)
        FlatSizes.addList(to, from.list)
        FlatSizes.addCall(to, from.call)
        return FlatSizes.endSizes(to)
    }

    fun openPage(from: OpenPage): Int = when (from) {
        is OpenPage.Question -> {
            val question = text(from.question.text)
            val sender = from.sender?.let { text(it.text) } ?: 0
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Question)
            FlatOpenPage.addQuestion(to, question)
            FlatOpenPage.addSender(to, sender)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Approval -> {
            val approval = approvalKey(from.approval)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Approval)
            FlatOpenPage.addApproval(to, approval)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Notes -> {
            val notes = openNotes(from.notes)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Notes)
            FlatOpenPage.addNotes(to, notes)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Document -> {
            val document = openDocument(from.document)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Document)
            FlatOpenPage.addDocument(to, document)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Card -> {
            val card = inDevicesCardId(from.card)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Card)
            FlatOpenPage.addCard(to, card)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Chat -> {
            val chat = openChat(from.chat)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Chat)
            FlatOpenPage.addChat(to, chat)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Transcript -> {
            val transcript = openTranscript(from.transcript)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Transcript)
            FlatOpenPage.addTranscript(to, transcript)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Step -> {
            val step = openStep(from.step)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Step)
            FlatOpenPage.addStep(to, step)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Search -> {
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Search)
            FlatOpenPage.addSearchChat(to, from.chat)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Permissions -> {
            val form = permissionsForm(from.form)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Permissions)
            FlatOpenPage.addForm(to, form)
            FlatOpenPage.endOpenPage(to)
        }
    }

    fun openNotes(from: OpenNotes): Int = when (from) {
        is OpenNotes.On -> {
            val document = inNotesDocument(from.document)
            FlatOpenNotes.startOpenNotes(to)
            FlatOpenNotes.addVariant(to, FlatOpenNotesVariant.On)
            FlatOpenNotes.addDocument(to, document)
            FlatOpenNotes.endOpenNotes(to)
        }
        is OpenNotes.Review -> {
            val review = text(from.review.text)
            val sender = from.sender?.let { text(it.text) } ?: 0
            FlatOpenNotes.startOpenNotes(to)
            FlatOpenNotes.addVariant(to, FlatOpenNotesVariant.Review)
            FlatOpenNotes.addReview(to, review)
            FlatOpenNotes.addSender(to, sender)
            FlatOpenNotes.endOpenNotes(to)
        }
    }

    fun openDocument(from: OpenDocument): Int = when (from) {
        is OpenDocument.Named -> {
            val opening = inDocumentsOpening(from.opening)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.Named)
            FlatOpenDocument.addOpening(to, opening)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.Linked -> {
            val itsFrom = linkIn(from.from)
            val link = inDocumentsOpens(from.link)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.Linked)
            FlatOpenDocument.addFrom(to, itsFrom)
            FlatOpenDocument.addLink(to, link)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.OnBoard -> {
            val fonso = text(from.fonso.text)
            val target = inWordsTarget(from.target)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.OnBoard)
            FlatOpenDocument.addFonso(to, fonso)
            FlatOpenDocument.addTarget(to, target)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.Attached -> {
            val question = text(from.question.text)
            val attachment = inQuestionAttachment(from.attachment)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.Attached)
            FlatOpenDocument.addQuestion(to, question)
            FlatOpenDocument.addAttachment(to, attachment)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.InChat -> {
            val file = inChatFileOpens(from.file)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.InChat)
            FlatOpenDocument.addPage(to, from.page)
            FlatOpenDocument.addFile(to, file)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.Whole -> {
            val row = text(from.row)
            val what = inChatAllOf(from.what)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.Whole)
            FlatOpenDocument.addPage(to, from.page)
            FlatOpenDocument.addRow(to, row)
            FlatOpenDocument.addWhat(to, what)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.QuestionWhole -> {
            val text = inQuestionQuestionText(from.text)
            val within = smallNumbers(from.within)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.QuestionWhole)
            FlatOpenDocument.addPage(to, from.page)
            FlatOpenDocument.addVersion(to, from.version)
            FlatOpenDocument.addText(to, text)
            FlatOpenDocument.addBlock(to, from.block)
            FlatOpenDocument.addWithin(to, within)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.RoomWhole -> {
            val room = text(from.room.text)
            val within = smallNumbers(from.within)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.RoomWhole)
            FlatOpenDocument.addRoom(to, room)
            FlatOpenDocument.addSeq(to, from.seq)
            FlatOpenDocument.addBlock(to, from.block)
            FlatOpenDocument.addWithin(to, within)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.SentWhole -> {
            val command = text(from.command.text)
            val within = smallNumbers(from.within)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.SentWhole)
            FlatOpenDocument.addCommand(to, command)
            FlatOpenDocument.addBlock(to, from.block)
            FlatOpenDocument.addWithin(to, within)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.ThreadWhole -> {
            val message = text(from.message)
            val within = smallNumbers(from.within)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.ThreadWhole)
            FlatOpenDocument.addPage(to, from.page)
            FlatOpenDocument.addMessage(to, message)
            FlatOpenDocument.addBlock(to, from.block)
            FlatOpenDocument.addWithin(to, within)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.Noted -> {
            val document = inNotesDocument(from.document)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.Noted)
            FlatOpenDocument.addDocument(to, document)
            FlatOpenDocument.endOpenDocument(to)
        }
    }

    fun inChatAllOf(from: AllOfOfChat): Int = when (from) {
        is AllOfOfChat.Block -> {
            val within = smallNumbers(from.within)
            FlatInChatAllOf.startInChatAllOf(to)
            FlatInChatAllOf.addVariant(to, FlatInChatAllOfVariant.Block)
            FlatInChatAllOf.addBlock(to, from.block)
            FlatInChatAllOf.addWithin(to, within)
            FlatInChatAllOf.endInChatAllOf(to)
        }
        AllOfOfChat.Reply -> {
            FlatInChatAllOf.startInChatAllOf(to)
            FlatInChatAllOf.addVariant(to, FlatInChatAllOfVariant.Reply)
            FlatInChatAllOf.endInChatAllOf(to)
        }
    }

    fun inQuestionQuestionText(from: QuestionTextOfQuestion): Int = when (from) {
        QuestionTextOfQuestion.Question -> {
            FlatInQuestionQuestionText.startInQuestionQuestionText(to)
            FlatInQuestionQuestionText.addVariant(to, FlatInQuestionQuestionTextVariant.Question)
            FlatInQuestionQuestionText.endInQuestionQuestionText(to)
        }
        QuestionTextOfQuestion.Context -> {
            FlatInQuestionQuestionText.startInQuestionQuestionText(to)
            FlatInQuestionQuestionText.addVariant(to, FlatInQuestionQuestionTextVariant.Context)
            FlatInQuestionQuestionText.endInQuestionQuestionText(to)
        }
        QuestionTextOfQuestion.Why -> {
            FlatInQuestionQuestionText.startInQuestionQuestionText(to)
            FlatInQuestionQuestionText.addVariant(to, FlatInQuestionQuestionTextVariant.Why)
            FlatInQuestionQuestionText.endInQuestionQuestionText(to)
        }
        QuestionTextOfQuestion.Scope -> {
            FlatInQuestionQuestionText.startInQuestionQuestionText(to)
            FlatInQuestionQuestionText.addVariant(to, FlatInQuestionQuestionTextVariant.Scope)
            FlatInQuestionQuestionText.endInQuestionQuestionText(to)
        }
        is QuestionTextOfQuestion.Thread -> {
            FlatInQuestionQuestionText.startInQuestionQuestionText(to)
            FlatInQuestionQuestionText.addVariant(to, FlatInQuestionQuestionTextVariant.Thread)
            FlatInQuestionQuestionText.addIndex(to, from.index)
            FlatInQuestionQuestionText.endInQuestionQuestionText(to)
        }
    }

    fun openChat(from: OpenChat): Int {
        val fonso = text(from.fonso.text)
        val aim = inChatAim(from.aim)
        FlatOpenChat.startOpenChat(to)
        FlatOpenChat.addFonso(to, fonso)
        FlatOpenChat.addAim(to, aim)
        return FlatOpenChat.endOpenChat(to)
    }

    fun inChatAim(from: AimOfChat): Int = when (from) {
        AimOfChat.Usual -> {
            FlatInChatAim.startInChatAim(to)
            FlatInChatAim.addVariant(to, FlatInChatAimVariant.Usual)
            FlatInChatAim.endInChatAim(to)
        }
        is AimOfChat.At -> {
            val goal = inChatGoal(from.goal)
            FlatInChatAim.startInChatAim(to)
            FlatInChatAim.addVariant(to, FlatInChatAimVariant.At)
            FlatInChatAim.addGoal(to, goal)
            from.sent?.let { present { FlatInChatAim.addSent(to, it) } }
            FlatInChatAim.endInChatAim(to)
        }
        AimOfChat.End -> {
            FlatInChatAim.startInChatAim(to)
            FlatInChatAim.addVariant(to, FlatInChatAimVariant.End)
            FlatInChatAim.endInChatAim(to)
        }
    }

    fun inChatGoal(from: GoalOfChat): Int = when (from) {
        is GoalOfChat.Message -> {
            val message = text(from.message)
            FlatInChatGoal.startInChatGoal(to)
            FlatInChatGoal.addVariant(to, FlatInChatGoalVariant.Message)
            FlatInChatGoal.addMessage(to, message)
            FlatInChatGoal.endInChatGoal(to)
        }
        is GoalOfChat.Call -> {
            val key = text(from.key)
            FlatInChatGoal.startInChatGoal(to)
            FlatInChatGoal.addVariant(to, FlatInChatGoalVariant.Call)
            FlatInChatGoal.addKey(to, key)
            FlatInChatGoal.endInChatGoal(to)
        }
    }

    fun openTranscript(from: OpenTranscript): Int {
        val computer = text(from.computer.text)
        val harness = text(from.harness)
        val session = text(from.session)
        val title = text(from.title)
        val fonso = text(from.fonso.text)
        FlatOpenTranscript.startOpenTranscript(to)
        FlatOpenTranscript.addComputer(to, computer)
        FlatOpenTranscript.addHarness(to, harness)
        FlatOpenTranscript.addSession(to, session)
        FlatOpenTranscript.addTitle(to, title)
        FlatOpenTranscript.addFonso(to, fonso)
        return FlatOpenTranscript.endOpenTranscript(to)
    }

    fun openStep(from: OpenStep): Int {
        val call = text(from.call)
        FlatOpenStep.startOpenStep(to)
        FlatOpenStep.addChat(to, from.chat)
        FlatOpenStep.addCall(to, call)
        return FlatOpenStep.endOpenStep(to)
    }

    fun permissionsForm(from: PermissionsForm): Int = when (from) {
        PermissionsForm.Holders -> {
            FlatPermissionsForm.startPermissionsForm(to)
            FlatPermissionsForm.addVariant(to, FlatPermissionsFormVariant.Holders)
            FlatPermissionsForm.endPermissionsForm(to)
        }
        is PermissionsForm.Holder -> {
            val holder = inPermissionsHolderKey(from.holder)
            FlatPermissionsForm.startPermissionsForm(to)
            FlatPermissionsForm.addVariant(to, FlatPermissionsFormVariant.Holder)
            FlatPermissionsForm.addHolder(to, holder)
            FlatPermissionsForm.endPermissionsForm(to)
        }
        is PermissionsForm.Search -> {
            val text = text(from.text)
            FlatPermissionsForm.startPermissionsForm(to)
            FlatPermissionsForm.addVariant(to, FlatPermissionsFormVariant.Search)
            FlatPermissionsForm.addText(to, text)
            FlatPermissionsForm.endPermissionsForm(to)
        }
        is PermissionsForm.Removal -> {
            val computer = text(from.computer.text)
            val module = text(from.module)
            val id = text(from.id)
            FlatPermissionsForm.startPermissionsForm(to)
            FlatPermissionsForm.addVariant(to, FlatPermissionsFormVariant.Removal)
            FlatPermissionsForm.addComputer(to, computer)
            FlatPermissionsForm.addModule(to, module)
            FlatPermissionsForm.addId(to, id)
            FlatPermissionsForm.endPermissionsForm(to)
        }
    }

    fun phoneNetwork(from: PhoneNetwork): Int {
        val connections = numbers(from.connections)
        val addresses = places(from.addresses) { phoneAddress(it) }
        val proxy = from.proxy?.let { phoneProxy(it) } ?: 0
        FlatPhoneNetwork.startPhoneNetwork(to)
        FlatPhoneNetwork.addConnections(to, connections)
        FlatPhoneNetwork.addAddresses(to, addresses)
        FlatPhoneNetwork.addProxy(to, proxy)
        return FlatPhoneNetwork.endPhoneNetwork(to)
    }

    fun phoneAddress(from: PhoneAddress): Int {
        val address = bytes(from.address)
        FlatPhoneAddress.startPhoneAddress(to)
        FlatPhoneAddress.addAddress(to, address)
        FlatPhoneAddress.addPrefix(to, from.prefix)
        return FlatPhoneAddress.endPhoneAddress(to)
    }

    fun phoneProxy(from: PhoneProxy): Int {
        val host = text(from.host)
        val exceptions = places(from.exceptions) { text(it) }
        FlatPhoneProxy.startPhoneProxy(to)
        FlatPhoneProxy.addHost(to, host)
        FlatPhoneProxy.addPort(to, from.port)
        FlatPhoneProxy.addExceptions(to, exceptions)
        return FlatPhoneProxy.endPhoneProxy(to)
    }

    fun command(from: Command): Int {
        val computer = from.computer?.let { text(it.text) } ?: 0
        val kind = kind(from.kind)
        FlatCommand.startCommand(to)
        FlatCommand.addId(to, from.id)
        FlatCommand.addAgain(to, from.again)
        FlatCommand.addComputer(to, computer)
        from.seenRevision?.let { present { FlatCommand.addSeenRevision(to, it) } }
        FlatCommand.addKind(to, kind)
        return FlatCommand.endCommand(to)
    }

    fun kind(from: Kind): Int = when (from) {
        is Kind.Show -> {
            val view = view(from.view)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Show)
            FlatKind.addView(to, view)
            FlatKind.endKind(to)
        }
        Kind.CheckComputer -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.CheckComputer)
            FlatKind.endKind(to)
        }
        is Kind.Open -> {
            val page = openPage(from.page)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Open)
            FlatKind.addPage(to, page)
            FlatKind.endKind(to)
        }
        is Kind.OnPage -> {
            val input = pageInput(from.input)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.OnPage)
            FlatKind.addOnPagePage(to, from.page)
            FlatKind.addInput(to, input)
            FlatKind.endKind(to)
        }
        is Kind.OnDetails -> {
            val fonso = text(from.fonso.text)
            val what = onDetails(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.OnDetails)
            FlatKind.addFonso(to, fonso)
            FlatKind.addWhat(to, what)
            FlatKind.endKind(to)
        }
        is Kind.OnRoom -> {
            val room = text(from.room.text)
            val onRoomWhat = onRoom(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.OnRoom)
            FlatKind.addRoom(to, room)
            FlatKind.addOnRoomWhat(to, onRoomWhat)
            FlatKind.endKind(to)
        }
        is Kind.Tap -> {
            val tap = inChangesTap(from.tap)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Tap)
            FlatKind.addTap(to, tap)
            FlatKind.endKind(to)
        }
        is Kind.Owe -> {
            val owed = inChangesOwed(from.owed)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Owe)
            FlatKind.addOwed(to, owed)
            FlatKind.endKind(to)
        }
        is Kind.Account -> {
            val accountWhat = onAccount(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Account)
            FlatKind.addAccountWhat(to, accountWhat)
            FlatKind.endKind(to)
        }
        is Kind.Told -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Told)
            FlatKind.addCommand(to, from.command)
            FlatKind.endKind(to)
        }
        is Kind.Post -> {
            val post = post(from.post)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Post)
            FlatKind.addPost(to, post)
            FlatKind.endKind(to)
        }
        is Kind.Send -> {
            val message = toFonso(from.message)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Send)
            FlatKind.addMessage(to, message)
            FlatKind.endKind(to)
        }
        is Kind.OnMessage -> {
            val onMessageMessage = text(from.message.text)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.OnMessage)
            FlatKind.addOnMessageMessage(to, onMessageMessage)
            FlatKind.addOnMessageWhat(to, from.what.ordinal)
            FlatKind.endKind(to)
        }
        is Kind.Dock -> {
            val dockCommand = dockCommand(from.command)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Dock)
            FlatKind.addDockCommand(to, dockCommand)
            FlatKind.endKind(to)
        }
        is Kind.BellOrder -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.BellOrder)
            FlatKind.addOrder(to, from.order.ordinal)
            FlatKind.endKind(to)
        }
        is Kind.Clear -> {
            val rows = ordinals(from.rows) { it.ordinal }
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Clear)
            FlatKind.addRows(to, rows)
            FlatKind.endKind(to)
        }
        is Kind.OnRecord -> {
            val onRecordWhat = onRecord(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.OnRecord)
            FlatKind.addOnRecordPage(to, from.page)
            FlatKind.addOnRecordWhat(to, onRecordWhat)
            FlatKind.endKind(to)
        }
        is Kind.AlertsOf -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.AlertsOf)
            FlatKind.addIsOn(to, from.isOn)
            FlatKind.endKind(to)
        }
        is Kind.Draft -> {
            val field = field(from.field)
            val text = text(from.text)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Draft)
            FlatKind.addField(to, field)
            FlatKind.addText(to, text)
            FlatKind.addEdition(to, from.edition)
            from.cursor?.let { present { FlatKind.addCursor(to, it) } }
            from.answers?.let { present { FlatKind.addAnswers(to, it) } }
            FlatKind.addUrgent(to, from.urgent)
            FlatKind.endKind(to)
        }
        is Kind.AddFile -> {
            val addFileField = fileField(from.field)
            val file = inFilesFile(from.file)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.AddFile)
            FlatKind.addAddFileField(to, addFileField)
            FlatKind.addFile(to, file)
            FlatKind.endKind(to)
        }
        is Kind.RemoveFile -> {
            val removeFileField = fileField(from.field)
            val removeFileFile = text(from.file.text)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.RemoveFile)
            FlatKind.addRemoveFileField(to, removeFileField)
            FlatKind.addRemoveFileFile(to, removeFileFile)
            FlatKind.endKind(to)
        }
        is Kind.Stage -> {
            val file = inFilesFile(from.file)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Stage)
            FlatKind.addStaged(to, from.staged)
            FlatKind.addFile(to, file)
            FlatKind.endKind(to)
        }
        is Kind.Unstage -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Unstage)
            FlatKind.addStaged(to, from.staged)
            FlatKind.endKind(to)
        }
        is Kind.ReadStaged -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.ReadStaged)
            FlatKind.addStaged(to, from.staged)
            FlatKind.endKind(to)
        }
        is Kind.Share -> {
            val share = toShare(from.share)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Share)
            FlatKind.addShare(to, share)
            FlatKind.endKind(to)
        }
        is Kind.ReadDraft -> {
            val field = field(from.field)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.ReadDraft)
            FlatKind.addField(to, field)
            FlatKind.endKind(to)
        }
        is Kind.Voice -> {
            val voiceWhat = onVoice(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Voice)
            FlatKind.addVoiceWhat(to, voiceWhat)
            FlatKind.endKind(to)
        }
        is Kind.Call -> {
            val call = callNumber(from.call)
            val callWhat = onCall(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Call)
            FlatKind.addCall(to, call)
            FlatKind.addCallWhat(to, callWhat)
            FlatKind.endKind(to)
        }
        Kind.ForgetLost -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.ForgetLost)
            FlatKind.endKind(to)
        }
        is Kind.Joining -> {
            val joiningWhat = onJoining(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Joining)
            FlatKind.addJoiningWhat(to, joiningWhat)
            FlatKind.endKind(to)
        }
        is Kind.Leave -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Leave)
            FlatKind.addStep(to, from.step.ordinal)
            FlatKind.endKind(to)
        }
        is Kind.Unpair -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Unpair)
            FlatKind.addStep(to, from.step.ordinal)
            FlatKind.endKind(to)
        }
        is Kind.Feature -> {
            val featureWhat = onFeature(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Feature)
            FlatKind.addFeatureWhat(to, featureWhat)
            FlatKind.endKind(to)
        }
        Kind.KeysAgain -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.KeysAgain)
            FlatKind.endKind(to)
        }
        Kind.SendWhatWaits -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.SendWhatWaits)
            FlatKind.endKind(to)
        }
        is Kind.Answer -> {
            val answer = answer(from.answer)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Answer)
            FlatKind.addQuestion(to, from.question)
            FlatKind.addAnswer(to, answer)
            FlatKind.endKind(to)
        }
        Kind.Malformed -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Malformed)
            FlatKind.endKind(to)
        }
        is Kind.Layout -> {
            val layout = layout(from.layout)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Layout)
            FlatKind.addLayout(to, layout)
            FlatKind.endKind(to)
        }
    }

    fun pageInput(from: PageInput): Int = when (from) {
        is PageInput.Question -> {
            val what = onQuestion(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Question)
            FlatPageInput.addWhat(to, what)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Approval -> {
            val approvalWhat = onApproval(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Approval)
            FlatPageInput.addApprovalWhat(to, approvalWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Notes -> {
            val notesWhat = onNotes(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Notes)
            FlatPageInput.addNotesWhat(to, notesWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Document -> {
            val documentWhat = onDocument(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Document)
            FlatPageInput.addDocumentWhat(to, documentWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Card -> {
            val cardWhat = onCard(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Card)
            FlatPageInput.addCardWhat(to, cardWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Chat -> {
            val chatWhat = onChat(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Chat)
            FlatPageInput.addChatWhat(to, chatWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Commands -> {
            val commandsWhat = onCommands(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Commands)
            FlatPageInput.addCommandsWhat(to, commandsWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Step -> {
            val stepWhat = onStep(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Step)
            FlatPageInput.addStepWhat(to, stepWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Search -> {
            val searchWhat = onSearch(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Search)
            FlatPageInput.addSearchWhat(to, searchWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Permissions -> {
            val permissionsWhat = onPermissions(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Permissions)
            FlatPageInput.addPermissionsWhat(to, permissionsWhat)
            FlatPageInput.endPageInput(to)
        }
    }

    fun onQuestion(from: OnQuestion): Int = when (from) {
        is OnQuestion.Typed -> {
            val field = inQuestionField(from.field)
            val text = text(from.text)
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Typed)
            FlatOnQuestion.addField(to, field)
            FlatOnQuestion.addNumber(to, from.number)
            FlatOnQuestion.addText(to, text)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Chose -> {
            val question = from.question?.let { text(it) } ?: 0
            val option = text(from.option)
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Chose)
            FlatOnQuestion.addQuestion(to, question)
            FlatOnQuestion.addOption(to, option)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Ticked -> {
            val tickedQuestion = text(from.question)
            val option = text(from.option)
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Ticked)
            FlatOnQuestion.addTickedQuestion(to, tickedQuestion)
            FlatOnQuestion.addOption(to, option)
            FlatOnQuestion.addOn(to, from.on)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.OwnWords -> {
            val question = from.question?.let { text(it) } ?: 0
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.OwnWords)
            FlatOnQuestion.addQuestion(to, question)
            FlatOnQuestion.addOn(to, from.on)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Stepped -> {
            val steppedQuestion = text(from.question)
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Stepped)
            FlatOnQuestion.addSteppedQuestion(to, steppedQuestion)
            FlatOnQuestion.addUp(to, from.up)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Send -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Send)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Approve -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Approve)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Decline -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Decline)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.AskBack -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.AskBack)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        OnQuestion.Keep -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Keep)
            FlatOnQuestion.endOnQuestion(to)
        }
        OnQuestion.TakeBack -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.TakeBack)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Dismiss -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Dismiss)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        OnQuestion.Recall -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Recall)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.DeleteWords -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.DeleteWords)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        OnQuestion.WithoutNotes -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.WithoutNotes)
            FlatOnQuestion.endOnQuestion(to)
        }
        OnQuestion.TryNow -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.TryNow)
            FlatOnQuestion.endOnQuestion(to)
        }
    }

    fun onApproval(from: OnApproval): Int = when (from) {
        is OnApproval.Tap -> {
            val tap = inApprovalTap(from.tap)
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Tap)
            FlatOnApproval.addTap(to, tap)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.FieldChanged -> {
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.FieldChanged)
            FlatOnApproval.addVersion(to, from.version.number)
            FlatOnApproval.addBytes(to, from.bytes)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.Send -> {
            val tap = inApprovalTap(from.tap)
            val typed = bytes(from.typed.bytes)
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Send)
            FlatOnApproval.addTap(to, tap)
            FlatOnApproval.addTyped(to, typed)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.Pick -> {
            val section = text(from.section)
            val thing = text(from.thing)
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Pick)
            FlatOnApproval.addVersion(to, from.version.number)
            FlatOnApproval.addSection(to, section)
            FlatOnApproval.addThing(to, thing)
            FlatOnApproval.addOn(to, from.on)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.Allow -> {
            val allow = inApprovalAllow(from.allow)
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Allow)
            FlatOnApproval.addAllow(to, allow)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.Switch -> {
            val thing = text(from.thing)
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Switch)
            FlatOnApproval.addVersion(to, from.version.number)
            FlatOnApproval.addThing(to, thing)
            FlatOnApproval.addOn(to, from.on)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.Length -> {
            val length = text(from.length)
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Length)
            FlatOnApproval.addVersion(to, from.version.number)
            FlatOnApproval.addLength(to, length)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.Worktrees -> {
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Worktrees)
            FlatOnApproval.addVersion(to, from.version.number)
            FlatOnApproval.addOn(to, from.on)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.TextWasRead -> {
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.TextWasRead)
            FlatOnApproval.addText(to, from.text.number)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.RowsWereRead -> {
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.RowsWereRead)
            FlatOnApproval.addRows(to, from.rows.number)
            FlatOnApproval.endOnApproval(to)
        }
        OnApproval.LookAgain -> {
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.LookAgain)
            FlatOnApproval.endOnApproval(to)
        }
    }

    fun inApprovalTap(from: TapOfApproval): Int {
        val option = text(from.option)
        FlatInApprovalTap.startInApprovalTap(to)
        FlatInApprovalTap.addVersion(to, from.version.number)
        FlatInApprovalTap.addChoices(to, from.choices.number)
        FlatInApprovalTap.addOption(to, option)
        return FlatInApprovalTap.endInApprovalTap(to)
    }

    fun inApprovalAllow(from: AllowOfApproval): Int {
        val length = text(from.length)
        val things = places(from.things) { text(it) }
        FlatInApprovalAllow.startInApprovalAllow(to)
        FlatInApprovalAllow.addVersion(to, from.version.number)
        FlatInApprovalAllow.addLength(to, length)
        FlatInApprovalAllow.addThings(to, things)
        return FlatInApprovalAllow.endInApprovalAllow(to)
    }

    fun onNotes(from: OnNotes): Int = when (from) {
        is OnNotes.Begin -> {
            val id = text(from.id.text)
            val on = selected(from.on)
            val version = text(from.version)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Begin)
            FlatOnNotes.addId(to, id)
            FlatOnNotes.addKind(to, from.kind.ordinal)
            FlatOnNotes.addOn(to, on)
            FlatOnNotes.addVersion(to, version)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Kind -> {
            val note = text(from.note.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Kind)
            FlatOnNotes.addNote(to, note)
            FlatOnNotes.addKind(to, from.kind.ordinal)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Answer -> {
            val id = text(from.id.text)
            val note = text(from.note.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Answer)
            FlatOnNotes.addId(to, id)
            FlatOnNotes.addNote(to, note)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Mark -> {
            val note = text(from.note.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Mark)
            FlatOnNotes.addNote(to, note)
            FlatOnNotes.addMark(to, from.mark.ordinal)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Typed -> {
            val field = inNotesField(from.field)
            val text = text(from.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Typed)
            FlatOnNotes.addField(to, field)
            FlatOnNotes.addEdition(to, from.edition)
            FlatOnNotes.addText(to, text)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Discard -> {
            val draft = inNotesDraft(from.draft)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Discard)
            FlatOnNotes.addDraft(to, draft)
            FlatOnNotes.endOnNotes(to)
        }
        OnNotes.SheetClosed -> {
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.SheetClosed)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Saw -> {
            val note = text(from.note.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Saw)
            FlatOnNotes.addNote(to, note)
            FlatOnNotes.endOnNotes(to)
        }
        OnNotes.Send -> {
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Send)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.TakeBack -> {
            val set = text(from.set.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.TakeBack)
            FlatOnNotes.addSet(to, set)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Delete -> {
            val set = text(from.set.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Delete)
            FlatOnNotes.addSet(to, set)
            FlatOnNotes.endOnNotes(to)
        }
        OnNotes.TryNow -> {
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.TryNow)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.OpenVersion -> {
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.OpenVersion)
            FlatOnNotes.addNumber(to, from.number)
            FlatOnNotes.addShows(to, from.shows.ordinal)
            from.line?.let { present { FlatOnNotes.addLine(to, it) } }
            FlatOnNotes.endOnNotes(to)
        }
        OnNotes.CloseVersion -> {
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.CloseVersion)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.VersionRows -> {
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.VersionRows)
            FlatOnNotes.addFirst(to, from.first)
            FlatOnNotes.endOnNotes(to)
        }
    }

    fun selected(from: Selected): Int = when (from) {
        is Selected.Between -> {
            val one = inDocumentsSpot(from.one)
            val other = inDocumentsSpot(from.other)
            FlatSelected.startSelected(to)
            FlatSelected.addVariant(to, FlatSelectedVariant.Between)
            FlatSelected.addOne(to, one)
            FlatSelected.addOther(to, other)
            FlatSelected.endSelected(to)
        }
        Selected.Whole -> {
            FlatSelected.startSelected(to)
            FlatSelected.addVariant(to, FlatSelectedVariant.Whole)
            FlatSelected.endSelected(to)
        }
    }

    fun inDocumentsSpot(from: SpotOfDocuments): Int {
        val piece = inDocumentsPiece(from.piece)
        FlatInDocumentsSpot.startInDocumentsSpot(to)
        FlatInDocumentsSpot.addPiece(to, piece)
        FlatInDocumentsSpot.addLetter(to, from.letter)
        return FlatInDocumentsSpot.endInDocumentsSpot(to)
    }

    fun inNotesDraft(from: DraftOfNotes): Int = when (from) {
        is DraftOfNotes.Note -> {
            val note = text(from.note.text)
            FlatInNotesDraft.startInNotesDraft(to)
            FlatInNotesDraft.addVariant(to, FlatInNotesDraftVariant.Note)
            FlatInNotesDraft.addNote(to, note)
            FlatInNotesDraft.endInNotesDraft(to)
        }
        is DraftOfNotes.Answer -> {
            val draft = text(from.draft.text)
            FlatInNotesDraft.startInNotesDraft(to)
            FlatInNotesDraft.addVariant(to, FlatInNotesDraftVariant.Answer)
            FlatInNotesDraft.addDraft(to, draft)
            FlatInNotesDraft.endInNotesDraft(to)
        }
        is DraftOfNotes.Mark -> {
            val note = text(from.note.text)
            FlatInNotesDraft.startInNotesDraft(to)
            FlatInNotesDraft.addVariant(to, FlatInNotesDraftVariant.Mark)
            FlatInNotesDraft.addNote(to, note)
            FlatInNotesDraft.endInNotesDraft(to)
        }
    }

    fun onDocument(from: OnDocument): Int = when (from) {
        is OnDocument.Rows -> {
            val itsFrom = rowsFrom(from.from)
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.Rows)
            FlatOnDocument.addText(to, from.text)
            FlatOnDocument.addFrom(to, itsFrom)
            FlatOnDocument.endOnDocument(to)
        }
        is OnDocument.MoreAbove -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.MoreAbove)
            FlatOnDocument.addNumber(to, from.number)
            FlatOnDocument.endOnDocument(to)
        }
        is OnDocument.MoreBelow -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.MoreBelow)
            FlatOnDocument.addNumber(to, from.number)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.LoadAll -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.LoadAll)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.TryAgain -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.TryAgain)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.ShowNewer -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.ShowNewer)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.ShowWeb -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.ShowWeb)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.RunFully -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.RunFully)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.Copy -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.Copy)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.CopyText -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.CopyText)
            FlatOnDocument.endOnDocument(to)
        }
    }

    fun rowsFrom(from: RowsFrom): Int = when (from) {
        is RowsFrom.At -> {
            FlatRowsFrom.startRowsFrom(to)
            FlatRowsFrom.addVariant(to, FlatRowsFromVariant.At)
            FlatRowsFrom.addRow(to, from.row)
            FlatRowsFrom.endRowsFrom(to)
        }
        is RowsFrom.Before -> {
            FlatRowsFrom.startRowsFrom(to)
            FlatRowsFrom.addVariant(to, FlatRowsFromVariant.Before)
            FlatRowsFrom.addRow(to, from.row)
            FlatRowsFrom.endRowsFrom(to)
        }
    }

    fun onCard(from: OnCard): Int = when (from) {
        is OnCard.Tap -> {
            val tap = inDevicesTap(from.tap)
            FlatOnCard.startOnCard(to)
            FlatOnCard.addVariant(to, FlatOnCardVariant.Tap)
            FlatOnCard.addTap(to, tap)
            FlatOnCard.endOnCard(to)
        }
        OnCard.CloseField -> {
            FlatOnCard.startOnCard(to)
            FlatOnCard.addVariant(to, FlatOnCardVariant.CloseField)
            FlatOnCard.endOnCard(to)
        }
        is OnCard.Typed -> {
            val text = text(from.text.text)
            FlatOnCard.startOnCard(to)
            FlatOnCard.addVariant(to, FlatOnCardVariant.Typed)
            FlatOnCard.addVersion(to, from.version.number)
            FlatOnCard.addText(to, text)
            FlatOnCard.endOnCard(to)
        }
        is OnCard.Confirm -> {
            FlatOnCard.startOnCard(to)
            FlatOnCard.addVariant(to, FlatOnCardVariant.Confirm)
            FlatOnCard.addVersion(to, from.version.number)
            FlatOnCard.endOnCard(to)
        }
    }

    fun inDevicesTap(from: TapOfDevices): Int {
        FlatInDevicesTap.startInDevicesTap(to)
        FlatInDevicesTap.addVersion(to, from.version.number)
        FlatInDevicesTap.addButton(to, from.button.ordinal)
        return FlatInDevicesTap.endInDevicesTap(to)
    }

    fun onChat(from: OnChat): Int = when (from) {
        is OnChat.Sees -> {
            val window = inChatWindow(from.window)
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.Sees)
            FlatOnChat.addWindow(to, window)
            FlatOnChat.endOnChat(to)
        }
        is OnChat.Near -> {
            val onScreen = places(from.onScreen) { text(it) }
            val beside = places(from.beside) { text(it) }
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.Near)
            FlatOnChat.addOnScreen(to, onScreen)
            FlatOnChat.addBeside(to, beside)
            FlatOnChat.endOnChat(to)
        }
        is OnChat.Folds -> {
            val line = text(from.line)
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.Folds)
            FlatOnChat.addLine(to, line)
            FlatOnChat.addOpen(to, from.open)
            FlatOnChat.endOnChat(to)
        }
        is OnChat.Shows -> {
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.Shows)
            FlatOnChat.addLevel(to, from.level.ordinal)
            FlatOnChat.endOnChat(to)
        }
        is OnChat.LookFor -> {
            val goal = inChatGoal(from.goal)
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.LookFor)
            FlatOnChat.addGoal(to, goal)
            from.sent?.let { present { FlatOnChat.addSent(to, it) } }
            FlatOnChat.endOnChat(to)
        }
        OnChat.ToEnd -> {
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.ToEnd)
            FlatOnChat.endOnChat(to)
        }
        is OnChat.TakesBack -> {
            val key = text(from.key)
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.TakesBack)
            FlatOnChat.addKey(to, key)
            FlatOnChat.endOnChat(to)
        }
    }

    fun inChatWindow(from: WindowOfChat): Int {
        val first = text(from.first)
        val last = text(from.last)
        FlatInChatWindow.startInChatWindow(to)
        FlatInChatWindow.addFirst(to, first)
        FlatInChatWindow.addOffset(to, from.offset)
        FlatInChatWindow.addLast(to, last)
        FlatInChatWindow.addIsAtEnd(to, from.isAtEnd)
        FlatInChatWindow.addByHand(to, from.byHand)
        return FlatInChatWindow.endInChatWindow(to)
    }

    fun onCommands(from: OnCommands): Int = when (from) {
        is OnCommands.Field -> {
            val text = text(from.text)
            FlatOnCommands.startOnCommands(to)
            FlatOnCommands.addVariant(to, FlatOnCommandsVariant.Field)
            FlatOnCommands.addText(to, text)
            FlatOnCommands.addHasMore(to, from.hasMore)
            FlatOnCommands.endOnCommands(to)
        }
        is OnCommands.Pick -> {
            val command = inCommandsCommandKey(from.command)
            FlatOnCommands.startOnCommands(to)
            FlatOnCommands.addVariant(to, FlatOnCommandsVariant.Pick)
            FlatOnCommands.addCommand(to, command)
            FlatOnCommands.endOnCommands(to)
        }
        OnCommands.Drop -> {
            FlatOnCommands.startOnCommands(to)
            FlatOnCommands.addVariant(to, FlatOnCommandsVariant.Drop)
            FlatOnCommands.endOnCommands(to)
        }
        is OnCommands.Set -> {
            val key = text(from.key)
            val given = inCommandsGiven(from.given)
            FlatOnCommands.startOnCommands(to)
            FlatOnCommands.addVariant(to, FlatOnCommandsVariant.Set)
            FlatOnCommands.addKey(to, key)
            FlatOnCommands.addGiven(to, given)
            FlatOnCommands.endOnCommands(to)
        }
        is OnCommands.Press -> {
            FlatOnCommands.startOnCommands(to)
            FlatOnCommands.addVariant(to, FlatOnCommandsVariant.Press)
            FlatOnCommands.addSeen(to, from.seen.number)
            FlatOnCommands.addHeld(to, from.held)
            FlatOnCommands.endOnCommands(to)
        }
        OnCommands.Dismiss -> {
            FlatOnCommands.startOnCommands(to)
            FlatOnCommands.addVariant(to, FlatOnCommandsVariant.Dismiss)
            FlatOnCommands.endOnCommands(to)
        }
    }

    fun inCommandsGiven(from: GivenOfCommands): Int = when (from) {
        is GivenOfCommands.Text -> {
            val text = text(from.text)
            FlatInCommandsGiven.startInCommandsGiven(to)
            FlatInCommandsGiven.addVariant(to, FlatInCommandsGivenVariant.Text)
            FlatInCommandsGiven.addText(to, text)
            FlatInCommandsGiven.endInCommandsGiven(to)
        }
        is GivenOfCommands.Choice -> {
            val value = text(from.value)
            FlatInCommandsGiven.startInCommandsGiven(to)
            FlatInCommandsGiven.addVariant(to, FlatInCommandsGivenVariant.Choice)
            FlatInCommandsGiven.addValue(to, value)
            FlatInCommandsGiven.endInCommandsGiven(to)
        }
        is GivenOfCommands.Switch -> {
            FlatInCommandsGiven.startInCommandsGiven(to)
            FlatInCommandsGiven.addVariant(to, FlatInCommandsGivenVariant.Switch)
            FlatInCommandsGiven.addIsOn(to, from.isOn)
            FlatInCommandsGiven.endInCommandsGiven(to)
        }
    }

    fun onStep(from: OnStep): Int = when (from) {
        OnStep.Next -> {
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Next)
            FlatOnStep.endOnStep(to)
        }
        OnStep.Before -> {
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Before)
            FlatOnStep.endOnStep(to)
        }
        OnStep.Again -> {
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Again)
            FlatOnStep.endOnStep(to)
        }
        is OnStep.Lines -> {
            val itsFrom = rowsFrom(from.from)
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Lines)
            FlatOnStep.addText(to, from.text)
            FlatOnStep.addFrom(to, itsFrom)
            FlatOnStep.endOnStep(to)
        }
        is OnStep.Follows -> {
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Follows)
            FlatOnStep.addOn(to, from.on)
            FlatOnStep.endOnStep(to)
        }
        is OnStep.Copy -> {
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Copy)
            FlatOnStep.addNumber(to, from.number)
            FlatOnStep.endOnStep(to)
        }
        is OnStep.Share -> {
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Share)
            FlatOnStep.addNumber(to, from.number)
            FlatOnStep.endOnStep(to)
        }
    }

    fun onSearch(from: OnSearch): Int = when (from) {
        is OnSearch.Types -> {
            val text = text(from.text)
            FlatOnSearch.startOnSearch(to)
            FlatOnSearch.addVariant(to, FlatOnSearchVariant.Types)
            FlatOnSearch.addText(to, text)
            FlatOnSearch.endOnSearch(to)
        }
        OnSearch.More -> {
            FlatOnSearch.startOnSearch(to)
            FlatOnSearch.addVariant(to, FlatOnSearchVariant.More)
            FlatOnSearch.endOnSearch(to)
        }
        OnSearch.Again -> {
            FlatOnSearch.startOnSearch(to)
            FlatOnSearch.addVariant(to, FlatOnSearchVariant.Again)
            FlatOnSearch.endOnSearch(to)
        }
        is OnSearch.GoTo -> {
            val text = text(from.text)
            FlatOnSearch.startOnSearch(to)
            FlatOnSearch.addVariant(to, FlatOnSearchVariant.GoTo)
            FlatOnSearch.addText(to, text)
            FlatOnSearch.endOnSearch(to)
        }
    }

    fun onPermissions(from: OnPermissions): Int = when (from) {
        is OnPermissions.Look -> {
            val form = permissionsForm(from.form)
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.Look)
            FlatOnPermissions.addForm(to, form)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.Press -> {
            val row = text(from.row.text)
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.Press)
            FlatOnPermissions.addRow(to, row)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.PressConfirm -> {
            val row = text(from.row.text)
            val computer = text(from.computer.text)
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.PressConfirm)
            FlatOnPermissions.addRow(to, row)
            FlatOnPermissions.addComputer(to, computer)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.PressConfirmAll -> {
            val holder = inPermissionsHolderKey(from.holder)
            val computer = text(from.computer.text)
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.PressConfirmAll)
            FlatOnPermissions.addHolder(to, holder)
            FlatOnPermissions.addComputer(to, computer)
            FlatOnPermissions.endOnPermissions(to)
        }
        OnPermissions.Again -> {
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.Again)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.Confirm -> {
            val confirmComputer = from.computer?.let { text(it.text) } ?: 0
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.Confirm)
            FlatOnPermissions.addQuestion(to, from.question.number)
            FlatOnPermissions.addConfirmComputer(to, confirmComputer)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.Sign -> {
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.Sign)
            FlatOnPermissions.addQuestion(to, from.question.number)
            FlatOnPermissions.endOnPermissions(to)
        }
        OnPermissions.Dismiss -> {
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.Dismiss)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.PutAway -> {
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.PutAway)
            FlatOnPermissions.addSaid(to, from.said)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.DismissWentBack -> {
            val computer = text(from.computer.text)
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.DismissWentBack)
            FlatOnPermissions.addComputer(to, computer)
            FlatOnPermissions.addNumber(to, from.number)
            FlatOnPermissions.endOnPermissions(to)
        }
    }

    fun onDetails(from: OnDetails): Int = when (from) {
        OnDetails.ReadAnew -> {
            FlatOnDetails.startOnDetails(to)
            FlatOnDetails.addVariant(to, FlatOnDetailsVariant.ReadAnew)
            FlatOnDetails.endOnDetails(to)
        }
        is OnDetails.Older -> {
            FlatOnDetails.startOnDetails(to)
            FlatOnDetails.addVariant(to, FlatOnDetailsVariant.Older)
            FlatOnDetails.addTab(to, from.tab.ordinal)
            FlatOnDetails.endOnDetails(to)
        }
        is OnDetails.Choose -> {
            val kind = from.kind?.let { inDetailsWorkKind(it) } ?: 0
            FlatOnDetails.startOnDetails(to)
            FlatOnDetails.addVariant(to, FlatOnDetailsVariant.Choose)
            FlatOnDetails.addKind(to, kind)
            FlatOnDetails.endOnDetails(to)
        }
        is OnDetails.Card -> {
            val work = from.work?.let { inDetailsWorkKey(it) } ?: 0
            FlatOnDetails.startOnDetails(to)
            FlatOnDetails.addVariant(to, FlatOnDetailsVariant.Card)
            FlatOnDetails.addWork(to, work)
            FlatOnDetails.endOnDetails(to)
        }
        is OnDetails.Work -> {
            val id = text(from.id)
            FlatOnDetails.startOnDetails(to)
            FlatOnDetails.addVariant(to, FlatOnDetailsVariant.Work)
            FlatOnDetails.addId(to, id)
            FlatOnDetails.endOnDetails(to)
        }
    }

    fun onRoom(from: OnRoom): Int = when (from) {
        is OnRoom.Older -> {
            FlatOnRoom.startOnRoom(to)
            FlatOnRoom.addVariant(to, FlatOnRoomVariant.Older)
            FlatOnRoom.addGap(to, from.gap)
            FlatOnRoom.endOnRoom(to)
        }
        is OnRoom.GoTo -> {
            FlatOnRoom.startOnRoom(to)
            FlatOnRoom.addVariant(to, FlatOnRoomVariant.GoTo)
            FlatOnRoom.addPost(to, from.post)
            FlatOnRoom.endOnRoom(to)
        }
        OnRoom.Moved -> {
            FlatOnRoom.startOnRoom(to)
            FlatOnRoom.addVariant(to, FlatOnRoomVariant.Moved)
            FlatOnRoom.endOnRoom(to)
        }
        is OnRoom.Read -> {
            FlatOnRoom.startOnRoom(to)
            FlatOnRoom.addVariant(to, FlatOnRoomVariant.Read)
            FlatOnRoom.addSeq(to, from.seq)
            FlatOnRoom.endOnRoom(to)
        }
        is OnRoom.Near -> {
            val onScreen = places(from.onScreen) { inRoomsRowKey(it) }
            val beside = places(from.beside) { inRoomsRowKey(it) }
            FlatOnRoom.startOnRoom(to)
            FlatOnRoom.addVariant(to, FlatOnRoomVariant.Near)
            FlatOnRoom.addOnScreen(to, onScreen)
            FlatOnRoom.addBeside(to, beside)
            FlatOnRoom.endOnRoom(to)
        }
    }

    fun inChangesTap(from: TapOfChanges): Int = when (from) {
        is TapOfChanges.Answer -> {
            val answerQuestion = inChangesAnswerQuestion(from.answerQuestion)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Answer)
            FlatInChangesTap.addAnswerQuestion(to, answerQuestion)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Clarify -> {
            val clarify = inChangesClarify(from.clarify)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Clarify)
            FlatInChangesTap.addClarify(to, clarify)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.KeepForLater -> {
            val keepForLater = inChangesKeepForLater(from.keepForLater)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.KeepForLater)
            FlatInChangesTap.addKeepForLater(to, keepForLater)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Dismiss -> {
            val dismiss = inChangesDismiss(from.dismiss)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Dismiss)
            FlatInChangesTap.addDismiss(to, dismiss)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Approve -> {
            val approve = inChangesApprove(from.approve)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Approve)
            FlatInChangesTap.addApprove(to, approve)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Stop -> {
            val stop = inChangesStop(from.stop)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Stop)
            FlatInChangesTap.addStop(to, stop)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.SetDnd -> {
            val setDnd = inChangesSetDnd(from.setDnd)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.SetDnd)
            FlatInChangesTap.addSetDnd(to, setDnd)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.ClearDnd -> {
            val clearDnd = inChangesClearDnd(from.clearDnd)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.ClearDnd)
            FlatInChangesTap.addClearDnd(to, clearDnd)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.CreateRoom -> {
            val createRoom = inChangesCreateRoom(from.createRoom)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.CreateRoom)
            FlatInChangesTap.addCreateRoom(to, createRoom)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Invite -> {
            val invite = inChangesInvite(from.invite)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Invite)
            FlatInChangesTap.addInvite(to, invite)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Remove -> {
            val remove = inChangesRemove(from.remove)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Remove)
            FlatInChangesTap.addRemove(to, remove)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Leave -> {
            val leave = inChangesLeave(from.leave)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Leave)
            FlatInChangesTap.addLeave(to, leave)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.EndRoom -> {
            val endRoom = inChangesEndRoom(from.endRoom)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.EndRoom)
            FlatInChangesTap.addEndRoom(to, endRoom)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.AgreeToPost -> {
            val agreeToPost = inChangesAgreeToPost(from.agreeToPost)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.AgreeToPost)
            FlatInChangesTap.addAgreeToPost(to, agreeToPost)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.RunCommand -> {
            val runCommand = inChangesRunCommand(from.runCommand)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.RunCommand)
            FlatInChangesTap.addRunCommand(to, runCommand)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Unmute -> {
            val unmute = inChangesUnmute(from.unmute)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Unmute)
            FlatInChangesTap.addUnmute(to, unmute)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Revoke -> {
            val revoke = inChangesRevoke(from.revoke)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Revoke)
            FlatInChangesTap.addRevoke(to, revoke)
            FlatInChangesTap.endInChangesTap(to)
        }
    }

    fun inChangesAnswerQuestion(from: AnswerQuestionOfChanges): Int {
        val question = text(from.question)
        val answer = inChangesAnswers(from.answer)
        val photos = places(from.photos) { inChangesPhoto(it) }
        val notes = from.notes?.let { text(it.text) } ?: 0
        FlatInChangesAnswerQuestion.startInChangesAnswerQuestion(to)
        FlatInChangesAnswerQuestion.addQuestion(to, question)
        FlatInChangesAnswerQuestion.addRevision(to, from.revision)
        FlatInChangesAnswerQuestion.addAnswer(to, answer)
        FlatInChangesAnswerQuestion.addPhotos(to, photos)
        FlatInChangesAnswerQuestion.addNotes(to, notes)
        return FlatInChangesAnswerQuestion.endInChangesAnswerQuestion(to)
    }

    fun inChangesAnswers(from: AnswersOfChanges): Int = when (from) {
        is AnswersOfChanges.One -> {
            val words = text(from.words.text)
            FlatInChangesAnswers.startInChangesAnswers(to)
            FlatInChangesAnswers.addVariant(to, FlatInChangesAnswersVariant.One)
            FlatInChangesAnswers.addWords(to, words)
            FlatInChangesAnswers.endInChangesAnswers(to)
        }
        is AnswersOfChanges.Proposal -> {
            val reply = from.reply?.let { text(it.text) } ?: 0
            FlatInChangesAnswers.startInChangesAnswers(to)
            FlatInChangesAnswers.addVariant(to, FlatInChangesAnswersVariant.Proposal)
            FlatInChangesAnswers.addYes(to, from.yes)
            FlatInChangesAnswers.addReply(to, reply)
            FlatInChangesAnswers.endInChangesAnswers(to)
        }
        is AnswersOfChanges.Form -> {
            val answers = places(from.answers) { pairOfTextAndInChangesFormAnswer(it) }
            FlatInChangesAnswers.startInChangesAnswers(to)
            FlatInChangesAnswers.addVariant(to, FlatInChangesAnswersVariant.Form)
            FlatInChangesAnswers.addRound(to, from.round)
            FlatInChangesAnswers.addAnswers(to, answers)
            FlatInChangesAnswers.endInChangesAnswers(to)
        }
    }

    fun inChangesFormAnswer(from: FormAnswerOfChanges): Int = when (from) {
        is FormAnswerOfChanges.One -> {
            val choice = inChangesChoice(from.choice)
            FlatInChangesFormAnswer.startInChangesFormAnswer(to)
            FlatInChangesFormAnswer.addVariant(to, FlatInChangesFormAnswerVariant.One)
            FlatInChangesFormAnswer.addChoice(to, choice)
            FlatInChangesFormAnswer.endInChangesFormAnswer(to)
        }
        is FormAnswerOfChanges.Several -> {
            val choices = places(from.choices) { inChangesChoice(it) }
            FlatInChangesFormAnswer.startInChangesFormAnswer(to)
            FlatInChangesFormAnswer.addVariant(to, FlatInChangesFormAnswerVariant.Several)
            FlatInChangesFormAnswer.addChoices(to, choices)
            FlatInChangesFormAnswer.endInChangesFormAnswer(to)
        }
        is FormAnswerOfChanges.Text -> {
            val words = text(from.words.text)
            FlatInChangesFormAnswer.startInChangesFormAnswer(to)
            FlatInChangesFormAnswer.addVariant(to, FlatInChangesFormAnswerVariant.Text)
            FlatInChangesFormAnswer.addWords(to, words)
            FlatInChangesFormAnswer.endInChangesFormAnswer(to)
        }
        is FormAnswerOfChanges.Number -> {
            FlatInChangesFormAnswer.startInChangesFormAnswer(to)
            FlatInChangesFormAnswer.addVariant(to, FlatInChangesFormAnswerVariant.Number)
            FlatInChangesFormAnswer.addNumber(to, from.number)
            FlatInChangesFormAnswer.endInChangesFormAnswer(to)
        }
    }

    fun inChangesChoice(from: ChoiceOfChanges): Int = when (from) {
        is ChoiceOfChanges.Option -> {
            val text = text(from.text)
            FlatInChangesChoice.startInChangesChoice(to)
            FlatInChangesChoice.addVariant(to, FlatInChangesChoiceVariant.Option)
            FlatInChangesChoice.addText(to, text)
            FlatInChangesChoice.endInChangesChoice(to)
        }
        is ChoiceOfChanges.Own -> {
            val words = text(from.words.text)
            FlatInChangesChoice.startInChangesChoice(to)
            FlatInChangesChoice.addVariant(to, FlatInChangesChoiceVariant.Own)
            FlatInChangesChoice.addWords(to, words)
            FlatInChangesChoice.endInChangesChoice(to)
        }
    }

    fun inChangesPhoto(from: PhotoOfChanges): Int {
        val file = text(from.file)
        val name = text(from.name)
        FlatInChangesPhoto.startInChangesPhoto(to)
        FlatInChangesPhoto.addFile(to, file)
        FlatInChangesPhoto.addName(to, name)
        return FlatInChangesPhoto.endInChangesPhoto(to)
    }

    fun inChangesClarify(from: ClarifyOfChanges): Int {
        val question = text(from.question)
        val text = text(from.text.text)
        val photos = places(from.photos) { inChangesPhoto(it) }
        FlatInChangesClarify.startInChangesClarify(to)
        FlatInChangesClarify.addQuestion(to, question)
        FlatInChangesClarify.addText(to, text)
        FlatInChangesClarify.addPhotos(to, photos)
        return FlatInChangesClarify.endInChangesClarify(to)
    }

    fun inChangesKeepForLater(from: KeepForLaterOfChanges): Int {
        val question = text(from.question)
        val keep = inChangesKeep(from.keep)
        FlatInChangesKeepForLater.startInChangesKeepForLater(to)
        FlatInChangesKeepForLater.addQuestion(to, question)
        FlatInChangesKeepForLater.addKeep(to, keep)
        return FlatInChangesKeepForLater.endInChangesKeepForLater(to)
    }

    fun inChangesKeep(from: KeepOfChanges): Int = when (from) {
        is KeepOfChanges.Yes -> {
            val words = from.words?.let { text(it.text) } ?: 0
            FlatInChangesKeep.startInChangesKeep(to)
            FlatInChangesKeep.addVariant(to, FlatInChangesKeepVariant.Yes)
            FlatInChangesKeep.addWords(to, words)
            FlatInChangesKeep.endInChangesKeep(to)
        }
        KeepOfChanges.No -> {
            FlatInChangesKeep.startInChangesKeep(to)
            FlatInChangesKeep.addVariant(to, FlatInChangesKeepVariant.No)
            FlatInChangesKeep.endInChangesKeep(to)
        }
    }

    fun inChangesDismiss(from: DismissOfChanges): Int {
        val question = text(from.question)
        val words = from.words?.let { text(it.text) } ?: 0
        FlatInChangesDismiss.startInChangesDismiss(to)
        FlatInChangesDismiss.addQuestion(to, question)
        FlatInChangesDismiss.addRevision(to, from.revision)
        FlatInChangesDismiss.addWords(to, words)
        return FlatInChangesDismiss.endInChangesDismiss(to)
    }

    fun inChangesApprove(from: ApproveOfChanges): Int {
        val params = text(from.params.text)
        FlatInChangesApprove.startInChangesApprove(to)
        FlatInChangesApprove.addParams(to, params)
        return FlatInChangesApprove.endInChangesApprove(to)
    }

    fun inChangesStop(from: StopOfChanges): Int {
        val harness = text(from.harness)
        val session = text(from.session)
        val run = text(from.run)
        FlatInChangesStop.startInChangesStop(to)
        FlatInChangesStop.addHarness(to, harness)
        FlatInChangesStop.addSession(to, session)
        FlatInChangesStop.addRun(to, run)
        return FlatInChangesStop.endInChangesStop(to)
    }

    fun inChangesSetDnd(from: SetDndOfChanges): Int {
        val whom = inChangesWhom(from.whom)
        FlatInChangesSetDnd.startInChangesSetDnd(to)
        FlatInChangesSetDnd.addWhom(to, whom)
        from.until?.let { present { FlatInChangesSetDnd.addUntil(to, it) } }
        return FlatInChangesSetDnd.endInChangesSetDnd(to)
    }

    fun inChangesWhom(from: WhomOfChanges): Int = when (from) {
        WhomOfChanges.All -> {
            FlatInChangesWhom.startInChangesWhom(to)
            FlatInChangesWhom.addVariant(to, FlatInChangesWhomVariant.All)
            FlatInChangesWhom.endInChangesWhom(to)
        }
        is WhomOfChanges.Fonso -> {
            val fonso = text(from.fonso)
            FlatInChangesWhom.startInChangesWhom(to)
            FlatInChangesWhom.addVariant(to, FlatInChangesWhomVariant.Fonso)
            FlatInChangesWhom.addFonso(to, fonso)
            FlatInChangesWhom.endInChangesWhom(to)
        }
        is WhomOfChanges.Asleep -> {
            val text = text(from.text)
            FlatInChangesWhom.startInChangesWhom(to)
            FlatInChangesWhom.addVariant(to, FlatInChangesWhomVariant.Asleep)
            FlatInChangesWhom.addText(to, text)
            FlatInChangesWhom.endInChangesWhom(to)
        }
    }

    fun inChangesClearDnd(from: ClearDndOfChanges): Int {
        val whom = inChangesWhom(from.whom)
        FlatInChangesClearDnd.startInChangesClearDnd(to)
        FlatInChangesClearDnd.addWhom(to, whom)
        return FlatInChangesClearDnd.endInChangesClearDnd(to)
    }

    fun inChangesCreateRoom(from: CreateRoomOfChanges): Int {
        val title = text(from.title.text)
        val members = places(from.members) { inChangesMember(it) }
        FlatInChangesCreateRoom.startInChangesCreateRoom(to)
        FlatInChangesCreateRoom.addTitle(to, title)
        FlatInChangesCreateRoom.addMembers(to, members)
        FlatInChangesCreateRoom.addOpen(to, from.open)
        return FlatInChangesCreateRoom.endInChangesCreateRoom(to)
    }

    fun inChangesMember(from: MemberOfChanges): Int = when (from) {
        is MemberOfChanges.Id -> {
            val text = text(from.text)
            FlatInChangesMember.startInChangesMember(to)
            FlatInChangesMember.addVariant(to, FlatInChangesMemberVariant.Id)
            FlatInChangesMember.addText(to, text)
            FlatInChangesMember.endInChangesMember(to)
        }
        is MemberOfChanges.Name -> {
            val text = text(from.text)
            FlatInChangesMember.startInChangesMember(to)
            FlatInChangesMember.addVariant(to, FlatInChangesMemberVariant.Name)
            FlatInChangesMember.addText(to, text)
            FlatInChangesMember.endInChangesMember(to)
        }
    }

    fun inChangesInvite(from: InviteOfChanges): Int {
        val room = text(from.room)
        val member = inChangesMember(from.member)
        FlatInChangesInvite.startInChangesInvite(to)
        FlatInChangesInvite.addRoom(to, room)
        FlatInChangesInvite.addMember(to, member)
        return FlatInChangesInvite.endInChangesInvite(to)
    }

    fun inChangesRemove(from: RemoveOfChanges): Int {
        val room = text(from.room)
        val member = inChangesMember(from.member)
        FlatInChangesRemove.startInChangesRemove(to)
        FlatInChangesRemove.addRoom(to, room)
        FlatInChangesRemove.addMember(to, member)
        return FlatInChangesRemove.endInChangesRemove(to)
    }

    fun inChangesLeave(from: LeaveOfChanges): Int {
        val room = text(from.room)
        FlatInChangesLeave.startInChangesLeave(to)
        FlatInChangesLeave.addRoom(to, room)
        return FlatInChangesLeave.endInChangesLeave(to)
    }

    fun inChangesEndRoom(from: EndRoomOfChanges): Int {
        val room = text(from.room)
        FlatInChangesEndRoom.startInChangesEndRoom(to)
        FlatInChangesEndRoom.addRoom(to, room)
        return FlatInChangesEndRoom.endInChangesEndRoom(to)
    }

    fun inChangesAgreeToPost(from: AgreeToPostOfChanges): Int {
        val room = text(from.room)
        FlatInChangesAgreeToPost.startInChangesAgreeToPost(to)
        FlatInChangesAgreeToPost.addRoom(to, room)
        FlatInChangesAgreeToPost.addPost(to, from.post)
        return FlatInChangesAgreeToPost.endInChangesAgreeToPost(to)
    }

    fun inChangesRunCommand(from: RunCommandOfChanges): Int {
        val module = text(from.module)
        val command = text(from.command)
        val subject = text(from.subject.text)
        val args = text(from.args.text)
        val preview = text(from.preview)
        FlatInChangesRunCommand.startInChangesRunCommand(to)
        FlatInChangesRunCommand.addModule(to, module)
        FlatInChangesRunCommand.addCommand(to, command)
        FlatInChangesRunCommand.addSubject(to, subject)
        FlatInChangesRunCommand.addArgs(to, args)
        FlatInChangesRunCommand.addPreview(to, preview)
        return FlatInChangesRunCommand.endInChangesRunCommand(to)
    }

    fun inChangesUnmute(from: UnmuteOfChanges): Int {
        FlatInChangesUnmute.startInChangesUnmute(to)
        FlatInChangesUnmute.addMute(to, from.mute)
        return FlatInChangesUnmute.endInChangesUnmute(to)
    }

    fun inChangesRevoke(from: RevokeOfChanges): Int {
        val params = text(from.params.text)
        FlatInChangesRevoke.startInChangesRevoke(to)
        FlatInChangesRevoke.addParams(to, params)
        return FlatInChangesRevoke.endInChangesRevoke(to)
    }

    fun onAccount(from: OnAccount): Int = when (from) {
        OnAccount.AlertTapped -> {
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.AlertTapped)
            FlatOnAccount.endOnAccount(to)
        }
        OnAccount.LookAgain -> {
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.LookAgain)
            FlatOnAccount.endOnAccount(to)
        }
        OnAccount.SetUp -> {
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.SetUp)
            FlatOnAccount.endOnAccount(to)
        }
        OnAccount.LeaveSetUp -> {
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.LeaveSetUp)
            FlatOnAccount.endOnAccount(to)
        }
        is OnAccount.CancelDeletion -> {
            val deletion = inDevicesCardId(from.deletion)
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.CancelDeletion)
            FlatOnAccount.addDeletion(to, deletion)
            FlatOnAccount.endOnAccount(to)
        }
        is OnAccount.Delete -> {
            val what = onDeleting(from.what)
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.Delete)
            FlatOnAccount.addWhat(to, what)
            FlatOnAccount.endOnAccount(to)
        }
    }

    fun onDeleting(from: OnDeleting): Int = when (from) {
        OnDeleting.Open -> {
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.Open)
            FlatOnDeleting.endOnDeleting(to)
        }
        OnDeleting.Continue -> {
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.Continue)
            FlatOnDeleting.endOnDeleting(to)
        }
        is OnDeleting.SignIn -> {
            val way = inJoinSignInWith(from.way)
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.SignIn)
            FlatOnDeleting.addWay(to, way)
            FlatOnDeleting.endOnDeleting(to)
        }
        is OnDeleting.EnterCode -> {
            val code = text(from.code.text)
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.EnterCode)
            FlatOnDeleting.addCode(to, code)
            FlatOnDeleting.endOnDeleting(to)
        }
        OnDeleting.SendAgain -> {
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.SendAgain)
            FlatOnDeleting.endOnDeleting(to)
        }
        is OnDeleting.Held -> {
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.Held)
            FlatOnDeleting.addHold(to, from.hold.number)
            FlatOnDeleting.endOnDeleting(to)
        }
        OnDeleting.LookAgain -> {
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.LookAgain)
            FlatOnDeleting.endOnDeleting(to)
        }
        OnDeleting.Back -> {
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.Back)
            FlatOnDeleting.endOnDeleting(to)
        }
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

    fun post(from: Post): Int {
        val room = text(from.room.text)
        val text = text(from.text)
        FlatPost.startPost(to)
        FlatPost.addRoom(to, room)
        FlatPost.addText(to, text)
        FlatPost.addEdition(to, from.edition)
        FlatPost.addUrgent(to, from.urgent)
        from.answers?.let { present { FlatPost.addAnswers(to, it) } }
        return FlatPost.endPost(to)
    }

    fun toFonso(from: ToFonso): Int {
        val fonso = text(from.fonso.text)
        val text = text(from.text)
        val files = places(from.files) { text(it.text) }
        FlatToFonso.startToFonso(to)
        FlatToFonso.addFonso(to, fonso)
        FlatToFonso.addText(to, text)
        FlatToFonso.addEdition(to, from.edition)
        FlatToFonso.addFiles(to, files)
        return FlatToFonso.endToFonso(to)
    }

    fun dockCommand(from: DockCommand): Int = when (from) {
        is DockCommand.Touched -> {
            FlatDockCommand.startDockCommand(to)
            FlatDockCommand.addVariant(to, FlatDockCommandVariant.Touched)
            FlatDockCommand.addOn(to, from.on)
            FlatDockCommand.endDockCommand(to)
        }
        is DockCommand.Passes -> {
            val fonso = text(from.fonso.text)
            FlatDockCommand.startDockCommand(to)
            FlatDockCommand.addVariant(to, FlatDockCommandVariant.Passes)
            FlatDockCommand.addFonso(to, fonso)
            FlatDockCommand.endDockCommand(to)
        }
        is DockCommand.Chosen -> {
            val fonso = text(from.fonso.text)
            FlatDockCommand.startDockCommand(to)
            FlatDockCommand.addVariant(to, FlatDockCommandVariant.Chosen)
            FlatDockCommand.addFonso(to, fonso)
            FlatDockCommand.endDockCommand(to)
        }
        is DockCommand.Filter -> {
            val value = filterValue(from.value)
            FlatDockCommand.startDockCommand(to)
            FlatDockCommand.addVariant(to, FlatDockCommandVariant.Filter)
            FlatDockCommand.addValue(to, value)
            FlatDockCommand.addIsChosen(to, from.isChosen)
            FlatDockCommand.endDockCommand(to)
        }
        DockCommand.ClearFilter -> {
            FlatDockCommand.startDockCommand(to)
            FlatDockCommand.addVariant(to, FlatDockCommandVariant.ClearFilter)
            FlatDockCommand.endDockCommand(to)
        }
    }

    fun onRecord(from: OnRecord): Int = when (from) {
        is OnRecord.Piece -> {
            FlatOnRecord.startOnRecord(to)
            FlatOnRecord.addVariant(to, FlatOnRecordVariant.Piece)
            FlatOnRecord.addNumber(to, from.number)
            FlatOnRecord.endOnRecord(to)
        }
        OnRecord.Share -> {
            FlatOnRecord.startOnRecord(to)
            FlatOnRecord.addVariant(to, FlatOnRecordVariant.Share)
            FlatOnRecord.endOnRecord(to)
        }
    }

    fun fileField(from: FileField): Int = when (from) {
        is FileField.Draft -> {
            val field = field(from.field)
            FlatFileField.startFileField(to)
            FlatFileField.addVariant(to, FlatFileFieldVariant.Draft)
            FlatFileField.addField(to, field)
            FlatFileField.endFileField(to)
        }
        is FileField.Question -> {
            val question = text(from.question.text)
            FlatFileField.startFileField(to)
            FlatFileField.addVariant(to, FlatFileFieldVariant.Question)
            FlatFileField.addQuestion(to, question)
            FlatFileField.addOf(to, from.of.ordinal)
            FlatFileField.endFileField(to)
        }
    }

    fun toShare(from: ToShare): Int {
        val note = text(from.note)
        val given = shared(from.given)
        val itsTo = places(from.to) { shareTo(it) }
        FlatToShare.startToShare(to)
        FlatToShare.addStaged(to, from.staged)
        FlatToShare.addNote(to, note)
        FlatToShare.addGiven(to, given)
        FlatToShare.addTo(to, itsTo)
        return FlatToShare.endToShare(to)
    }

    fun shared(from: Shared): Int {
        val title = from.title?.let { text(it) } ?: 0
        val texts = places(from.texts) { text(it) }
        val files = places(from.files) { text(it.text) }
        FlatShared.startShared(to)
        FlatShared.addTitle(to, title)
        FlatShared.addTexts(to, texts)
        FlatShared.addFiles(to, files)
        return FlatShared.endShared(to)
    }

    fun onVoice(from: OnVoice): Int = when (from) {
        is OnVoice.Begin -> {
            val recording = text(from.recording.text)
            val field = writingField(from.field)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.Begin)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.addField(to, field)
            from.cursor?.let { present { FlatOnVoice.addCursor(to, it) } }
            FlatOnVoice.endOnVoice(to)
        }
        is OnVoice.LetGo -> {
            val recording = text(from.recording.text)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.LetGo)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.endOnVoice(to)
        }
        is OnVoice.CutOff -> {
            val recording = text(from.recording.text)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.CutOff)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.endOnVoice(to)
        }
        is OnVoice.NoMicrophone -> {
            val recording = text(from.recording.text)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.NoMicrophone)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.endOnVoice(to)
        }
        is OnVoice.IsOff -> {
            val recording = text(from.recording.text)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.IsOff)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.endOnVoice(to)
        }
        is OnVoice.Discard -> {
            val recording = text(from.recording.text)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.Discard)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.endOnVoice(to)
        }
        is OnVoice.Use -> {
            val recording = text(from.recording.text)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.Use)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.endOnVoice(to)
        }
    }

    fun onCall(from: OnCall): Int = when (from) {
        is OnCall.Begin -> {
            val fonso = text(from.fonso.text)
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.Begin)
            FlatOnCall.addFonso(to, fonso)
            FlatOnCall.endOnCall(to)
        }
        OnCall.HangUp -> {
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.HangUp)
            FlatOnCall.endOnCall(to)
        }
        is OnCall.Mute -> {
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.Mute)
            FlatOnCall.addOn(to, from.on)
            FlatOnCall.endOnCall(to)
        }
        OnCall.Resume -> {
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.Resume)
            FlatOnCall.endOnCall(to)
        }
        is OnCall.Camera -> {
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.Camera)
            FlatOnCall.addOn(to, from.on)
            FlatOnCall.endOnCall(to)
        }
        OnCall.TurnCamera -> {
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.TurnCamera)
            FlatOnCall.endOnCall(to)
        }
        OnCall.Close -> {
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.Close)
            FlatOnCall.endOnCall(to)
        }
    }

    fun onJoining(from: OnJoining): Int = when (from) {
        is OnJoining.SignIn -> {
            val way = inJoinSignInWith(from.way)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.SignIn)
            FlatOnJoining.addWay(to, way)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.SecondAccount -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.SecondAccount)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.EnterCode -> {
            val code = text(from.code.text)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.EnterCode)
            FlatOnJoining.addCode(to, code)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.SendAgain -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.SendAgain)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.TryAgain -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.TryAgain)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.StopWaiting -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.StopWaiting)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.Scanned -> {
            val text = text(from.text.text)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Scanned)
            FlatOnJoining.addText(to, text)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.PairItToo -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.PairItToo)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.Accepted -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Accepted)
            FlatOnJoining.addYes(to, from.yes)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.Confirm -> {
            val computer = text(from.computer.text)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Confirm)
            FlatOnJoining.addComputer(to, computer)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.Compared -> {
            val code = text(from.code)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Compared)
            FlatOnJoining.addCode(to, code)
            FlatOnJoining.addSame(to, from.same)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.Stop -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Stop)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.LookAgain -> {
            val computer = text(from.computer.text)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.LookAgain)
            FlatOnJoining.addComputer(to, computer)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.Rename -> {
            val name = text(from.name)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Rename)
            FlatOnJoining.addName(to, name)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.AcceptOffer -> {
            val computers = places(from.computers) { text(it.text) }
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.AcceptOffer)
            FlatOnJoining.addOffer(to, from.offer.number)
            FlatOnJoining.addComputers(to, computers)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.CloseOffer -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.CloseOffer)
            FlatOnJoining.addOffer(to, from.offer.number)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.Close -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Close)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.Returned -> {
            val address = text(from.address.text)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Returned)
            FlatOnJoining.addAddress(to, address)
            FlatOnJoining.endOnJoining(to)
        }
    }

    fun onFeature(from: OnFeature): Int = when (from) {
        is OnFeature.Open -> {
            val page = inFeaturesOpen(from.page)
            FlatOnFeature.startOnFeature(to)
            FlatOnFeature.addVariant(to, FlatOnFeatureVariant.Open)
            FlatOnFeature.addPage(to, page)
            FlatOnFeature.endOnFeature(to)
        }
        is OnFeature.Waits -> {
            val waits = waitsKey(from.waits)
            FlatOnFeature.startOnFeature(to)
            FlatOnFeature.addVariant(to, FlatOnFeatureVariant.Waits)
            FlatOnFeature.addWaits(to, waits)
            FlatOnFeature.endOnFeature(to)
        }
        is OnFeature.Input -> {
            val input = inFeaturesInput(from.input)
            FlatOnFeature.startOnFeature(to)
            FlatOnFeature.addVariant(to, FlatOnFeatureVariant.Input)
            FlatOnFeature.addInputPage(to, from.page)
            FlatOnFeature.addInput(to, input)
            FlatOnFeature.endOnFeature(to)
        }
        is OnFeature.Close -> {
            FlatOnFeature.startOnFeature(to)
            FlatOnFeature.addVariant(to, FlatOnFeatureVariant.Close)
            FlatOnFeature.addClosePage(to, from.page)
            FlatOnFeature.endOnFeature(to)
        }
        is OnFeature.OnTop -> {
            FlatOnFeature.startOnFeature(to)
            FlatOnFeature.addVariant(to, FlatOnFeatureVariant.OnTop)
            from.page?.let { present { FlatOnFeature.addOnTopPage(to, it) } }
            FlatOnFeature.endOnFeature(to)
        }
    }

    fun inFeaturesInput(from: InputOfFeatures): Int = when (from) {
        is InputOfFeatures.Programs -> {
            val onPrograms = inFeaturesOnPrograms(from.onPrograms)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Programs)
            FlatInFeaturesInput.addOnPrograms(to, onPrograms)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Run -> {
            val onRun = inFeaturesOnRun(from.onRun)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Run)
            FlatInFeaturesInput.addOnRun(to, onRun)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Budgets -> {
            val onBudgets = inFeaturesOnBudgets(from.onBudgets)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Budgets)
            FlatInFeaturesInput.addOnBudgets(to, onBudgets)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.SignIns -> {
            val onSignIns = inFeaturesOnSignIns(from.onSignIns)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.SignIns)
            FlatInFeaturesInput.addOnSignIns(to, onSignIns)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Secrets -> {
            val onSecrets = inFeaturesOnSecrets(from.onSecrets)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Secrets)
            FlatInFeaturesInput.addOnSecrets(to, onSecrets)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Shells -> {
            val onShells = inFeaturesOnShells(from.onShells)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Shells)
            FlatInFeaturesInput.addOnShells(to, onShells)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Verify -> {
            val onVerify = inFeaturesOnVerify(from.onVerify)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Verify)
            FlatInFeaturesInput.addOnVerify(to, onVerify)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Folders -> {
            val onFolders = inFeaturesOnFolders(from.onFolders)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Folders)
            FlatInFeaturesInput.addOnFolders(to, onFolders)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.History -> {
            val onHistory = inFeaturesOnHistory(from.onHistory)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.History)
            FlatInFeaturesInput.addOnHistory(to, onHistory)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Profile -> {
            val onProfile = inFeaturesOnProfile(from.onProfile)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Profile)
            FlatInFeaturesInput.addOnProfile(to, onProfile)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Reach -> {
            val onReach = inFeaturesOnReach(from.onReach)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Reach)
            FlatInFeaturesInput.addOnReach(to, onReach)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Hiring -> {
            val onHiring = inFeaturesOnHiring(from.onHiring)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Hiring)
            FlatInFeaturesInput.addOnHiring(to, onHiring)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Setup -> {
            val onSetup = inFeaturesOnSetup(from.onSetup)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Setup)
            FlatInFeaturesInput.addOnSetup(to, onSetup)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Journey -> {
            val onJourney = inFeaturesOnJourney(from.onJourney)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Journey)
            FlatInFeaturesInput.addOnJourney(to, onJourney)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Automations -> {
            val onAutomations = inFeaturesOnAutomations(from.onAutomations)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Automations)
            FlatInFeaturesInput.addOnAutomations(to, onAutomations)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Project -> {
            val onProject = inFeaturesOnProject(from.onProject)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Project)
            FlatInFeaturesInput.addOnProject(to, onProject)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Makeup -> {
            val onMakeup = inFeaturesOnMakeup(from.onMakeup)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Makeup)
            FlatInFeaturesInput.addOnMakeup(to, onMakeup)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.MakeupPreview -> {
            val onMakeupPreview = inFeaturesOnMakeupPreview(from.onMakeupPreview)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.MakeupPreview)
            FlatInFeaturesInput.addOnMakeupPreview(to, onMakeupPreview)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Context -> {
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Context)
            FlatInFeaturesInput.addOnContext(to, from.onContext.ordinal)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Notices -> {
            val does = inNoticesDoes(from.does)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Notices)
            FlatInFeaturesInput.addDoes(to, does)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Quotas -> {
            val onQuotas = inFeaturesOnQuotas(from.onQuotas)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Quotas)
            FlatInFeaturesInput.addOnQuotas(to, onQuotas)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Panel -> {
            val onPanel = inPanelOnPanel(from.onPanel)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Panel)
            FlatInFeaturesInput.addOnPanel(to, onPanel)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Catalog -> {
            val onCatalog = inFeaturesOnCatalog(from.onCatalog)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Catalog)
            FlatInFeaturesInput.addOnCatalog(to, onCatalog)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Connections -> {
            val onConnections = inFeaturesOnConnections(from.onConnections)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Connections)
            FlatInFeaturesInput.addOnConnections(to, onConnections)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Recovery -> {
            val onRecovery = inFeaturesOnRecovery(from.onRecovery)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Recovery)
            FlatInFeaturesInput.addOnRecovery(to, onRecovery)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Threads -> {
            val onThread = inThreadsOnThread(from.onThread)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Threads)
            FlatInFeaturesInput.addOnThread(to, onThread)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Artifacts -> {
            val onArtifacts = inFeaturesOnArtifacts(from.onArtifacts)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Artifacts)
            FlatInFeaturesInput.addOnArtifacts(to, onArtifacts)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Members -> {
            val did = inMembersDid(from.did)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Members)
            FlatInFeaturesInput.addDid(to, did)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Worker -> {
            val onWorker = inFeaturesOnWorker(from.onWorker)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Worker)
            FlatInFeaturesInput.addOnWorker(to, onWorker)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
    }

    fun inFeaturesOnPrograms(from: OnProgramsOfFeatures): Int = when (from) {
        is OnProgramsOfFeatures.Refused -> {
            val refusedMessage = inFeaturesRefusedMessage(from.refusedMessage)
            FlatInFeaturesOnPrograms.startInFeaturesOnPrograms(to)
            FlatInFeaturesOnPrograms.addVariant(to, FlatInFeaturesOnProgramsVariant.Refused)
            FlatInFeaturesOnPrograms.addRefusedMessage(to, refusedMessage)
            FlatInFeaturesOnPrograms.endInFeaturesOnPrograms(to)
        }
        is OnProgramsOfFeatures.CardGone -> {
            val card = text(from.card.text)
            FlatInFeaturesOnPrograms.startInFeaturesOnPrograms(to)
            FlatInFeaturesOnPrograms.addVariant(to, FlatInFeaturesOnProgramsVariant.CardGone)
            FlatInFeaturesOnPrograms.addCard(to, card)
            FlatInFeaturesOnPrograms.endInFeaturesOnPrograms(to)
        }
        is OnProgramsOfFeatures.InSight -> {
            val list = places(from.list) { inProgramsShown(it) }
            FlatInFeaturesOnPrograms.startInFeaturesOnPrograms(to)
            FlatInFeaturesOnPrograms.addVariant(to, FlatInFeaturesOnProgramsVariant.InSight)
            FlatInFeaturesOnPrograms.addList(to, list)
            FlatInFeaturesOnPrograms.endInFeaturesOnPrograms(to)
        }
        OnProgramsOfFeatures.LookAgain -> {
            FlatInFeaturesOnPrograms.startInFeaturesOnPrograms(to)
            FlatInFeaturesOnPrograms.addVariant(to, FlatInFeaturesOnProgramsVariant.LookAgain)
            FlatInFeaturesOnPrograms.endInFeaturesOnPrograms(to)
        }
        is OnProgramsOfFeatures.OpenSheet -> {
            val computer = text(from.computer.text)
            val program = inProgramsProgram(from.program)
            FlatInFeaturesOnPrograms.startInFeaturesOnPrograms(to)
            FlatInFeaturesOnPrograms.addVariant(to, FlatInFeaturesOnProgramsVariant.OpenSheet)
            FlatInFeaturesOnPrograms.addComputer(to, computer)
            FlatInFeaturesOnPrograms.addProgram(to, program)
            FlatInFeaturesOnPrograms.endInFeaturesOnPrograms(to)
        }
        is OnProgramsOfFeatures.Press -> {
            FlatInFeaturesOnPrograms.startInFeaturesOnPrograms(to)
            FlatInFeaturesOnPrograms.addVariant(to, FlatInFeaturesOnProgramsVariant.Press)
            FlatInFeaturesOnPrograms.addPage(to, from.page.number)
            FlatInFeaturesOnPrograms.addButton(to, from.button.ordinal)
            FlatInFeaturesOnPrograms.endInFeaturesOnPrograms(to)
        }
    }

    fun inFeaturesOnRun(from: OnRunOfFeatures): Int = when (from) {
        is OnRunOfFeatures.Finger -> {
            FlatInFeaturesOnRun.startInFeaturesOnRun(to)
            FlatInFeaturesOnRun.addVariant(to, FlatInFeaturesOnRunVariant.Finger)
            FlatInFeaturesOnRun.addOn(to, from.on)
            FlatInFeaturesOnRun.endInFeaturesOnRun(to)
        }
        is OnRunOfFeatures.TextSize -> {
            FlatInFeaturesOnRun.startInFeaturesOnRun(to)
            FlatInFeaturesOnRun.addVariant(to, FlatInFeaturesOnRunVariant.TextSize)
            FlatInFeaturesOnRun.addPercent(to, from.percent)
            FlatInFeaturesOnRun.endInFeaturesOnRun(to)
        }
    }

    fun inFeaturesOnBudgets(from: OnBudgetsOfFeatures): Int = when (from) {
        OnBudgetsOfFeatures.Read -> {
            FlatInFeaturesOnBudgets.startInFeaturesOnBudgets(to)
            FlatInFeaturesOnBudgets.addVariant(to, FlatInFeaturesOnBudgetsVariant.Read)
            FlatInFeaturesOnBudgets.endInFeaturesOnBudgets(to)
        }
        is OnBudgetsOfFeatures.Unfold -> {
            FlatInFeaturesOnBudgets.startInFeaturesOnBudgets(to)
            FlatInFeaturesOnBudgets.addVariant(to, FlatInFeaturesOnBudgetsVariant.Unfold)
            FlatInFeaturesOnBudgets.addShortList(to, from.shortList.ordinal)
            FlatInFeaturesOnBudgets.addOn(to, from.on)
            FlatInFeaturesOnBudgets.endInFeaturesOnBudgets(to)
        }
        is OnBudgetsOfFeatures.CheckFonso -> {
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            FlatInFeaturesOnBudgets.startInFeaturesOnBudgets(to)
            FlatInFeaturesOnBudgets.addVariant(to, FlatInFeaturesOnBudgetsVariant.CheckFonso)
            FlatInFeaturesOnBudgets.addFonso(to, fonso)
            FlatInFeaturesOnBudgets.endInFeaturesOnBudgets(to)
        }
        is OnBudgetsOfFeatures.CheckProject -> {
            val project = from.project?.let { text(it) } ?: 0
            FlatInFeaturesOnBudgets.startInFeaturesOnBudgets(to)
            FlatInFeaturesOnBudgets.addVariant(to, FlatInFeaturesOnBudgetsVariant.CheckProject)
            FlatInFeaturesOnBudgets.addProject(to, project)
            FlatInFeaturesOnBudgets.endInFeaturesOnBudgets(to)
        }
        is OnBudgetsOfFeatures.OpenApproval -> {
            val computer = text(from.computer.text)
            val approval = text(from.approval)
            FlatInFeaturesOnBudgets.startInFeaturesOnBudgets(to)
            FlatInFeaturesOnBudgets.addVariant(to, FlatInFeaturesOnBudgetsVariant.OpenApproval)
            FlatInFeaturesOnBudgets.addComputer(to, computer)
            FlatInFeaturesOnBudgets.addApproval(to, approval)
            FlatInFeaturesOnBudgets.endInFeaturesOnBudgets(to)
        }
        is OnBudgetsOfFeatures.OpenSignIn -> {
            val computer = text(from.computer.text)
            val id = text(from.id)
            FlatInFeaturesOnBudgets.startInFeaturesOnBudgets(to)
            FlatInFeaturesOnBudgets.addVariant(to, FlatInFeaturesOnBudgetsVariant.OpenSignIn)
            FlatInFeaturesOnBudgets.addComputer(to, computer)
            FlatInFeaturesOnBudgets.addId(to, id)
            FlatInFeaturesOnBudgets.endInFeaturesOnBudgets(to)
        }
    }

    fun inFeaturesOnSignIns(from: OnSignInsOfFeatures): Int = when (from) {
        OnSignInsOfFeatures.Read -> {
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.Read)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.Search -> {
            val text = text(from.text)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.Search)
            FlatInFeaturesOnSignIns.addText(to, text)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.Goes -> {
            val signInsAt = inFeaturesSignInsAt(from.signInsAt)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.Goes)
            FlatInFeaturesOnSignIns.addSignInsAt(to, signInsAt)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.Does -> {
            val seen = inSigninsSeen(from.seen)
            val action = inSigninsAction(from.action)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.Does)
            FlatInFeaturesOnSignIns.addSeen(to, seen)
            FlatInFeaturesOnSignIns.addAction(to, action)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.OpenPlans -> {
            val seen = inSigninsSeen(from.seen)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.OpenPlans)
            FlatInFeaturesOnSignIns.addSeen(to, seen)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.OpenCost -> {
            val seen = inSigninsSeen(from.seen)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.OpenCost)
            FlatInFeaturesOnSignIns.addSeen(to, seen)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.OpenVersions -> {
            val seen = inSigninsSeen(from.seen)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.OpenVersions)
            FlatInFeaturesOnSignIns.addSeen(to, seen)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        OnSignInsOfFeatures.CloseSheet -> {
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.CloseSheet)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.ChoosePlan -> {
            val plan = from.plan?.let { text(it) } ?: 0
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.ChoosePlan)
            FlatInFeaturesOnSignIns.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSignIns.addPlan(to, plan)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.ChooseCost -> {
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.ChooseCost)
            FlatInFeaturesOnSignIns.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSignIns.addCost(to, from.cost.ordinal)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.ChooseVersion -> {
            val version = text(from.version)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.ChooseVersion)
            FlatInFeaturesOnSignIns.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSignIns.addVersion(to, version)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.OpenService -> {
            val key = inConnectionsConnectionKey(from.key)
            val openServiceSeen = bytes(from.seen.bytes)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.OpenService)
            FlatInFeaturesOnSignIns.addKey(to, key)
            FlatInFeaturesOnSignIns.addOpenServiceSeen(to, openServiceSeen)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
    }

    fun inFeaturesOnSecrets(from: OnSecretsOfFeatures): Int = when (from) {
        OnSecretsOfFeatures.Read -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Read)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Search -> {
            val text = text(from.text)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Search)
            FlatInFeaturesOnSecrets.addText(to, text)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.PutAway -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.PutAway)
            FlatInFeaturesOnSecrets.addNumber(to, from.number)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Revoke -> {
            val row = inSecretsRowKey(from.row)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Revoke)
            FlatInFeaturesOnSecrets.addRow(to, row)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Delete -> {
            val card = inSecretsCardKey(from.card)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Delete)
            FlatInFeaturesOnSecrets.addCard(to, card)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Keep -> {
            val card = inSecretsCardKey(from.card)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Keep)
            FlatInFeaturesOnSecrets.addCard(to, card)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.KeepOn -> {
            val card = inSecretsCardKey(from.card)
            val computer = text(from.computer.text)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.KeepOn)
            FlatInFeaturesOnSecrets.addCard(to, card)
            FlatInFeaturesOnSecrets.addComputer(to, computer)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Pick -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Pick)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.addComputer(to, computer)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.KeepPicked -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.KeepPicked)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.addComputer(to, computer)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Share -> {
            val card = inSecretsCardKey(from.card)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Share)
            FlatInFeaturesOnSecrets.addCard(to, card)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        OnSecretsOfFeatures.Add -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Add)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Confirm -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Confirm)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Dismiss -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Dismiss)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Edits -> {
            val edit = inSecretsEdit(from.edit)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Edits)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.addEdit(to, edit)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Types -> {
            val field = inSecretsField(from.field)
            val typed = bytes(from.typed.bytes)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Types)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.addField(to, field)
            FlatInFeaturesOnSecrets.addTyped(to, typed)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Save -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Save)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.TryAgain -> {
            val saving = text(from.saving.text)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.TryAgain)
            FlatInFeaturesOnSecrets.addSaving(to, saving)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.StartOver -> {
            val saving = text(from.saving.text)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.StartOver)
            FlatInFeaturesOnSecrets.addSaving(to, saving)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.AskAgain -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.AskAgain)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.GetKey -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.GetKey)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
    }

    fun inSecretsEdit(from: EditOfSecrets): Int = when (from) {
        is EditOfSecrets.Kind -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.Kind)
            FlatInSecretsEdit.addSecretKind(to, from.secretKind.ordinal)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.Name -> {
            val text = text(from.text)
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.Name)
            FlatInSecretsEdit.addText(to, text)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.Address -> {
            val text = text(from.text)
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.Address)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.addText(to, text)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.Path -> {
            val text = text(from.text)
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.Path)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.addText(to, text)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.LeftAddress -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.LeftAddress)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        EditOfSecrets.AddAddress -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.AddAddress)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.RemoveAddress -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.RemoveAddress)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.Place -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.Place)
            FlatInSecretsEdit.addPlaceKind(to, from.placeKind.ordinal)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.PlaceName -> {
            val text = text(from.text)
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.PlaceName)
            FlatInSecretsEdit.addText(to, text)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.Site -> {
            val text = text(from.text)
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.Site)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.addText(to, text)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.LeftSite -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.LeftSite)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        EditOfSecrets.AddSite -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.AddSite)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.RemoveSite -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.RemoveSite)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
    }

    fun inFeaturesOnShells(from: OnShellsOfFeatures): Int = when (from) {
        is OnShellsOfFeatures.InFront -> {
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.InFront)
            FlatInFeaturesOnShells.addOn(to, from.on)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        is OnShellsOfFeatures.Choose -> {
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.Choose)
            FlatInFeaturesOnShells.addChoice(to, from.choice.ordinal)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        is OnShellsOfFeatures.Open -> {
            val command = text(from.command)
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.Open)
            FlatInFeaturesOnShells.addCommand(to, command)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        OnShellsOfFeatures.Close -> {
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.Close)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        OnShellsOfFeatures.Stop -> {
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.Stop)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        is OnShellsOfFeatures.LookAt -> {
            val part = inFeaturesPart(from.part)
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.LookAt)
            FlatInFeaturesOnShells.addPart(to, part)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        OnShellsOfFeatures.Copy -> {
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.Copy)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        OnShellsOfFeatures.Share -> {
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.Share)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
    }

    fun inFeaturesOnVerify(from: OnVerifyOfFeatures): Int = when (from) {
        is OnVerifyOfFeatures.Touch -> {
            FlatInFeaturesOnVerify.startInFeaturesOnVerify(to)
            FlatInFeaturesOnVerify.addVariant(to, FlatInFeaturesOnVerifyVariant.Touch)
            FlatInFeaturesOnVerify.addSheet(to, from.sheet.number)
            FlatInFeaturesOnVerify.addTouch(to, from.touch.ordinal)
            FlatInFeaturesOnVerify.endInFeaturesOnVerify(to)
        }
        is OnVerifyOfFeatures.WasRead -> {
            FlatInFeaturesOnVerify.startInFeaturesOnVerify(to)
            FlatInFeaturesOnVerify.addVariant(to, FlatInFeaturesOnVerifyVariant.WasRead)
            FlatInFeaturesOnVerify.addSheet(to, from.sheet.number)
            FlatInFeaturesOnVerify.endInFeaturesOnVerify(to)
        }
    }

    fun inFeaturesOnFolders(from: OnFoldersOfFeatures): Int = when (from) {
        OnFoldersOfFeatures.Look -> {
            FlatInFeaturesOnFolders.startInFeaturesOnFolders(to)
            FlatInFeaturesOnFolders.addVariant(to, FlatInFeaturesOnFoldersVariant.Look)
            FlatInFeaturesOnFolders.endInFeaturesOnFolders(to)
        }
        is OnFoldersOfFeatures.Press -> {
            val row = text(from.row.text)
            FlatInFeaturesOnFolders.startInFeaturesOnFolders(to)
            FlatInFeaturesOnFolders.addVariant(to, FlatInFeaturesOnFoldersVariant.Press)
            FlatInFeaturesOnFolders.addRow(to, row)
            FlatInFeaturesOnFolders.endInFeaturesOnFolders(to)
        }
        is OnFoldersOfFeatures.Approve -> {
            FlatInFeaturesOnFolders.startInFeaturesOnFolders(to)
            FlatInFeaturesOnFolders.addVariant(to, FlatInFeaturesOnFoldersVariant.Approve)
            FlatInFeaturesOnFolders.addSheet(to, from.sheet.number)
            FlatInFeaturesOnFolders.endInFeaturesOnFolders(to)
        }
        OnFoldersOfFeatures.Dismiss -> {
            FlatInFeaturesOnFolders.startInFeaturesOnFolders(to)
            FlatInFeaturesOnFolders.addVariant(to, FlatInFeaturesOnFoldersVariant.Dismiss)
            FlatInFeaturesOnFolders.endInFeaturesOnFolders(to)
        }
    }

    fun inFeaturesOnHistory(from: OnHistoryOfFeatures): Int = when (from) {
        OnHistoryOfFeatures.Refresh -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.Refresh)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        OnHistoryOfFeatures.More -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.More)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        is OnHistoryOfFeatures.ChooseBy -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.ChooseBy)
            FlatInFeaturesOnHistory.addWhose(to, from.whose.ordinal)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        is OnHistoryOfFeatures.ChooseFonso -> {
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.ChooseFonso)
            FlatInFeaturesOnHistory.addFonso(to, fonso)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        OnHistoryOfFeatures.ShowAll -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.ShowAll)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        is OnHistoryOfFeatures.Open -> {
            val row = text(from.row.text)
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.Open)
            FlatInFeaturesOnHistory.addRow(to, row)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        OnHistoryOfFeatures.Close -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.Close)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        is OnHistoryOfFeatures.PressDelete -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.PressDelete)
            FlatInFeaturesOnHistory.addComputer(to, computer)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        is OnHistoryOfFeatures.Delete -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.Delete)
            FlatInFeaturesOnHistory.addQuestion(to, from.question.number)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        OnHistoryOfFeatures.Dismiss -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.Dismiss)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        is OnHistoryOfFeatures.PutAway -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.PutAway)
            FlatInFeaturesOnHistory.addComputer(to, computer)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
    }

    fun inFeaturesOnProfile(from: OnProfileOfFeatures): Int = when (from) {
        is OnProfileOfFeatures.ShowsKnown -> {
            FlatInFeaturesOnProfile.startInFeaturesOnProfile(to)
            FlatInFeaturesOnProfile.addVariant(to, FlatInFeaturesOnProfileVariant.ShowsKnown)
            FlatInFeaturesOnProfile.addOn(to, from.on)
            FlatInFeaturesOnProfile.endInFeaturesOnProfile(to)
        }
        is OnProfileOfFeatures.Save -> {
            val change = inProfileChange(from.change)
            FlatInFeaturesOnProfile.startInFeaturesOnProfile(to)
            FlatInFeaturesOnProfile.addVariant(to, FlatInFeaturesOnProfileVariant.Save)
            FlatInFeaturesOnProfile.addChange(to, change)
            FlatInFeaturesOnProfile.endInFeaturesOnProfile(to)
        }
    }

    fun inProfileChange(from: ChangeOfProfile): Int = when (from) {
        is ChangeOfProfile.Name -> {
            val text = text(from.text)
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.Name)
            FlatInProfileChange.addText(to, text)
            FlatInProfileChange.endInProfileChange(to)
        }
        is ChangeOfProfile.Called -> {
            val text = text(from.text)
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.Called)
            FlatInProfileChange.addText(to, text)
            FlatInProfileChange.endInProfileChange(to)
        }
        is ChangeOfProfile.Pronouns -> {
            val text = text(from.text)
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.Pronouns)
            FlatInProfileChange.addText(to, text)
            FlatInProfileChange.endInProfileChange(to)
        }
        is ChangeOfProfile.Technical -> {
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.Technical)
            FlatInProfileChange.addTechnical(to, from.technical.ordinal)
            FlatInProfileChange.endInProfileChange(to)
        }
        is ChangeOfProfile.ReplyLength -> {
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.ReplyLength)
            FlatInProfileChange.addReplyLength(to, from.replyLength.ordinal)
            FlatInProfileChange.endInProfileChange(to)
        }
        is ChangeOfProfile.TimeZone -> {
            val timeZoneText = from.text?.let { text(it) } ?: 0
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.TimeZone)
            FlatInProfileChange.addTimeZoneText(to, timeZoneText)
            FlatInProfileChange.endInProfileChange(to)
        }
        is ChangeOfProfile.Knows -> {
            val scope = inProfileScope(from.scope)
            val text = text(from.text)
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.Knows)
            FlatInProfileChange.addScope(to, scope)
            FlatInProfileChange.addText(to, text)
            FlatInProfileChange.endInProfileChange(to)
        }
    }

    fun inFeaturesOnReach(from: OnReachOfFeatures): Int = when (from) {
        is OnReachOfFeatures.GoTo -> {
            val reachAt = inFeaturesReachAt(from.reachAt)
            FlatInFeaturesOnReach.startInFeaturesOnReach(to)
            FlatInFeaturesOnReach.addVariant(to, FlatInFeaturesOnReachVariant.GoTo)
            FlatInFeaturesOnReach.addReachAt(to, reachAt)
            FlatInFeaturesOnReach.endInFeaturesOnReach(to)
        }
        OnReachOfFeatures.Look -> {
            FlatInFeaturesOnReach.startInFeaturesOnReach(to)
            FlatInFeaturesOnReach.addVariant(to, FlatInFeaturesOnReachVariant.Look)
            FlatInFeaturesOnReach.endInFeaturesOnReach(to)
        }
    }

    fun inFeaturesOnHiring(from: OnHiringOfFeatures): Int = when (from) {
        OnHiringOfFeatures.Look -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Look)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Choose -> {
            val computer = text(from.computer.text)
            val place = text(from.place)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Choose)
            FlatInFeaturesOnHiring.addComputer(to, computer)
            FlatInFeaturesOnHiring.addIsWorkspace(to, from.isWorkspace)
            FlatInFeaturesOnHiring.addPlace(to, place)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        OnHiringOfFeatures.ToPlaces -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.ToPlaces)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Typed -> {
            val text = text(from.text.text)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Typed)
            FlatInFeaturesOnHiring.addField(to, from.field.ordinal)
            FlatInFeaturesOnHiring.addNumber(to, from.number)
            FlatInFeaturesOnHiring.addText(to, text)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Persona -> {
            val id = text(from.id)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Persona)
            FlatInFeaturesOnHiring.addId(to, id)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        OnHiringOfFeatures.ProposedPersona -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.ProposedPersona)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.ReportsTo -> {
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.ReportsTo)
            FlatInFeaturesOnHiring.addFonso(to, fonso)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Runner -> {
            val id = text(from.id)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Runner)
            FlatInFeaturesOnHiring.addId(to, id)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Model -> {
            val provider = text(from.provider)
            val model = text(from.model)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Model)
            FlatInFeaturesOnHiring.addProvider(to, provider)
            FlatInFeaturesOnHiring.addModel(to, model)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        OnHiringOfFeatures.Another -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Another)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Hire -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Hire)
            FlatInFeaturesOnHiring.addPage(to, from.page)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        OnHiringOfFeatures.TryAgain -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.TryAgain)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        OnHiringOfFeatures.Back -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Back)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        OnHiringOfFeatures.Seen -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Seen)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
    }

    fun inFeaturesOnSetup(from: OnSetupOfFeatures): Int = when (from) {
        is OnSetupOfFeatures.Turn -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.Turn)
            FlatInFeaturesOnSetup.addPlace(to, from.place.ordinal)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.Zone -> {
            val zone = inSetupZone(from.zone)
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.Zone)
            FlatInFeaturesOnSetup.addZone(to, zone)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        OnSetupOfFeatures.ReadAnew -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.ReadAnew)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        OnSetupOfFeatures.OpenPlan -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.OpenPlan)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        OnSetupOfFeatures.ClosePlan -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.ClosePlan)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.Apply -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.Apply)
            FlatInFeaturesOnSetup.addGeneration(to, from.generation)
            FlatInFeaturesOnSetup.addButton(to, from.button.ordinal)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        OnSetupOfFeatures.OpenMove -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.OpenMove)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        OnSetupOfFeatures.CloseMove -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.CloseMove)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.ChooseHarness -> {
            val harness = text(from.harness)
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.ChooseHarness)
            FlatInFeaturesOnSetup.addHarness(to, harness)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.ChooseModel -> {
            val model = inSetupModel(from.model)
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.ChooseModel)
            FlatInFeaturesOnSetup.addModel(to, model)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        OnSetupOfFeatures.BackInMove -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.BackInMove)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.NoticeShown -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.NoticeShown)
            FlatInFeaturesOnSetup.addQuestion(to, from.question.number)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.Confirm -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.Confirm)
            FlatInFeaturesOnSetup.addQuestion(to, from.question.number)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.TryAgain -> {
            val switchIt = text(from.switch)
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.TryAgain)
            FlatInFeaturesOnSetup.addSwitchIt(to, switchIt)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.StopMove -> {
            val switchIt = text(from.switch)
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.StopMove)
            FlatInFeaturesOnSetup.addSwitchIt(to, switchIt)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.Quieten -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.Quieten)
            FlatInFeaturesOnSetup.addQuietKind(to, from.quietKind.ordinal)
            FlatInFeaturesOnSetup.addUntil(to, from.until.ordinal)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.EndQuiet -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.EndQuiet)
            FlatInFeaturesOnSetup.addQuietKind(to, from.quietKind.ordinal)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
    }

    fun inFeaturesOnJourney(from: OnJourneyOfFeatures): Int = when (from) {
        is OnJourneyOfFeatures.InFront -> {
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.InFront)
            FlatInFeaturesOnJourney.addOn(to, from.on)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
        OnJourneyOfFeatures.OpenSheet -> {
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.OpenSheet)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
        OnJourneyOfFeatures.CloseSheet -> {
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.CloseSheet)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
        OnJourneyOfFeatures.ReadAgain -> {
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.ReadAgain)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
        is OnJourneyOfFeatures.Pick -> {
            val member = text(from.member)
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.Pick)
            FlatInFeaturesOnJourney.addMember(to, member)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
        is OnJourneyOfFeatures.Start -> {
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.Start)
            FlatInFeaturesOnJourney.addStamp(to, from.stamp.number)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
        is OnJourneyOfFeatures.Stop -> {
            val cut = text(from.cut)
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.Stop)
            FlatInFeaturesOnJourney.addCut(to, cut)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
    }

    fun inFeaturesOnAutomations(from: OnAutomationsOfFeatures): Int = when (from) {
        is OnAutomationsOfFeatures.Look -> {
            val view = inAutomationsView(from.view)
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.Look)
            FlatInFeaturesOnAutomations.addView(to, view)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        is OnAutomationsOfFeatures.MoreRemoved -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.MoreRemoved)
            FlatInFeaturesOnAutomations.addComputer(to, computer)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        is OnAutomationsOfFeatures.OpenSheet -> {
            val automation = inAutomationsAutomationKey(from.automation)
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.OpenSheet)
            FlatInFeaturesOnAutomations.addAutomation(to, automation)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        OnAutomationsOfFeatures.CloseSheet -> {
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.CloseSheet)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        OnAutomationsOfFeatures.ReadAgain -> {
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.ReadAgain)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        is OnAutomationsOfFeatures.Press -> {
            val automation = inAutomationsAutomationKey(from.automation)
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.Press)
            FlatInFeaturesOnAutomations.addAutomation(to, automation)
            FlatInFeaturesOnAutomations.addAction(to, from.action.ordinal)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        is OnAutomationsOfFeatures.Confirm -> {
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.Confirm)
            FlatInFeaturesOnAutomations.addQuestion(to, from.question.number)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        OnAutomationsOfFeatures.Dismiss -> {
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.Dismiss)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
    }

    fun inFeaturesOnProject(from: OnProjectOfFeatures): Int = when (from) {
        is OnProjectOfFeatures.Choose -> {
            val subject = inProjectSubject(from.subject)
            FlatInFeaturesOnProject.startInFeaturesOnProject(to)
            FlatInFeaturesOnProject.addVariant(to, FlatInFeaturesOnProjectVariant.Choose)
            FlatInFeaturesOnProject.addSubject(to, subject)
            FlatInFeaturesOnProject.endInFeaturesOnProject(to)
        }
        is OnProjectOfFeatures.Confirm -> {
            FlatInFeaturesOnProject.startInFeaturesOnProject(to)
            FlatInFeaturesOnProject.addVariant(to, FlatInFeaturesOnProjectVariant.Confirm)
            FlatInFeaturesOnProject.addQuestion(to, from.question.number)
            FlatInFeaturesOnProject.endInFeaturesOnProject(to)
        }
        OnProjectOfFeatures.Dismiss -> {
            FlatInFeaturesOnProject.startInFeaturesOnProject(to)
            FlatInFeaturesOnProject.addVariant(to, FlatInFeaturesOnProjectVariant.Dismiss)
            FlatInFeaturesOnProject.endInFeaturesOnProject(to)
        }
        OnProjectOfFeatures.CheckStatus -> {
            FlatInFeaturesOnProject.startInFeaturesOnProject(to)
            FlatInFeaturesOnProject.addVariant(to, FlatInFeaturesOnProjectVariant.CheckStatus)
            FlatInFeaturesOnProject.endInFeaturesOnProject(to)
        }
    }

    fun inFeaturesOnMakeup(from: OnMakeupOfFeatures): Int = when (from) {
        is OnMakeupOfFeatures.Opens -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Opens)
            FlatInFeaturesOnMakeup.addTab(to, from.tab.ordinal)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        OnMakeupOfFeatures.Leaves -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Leaves)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.Shows -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Shows)
            FlatInFeaturesOnMakeup.addTab(to, from.tab.ordinal)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.OpensTool -> {
            val tag = from.tag?.let { text(it) } ?: 0
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.OpensTool)
            FlatInFeaturesOnMakeup.addTag(to, tag)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.Changes -> {
            val tap = inMakeupTap(from.tap)
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Changes)
            FlatInFeaturesOnMakeup.addTap(to, tap)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.OpensAbility -> {
            val id = text(from.id)
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.OpensAbility)
            FlatInFeaturesOnMakeup.addId(to, id)
            FlatInFeaturesOnMakeup.addIsOpen(to, from.isOpen)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.Searches -> {
            val ability = text(from.ability)
            val section = text(from.section)
            val text = text(from.text)
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Searches)
            FlatInFeaturesOnMakeup.addAbility(to, ability)
            FlatInFeaturesOnMakeup.addSection(to, section)
            FlatInFeaturesOnMakeup.addText(to, text)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        OnMakeupOfFeatures.Save -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Save)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.Signs -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Signs)
            FlatInFeaturesOnMakeup.addQuestion(to, from.question.number)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.ClosesSheet -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.ClosesSheet)
            FlatInFeaturesOnMakeup.addQuestion(to, from.question.number)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        OnMakeupOfFeatures.Discard -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Discard)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
    }

    fun inMakeupTap(from: TapOfMakeup): Int = when (from) {
        is TapOfMakeup.Tool -> {
            val tag = text(from.tag)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Tool)
            FlatInMakeupTap.addTag(to, tag)
            FlatInMakeupTap.addOn(to, from.on)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Way -> {
            val tag = text(from.tag)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Way)
            FlatInMakeupTap.addTag(to, tag)
            FlatInMakeupTap.addWay(to, from.way.ordinal)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.ServedBy -> {
            val tag = text(from.tag)
            val service = text(from.service)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.ServedBy)
            FlatInMakeupTap.addTag(to, tag)
            FlatInMakeupTap.addService(to, service)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Single -> {
            val tag = text(from.tag)
            val name = text(from.name)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Single)
            FlatInMakeupTap.addTag(to, tag)
            FlatInMakeupTap.addName(to, name)
            FlatInMakeupTap.addOn(to, from.on)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Flow -> {
            val packageIt = text(from.`package`)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Flow)
            FlatInMakeupTap.addPackageIt(to, packageIt)
            FlatInMakeupTap.addOn(to, from.on)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Skill -> {
            val id = text(from.id)
            val wish = inMakeupSkillWish(from.wish)
            val list = text(from.list)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Skill)
            FlatInMakeupTap.addId(to, id)
            FlatInMakeupTap.addWish(to, wish)
            FlatInMakeupTap.addList(to, list)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Plugin -> {
            val packageIt = text(from.`package`)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Plugin)
            FlatInMakeupTap.addPackageIt(to, packageIt)
            FlatInMakeupTap.addOn(to, from.on)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Ability -> {
            val id = text(from.id)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Ability)
            FlatInMakeupTap.addId(to, id)
            FlatInMakeupTap.addOn(to, from.on)
            FlatInMakeupTap.endInMakeupTap(to)
        }
        is TapOfMakeup.Pick -> {
            val ability = text(from.ability)
            val section = text(from.section)
            val id = text(from.id)
            FlatInMakeupTap.startInMakeupTap(to)
            FlatInMakeupTap.addVariant(to, FlatInMakeupTapVariant.Pick)
            FlatInMakeupTap.addAbility(to, ability)
            FlatInMakeupTap.addSection(to, section)
            FlatInMakeupTap.addId(to, id)
            FlatInMakeupTap.endInMakeupTap(to)
        }
    }

    fun inMakeupSkillWish(from: SkillWishOfMakeup): Int = when (from) {
        SkillWishOfMakeup.Default -> {
            FlatInMakeupSkillWish.startInMakeupSkillWish(to)
            FlatInMakeupSkillWish.addVariant(to, FlatInMakeupSkillWishVariant.Default)
            FlatInMakeupSkillWish.endInMakeupSkillWish(to)
        }
        is SkillWishOfMakeup.To -> {
            FlatInMakeupSkillWish.startInMakeupSkillWish(to)
            FlatInMakeupSkillWish.addVariant(to, FlatInMakeupSkillWishVariant.To)
            FlatInMakeupSkillWish.addUseIt(to, from.use.ordinal)
            FlatInMakeupSkillWish.endInMakeupSkillWish(to)
        }
    }

    fun inFeaturesOnMakeupPreview(from: OnMakeupPreviewOfFeatures): Int = when (from) {
        is OnMakeupPreviewOfFeatures.Shows -> {
            FlatInFeaturesOnMakeupPreview.startInFeaturesOnMakeupPreview(to)
            FlatInFeaturesOnMakeupPreview.addVariant(to, FlatInFeaturesOnMakeupPreviewVariant.Shows)
            FlatInFeaturesOnMakeupPreview.addTab(to, from.tab.ordinal)
            FlatInFeaturesOnMakeupPreview.endInFeaturesOnMakeupPreview(to)
        }
        OnMakeupPreviewOfFeatures.TryAgain -> {
            FlatInFeaturesOnMakeupPreview.startInFeaturesOnMakeupPreview(to)
            FlatInFeaturesOnMakeupPreview.addVariant(to, FlatInFeaturesOnMakeupPreviewVariant.TryAgain)
            FlatInFeaturesOnMakeupPreview.endInFeaturesOnMakeupPreview(to)
        }
    }

    fun inNoticesDoes(from: DoesOfNotices): Int = when (from) {
        is DoesOfNotices.Open -> {
            val notice = inNoticesNoticeKey(from.notice)
            FlatInNoticesDoes.startInNoticesDoes(to)
            FlatInNoticesDoes.addVariant(to, FlatInNoticesDoesVariant.Open)
            FlatInNoticesDoes.addNotice(to, notice)
            FlatInNoticesDoes.endInNoticesDoes(to)
        }
        DoesOfNotices.Back -> {
            FlatInNoticesDoes.startInNoticesDoes(to)
            FlatInNoticesDoes.addVariant(to, FlatInNoticesDoesVariant.Back)
            FlatInNoticesDoes.endInNoticesDoes(to)
        }
        is DoesOfNotices.Dismiss -> {
            val notice = inNoticesNoticeKey(from.notice)
            FlatInNoticesDoes.startInNoticesDoes(to)
            FlatInNoticesDoes.addVariant(to, FlatInNoticesDoesVariant.Dismiss)
            FlatInNoticesDoes.addNotice(to, notice)
            FlatInNoticesDoes.endInNoticesDoes(to)
        }
        is DoesOfNotices.Mute -> {
            val notice = inNoticesNoticeKey(from.notice)
            FlatInNoticesDoes.startInNoticesDoes(to)
            FlatInNoticesDoes.addVariant(to, FlatInNoticesDoesVariant.Mute)
            FlatInNoticesDoes.addNotice(to, notice)
            FlatInNoticesDoes.addScope(to, from.scope.ordinal)
            FlatInNoticesDoes.addTime(to, from.time.ordinal)
            FlatInNoticesDoes.endInNoticesDoes(to)
        }
        is DoesOfNotices.Unmute -> {
            val mute = inNoticesMuteKey(from.mute)
            FlatInNoticesDoes.startInNoticesDoes(to)
            FlatInNoticesDoes.addVariant(to, FlatInNoticesDoesVariant.Unmute)
            FlatInNoticesDoes.addMute(to, mute)
            FlatInNoticesDoes.endInNoticesDoes(to)
        }
        DoesOfNotices.More -> {
            FlatInNoticesDoes.startInNoticesDoes(to)
            FlatInNoticesDoes.addVariant(to, FlatInNoticesDoesVariant.More)
            FlatInNoticesDoes.endInNoticesDoes(to)
        }
    }

    fun inFeaturesOnQuotas(from: OnQuotasOfFeatures): Int = when (from) {
        is OnQuotasOfFeatures.Open -> {
            val account = inQuotasAccountKey(from.account)
            FlatInFeaturesOnQuotas.startInFeaturesOnQuotas(to)
            FlatInFeaturesOnQuotas.addVariant(to, FlatInFeaturesOnQuotasVariant.Open)
            FlatInFeaturesOnQuotas.addAccount(to, account)
            FlatInFeaturesOnQuotas.endInFeaturesOnQuotas(to)
        }
        OnQuotasOfFeatures.Close -> {
            FlatInFeaturesOnQuotas.startInFeaturesOnQuotas(to)
            FlatInFeaturesOnQuotas.addVariant(to, FlatInFeaturesOnQuotasVariant.Close)
            FlatInFeaturesOnQuotas.endInFeaturesOnQuotas(to)
        }
        OnQuotasOfFeatures.Refresh -> {
            FlatInFeaturesOnQuotas.startInFeaturesOnQuotas(to)
            FlatInFeaturesOnQuotas.addVariant(to, FlatInFeaturesOnQuotasVariant.Refresh)
            FlatInFeaturesOnQuotas.endInFeaturesOnQuotas(to)
        }
        is OnQuotasOfFeatures.Touched -> {
            FlatInFeaturesOnQuotas.startInFeaturesOnQuotas(to)
            FlatInFeaturesOnQuotas.addVariant(to, FlatInFeaturesOnQuotasVariant.Touched)
            FlatInFeaturesOnQuotas.addOn(to, from.on)
            FlatInFeaturesOnQuotas.endInFeaturesOnQuotas(to)
        }
        is OnQuotasOfFeatures.Held -> {
            val account = inQuotasAccountKey(from.account)
            val kind = from.kind?.let { inQuotasResetKind(it) } ?: 0
            FlatInFeaturesOnQuotas.startInFeaturesOnQuotas(to)
            FlatInFeaturesOnQuotas.addVariant(to, FlatInFeaturesOnQuotasVariant.Held)
            FlatInFeaturesOnQuotas.addAccount(to, account)
            FlatInFeaturesOnQuotas.addKind(to, kind)
            FlatInFeaturesOnQuotas.endInFeaturesOnQuotas(to)
        }
    }

    fun inPanelOnPanel(from: OnPanelOfPanel): Int = when (from) {
        OnPanelOfPanel.OpensList -> {
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.OpensList)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        OnPanelOfPanel.ClosesList -> {
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.ClosesList)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        is OnPanelOfPanel.Searches -> {
            val text = text(from.text)
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.Searches)
            FlatInPanelOnPanel.addText(to, text)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        is OnPanelOfPanel.TapsRow -> {
            val provider = text(from.provider)
            val model = text(from.model)
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.TapsRow)
            FlatInPanelOnPanel.addProvider(to, provider)
            FlatInPanelOnPanel.addModel(to, model)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        is OnPanelOfPanel.TapsEffort -> {
            val provider = text(from.provider)
            val model = text(from.model)
            val effort = text(from.effort)
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.TapsEffort)
            FlatInPanelOnPanel.addProvider(to, provider)
            FlatInPanelOnPanel.addModel(to, model)
            FlatInPanelOnPanel.addEffort(to, effort)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        is OnPanelOfPanel.TapsSpeed -> {
            val provider = text(from.provider)
            val model = text(from.model)
            val speed = inPanelSpeed(from.speed)
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.TapsSpeed)
            FlatInPanelOnPanel.addProvider(to, provider)
            FlatInPanelOnPanel.addModel(to, model)
            FlatInPanelOnPanel.addSpeed(to, speed)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        OnPanelOfPanel.TriesAgain -> {
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.TriesAgain)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
    }

    fun inFeaturesOnCatalog(from: OnCatalogOfFeatures): Int = when (from) {
        is OnCatalogOfFeatures.Looks -> {
            val view = inCatalogView(from.view)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.Looks)
            FlatInFeaturesOnCatalog.addView(to, view)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.InSight -> {
            val packages = places(from.packages) { inCatalogPackageId(it) }
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.InSight)
            FlatInFeaturesOnCatalog.addPackages(to, packages)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.TryAgain -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.TryAgain)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.OpenPackage -> {
            val packageIt = inCatalogPackageId(from.`package`)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.OpenPackage)
            FlatInFeaturesOnCatalog.addPackageIt(to, packageIt)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.ClosePackage -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.ClosePackage)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.TapSwitch -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.TapSwitch)
            FlatInFeaturesOnCatalog.addSeen(to, from.seen.number)
            FlatInFeaturesOnCatalog.addOn(to, from.on)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.Review -> {
            val asked = inInstallAsked(from.asked)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.Review)
            FlatInFeaturesOnCatalog.addAsked(to, asked)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.CloseSheet -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.CloseSheet)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.Yes -> {
            val drawn = inFeaturesDrawn(from.drawn)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.Yes)
            FlatInFeaturesOnCatalog.addDrawn(to, drawn)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.Choose -> {
            val list = text(from.list)
            val choice = text(from.choice)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.Choose)
            FlatInFeaturesOnCatalog.addVersion(to, from.version.number)
            FlatInFeaturesOnCatalog.addList(to, list)
            FlatInFeaturesOnCatalog.addChoice(to, choice)
            FlatInFeaturesOnCatalog.addOn(to, from.on)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.TickAccess -> {
            val tickAccessPackageIt = text(from.`package`)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.TickAccess)
            FlatInFeaturesOnCatalog.addVersion(to, from.version.number)
            FlatInFeaturesOnCatalog.addTickAccessPackageIt(to, tickAccessPackageIt)
            FlatInFeaturesOnCatalog.addOn(to, from.on)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.RowsWereRead -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.RowsWereRead)
            FlatInFeaturesOnCatalog.addRows(to, from.rows.number)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.ReadTicksAgain -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.ReadTicksAgain)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.CheckAgain -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.CheckAgain)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.OpenSource -> {
            val openSourcePackageIt = text(from.`package`)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.OpenSource)
            FlatInFeaturesOnCatalog.addVersion(to, from.version.number)
            FlatInFeaturesOnCatalog.addOpenSourcePackageIt(to, openSourcePackageIt)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.OpenFiles -> {
            val openFilesPackageIt = text(from.`package`)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.OpenFiles)
            FlatInFeaturesOnCatalog.addVersion(to, from.version.number)
            FlatInFeaturesOnCatalog.addOpenFilesPackageIt(to, openFilesPackageIt)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.ReadAgain -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.ReadAgain)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.CloseText -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.CloseText)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
    }

    fun inFeaturesDrawn(from: DrawnOfFeatures): Int {
        val review = text(from.review)
        val digest = text(from.digest)
        FlatInFeaturesDrawn.startInFeaturesDrawn(to)
        FlatInFeaturesDrawn.addVersion(to, from.version.number)
        FlatInFeaturesDrawn.addChoices(to, from.choices.number)
        FlatInFeaturesDrawn.addReview(to, review)
        FlatInFeaturesDrawn.addDigest(to, digest)
        return FlatInFeaturesDrawn.endInFeaturesDrawn(to)
    }

    fun inFeaturesOnConnections(from: OnConnectionsOfFeatures): Int = when (from) {
        is OnConnectionsOfFeatures.Goes -> {
            val connectionsAt = inFeaturesConnectionsAt(from.connectionsAt)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.Goes)
            FlatInFeaturesOnConnections.addConnectionsAt(to, connectionsAt)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        OnConnectionsOfFeatures.Pull -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.Pull)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.Set -> {
            val action = text(from.action)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.Set)
            FlatInFeaturesOnConnections.addAction(to, action)
            FlatInFeaturesOnConnections.addStamp(to, from.stamp.number)
            FlatInFeaturesOnConnections.addEffect(to, from.effect.ordinal)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.RemoveRule -> {
            val rule = text(from.rule)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.RemoveRule)
            FlatInFeaturesOnConnections.addRule(to, rule)
            FlatInFeaturesOnConnections.addStamp(to, from.stamp.number)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.AskForAccess -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.AskForAccess)
            FlatInFeaturesOnConnections.addOn(to, from.on)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.OpenCard -> {
            val card = text(from.card)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.OpenCard)
            FlatInFeaturesOnConnections.addCard(to, card)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        OnConnectionsOfFeatures.StartRule -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.StartRule)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.Draft -> {
            val edit = inConnectionsEdit(from.edit)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.Draft)
            FlatInFeaturesOnConnections.addEdit(to, edit)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.AddRule -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.AddRule)
            FlatInFeaturesOnConnections.addStamp(to, from.stamp.number)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        OnConnectionsOfFeatures.EndRule -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.EndRule)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.Choose -> {
            val tool = inConnectionsToolKey(from.tool)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.Choose)
            FlatInFeaturesOnConnections.addTool(to, tool)
            FlatInFeaturesOnConnections.addOn(to, from.on)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.Approve -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.Approve)
            FlatInFeaturesOnConnections.addStamp(to, from.stamp.number)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.SwitchTool -> {
            val tool = inConnectionsToolKey(from.tool)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.SwitchTool)
            FlatInFeaturesOnConnections.addTool(to, tool)
            FlatInFeaturesOnConnections.addOn(to, from.on)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.MoreUses -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.MoreUses)
            from.use?.let { present { FlatInFeaturesOnConnections.addUseIt(to, it.number) } }
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        OnConnectionsOfFeatures.HistoryAnew -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.HistoryAnew)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.OpenUse -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.OpenUse)
            FlatInFeaturesOnConnections.addOpenUseUseIt(to, from.use.number)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        OnConnectionsOfFeatures.CloseUse -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.CloseUse)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
    }

    fun inConnectionsEdit(from: EditOfConnections): Int = when (from) {
        is EditOfConnections.Effect -> {
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.Effect)
            FlatInConnectionsEdit.addRuleEffect(to, from.ruleEffect.ordinal)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
        EditOfConnections.AnyFonso -> {
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.AnyFonso)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
        is EditOfConnections.Fonso -> {
            val id = text(from.id)
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.Fonso)
            FlatInConnectionsEdit.addId(to, id)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
        is EditOfConnections.Action -> {
            val id = text(from.id)
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.Action)
            FlatInConnectionsEdit.addId(to, id)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
        is EditOfConnections.Kind -> {
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.Kind)
            FlatInConnectionsEdit.addTargetKind(to, from.targetKind.ordinal)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
        is EditOfConnections.Text -> {
            val text = text(from.text)
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.Text)
            FlatInConnectionsEdit.addText(to, text)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
        is EditOfConnections.WholeDomain -> {
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.WholeDomain)
            FlatInConnectionsEdit.addOn(to, from.on)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
    }

    fun inFeaturesOnRecovery(from: OnRecoveryOfFeatures): Int = when (from) {
        is OnRecoveryOfFeatures.Touch -> {
            FlatInFeaturesOnRecovery.startInFeaturesOnRecovery(to)
            FlatInFeaturesOnRecovery.addVariant(to, FlatInFeaturesOnRecoveryVariant.Touch)
            FlatInFeaturesOnRecovery.addPage(to, from.page.number)
            FlatInFeaturesOnRecovery.addTouch(to, from.touch.ordinal)
            FlatInFeaturesOnRecovery.endInFeaturesOnRecovery(to)
        }
        OnRecoveryOfFeatures.Choose -> {
            FlatInFeaturesOnRecovery.startInFeaturesOnRecovery(to)
            FlatInFeaturesOnRecovery.addVariant(to, FlatInFeaturesOnRecoveryVariant.Choose)
            FlatInFeaturesOnRecovery.endInFeaturesOnRecovery(to)
        }
        OnRecoveryOfFeatures.Back -> {
            FlatInFeaturesOnRecovery.startInFeaturesOnRecovery(to)
            FlatInFeaturesOnRecovery.addVariant(to, FlatInFeaturesOnRecoveryVariant.Back)
            FlatInFeaturesOnRecovery.endInFeaturesOnRecovery(to)
        }
    }

    fun inThreadsOnThread(from: OnThreadOfThreads): Int = when (from) {
        OnThreadOfThreads.Older -> {
            FlatInThreadsOnThread.startInThreadsOnThread(to)
            FlatInThreadsOnThread.addVariant(to, FlatInThreadsOnThreadVariant.Older)
            FlatInThreadsOnThread.endInThreadsOnThread(to)
        }
        OnThreadOfThreads.Newer -> {
            FlatInThreadsOnThread.startInThreadsOnThread(to)
            FlatInThreadsOnThread.addVariant(to, FlatInThreadsOnThreadVariant.Newer)
            FlatInThreadsOnThread.endInThreadsOnThread(to)
        }
        is OnThreadOfThreads.AtEnd -> {
            FlatInThreadsOnThread.startInThreadsOnThread(to)
            FlatInThreadsOnThread.addVariant(to, FlatInThreadsOnThreadVariant.AtEnd)
            FlatInThreadsOnThread.addOn(to, from.on)
            FlatInThreadsOnThread.endInThreadsOnThread(to)
        }
        OnThreadOfThreads.RetryOlder -> {
            FlatInThreadsOnThread.startInThreadsOnThread(to)
            FlatInThreadsOnThread.addVariant(to, FlatInThreadsOnThreadVariant.RetryOlder)
            FlatInThreadsOnThread.endInThreadsOnThread(to)
        }
        OnThreadOfThreads.Retry -> {
            FlatInThreadsOnThread.startInThreadsOnThread(to)
            FlatInThreadsOnThread.addVariant(to, FlatInThreadsOnThreadVariant.Retry)
            FlatInThreadsOnThread.endInThreadsOnThread(to)
        }
    }

    fun inFeaturesOnArtifacts(from: OnArtifactsOfFeatures): Int = when (from) {
        is OnArtifactsOfFeatures.InFront -> {
            FlatInFeaturesOnArtifacts.startInFeaturesOnArtifacts(to)
            FlatInFeaturesOnArtifacts.addVariant(to, FlatInFeaturesOnArtifactsVariant.InFront)
            FlatInFeaturesOnArtifacts.addOn(to, from.on)
            FlatInFeaturesOnArtifacts.endInFeaturesOnArtifacts(to)
        }
        OnArtifactsOfFeatures.Older -> {
            FlatInFeaturesOnArtifacts.startInFeaturesOnArtifacts(to)
            FlatInFeaturesOnArtifacts.addVariant(to, FlatInFeaturesOnArtifactsVariant.Older)
            FlatInFeaturesOnArtifacts.endInFeaturesOnArtifacts(to)
        }
        OnArtifactsOfFeatures.TryAgain -> {
            FlatInFeaturesOnArtifacts.startInFeaturesOnArtifacts(to)
            FlatInFeaturesOnArtifacts.addVariant(to, FlatInFeaturesOnArtifactsVariant.TryAgain)
            FlatInFeaturesOnArtifacts.endInFeaturesOnArtifacts(to)
        }
    }

    fun inMembersDid(from: DidOfMembers): Int = when (from) {
        is DidOfMembers.Title -> {
            val words = text(from.words.text)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Title)
            FlatInMembersDid.addWords(to, words)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Joins -> {
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Joins)
            FlatInMembersDid.addJoins(to, from.joins.ordinal)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Choose -> {
            val fonso = text(from.fonso.text)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Choose)
            FlatInMembersDid.addFonso(to, fonso)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.On -> {
            val computer = text(from.computer.text)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.On)
            FlatInMembersDid.addComputer(to, computer)
            FlatInMembersDid.endInMembersDid(to)
        }
        DidOfMembers.Create -> {
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Create)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Search -> {
            val words = text(from.words.text)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Search)
            FlatInMembersDid.addWords(to, words)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Look -> {
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Look)
            FlatInMembersDid.addLook(to, from.look.ordinal)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Invite -> {
            val fonso = text(from.fonso.text)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Invite)
            FlatInMembersDid.addFonso(to, fonso)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Remove -> {
            val fonso = text(from.fonso.text)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Remove)
            FlatInMembersDid.addFonso(to, fonso)
            FlatInMembersDid.endInMembersDid(to)
        }
        DidOfMembers.Leave -> {
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Leave)
            FlatInMembersDid.endInMembersDid(to)
        }
        DidOfMembers.End -> {
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.End)
            FlatInMembersDid.endInMembersDid(to)
        }
        DidOfMembers.Repair -> {
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Repair)
            FlatInMembersDid.endInMembersDid(to)
        }
        is DidOfMembers.Dismiss -> {
            val sendId = text(from.sendId)
            FlatInMembersDid.startInMembersDid(to)
            FlatInMembersDid.addVariant(to, FlatInMembersDidVariant.Dismiss)
            FlatInMembersDid.addSendId(to, sendId)
            FlatInMembersDid.endInMembersDid(to)
        }
    }

    fun inFeaturesOnWorker(from: OnWorkerOfFeatures): Int = when (from) {
        is OnWorkerOfFeatures.Press -> {
            FlatInFeaturesOnWorker.startInFeaturesOnWorker(to)
            FlatInFeaturesOnWorker.addVariant(to, FlatInFeaturesOnWorkerVariant.Press)
            FlatInFeaturesOnWorker.addAction(to, from.action.ordinal)
            FlatInFeaturesOnWorker.addMark(to, from.mark)
            FlatInFeaturesOnWorker.endInFeaturesOnWorker(to)
        }
        OnWorkerOfFeatures.Dismiss -> {
            FlatInFeaturesOnWorker.startInFeaturesOnWorker(to)
            FlatInFeaturesOnWorker.addVariant(to, FlatInFeaturesOnWorkerVariant.Dismiss)
            FlatInFeaturesOnWorker.endInFeaturesOnWorker(to)
        }
        is OnWorkerOfFeatures.Confirm -> {
            val loss = from.loss?.let { inWorkerLoss(it) } ?: 0
            FlatInFeaturesOnWorker.startInFeaturesOnWorker(to)
            FlatInFeaturesOnWorker.addVariant(to, FlatInFeaturesOnWorkerVariant.Confirm)
            FlatInFeaturesOnWorker.addMark(to, from.mark)
            FlatInFeaturesOnWorker.addLoss(to, loss)
            FlatInFeaturesOnWorker.endInFeaturesOnWorker(to)
        }
    }

    fun answer(from: Answer): Int = when (from) {
        is Answer.Key -> {
            val key = bytes(from.key)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Key)
            FlatAnswer.addKey(to, key)
            FlatAnswer.endAnswer(to)
        }
        Answer.Failed -> {
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Failed)
            FlatAnswer.endAnswer(to)
        }
        Answer.Gone -> {
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Gone)
            FlatAnswer.endAnswer(to)
        }
        is Answer.Checked -> {
            val checked = inApprovalChecked(from.checked)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Checked)
            FlatAnswer.addChecked(to, checked)
            FlatAnswer.endAnswer(to)
        }
        is Answer.SignIn -> {
            val answer = inJoinAndroidAnswer(from.answer)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.SignIn)
            FlatAnswer.addAnswer(to, answer)
            FlatAnswer.endAnswer(to)
        }
        is Answer.Proof -> {
            val proofAnswer = proofAnswer(from.answer)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Proof)
            FlatAnswer.addProofAnswer(to, proofAnswer)
            FlatAnswer.endAnswer(to)
        }
        Answer.Deleted -> {
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Deleted)
            FlatAnswer.endAnswer(to)
        }
        is Answer.Smaller -> {
            val file = from.file?.let { inFilesFile(it) } ?: 0
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Smaller)
            FlatAnswer.addFile(to, file)
            FlatAnswer.endAnswer(to)
        }
        is Answer.ApprovalKey -> {
            val approvalKeyKey = approvalKeyIs(from.key)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.ApprovalKey)
            FlatAnswer.addApprovalKeyKey(to, approvalKeyKey)
            FlatAnswer.endAnswer(to)
        }
        is Answer.Signed -> {
            val signature = bytes(from.signature)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Signed)
            FlatAnswer.addSignature(to, signature)
            FlatAnswer.endAnswer(to)
        }
        Answer.Cancelled -> {
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Cancelled)
            FlatAnswer.endAnswer(to)
        }
        is Answer.ForAFeature -> {
            val end = androidEnd(from.end)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.ForAFeature)
            FlatAnswer.addEnd(to, end)
            FlatAnswer.endAnswer(to)
        }
    }

    fun inApprovalChecked(from: CheckedOfApproval): Int = when (from) {
        CheckedOfApproval.Verified -> {
            FlatInApprovalChecked.startInApprovalChecked(to)
            FlatInApprovalChecked.addVariant(to, FlatInApprovalCheckedVariant.Verified)
            FlatInApprovalChecked.endInApprovalChecked(to)
        }
        CheckedOfApproval.Cancelled -> {
            FlatInApprovalChecked.startInApprovalChecked(to)
            FlatInApprovalChecked.addVariant(to, FlatInApprovalCheckedVariant.Cancelled)
            FlatInApprovalChecked.endInApprovalChecked(to)
        }
        is CheckedOfApproval.NotPossible -> {
            FlatInApprovalChecked.startInApprovalChecked(to)
            FlatInApprovalChecked.addVariant(to, FlatInApprovalCheckedVariant.NotPossible)
            FlatInApprovalChecked.addWhy(to, from.why.ordinal)
            FlatInApprovalChecked.endInApprovalChecked(to)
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

    fun proofAnswer(from: ProofAnswer): Int = when (from) {
        is ProofAnswer.Signature -> {
            val signature = bytes(from.signature)
            FlatProofAnswer.startProofAnswer(to)
            FlatProofAnswer.addVariant(to, FlatProofAnswerVariant.Signature)
            FlatProofAnswer.addSignature(to, signature)
            FlatProofAnswer.endProofAnswer(to)
        }
        is ProofAnswer.Chain -> {
            val certificates = places(from.certificates) { blob(it) }
            FlatProofAnswer.startProofAnswer(to)
            FlatProofAnswer.addVariant(to, FlatProofAnswerVariant.Chain)
            FlatProofAnswer.addCertificates(to, certificates)
            FlatProofAnswer.endProofAnswer(to)
        }
    }

    fun approvalKeyIs(from: ApprovalKeyIs): Int = when (from) {
        is ApprovalKeyIs.There -> {
            val key = bytes(from.key)
            val chain = places(from.chain) { blob(it) }
            FlatApprovalKeyIs.startApprovalKeyIs(to)
            FlatApprovalKeyIs.addVariant(to, FlatApprovalKeyIsVariant.There)
            FlatApprovalKeyIs.addKey(to, key)
            FlatApprovalKeyIs.addChain(to, chain)
            FlatApprovalKeyIs.endApprovalKeyIs(to)
        }
        ApprovalKeyIs.Missing -> {
            FlatApprovalKeyIs.startApprovalKeyIs(to)
            FlatApprovalKeyIs.addVariant(to, FlatApprovalKeyIsVariant.Missing)
            FlatApprovalKeyIs.endApprovalKeyIs(to)
        }
        ApprovalKeyIs.NoScreenLock -> {
            FlatApprovalKeyIs.startApprovalKeyIs(to)
            FlatApprovalKeyIs.addVariant(to, FlatApprovalKeyIsVariant.NoScreenLock)
            FlatApprovalKeyIs.endApprovalKeyIs(to)
        }
    }

    fun androidEnd(from: AndroidEnd): Int = when (from) {
        is AndroidEnd.Passkey -> {
            val credential = bytes(from.credential)
            val gave = passkeyGave(from.gave)
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.Passkey)
            FlatAndroidEnd.addCredential(to, credential)
            FlatAndroidEnd.addGave(to, gave)
            FlatAndroidEnd.endAndroidEnd(to)
        }
        AndroidEnd.NoneThere -> {
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.NoneThere)
            FlatAndroidEnd.endAndroidEnd(to)
        }
        AndroidEnd.NotOnThisPhone -> {
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.NotOnThisPhone)
            FlatAndroidEnd.endAndroidEnd(to)
        }
        AndroidEnd.Saved -> {
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.Saved)
            FlatAndroidEnd.endAndroidEnd(to)
        }
        is AndroidEnd.Opened -> {
            val bytes = bytes(from.bytes.bytes)
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.Opened)
            FlatAndroidEnd.addBytes(to, bytes)
            FlatAndroidEnd.endAndroidEnd(to)
        }
        AndroidEnd.Cancelled -> {
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.Cancelled)
            FlatAndroidEnd.endAndroidEnd(to)
        }
        AndroidEnd.Failed -> {
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.Failed)
            FlatAndroidEnd.endAndroidEnd(to)
        }
    }

    fun passkeyGave(from: PasskeyGave): Int = when (from) {
        is PasskeyGave.Value -> {
            val bytes = bytes(from.bytes.bytes)
            FlatPasskeyGave.startPasskeyGave(to)
            FlatPasskeyGave.addVariant(to, FlatPasskeyGaveVariant.Value)
            FlatPasskeyGave.addBytes(to, bytes)
            FlatPasskeyGave.endPasskeyGave(to)
        }
        PasskeyGave.Nothing -> {
            FlatPasskeyGave.startPasskeyGave(to)
            FlatPasskeyGave.addVariant(to, FlatPasskeyGaveVariant.Nothing)
            FlatPasskeyGave.endPasskeyGave(to)
        }
        PasskeyGave.CannotLock -> {
            FlatPasskeyGave.startPasskeyGave(to)
            FlatPasskeyGave.addVariant(to, FlatPasskeyGaveVariant.CannotLock)
            FlatPasskeyGave.endPasskeyGave(to)
        }
    }

    fun layout(from: Layout): Int = when (from) {
        Layout.One -> {
            FlatLayout.startLayout(to)
            FlatLayout.addVariant(to, FlatLayoutVariant.One)
            FlatLayout.endLayout(to)
        }
        is Layout.Desk -> {
            FlatLayout.startLayout(to)
            FlatLayout.addVariant(to, FlatLayoutVariant.Desk)
            FlatLayout.addAtChat(to, from.atChat)
            FlatLayout.endLayout(to)
        }
    }

    fun signal(from: Signal): Int = when (from) {
        is Signal.Front -> {
            val onScreen = places(from.onScreen) { text(it) }
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Front)
            FlatSignal.addOnScreen(to, onScreen)
            FlatSignal.endSignal(to)
        }
        Signal.Back -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Back)
            FlatSignal.endSignal(to)
        }
        is Signal.Network -> {
            val network = from.network?.let { phoneNetwork(it) } ?: 0
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Network)
            FlatSignal.addNetwork(to, network)
            FlatSignal.endSignal(to)
        }
        is Signal.Metered -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Metered)
            FlatSignal.addIsMetered(to, from.isMetered)
            FlatSignal.endSignal(to)
        }
        Signal.TimeChanged -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.TimeChanged)
            FlatSignal.endSignal(to)
        }
        is Signal.LocalNetwork -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.LocalNetwork)
            FlatSignal.addIsAllowed(to, from.isAllowed)
            FlatSignal.endSignal(to)
        }
        is Signal.Alerts -> {
            val how = alertsAre(from.how)
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Alerts)
            FlatSignal.addHow(to, how)
            FlatSignal.endSignal(to)
        }
        Signal.AccountAlert -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.AccountAlert)
            FlatSignal.endSignal(to)
        }
        is Signal.ReviewAlert -> {
            val review = text(from.review.text)
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.ReviewAlert)
            FlatSignal.addReview(to, review)
            FlatSignal.endSignal(to)
        }
        Signal.WorkEnds -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.WorkEnds)
            FlatSignal.endSignal(to)
        }
        Signal.LowMemory -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.LowMemory)
            FlatSignal.endSignal(to)
        }
        Signal.Locked -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Locked)
            FlatSignal.endSignal(to)
        }
        Signal.Unlocked -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Unlocked)
            FlatSignal.endSignal(to)
        }
        is Signal.Sizes -> {
            val sizes = sizes(from.sizes)
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Sizes)
            FlatSignal.addSizes(to, sizes)
            FlatSignal.endSignal(to)
        }
        is Signal.PictureGone -> {
            val file = text(from.file)
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.PictureGone)
            FlatSignal.addFile(to, file)
            FlatSignal.endSignal(to)
        }
        is Signal.DocumentGone -> {
            val name = text(from.name)
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.DocumentGone)
            FlatSignal.addName(to, name)
            FlatSignal.endSignal(to)
        }
        is Signal.Call -> {
            val report = callReport(from.report)
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Call)
            FlatSignal.addReport(to, report)
            FlatSignal.endSignal(to)
        }
    }

    fun alertsAre(from: AlertsAre): Int = when (from) {
        is AlertsAre.Address -> {
            val address = text(from.address.text)
            FlatAlertsAre.startAlertsAre(to)
            FlatAlertsAre.addVariant(to, FlatAlertsAreVariant.Address)
            FlatAlertsAre.addAddress(to, address)
            FlatAlertsAre.endAlertsAre(to)
        }
        AlertsAre.NotAllowed -> {
            FlatAlertsAre.startAlertsAre(to)
            FlatAlertsAre.addVariant(to, FlatAlertsAreVariant.NotAllowed)
            FlatAlertsAre.endAlertsAre(to)
        }
        AlertsAre.NotAvailable -> {
            FlatAlertsAre.startAlertsAre(to)
            FlatAlertsAre.addVariant(to, FlatAlertsAreVariant.NotAvailable)
            FlatAlertsAre.endAlertsAre(to)
        }
    }

    fun callReport(from: CallReport): Int = when (from) {
        is CallReport.Shown -> {
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Shown)
            FlatCallReport.addOn(to, from.on)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Ready -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Ready)
            FlatCallReport.addCall(to, call)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.NotReady -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.NotReady)
            FlatCallReport.addCall(to, call)
            FlatCallReport.addHindrance(to, from.hindrance.ordinal)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Offer -> {
            val call = callNumber(from.call)
            val sdp = from.sdp?.let { text(it.text) } ?: 0
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Offer)
            FlatCallReport.addCall(to, call)
            FlatCallReport.addSdp(to, sdp)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Active -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Active)
            FlatCallReport.addCall(to, call)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.OnHold -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.OnHold)
            FlatCallReport.addCall(to, call)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Lost -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Lost)
            FlatCallReport.addCall(to, call)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.SoundFailed -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.SoundFailed)
            FlatCallReport.addCall(to, call)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Provider -> {
            val call = callNumber(from.call)
            val message = bytes(from.message.bytes)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Provider)
            FlatCallReport.addCall(to, call)
            FlatCallReport.addMessage(to, message)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Closed -> {
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Closed)
            FlatCallReport.addClose(to, from.close.number)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Told -> {
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Told)
            FlatCallReport.addSay(to, from.say.number)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Heard -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Heard)
            FlatCallReport.addCall(to, call)
            FlatCallReport.addSide(to, from.side.ordinal)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.CameraOn -> {
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.CameraOn)
            FlatCallReport.addCamera(to, from.camera.number)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.CameraOff -> {
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.CameraOff)
            FlatCallReport.addCamera(to, from.camera.number)
            FlatCallReport.addWhy(to, from.why.ordinal)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Mute -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Mute)
            FlatCallReport.addCall(to, call)
            FlatCallReport.addOn(to, from.on)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.HangUp -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.HangUp)
            FlatCallReport.addCall(to, call)
            FlatCallReport.endCallReport(to)
        }
    }

    fun arrived(from: Arrived): Int {
        val what = came(from.what)
        val onScreen = places(from.onScreen) { text(it) }
        FlatArrived.startArrived(to)
        FlatArrived.addWhat(to, what)
        FlatArrived.addOnScreen(to, onScreen)
        return FlatArrived.endArrived(to)
    }

    fun came(from: Came): Int = when (from) {
        is Came.Message -> {
            val fields = places(from.fields) { pairOfTextAndText(it) }
            FlatCame.startCame(to)
            FlatCame.addVariant(to, FlatCameVariant.Message)
            FlatCame.addFields(to, fields)
            FlatCame.endCame(to)
        }
        Came.Dropped -> {
            FlatCame.startCame(to)
            FlatCame.addVariant(to, FlatCameVariant.Dropped)
            FlatCame.endCame(to)
        }
    }

    private fun pairOfComputerKeyAndInProgramsProgram(from: Pair<ComputerKey, ProgramOfPrograms>): Int {
        val first = text(from.first.text)
        val second = inProgramsProgram(from.second)
        FlatPairOfComputerKeyAndInProgramsProgram.startPairOfComputerKeyAndInProgramsProgram(to)
        FlatPairOfComputerKeyAndInProgramsProgram.addFirst(to, first)
        FlatPairOfComputerKeyAndInProgramsProgram.addSecond(to, second)
        return FlatPairOfComputerKeyAndInProgramsProgram.endPairOfComputerKeyAndInProgramsProgram(to)
    }

    private fun pairOfTextAndInChangesFormAnswer(from: Pair<String, FormAnswerOfChanges>): Int {
        val first = text(from.first)
        val second = inChangesFormAnswer(from.second)
        FlatPairOfTextAndInChangesFormAnswer.startPairOfTextAndInChangesFormAnswer(to)
        FlatPairOfTextAndInChangesFormAnswer.addFirst(to, first)
        FlatPairOfTextAndInChangesFormAnswer.addSecond(to, second)
        return FlatPairOfTextAndInChangesFormAnswer.endPairOfTextAndInChangesFormAnswer(to)
    }

    private fun pairOfTextAndText(from: Pair<String, String>): Int {
        val first = text(from.first)
        val second = text(from.second)
        FlatPairOfTextAndText.startPairOfTextAndText(to)
        FlatPairOfTextAndText.addFirst(to, first)
        FlatPairOfTextAndText.addSecond(to, second)
        return FlatPairOfTextAndText.endPairOfTextAndText(to)
    }

    private fun pairOfU32AndU32(from: Pair<Long, Long>): Int {
        FlatPairOfU32AndU32.startPairOfU32AndU32(to)
        FlatPairOfU32AndU32.addFirst(to, from.first)
        FlatPairOfU32AndU32.addSecond(to, from.second)
        return FlatPairOfU32AndU32.endPairOfU32AndU32(to)
    }
}
