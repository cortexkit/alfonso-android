// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.AlertsAre
import io.cortexkit.alfonso.bridge.AndroidEnd
import io.cortexkit.alfonso.bridge.Answer
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.ApprovalKeyIs
import io.cortexkit.alfonso.bridge.Arrived
import io.cortexkit.alfonso.bridge.BellOrder
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallReport
import io.cortexkit.alfonso.bridge.Came
import io.cortexkit.alfonso.bridge.Command
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Computers
import io.cortexkit.alfonso.bridge.Config
import io.cortexkit.alfonso.bridge.DockCommand
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FileField
import io.cortexkit.alfonso.bridge.FilterValue
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Json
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
import io.cortexkit.alfonso.bridge.OnLeaving
import io.cortexkit.alfonso.bridge.OnMessage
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
import io.cortexkit.alfonso.bridge.PushAddress
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.RowsFrom
import io.cortexkit.alfonso.bridge.SavedForm
import io.cortexkit.alfonso.bridge.Selected
import io.cortexkit.alfonso.bridge.ShareTo
import io.cortexkit.alfonso.bridge.Shared
import io.cortexkit.alfonso.bridge.Signal
import io.cortexkit.alfonso.bridge.Sizes
import io.cortexkit.alfonso.bridge.StorageRow
import io.cortexkit.alfonso.bridge.ToFonso
import io.cortexkit.alfonso.bridge.ToShare
import io.cortexkit.alfonso.bridge.TypedSecret
import io.cortexkit.alfonso.bridge.VaultCode
import io.cortexkit.alfonso.bridge.VersionShows
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.WaitsKey
import io.cortexkit.alfonso.bridge.WipedBytes
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.approval.Allow as AllowOfApproval
import io.cortexkit.alfonso.bridge.approval.Checked as CheckedOfApproval
import io.cortexkit.alfonso.bridge.approval.ChoicesVersion as ChoicesVersionOfApproval
import io.cortexkit.alfonso.bridge.approval.NoCheck as NoCheckOfApproval
import io.cortexkit.alfonso.bridge.approval.RowsId as RowsIdOfApproval
import io.cortexkit.alfonso.bridge.approval.Tap as TapOfApproval
import io.cortexkit.alfonso.bridge.approval.TextId as TextIdOfApproval
import io.cortexkit.alfonso.bridge.approval.Version as VersionOfApproval
import io.cortexkit.alfonso.bridge.automations.Action as ActionOfAutomations
import io.cortexkit.alfonso.bridge.automations.AutomationKey as AutomationKeyOfAutomations
import io.cortexkit.alfonso.bridge.automations.Filter as FilterOfAutomations
import io.cortexkit.alfonso.bridge.automations.GroupKey as GroupKeyOfAutomations
import io.cortexkit.alfonso.bridge.automations.QuestionId as QuestionIdOfAutomations
import io.cortexkit.alfonso.bridge.automations.View as ViewOfAutomations
import io.cortexkit.alfonso.bridge.automations.Which as WhichOfAutomations
import io.cortexkit.alfonso.bridge.budgets.ShortList as ShortListOfBudgets
import io.cortexkit.alfonso.bridge.call.CameraId as CameraIdOfCall
import io.cortexkit.alfonso.bridge.call.CameraTrouble as CameraTroubleOfCall
import io.cortexkit.alfonso.bridge.call.CloseId as CloseIdOfCall
import io.cortexkit.alfonso.bridge.call.Hindrance as HindranceOfCall
import io.cortexkit.alfonso.bridge.call.Message as MessageOfCall
import io.cortexkit.alfonso.bridge.call.SayId as SayIdOfCall
import io.cortexkit.alfonso.bridge.call.Sdp as SdpOfCall
import io.cortexkit.alfonso.bridge.call.Side as SideOfCall
import io.cortexkit.alfonso.bridge.catalog.Filter as FilterOfCatalog
import io.cortexkit.alfonso.bridge.catalog.PackageId as PackageIdOfCatalog
import io.cortexkit.alfonso.bridge.catalog.SwitchId as SwitchIdOfCatalog
import io.cortexkit.alfonso.bridge.catalog.View as ViewOfCatalog
import io.cortexkit.alfonso.bridge.changes.AgreeToPost as AgreeToPostOfChanges
import io.cortexkit.alfonso.bridge.changes.AnswerQuestion as AnswerQuestionOfChanges
import io.cortexkit.alfonso.bridge.changes.Answers as AnswersOfChanges
import io.cortexkit.alfonso.bridge.changes.Approve as ApproveOfChanges
import io.cortexkit.alfonso.bridge.changes.CardAnswer as CardAnswerOfChanges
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
import io.cortexkit.alfonso.bridge.changes.MuteScope as MuteScopeOfChanges
import io.cortexkit.alfonso.bridge.changes.MuteTime as MuteTimeOfChanges
import io.cortexkit.alfonso.bridge.changes.NotGranted as NotGrantedOfChanges
import io.cortexkit.alfonso.bridge.changes.Notes as NotesOfChanges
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
import io.cortexkit.alfonso.bridge.changes.Words as WordsOfChanges
import io.cortexkit.alfonso.bridge.chat.Aim as AimOfChat
import io.cortexkit.alfonso.bridge.chat.AllOf as AllOfOfChat
import io.cortexkit.alfonso.bridge.chat.FileKey as FileKeyOfChat
import io.cortexkit.alfonso.bridge.chat.FileOpens as FileOpensOfChat
import io.cortexkit.alfonso.bridge.chat.Goal as GoalOfChat
import io.cortexkit.alfonso.bridge.chat.Level as LevelOfChat
import io.cortexkit.alfonso.bridge.chat.Window as WindowOfChat
import io.cortexkit.alfonso.bridge.commands.CommandKey as CommandKeyOfCommands
import io.cortexkit.alfonso.bridge.commands.Given as GivenOfCommands
import io.cortexkit.alfonso.bridge.commands.PreviewId as PreviewIdOfCommands
import io.cortexkit.alfonso.bridge.connections.ConnectionKey as ConnectionKeyOfConnections
import io.cortexkit.alfonso.bridge.connections.Edit as EditOfConnections
import io.cortexkit.alfonso.bridge.connections.Effect as EffectOfConnections
import io.cortexkit.alfonso.bridge.connections.RuleEffect as RuleEffectOfConnections
import io.cortexkit.alfonso.bridge.connections.Seen as SeenOfConnections
import io.cortexkit.alfonso.bridge.connections.Stamp as StampOfConnections
import io.cortexkit.alfonso.bridge.connections.TargetKind as TargetKindOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolKey as ToolKeyOfConnections
import io.cortexkit.alfonso.bridge.connections.UseId as UseIdOfConnections
import io.cortexkit.alfonso.bridge.deletion.HoldId as HoldIdOfDeletion
import io.cortexkit.alfonso.bridge.details.Tab as TabOfDetails
import io.cortexkit.alfonso.bridge.details.WorkKey as WorkKeyOfDetails
import io.cortexkit.alfonso.bridge.details.WorkKind as WorkKindOfDetails
import io.cortexkit.alfonso.bridge.devices.Button as ButtonOfDevices
import io.cortexkit.alfonso.bridge.devices.CardId as CardIdOfDevices
import io.cortexkit.alfonso.bridge.devices.Kind as KindOfDevices
import io.cortexkit.alfonso.bridge.devices.Tap as TapOfDevices
import io.cortexkit.alfonso.bridge.devices.Typed as TypedOfDevices
import io.cortexkit.alfonso.bridge.devices.Version as VersionOfDevices
import io.cortexkit.alfonso.bridge.documents.Chat as ChatOfDocuments
import io.cortexkit.alfonso.bridge.documents.Opening as OpeningOfDocuments
import io.cortexkit.alfonso.bridge.documents.Opens as OpensOfDocuments
import io.cortexkit.alfonso.bridge.documents.Piece as PieceOfDocuments
import io.cortexkit.alfonso.bridge.documents.Source as SourceOfDocuments
import io.cortexkit.alfonso.bridge.documents.Spot as SpotOfDocuments
import io.cortexkit.alfonso.bridge.documents.Within as WithinOfDocuments
import io.cortexkit.alfonso.bridge.features.ConnectionsAt as ConnectionsAtOfFeatures
import io.cortexkit.alfonso.bridge.features.ContextView as ContextViewOfFeatures
import io.cortexkit.alfonso.bridge.features.Drawn as DrawnOfFeatures
import io.cortexkit.alfonso.bridge.features.Input as InputOfFeatures
import io.cortexkit.alfonso.bridge.features.OnArtifacts as OnArtifactsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnAutomations as OnAutomationsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnBudgets as OnBudgetsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnCatalog as OnCatalogOfFeatures
import io.cortexkit.alfonso.bridge.features.OnConnections as OnConnectionsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnContext as OnContextOfFeatures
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
import io.cortexkit.alfonso.bridge.flat.Blob as FlatBlob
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
import io.cortexkit.alfonso.bridge.folders.RowKey as RowKeyOfFolders
import io.cortexkit.alfonso.bridge.folders.SheetId as SheetIdOfFolders
import io.cortexkit.alfonso.bridge.hiring.Field as FieldOfHiring
import io.cortexkit.alfonso.bridge.hiring.PersonaPreview as PersonaPreviewOfHiring
import io.cortexkit.alfonso.bridge.hiring.Words as WordsOfHiring
import io.cortexkit.alfonso.bridge.history.QuestionId as QuestionIdOfHistory
import io.cortexkit.alfonso.bridge.history.Whose as WhoseOfHistory
import io.cortexkit.alfonso.bridge.install.Asked as AskedOfInstall
import io.cortexkit.alfonso.bridge.install.ChoicesVersion as ChoicesVersionOfInstall
import io.cortexkit.alfonso.bridge.install.PackageKind as PackageKindOfInstall
import io.cortexkit.alfonso.bridge.install.Version as VersionOfInstall
import io.cortexkit.alfonso.bridge.install.What as WhatOfInstall
import io.cortexkit.alfonso.bridge.join.Address as AddressOfJoin
import io.cortexkit.alfonso.bridge.join.AndroidAnswer as AndroidAnswerOfJoin
import io.cortexkit.alfonso.bridge.join.GivenNames as GivenNamesOfJoin
import io.cortexkit.alfonso.bridge.join.OfferId as OfferIdOfJoin
import io.cortexkit.alfonso.bridge.join.Secret as SecretOfJoin
import io.cortexkit.alfonso.bridge.join.SignInWith as SignInWithOfJoin
import io.cortexkit.alfonso.bridge.journey.Stamp as StampOfJourney
import io.cortexkit.alfonso.bridge.makeup.PreviewTab as PreviewTabOfMakeup
import io.cortexkit.alfonso.bridge.makeup.SkillWish as SkillWishOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Tab as TabOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Tap as TapOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Use as UseOfMakeup
import io.cortexkit.alfonso.bridge.makeup.Way as WayOfMakeup
import io.cortexkit.alfonso.bridge.members.Did as DidOfMembers
import io.cortexkit.alfonso.bridge.members.Draft as DraftOfMembers
import io.cortexkit.alfonso.bridge.members.Joins as JoinsOfMembers
import io.cortexkit.alfonso.bridge.members.Look as LookOfMembers
import io.cortexkit.alfonso.bridge.members.Named as NamedOfMembers
import io.cortexkit.alfonso.bridge.members.Open as OpenOfMembers
import io.cortexkit.alfonso.bridge.notes.Document as DocumentOfNotes
import io.cortexkit.alfonso.bridge.notes.Draft as DraftOfNotes
import io.cortexkit.alfonso.bridge.notes.DraftId as DraftIdOfNotes
import io.cortexkit.alfonso.bridge.notes.Field as FieldOfNotes
import io.cortexkit.alfonso.bridge.notes.Marks as MarksOfNotes
import io.cortexkit.alfonso.bridge.notes.NoteKey as NoteKeyOfNotes
import io.cortexkit.alfonso.bridge.notes.ReviewId as ReviewIdOfNotes
import io.cortexkit.alfonso.bridge.notes.SetNumber as SetNumberOfNotes
import io.cortexkit.alfonso.bridge.notes.Writes as WritesOfNotes
import io.cortexkit.alfonso.bridge.notices.Does as DoesOfNotices
import io.cortexkit.alfonso.bridge.notices.MuteKey as MuteKeyOfNotices
import io.cortexkit.alfonso.bridge.notices.NoticeKey as NoticeKeyOfNotices
import io.cortexkit.alfonso.bridge.outbox.FileId as FileIdOfOutbox
import io.cortexkit.alfonso.bridge.outbox.MessageId as MessageIdOfOutbox
import io.cortexkit.alfonso.bridge.panel.OnPanel as OnPanelOfPanel
import io.cortexkit.alfonso.bridge.panel.Speed as SpeedOfPanel
import io.cortexkit.alfonso.bridge.permissions.HolderKey as HolderKeyOfPermissions
import io.cortexkit.alfonso.bridge.permissions.QuestionId as QuestionIdOfPermissions
import io.cortexkit.alfonso.bridge.permissions.RowKey as RowKeyOfPermissions
import io.cortexkit.alfonso.bridge.profile.Change as ChangeOfProfile
import io.cortexkit.alfonso.bridge.profile.ReplyLength as ReplyLengthOfProfile
import io.cortexkit.alfonso.bridge.profile.Scope as ScopeOfProfile
import io.cortexkit.alfonso.bridge.profile.ScopeKind as ScopeKindOfProfile
import io.cortexkit.alfonso.bridge.profile.Technical as TechnicalOfProfile
import io.cortexkit.alfonso.bridge.programs.Button as ButtonOfPrograms
import io.cortexkit.alfonso.bridge.programs.CardId as CardIdOfPrograms
import io.cortexkit.alfonso.bridge.programs.PageId as PageIdOfPrograms
import io.cortexkit.alfonso.bridge.programs.Program as ProgramOfPrograms
import io.cortexkit.alfonso.bridge.programs.Shown as ShownOfPrograms
import io.cortexkit.alfonso.bridge.project.Kind as KindOfProject
import io.cortexkit.alfonso.bridge.project.Mark as MarkOfProject
import io.cortexkit.alfonso.bridge.project.Pack as PackOfProject
import io.cortexkit.alfonso.bridge.project.PackId as PackIdOfProject
import io.cortexkit.alfonso.bridge.project.QuestionId as QuestionIdOfProject
import io.cortexkit.alfonso.bridge.project.Subject as SubjectOfProject
import io.cortexkit.alfonso.bridge.question.Attachment as AttachmentOfQuestion
import io.cortexkit.alfonso.bridge.question.AttachmentKind as AttachmentKindOfQuestion
import io.cortexkit.alfonso.bridge.question.DecimalMark as DecimalMarkOfQuestion
import io.cortexkit.alfonso.bridge.question.Field as FieldOfQuestion
import io.cortexkit.alfonso.bridge.question.Opens as OpensOfQuestion
import io.cortexkit.alfonso.bridge.question.PhotosOf as PhotosOfOfQuestion
import io.cortexkit.alfonso.bridge.question.QuestionText as QuestionTextOfQuestion
import io.cortexkit.alfonso.bridge.quotas.AccountKey as AccountKeyOfQuotas
import io.cortexkit.alfonso.bridge.quotas.ResetKind as ResetKindOfQuotas
import io.cortexkit.alfonso.bridge.recovery.PageId as PageIdOfRecovery
import io.cortexkit.alfonso.bridge.recovery.Touch as TouchOfRecovery
import io.cortexkit.alfonso.bridge.rooms.RowKey as RowKeyOfRooms
import io.cortexkit.alfonso.bridge.secrets.CardKey as CardKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Edit as EditOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Field as FieldOfSecrets
import io.cortexkit.alfonso.bridge.secrets.FieldName as FieldNameOfSecrets
import io.cortexkit.alfonso.bridge.secrets.PlaceKind as PlaceKindOfSecrets
import io.cortexkit.alfonso.bridge.secrets.RowKey as RowKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SavingId as SavingIdOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SecretKind as SecretKindOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SheetId as SheetIdOfSecrets
import io.cortexkit.alfonso.bridge.setup.ApplyButton as ApplyButtonOfSetup
import io.cortexkit.alfonso.bridge.setup.Model as ModelOfSetup
import io.cortexkit.alfonso.bridge.setup.Place as PlaceOfSetup
import io.cortexkit.alfonso.bridge.setup.QuestionId as QuestionIdOfSetup
import io.cortexkit.alfonso.bridge.setup.QuietKind as QuietKindOfSetup
import io.cortexkit.alfonso.bridge.setup.Until as UntilOfSetup
import io.cortexkit.alfonso.bridge.setup.Zone as ZoneOfSetup
import io.cortexkit.alfonso.bridge.setup.ZoneChange as ZoneChangeOfSetup
import io.cortexkit.alfonso.bridge.shells.Choice as ChoiceOfShells
import io.cortexkit.alfonso.bridge.signins.Action as ActionOfSignins
import io.cortexkit.alfonso.bridge.signins.Cost as CostOfSignins
import io.cortexkit.alfonso.bridge.signins.Place as PlaceOfSignins
import io.cortexkit.alfonso.bridge.signins.Seen as SeenOfSignins
import io.cortexkit.alfonso.bridge.signins.SheetId as SheetIdOfSignins
import io.cortexkit.alfonso.bridge.threads.OnThread as OnThreadOfThreads
import io.cortexkit.alfonso.bridge.verify.SheetId as SheetIdOfVerify
import io.cortexkit.alfonso.bridge.verify.Touch as TouchOfVerify
import io.cortexkit.alfonso.bridge.voice.RecordingId as RecordingIdOfVoice
import io.cortexkit.alfonso.bridge.words.Misled as MisledOfWords
import io.cortexkit.alfonso.bridge.words.Target as TargetOfWords
import io.cortexkit.alfonso.bridge.worker.Action as ActionOfWorker
import io.cortexkit.alfonso.bridge.worker.Loss as LossOfWorker

/**
 * Reads what goes to the core, so that a test can compare it with what Rust has made.
 *
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class UpReader {
    private val androidEndPasskeyGave = FlatPasskeyGave()
    private val answerApprovalKeyApprovalKeyKey = FlatApprovalKeyIs()
    private val answerCheckedChecked = FlatInApprovalChecked()
    private val answerForAFeatureEnd = FlatAndroidEnd()
    private val answerProofProofAnswer = FlatProofAnswer()
    private val answerSignInAnswer = FlatInJoinAndroidAnswer()
    private val answerSmallerFile = FlatInFilesFile()
    private val approvalKeyIsThereChain = FlatBlob()
    private val arrivedWhat = FlatCame()
    private val callReportActiveCall = FlatCallNumber()
    private val callReportHangUpCall = FlatCallNumber()
    private val callReportHeardCall = FlatCallNumber()
    private val callReportLostCall = FlatCallNumber()
    private val callReportMuteCall = FlatCallNumber()
    private val callReportNotReadyCall = FlatCallNumber()
    private val callReportOfferCall = FlatCallNumber()
    private val callReportOnHoldCall = FlatCallNumber()
    private val callReportProviderCall = FlatCallNumber()
    private val callReportReadyCall = FlatCallNumber()
    private val callReportSoundFailedCall = FlatCallNumber()
    private val cameMessageFields = FlatPairOfTextAndText()
    private val commandKind = FlatKind()
    private val configNetwork = FlatPhoneNetwork()
    private val configOpen = FlatOpenPage()
    private val configPhone = FlatInJoinGivenNames()
    private val configSizes = FlatSizes()
    private val configView = FlatView()
    private val dockCommandFilterValue = FlatFilterValue()
    private val fileFieldDraftField = FlatField()
    private val inAutomationsGroupKeySingleAutomation = FlatInAutomationsAutomationKey()
    private val inAutomationsViewGroupGroup = FlatInAutomationsGroupKey()
    private val inAutomationsViewGroupsFilter = FlatInAutomationsFilter()
    private val inCatalogViewTop = FlatInCatalogPackageId()
    private val inChangesAnswerQuestionAnswer = FlatInChangesAnswers()
    private val inChangesAnswerQuestionPhotos = FlatInChangesPhoto()
    private val inChangesAnswersFormAnswers = FlatPairOfTextAndInChangesFormAnswer()
    private val inChangesClarifyPhotos = FlatInChangesPhoto()
    private val inChangesClearDndWhom = FlatInChangesWhom()
    private val inChangesCreateRoomMembers = FlatInChangesMember()
    private val inChangesFormAnswerOneChoice = FlatInChangesChoice()
    private val inChangesFormAnswerSeveralChoices = FlatInChangesChoice()
    private val inChangesInviteMember = FlatInChangesMember()
    private val inChangesKeepForLaterKeep = FlatInChangesKeep()
    private val inChangesNotGrantedCode = FlatVaultCode()
    private val inChangesOwedCardAllowedLeftOut = FlatInChangesNotGranted()
    private val inChangesOwedHerePerson = FlatPersonIs()
    private val inChangesOwedSenderKeysSecretIds = FlatPairOfTextAndText()
    private val inChangesRemoveMember = FlatInChangesMember()
    private val inChangesSetDndWhom = FlatInChangesWhom()
    private val inChangesTapAgreeToPostAgreeToPost = FlatInChangesAgreeToPost()
    private val inChangesTapAnswerAnswerQuestion = FlatInChangesAnswerQuestion()
    private val inChangesTapApproveApprove = FlatInChangesApprove()
    private val inChangesTapClarifyClarify = FlatInChangesClarify()
    private val inChangesTapClearDndClearDnd = FlatInChangesClearDnd()
    private val inChangesTapCreateRoomCreateRoom = FlatInChangesCreateRoom()
    private val inChangesTapDismissDismiss = FlatInChangesDismiss()
    private val inChangesTapEndRoomEndRoom = FlatInChangesEndRoom()
    private val inChangesTapInviteInvite = FlatInChangesInvite()
    private val inChangesTapKeepForLaterKeepForLater = FlatInChangesKeepForLater()
    private val inChangesTapLeaveLeave = FlatInChangesLeave()
    private val inChangesTapRemoveRemove = FlatInChangesRemove()
    private val inChangesTapRevokeRevoke = FlatInChangesRevoke()
    private val inChangesTapRunCommandRunCommand = FlatInChangesRunCommand()
    private val inChangesTapSetDndSetDnd = FlatInChangesSetDnd()
    private val inChangesTapStopStop = FlatInChangesStop()
    private val inChangesTapUnmuteUnmute = FlatInChangesUnmute()
    private val inChatAimAtGoal = FlatInChatGoal()
    private val inChatFileOpensBy = FlatInChatFileKey()
    private val inDetailsWorkKeyKind = FlatInDetailsWorkKind()
    private val inDocumentsOpeningSource = FlatInDocumentsSource()
    private val inDocumentsOpeningWithin = FlatInDocumentsWithin()
    private val inDocumentsOpensDocumentSource = FlatInDocumentsSource()
    private val inDocumentsSourceMediaChat = FlatInDocumentsChat()
    private val inDocumentsSpotPiece = FlatInDocumentsPiece()
    private val inDocumentsWithinChatChat = FlatInDocumentsChat()
    private val inFeaturesConnectionsAtHistoryOpenConnection = FlatInFeaturesOpenConnection()
    private val inFeaturesConnectionsAtOneOpenConnection = FlatInFeaturesOpenConnection()
    private val inFeaturesConnectionsAtToolsOpenConnection = FlatInFeaturesOpenConnection()
    private val inFeaturesInputArtifactsOnArtifacts = FlatInFeaturesOnArtifacts()
    private val inFeaturesInputAutomationsOnAutomations = FlatInFeaturesOnAutomations()
    private val inFeaturesInputBudgetsOnBudgets = FlatInFeaturesOnBudgets()
    private val inFeaturesInputCatalogOnCatalog = FlatInFeaturesOnCatalog()
    private val inFeaturesInputConnectionsOnConnections = FlatInFeaturesOnConnections()
    private val inFeaturesInputFoldersOnFolders = FlatInFeaturesOnFolders()
    private val inFeaturesInputHiringOnHiring = FlatInFeaturesOnHiring()
    private val inFeaturesInputHistoryOnHistory = FlatInFeaturesOnHistory()
    private val inFeaturesInputJourneyOnJourney = FlatInFeaturesOnJourney()
    private val inFeaturesInputMakeupOnMakeup = FlatInFeaturesOnMakeup()
    private val inFeaturesInputMakeupPreviewOnMakeupPreview = FlatInFeaturesOnMakeupPreview()
    private val inFeaturesInputMembersDid = FlatInMembersDid()
    private val inFeaturesInputNoticesDoes = FlatInNoticesDoes()
    private val inFeaturesInputPanelOnPanel = FlatInPanelOnPanel()
    private val inFeaturesInputProfileOnProfile = FlatInFeaturesOnProfile()
    private val inFeaturesInputProgramsOnPrograms = FlatInFeaturesOnPrograms()
    private val inFeaturesInputProjectOnProject = FlatInFeaturesOnProject()
    private val inFeaturesInputQuotasOnQuotas = FlatInFeaturesOnQuotas()
    private val inFeaturesInputReachOnReach = FlatInFeaturesOnReach()
    private val inFeaturesInputRecoveryOnRecovery = FlatInFeaturesOnRecovery()
    private val inFeaturesInputRunOnRun = FlatInFeaturesOnRun()
    private val inFeaturesInputSecretsOnSecrets = FlatInFeaturesOnSecrets()
    private val inFeaturesInputSetupOnSetup = FlatInFeaturesOnSetup()
    private val inFeaturesInputShellsOnShells = FlatInFeaturesOnShells()
    private val inFeaturesInputSignInsOnSignIns = FlatInFeaturesOnSignIns()
    private val inFeaturesInputThreadsOnThread = FlatInThreadsOnThread()
    private val inFeaturesInputVerifyOnVerify = FlatInFeaturesOnVerify()
    private val inFeaturesInputWorkerOnWorker = FlatInFeaturesOnWorker()
    private val inFeaturesOnAutomationsLookView = FlatInAutomationsView()
    private val inFeaturesOnAutomationsOpenSheetAutomation = FlatInAutomationsAutomationKey()
    private val inFeaturesOnAutomationsPressAutomation = FlatInAutomationsAutomationKey()
    private val inFeaturesOnCatalogInSightPackages = FlatInCatalogPackageId()
    private val inFeaturesOnCatalogLooksView = FlatInCatalogView()
    private val inFeaturesOnCatalogOpenPackagePackageIt = FlatInCatalogPackageId()
    private val inFeaturesOnCatalogReviewAsked = FlatInInstallAsked()
    private val inFeaturesOnCatalogYesDrawn = FlatInFeaturesDrawn()
    private val inFeaturesOnConnectionsChooseTool = FlatInConnectionsToolKey()
    private val inFeaturesOnConnectionsDraftEdit = FlatInConnectionsEdit()
    private val inFeaturesOnConnectionsGoesConnectionsAt = FlatInFeaturesConnectionsAt()
    private val inFeaturesOnConnectionsSwitchToolTool = FlatInConnectionsToolKey()
    private val inFeaturesOnMakeupChangesTap = FlatInMakeupTap()
    private val inFeaturesOnProfileSaveChange = FlatInProfileChange()
    private val inFeaturesOnProgramsInSightList = FlatInProgramsShown()
    private val inFeaturesOnProgramsOpenSheetProgram = FlatInProgramsProgram()
    private val inFeaturesOnProgramsRefusedRefusedMessage = FlatInFeaturesRefusedMessage()
    private val inFeaturesOnProjectChooseSubject = FlatInProjectSubject()
    private val inFeaturesOnQuotasHeldAccount = FlatInQuotasAccountKey()
    private val inFeaturesOnQuotasHeldKind = FlatInQuotasResetKind()
    private val inFeaturesOnQuotasOpenAccount = FlatInQuotasAccountKey()
    private val inFeaturesOnReachGoToReachAt = FlatInFeaturesReachAt()
    private val inFeaturesOnSecretsDeleteCard = FlatInSecretsCardKey()
    private val inFeaturesOnSecretsEditsEdit = FlatInSecretsEdit()
    private val inFeaturesOnSecretsKeepCard = FlatInSecretsCardKey()
    private val inFeaturesOnSecretsKeepOnCard = FlatInSecretsCardKey()
    private val inFeaturesOnSecretsRevokeRow = FlatInSecretsRowKey()
    private val inFeaturesOnSecretsShareCard = FlatInSecretsCardKey()
    private val inFeaturesOnSecretsTypesField = FlatInSecretsField()
    private val inFeaturesOnSetupChooseModelModel = FlatInSetupModel()
    private val inFeaturesOnSetupZoneZone = FlatInSetupZone()
    private val inFeaturesOnShellsLookAtPart = FlatInFeaturesPart()
    private val inFeaturesOnSignInsDoesAction = FlatInSigninsAction()
    private val inFeaturesOnSignInsDoesSeen = FlatInSigninsSeen()
    private val inFeaturesOnSignInsGoesSignInsAt = FlatInFeaturesSignInsAt()
    private val inFeaturesOnSignInsOpenCostSeen = FlatInSigninsSeen()
    private val inFeaturesOnSignInsOpenPlansSeen = FlatInSigninsSeen()
    private val inFeaturesOnSignInsOpenServiceKey = FlatInConnectionsConnectionKey()
    private val inFeaturesOnSignInsOpenVersionsSeen = FlatInSigninsSeen()
    private val inFeaturesOnWorkerConfirmLoss = FlatInWorkerLoss()
    private val inFeaturesOpenArtifactsOpenArtifacts = FlatInFeaturesOpenArtifacts()
    private val inFeaturesOpenAutomationsView = FlatInAutomationsView()
    private val inFeaturesOpenCatalogOpenCatalog = FlatInFeaturesOpenCatalog()
    private val inFeaturesOpenCatalogPackageIt = FlatInCatalogPackageId()
    private val inFeaturesOpenCatalogSheet = FlatInInstallAsked()
    private val inFeaturesOpenCatalogView = FlatInCatalogView()
    private val inFeaturesOpenConnectionKey = FlatInConnectionsConnectionKey()
    private val inFeaturesOpenConnectionsConnectionsAt = FlatInFeaturesConnectionsAt()
    private val inFeaturesOpenContextOpenContext = FlatInFeaturesOpenContext()
    private val inFeaturesOpenHiringOpenHiring = FlatInFeaturesOpenHiring()
    private val inFeaturesOpenHistoryOpenHistory = FlatInFeaturesOpenHistory()
    private val inFeaturesOpenJourneyOpenJourney = FlatInFeaturesOpenJourney()
    private val inFeaturesOpenMakeupOpenMakeup = FlatInFeaturesOpenMakeup()
    private val inFeaturesOpenMakeupPreviewOpenMakeupPreview = FlatInFeaturesOpenMakeupPreview()
    private val inFeaturesOpenMakeupPreviewPersona = FlatInHiringPersonaPreview()
    private val inFeaturesOpenMembersOpen = FlatInMembersOpen()
    private val inFeaturesOpenNoticesOneNotice = FlatInNoticesNoticeKey()
    private val inFeaturesOpenNoticesOpenNotices = FlatInFeaturesOpenNotices()
    private val inFeaturesOpenPanelOpenPanel = FlatInFeaturesOpenPanel()
    private val inFeaturesOpenProfileOpenProfile = FlatInFeaturesOpenProfile()
    private val inFeaturesOpenProgramsInSight = FlatInProgramsShown()
    private val inFeaturesOpenProgramsOpenPrograms = FlatInFeaturesOpenPrograms()
    private val inFeaturesOpenProgramsRefused = FlatInFeaturesRefusedMessage()
    private val inFeaturesOpenProgramsSheet = FlatPairOfComputerKeyAndInProgramsProgram()
    private val inFeaturesOpenProjectOpenProject = FlatInFeaturesOpenProject()
    private val inFeaturesOpenQuotasAccount = FlatInQuotasAccountKey()
    private val inFeaturesOpenQuotasOpenQuotas = FlatInFeaturesOpenQuotas()
    private val inFeaturesOpenReachAt = FlatInFeaturesReachAt()
    private val inFeaturesOpenReachOpenReach = FlatInFeaturesOpenReach()
    private val inFeaturesOpenRecoveryOpenRecovery = FlatInFeaturesOpenRecovery()
    private val inFeaturesOpenRunOpenRun = FlatInFeaturesOpenRun()
    private val inFeaturesOpenSecretsOpenSecrets = FlatInFeaturesOpenSecrets()
    private val inFeaturesOpenSetupOpenSetup = FlatInFeaturesOpenSetup()
    private val inFeaturesOpenSetupZone = FlatInSetupZone()
    private val inFeaturesOpenShellsOpenShells = FlatInFeaturesOpenShells()
    private val inFeaturesOpenSignInsSignInsAt = FlatInFeaturesSignInsAt()
    private val inFeaturesOpenThreadsOpenThread = FlatInFeaturesOpenThread()
    private val inFeaturesOpenVerifyOpenVerify = FlatInFeaturesOpenVerify()
    private val inFeaturesOpenWorkerOpenWorker = FlatInFeaturesOpenWorker()
    private val inFeaturesOpenWorkerWork = FlatInDetailsWorkKey()
    private val inFeaturesSignInsAtAccessPlace = FlatInSigninsPlace()
    private val inFeaturesSignInsAtComputersPlace = FlatInSigninsPlace()
    private val inFeaturesSignInsAtOnePlace = FlatInSigninsPlace()
    private val inHiringPersonaPreviewInfo = FlatPersonaInfo()
    private val inInstallAskedKind = FlatInInstallPackageKind()
    private val inInstallAskedWhat = FlatInInstallWhat()
    private val inMakeupTapSkillWish = FlatInMakeupSkillWish()
    private val inMembersDraftFonsos = FlatInMembersNamed()
    private val inMembersOpenNewRoomDraft = FlatInMembersDraft()
    private val inNoticesDoesDismissNotice = FlatInNoticesNoticeKey()
    private val inNoticesDoesMuteNotice = FlatInNoticesNoticeKey()
    private val inNoticesDoesOpenNotice = FlatInNoticesNoticeKey()
    private val inNoticesDoesUnmuteMute = FlatInNoticesMuteKey()
    private val inPanelOnPanelTapsSpeedSpeed = FlatInPanelSpeed()
    private val inProfileChangeKnowsScope = FlatInProfileScope()
    private val inProjectPackId = FlatInProjectPackId()
    private val inProjectSubjectKindKind = FlatInProjectKind()
    private val inProjectSubjectPackPack = FlatInProjectPack()
    private val inQuestionAttachmentKind = FlatInQuestionAttachmentKind()
    private val inQuestionAttachmentOpens = FlatInQuestionOpens()
    private val inQuestionAttachmentPixels = FlatPairOfU32AndU32()
    private val inSecretsFieldPartFieldName = FlatInSecretsFieldName()
    private val inSetupZoneChanges = FlatInSetupZoneChange()
    private val inSigninsSeenPlace = FlatInSigninsPlace()
    private val inWordsTargetWebMisled = FlatInWordsMisled()
    private val kindAccountAccountWhat = FlatOnAccount()
    private val kindAddFileAddFileField = FlatFileField()
    private val kindAddFileFile = FlatInFilesFile()
    private val kindAnswerAnswer = FlatAnswer()
    private val kindCallCall = FlatCallNumber()
    private val kindCallCallWhat = FlatOnCall()
    private val kindDockDockCommand = FlatDockCommand()
    private val kindDraftField = FlatField()
    private val kindFeatureFeatureWhat = FlatOnFeature()
    private val kindJoiningJoiningWhat = FlatOnJoining()
    private val kindLayoutLayout = FlatLayout()
    private val kindOnDetailsWhat = FlatOnDetails()
    private val kindOnPageInput = FlatPageInput()
    private val kindOnRecordOnRecordWhat = FlatOnRecord()
    private val kindOnRoomOnRoomWhat = FlatOnRoom()
    private val kindOpenPage = FlatOpenPage()
    private val kindOweOwed = FlatInChangesOwed()
    private val kindPostPost = FlatPost()
    private val kindReadDraftField = FlatField()
    private val kindRemoveFileRemoveFileField = FlatFileField()
    private val kindSendMessage = FlatToFonso()
    private val kindShareShare = FlatToShare()
    private val kindShowView = FlatView()
    private val kindStageFile = FlatInFilesFile()
    private val kindTapTap = FlatInChangesTap()
    private val kindVoiceVoiceWhat = FlatOnVoice()
    private val linkInChatChat = FlatInDocumentsChat()
    private val onAccountCancelDeletionDeletion = FlatInDevicesCardId()
    private val onAccountDeleteWhat = FlatOnDeleting()
    private val onApprovalAllowAllow = FlatInApprovalAllow()
    private val onApprovalSendTap = FlatInApprovalTap()
    private val onApprovalTapTap = FlatInApprovalTap()
    private val onCardTapTap = FlatInDevicesTap()
    private val onChatLookForGoal = FlatInChatGoal()
    private val onChatSeesWindow = FlatInChatWindow()
    private val onCommandsPickCommand = FlatInCommandsCommandKey()
    private val onCommandsSetGiven = FlatInCommandsGiven()
    private val onDeletingSignInWay = FlatInJoinSignInWith()
    private val onDetailsCardWork = FlatInDetailsWorkKey()
    private val onDetailsChooseKind = FlatInDetailsWorkKind()
    private val onDocumentRowsFrom = FlatRowsFrom()
    private val onFeatureInputInput = FlatInFeaturesInput()
    private val onFeatureOpenPage = FlatInFeaturesOpen()
    private val onFeatureWaitsWaits = FlatWaitsKey()
    private val onJoiningSignInWay = FlatInJoinSignInWith()
    private val onNotesBeginOn = FlatSelected()
    private val onNotesDiscardDraft = FlatInNotesDraft()
    private val onNotesTypedField = FlatInNotesField()
    private val onPermissionsLookForm = FlatPermissionsForm()
    private val onPermissionsPressConfirmAllHolder = FlatInPermissionsHolderKey()
    private val onQuestionTypedField = FlatInQuestionField()
    private val onRoomNearBeside = FlatInRoomsRowKey()
    private val onRoomNearOnScreen = FlatInRoomsRowKey()
    private val onStepLinesFrom = FlatRowsFrom()
    private val onVoiceBeginField = FlatWritingField()
    private val openChatAim = FlatInChatAim()
    private val openDocumentAttachedAttachment = FlatInQuestionAttachment()
    private val openDocumentInChatFile = FlatInChatFileOpens()
    private val openDocumentLinkedFrom = FlatLinkIn()
    private val openDocumentLinkedLink = FlatInDocumentsOpens()
    private val openDocumentNamedOpening = FlatInDocumentsOpening()
    private val openDocumentNotedDocument = FlatInNotesDocument()
    private val openDocumentOnBoardTarget = FlatInWordsTarget()
    private val openDocumentQuestionWholeText = FlatInQuestionQuestionText()
    private val openDocumentWholeWhat = FlatInChatAllOf()
    private val openNotesOnDocument = FlatInNotesDocument()
    private val openPageApprovalApproval = FlatApprovalKey()
    private val openPageCardCard = FlatInDevicesCardId()
    private val openPageChatChat = FlatOpenChat()
    private val openPageDocumentDocument = FlatOpenDocument()
    private val openPageNotesNotes = FlatOpenNotes()
    private val openPagePermissionsForm = FlatPermissionsForm()
    private val openPageStepStep = FlatOpenStep()
    private val openPageTranscriptTranscript = FlatOpenTranscript()
    private val openingConfig = FlatConfig()
    private val pageInputApprovalApprovalWhat = FlatOnApproval()
    private val pageInputCardCardWhat = FlatOnCard()
    private val pageInputChatChatWhat = FlatOnChat()
    private val pageInputCommandsCommandsWhat = FlatOnCommands()
    private val pageInputDocumentDocumentWhat = FlatOnDocument()
    private val pageInputNotesNotesWhat = FlatOnNotes()
    private val pageInputPermissionsPermissionsWhat = FlatOnPermissions()
    private val pageInputQuestionWhat = FlatOnQuestion()
    private val pageInputSearchSearchWhat = FlatOnSearch()
    private val pageInputStepStepWhat = FlatOnStep()
    private val pairOfComputerKeyAndInProgramsProgramSecond = FlatInProgramsProgram()
    private val pairOfTextAndInChangesFormAnswerSecond = FlatInChangesFormAnswer()
    private val permissionsFormHolderHolder = FlatInPermissionsHolderKey()
    private val personaInfoSource = FlatPersonaSource()
    private val phoneNetworkAddresses = FlatPhoneAddress()
    private val phoneNetworkProxy = FlatPhoneProxy()
    private val proofAnswerChainCertificates = FlatBlob()
    private val selectedBetweenOne = FlatInDocumentsSpot()
    private val selectedBetweenOther = FlatInDocumentsSpot()
    private val signalAlertsHow = FlatAlertsAre()
    private val signalCallReport = FlatCallReport()
    private val signalNetworkNetwork = FlatPhoneNetwork()
    private val signalSizesSizes = FlatSizes()
    private val toShareGiven = FlatShared()
    private val toShareTo = FlatShareTo()
    private val writingFieldMessageField = FlatField()
    private val writingFieldNoteDocument = FlatInNotesDocument()
    private val writingFieldNoteNoteField = FlatInNotesField()
    private val writingFieldQuestionQuestionField = FlatInQuestionField()

    fun inFilesFile(from: FlatInFilesFile): FileOfFiles = FileOfFiles(
        id = FileIdOfOutbox(from.id()),
        storedAs = from.storedAs(),
        name = from.name(),
        mime = from.mime(),
        size = from.size(),
        sha256 = from.sha256(),
        longSide = if (from.hasLongSide()) from.longSide() else null,
    )

    fun view(from: FlatView): View = when (val variant = from.variant()) {
        FlatViewVariant.App -> View.App
        FlatViewVariant.Home -> View.Home
        FlatViewVariant.Bell -> View.Bell
        FlatViewVariant.Filter -> View.Filter
        FlatViewVariant.Rooms -> View.Rooms
        FlatViewVariant.Room -> View.Room(room = RoomId(from.room()))
        FlatViewVariant.Fonso -> View.Fonso(fonso = FonsoId(from.fonso()))
        FlatViewVariant.Details -> View.Details(fonso = FonsoId(from.fonso()))
        FlatViewVariant.Question -> View.Question
        FlatViewVariant.Approval -> View.Approval
        FlatViewVariant.Notes -> View.Notes
        FlatViewVariant.Version -> View.Version
        FlatViewVariant.Document -> View.Document
        FlatViewVariant.Account -> View.Account
        FlatViewVariant.Chat -> View.Chat
        FlatViewVariant.Commands -> View.Commands
        FlatViewVariant.Step -> View.Step
        FlatViewVariant.Search -> View.Search
        FlatViewVariant.Permissions -> View.Permissions
        FlatViewVariant.Share -> View.Share(query = from.query())
        FlatViewVariant.Fields -> View.Fields
        FlatViewVariant.Calls -> View.Calls
        FlatViewVariant.Shortcuts -> View.Shortcuts
        FlatViewVariant.Record -> View.Record
        FlatViewVariant.Storage -> View.Storage
        FlatViewVariant.Feature -> View.Feature(feature = from.feature())
        else -> throw BadBytes("View $variant")
    }

    fun field(from: FlatField): Field = when (val variant = from.variant()) {
        FlatFieldVariant.Fonso -> Field.Fonso(fonso = FonsoId(from.fonso()))
        FlatFieldVariant.Room -> Field.Room(room = RoomId(from.room()))
        else -> throw BadBytes("Field $variant")
    }

    fun inNotesDocument(from: FlatInNotesDocument): DocumentOfNotes = when (val variant = from.variant()) {
        FlatInNotesDocumentVariant.File -> DocumentOfNotes.File(fonso = FonsoId(from.fonso()), path = from.path())
        FlatInNotesDocumentVariant.Attachment -> DocumentOfNotes.Attachment(question = QuestionId(from.question()), artifact = from.artifact())
        else -> throw BadBytes("DocumentOfNotes $variant")
    }

    fun approvalKey(from: FlatApprovalKey): ApprovalKey = ApprovalKey(
        computer = ComputerKey(from.computer()),
        id = ApprovalId(from.id()),
    )

    fun waitsKey(from: FlatWaitsKey): WaitsKey = WaitsKey(
        feature = from.feature(),
        code = from.code(),
        computer = ComputerKey(from.computer()),
        since = from.since(),
    )

    fun inChangesOwed(from: FlatInChangesOwed): OwedOfChanges = when (val variant = from.variant()) {
        FlatInChangesOwedVariant.NoticeRead -> OwedOfChanges.NoticeRead(notice = from.notice())
        FlatInChangesOwedVariant.NoticeDismissed -> OwedOfChanges.NoticeDismissed(notice = from.notice())
        FlatInChangesOwedVariant.NoticeMuted -> OwedOfChanges.NoticeMuted(
            notice = from.notice(),
            scope = inChangesMuteScope(from.scope()),
            time = inChangesMuteTime(from.time()),
        )
        FlatInChangesOwedVariant.RoomRead -> OwedOfChanges.RoomRead(room = from.room(), through = from.through())
        FlatInChangesOwedVariant.PostSettled -> OwedOfChanges.PostSettled(room = from.room(), post = from.post())
        FlatInChangesOwedVariant.CardAllowed -> OwedOfChanges.CardAllowed(
            card = from.card(),
            round = from.round(),
            command = from.command(),
            answer = CardAnswerOfChanges(from.answer()),
            until = from.until(),
            leftOut = list(from.leftOutLength()) { inChangesNotGranted(from.leftOut(inChangesOwedCardAllowedLeftOut, it)) },
        )
        FlatInChangesOwedVariant.SenderKeys -> OwedOfChanges.SenderKeys(
            ids = list(from.idsLength()) { from.ids(it) },
            sealKey = from.sealKey(),
            secretIds = list(from.secretIdsLength()) { pairOfTextAndText(from.secretIds(inChangesOwedSenderKeysSecretIds, it)) },
        )
        FlatInChangesOwedVariant.Here -> OwedOfChanges.Here(person = personIs(from.person(inChangesOwedHerePerson)))
        else -> throw BadBytes("OwedOfChanges $variant")
    }

    private fun inChangesMuteScope(number: Int) = MuteScopeOfChanges.entries[number]

    private fun inChangesMuteTime(number: Int) = MuteTimeOfChanges.entries[number]

    fun inChangesNotGranted(from: FlatInChangesNotGranted): NotGrantedOfChanges = NotGrantedOfChanges(
        request = from.request(),
        code = vaultCode(from.code(inChangesNotGrantedCode)),
    )

    fun vaultCode(from: FlatVaultCode): VaultCode = when (val variant = from.variant()) {
        FlatVaultCodeVariant.ApprovalInvalid -> VaultCode.ApprovalInvalid
        FlatVaultCodeVariant.PhoneNotRegistered -> VaultCode.PhoneNotRegistered
        FlatVaultCodeVariant.PhoneNotAttested -> VaultCode.PhoneNotAttested
        FlatVaultCodeVariant.PhoneKeyConflict -> VaultCode.PhoneKeyConflict
        FlatVaultCodeVariant.ApprovalKeyUnproven -> VaultCode.ApprovalKeyUnproven
        FlatVaultCodeVariant.PairingUnavailable -> VaultCode.PairingUnavailable
        FlatVaultCodeVariant.StoreError -> VaultCode.StoreError
        FlatVaultCodeVariant.NotFound -> VaultCode.NotFound
        FlatVaultCodeVariant.PhoneAccessOff -> VaultCode.PhoneAccessOff
        FlatVaultCodeVariant.SyncNotReady -> VaultCode.SyncNotReady
        FlatVaultCodeVariant.LocalProgramsDisabled -> VaultCode.LocalProgramsDisabled
        FlatVaultCodeVariant.HomeElsewhere -> VaultCode.HomeElsewhere
        FlatVaultCodeVariant.SetupIncomplete -> VaultCode.SetupIncomplete
        FlatVaultCodeVariant.RemoteSetupIncomplete -> VaultCode.RemoteSetupIncomplete
        FlatVaultCodeVariant.AlreadyDecided -> VaultCode.AlreadyDecided
        FlatVaultCodeVariant.Expired -> VaultCode.Expired
        FlatVaultCodeVariant.StatementChanged -> VaultCode.StatementChanged
        FlatVaultCodeVariant.PrincipalNotEnrolled -> VaultCode.PrincipalNotEnrolled
        FlatVaultCodeVariant.EnrollmentNameInUse -> VaultCode.EnrollmentNameInUse
        FlatVaultCodeVariant.EnrollmentNameHasGrants -> VaultCode.EnrollmentNameHasGrants
        FlatVaultCodeVariant.GrantConflict -> VaultCode.GrantConflict
        FlatVaultCodeVariant.CredentialReplaced -> VaultCode.CredentialReplaced
        FlatVaultCodeVariant.GrantRevocationsPending -> VaultCode.GrantRevocationsPending
        FlatVaultCodeVariant.LimitExceeded -> VaultCode.LimitExceeded
        FlatVaultCodeVariant.InvalidParams -> VaultCode.InvalidParams
        FlatVaultCodeVariant.UnknownMethod -> VaultCode.UnknownMethod
        FlatVaultCodeVariant.Other -> VaultCode.Other(word = from.word())
        else -> throw BadBytes("VaultCode $variant")
    }

    fun personIs(from: FlatPersonIs): PersonIs = when (val variant = from.variant()) {
        FlatPersonIsVariant.InFront -> PersonIs.InFront(chatOf = from.chatOf())
        FlatPersonIsVariant.InBack -> PersonIs.InBack
        FlatPersonIsVariant.Locked -> PersonIs.Locked
        else -> throw BadBytes("PersonIs $variant")
    }

    fun inWordsTarget(from: FlatInWordsTarget): TargetOfWords = when (val variant = from.variant()) {
        FlatInWordsTargetVariant.Web -> TargetOfWords.Web(
            address = from.address(),
            misled = from.misled(inWordsTargetWebMisled)?.let { inWordsMisled(it) },
        )
        FlatInWordsTargetVariant.File -> TargetOfWords.File(path = from.path(), line = if (from.hasLine()) from.line() else null)
        FlatInWordsTargetVariant.Artifact -> TargetOfWords.Artifact(id = from.id())
        FlatInWordsTargetVariant.Question -> TargetOfWords.Question(id = from.id())
        FlatInWordsTargetVariant.Nothing -> TargetOfWords.Nothing
        else -> throw BadBytes("TargetOfWords $variant")
    }

    fun inWordsMisled(from: FlatInWordsMisled): MisledOfWords = MisledOfWords(
        says = from.says(),
        leads = from.leads(),
        address = from.address(),
    )

    private fun bellOrder(number: Int) = BellOrder.entries[number]

    fun filterValue(from: FlatFilterValue): FilterValue = when (val variant = from.variant()) {
        FlatFilterValueVariant.Workspace -> FilterValue.Workspace(id = from.id())
        FlatFilterValueVariant.Program -> FilterValue.Program(word = from.word())
        FlatFilterValueVariant.Label -> FilterValue.Label(label = from.label())
        FlatFilterValueVariant.Computer -> FilterValue.Computer(computer = ComputerKey(from.computer()))
        FlatFilterValueVariant.Project -> FilterValue.Project(id = from.id())
        else -> throw BadBytes("FilterValue $variant")
    }

    fun inDetailsWorkKey(from: FlatInDetailsWorkKey): WorkKeyOfDetails = WorkKeyOfDetails(
        kind = inDetailsWorkKind(from.kind(inDetailsWorkKeyKind)),
        id = from.id(),
    )

    fun inDetailsWorkKind(from: FlatInDetailsWorkKind): WorkKindOfDetails = when (val variant = from.variant()) {
        FlatInDetailsWorkKindVariant.Mason -> WorkKindOfDetails.Mason
        FlatInDetailsWorkKindVariant.Sidekick -> WorkKindOfDetails.Sidekick
        FlatInDetailsWorkKindVariant.Consult -> WorkKindOfDetails.Consult
        FlatInDetailsWorkKindVariant.Campaign -> WorkKindOfDetails.Campaign
        FlatInDetailsWorkKindVariant.Other -> WorkKindOfDetails.Other(word = from.word())
        else -> throw BadBytes("WorkKindOfDetails $variant")
    }

    fun inRoomsRowKey(from: FlatInRoomsRowKey): RowKeyOfRooms = when (val variant = from.variant()) {
        FlatInRoomsRowKeyVariant.Event -> RowKeyOfRooms.Event(seq = from.seq())
        FlatInRoomsRowKeyVariant.Sent -> RowKeyOfRooms.Sent(command = from.command())
        FlatInRoomsRowKeyVariant.Gap -> RowKeyOfRooms.Gap(after = from.after())
        FlatInRoomsRowKeyVariant.New -> RowKeyOfRooms.New
        else -> throw BadBytes("RowKeyOfRooms $variant")
    }

    fun linkIn(from: FlatLinkIn): LinkIn = when (val variant = from.variant()) {
        FlatLinkInVariant.Chat -> LinkIn.Chat(chat = inDocumentsChat(from.chat(linkInChatChat)))
        FlatLinkInVariant.Board -> LinkIn.Board(fonso = FonsoId(from.fonso()))
        FlatLinkInVariant.Elsewhere -> LinkIn.Elsewhere
        else -> throw BadBytes("LinkIn $variant")
    }

    fun inDocumentsChat(from: FlatInDocumentsChat): ChatOfDocuments = ChatOfDocuments(
        computer = ComputerKey(from.computer()),
        harness = from.harness(),
        session = from.session(),
    )

    fun inDocumentsOpens(from: FlatInDocumentsOpens): OpensOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsOpensVariant.Not -> OpensOfDocuments.Not
        FlatInDocumentsOpensVariant.Web -> OpensOfDocuments.Web(address = from.address())
        FlatInDocumentsOpensVariant.Question -> OpensOfDocuments.Question(question = from.question())
        FlatInDocumentsOpensVariant.Document -> OpensOfDocuments.Document(
            source = inDocumentsSource(from.source(inDocumentsOpensDocumentSource)),
            line = if (from.hasLine()) from.line() else null,
            size = if (from.hasSize()) from.size() else null,
            name = from.name(),
        )
        else -> throw BadBytes("OpensOfDocuments $variant")
    }

    fun inDocumentsSource(from: FlatInDocumentsSource): SourceOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsSourceVariant.File -> SourceOfDocuments.File(computer = ComputerKey(from.computer()), path = from.path())
        FlatInDocumentsSourceVariant.Artifact -> SourceOfDocuments.Artifact(computer = ComputerKey(from.computer()), id = from.id())
        FlatInDocumentsSourceVariant.Attachment -> SourceOfDocuments.Attachment(
            computer = ComputerKey(from.computer()),
            question = from.question(),
            index = from.index(),
        )
        FlatInDocumentsSourceVariant.Media -> SourceOfDocuments.Media(
            chat = inDocumentsChat(from.chat(inDocumentsSourceMediaChat)),
            sha256 = from.sha256(),
        )
        else -> throw BadBytes("SourceOfDocuments $variant")
    }

    fun inQuestionAttachment(from: FlatInQuestionAttachment): AttachmentOfQuestion = AttachmentOfQuestion(
        title = from.title(),
        kind = inQuestionAttachmentKind(from.kind(inQuestionAttachmentKind)),
        mime = from.mime(),
        bytes = if (from.hasBytes()) from.bytes() else null,
        pixels = from.pixels(inQuestionAttachmentPixels)?.let { pairOfU32AndU32(it) },
        opens = from.opens(inQuestionAttachmentOpens)?.let { inQuestionOpens(it) },
    )

    fun inQuestionAttachmentKind(from: FlatInQuestionAttachmentKind): AttachmentKindOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionAttachmentKindVariant.File -> AttachmentKindOfQuestion.File
        FlatInQuestionAttachmentKindVariant.Artifact -> AttachmentKindOfQuestion.Artifact
        FlatInQuestionAttachmentKindVariant.Link -> AttachmentKindOfQuestion.Link
        FlatInQuestionAttachmentKindVariant.Other -> AttachmentKindOfQuestion.Other(word = from.word())
        else -> throw BadBytes("AttachmentKindOfQuestion $variant")
    }

    fun inQuestionOpens(from: FlatInQuestionOpens): OpensOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionOpensVariant.Artifact -> OpensOfQuestion.Artifact(text = from.text())
        FlatInQuestionOpensVariant.Inline -> OpensOfQuestion.Inline(number = from.number())
        FlatInQuestionOpensVariant.Web -> OpensOfQuestion.Web(text = from.text())
        else -> throw BadBytes("OpensOfQuestion $variant")
    }

    private fun inApprovalNoCheck(number: Int) = NoCheckOfApproval.entries[number]

    fun inDocumentsPiece(from: FlatInDocumentsPiece): PieceOfDocuments = PieceOfDocuments(
        block = from.block(),
        text = from.text(),
    )

    private fun versionShows(number: Int) = VersionShows.entries[number]

    fun inDevicesCardId(from: FlatInDevicesCardId): CardIdOfDevices = CardIdOfDevices(
        kind = inDevicesKind(from.kind()),
        id = from.id(),
    )

    private fun inDevicesKind(number: Int) = KindOfDevices.entries[number]

    fun inChatFileOpens(from: FlatInChatFileOpens): FileOpensOfChat = FileOpensOfChat(
        by = inChatFileKey(from.by(inChatFileOpensBy)),
        name = from.name(),
        mime = from.mime(),
    )

    fun inChatFileKey(from: FlatInChatFileKey): FileKeyOfChat = when (val variant = from.variant()) {
        FlatInChatFileKeyVariant.Checksum -> FileKeyOfChat.Checksum(text = from.text())
        FlatInChatFileKeyVariant.Artifact -> FileKeyOfChat.Artifact(id = from.id(), message = from.message())
        else -> throw BadBytes("FileKeyOfChat $variant")
    }

    private fun inChatLevel(number: Int) = LevelOfChat.entries[number]

    fun inDocumentsOpening(from: FlatInDocumentsOpening): OpeningOfDocuments = OpeningOfDocuments(
        source = inDocumentsSource(from.source(inDocumentsOpeningSource)),
        name = from.name(),
        mime = from.mime(),
        line = if (from.hasLine()) from.line() else null,
        within = inDocumentsWithin(from.within(inDocumentsOpeningWithin)),
        artifactIsPage = if (from.hasArtifactIsPage()) from.artifactIsPage() else null,
    )

    fun inDocumentsWithin(from: FlatInDocumentsWithin): WithinOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsWithinVariant.Chat -> WithinOfDocuments.Chat(chat = inDocumentsChat(from.chat(inDocumentsWithinChatChat)))
        FlatInDocumentsWithinVariant.Question -> WithinOfDocuments.Question(question = from.question())
        FlatInDocumentsWithinVariant.Elsewhere -> WithinOfDocuments.Elsewhere
        else -> throw BadBytes("WithinOfDocuments $variant")
    }

    fun inCommandsCommandKey(from: FlatInCommandsCommandKey): CommandKeyOfCommands = CommandKeyOfCommands(
        service = from.service(),
        id = from.id(),
    )

    fun inPermissionsHolderKey(from: FlatInPermissionsHolderKey): HolderKeyOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsHolderKeyVariant.Fonso -> HolderKeyOfPermissions.Fonso(fonso = FonsoId(from.fonso()))
        FlatInPermissionsHolderKeyVariant.FonsoAndWorkers -> HolderKeyOfPermissions.FonsoAndWorkers(fonso = FonsoId(from.fonso()))
        FlatInPermissionsHolderKeyVariant.AnyFonso -> HolderKeyOfPermissions.AnyFonso
        FlatInPermissionsHolderKeyVariant.Project -> HolderKeyOfPermissions.Project(folder = from.folder())
        FlatInPermissionsHolderKeyVariant.Modules -> HolderKeyOfPermissions.Modules
        FlatInPermissionsHolderKeyVariant.Installed -> HolderKeyOfPermissions.Installed(text = from.text())
        FlatInPermissionsHolderKeyVariant.Programs -> HolderKeyOfPermissions.Programs
        FlatInPermissionsHolderKeyVariant.Flows -> HolderKeyOfPermissions.Flows
        FlatInPermissionsHolderKeyVariant.Yours -> HolderKeyOfPermissions.Yours
        FlatInPermissionsHolderKeyVariant.Others -> HolderKeyOfPermissions.Others
        else -> throw BadBytes("HolderKeyOfPermissions $variant")
    }

    fun shareTo(from: FlatShareTo): ShareTo = when (val variant = from.variant()) {
        FlatShareToVariant.Fonso -> ShareTo.Fonso(fonso = FonsoId(from.fonso()))
        FlatShareToVariant.Room -> ShareTo.Room(room = RoomId(from.room()), on = ComputerKey(from.on()))
        else -> throw BadBytes("ShareTo $variant")
    }

    fun writingField(from: FlatWritingField): WritingField = when (val variant = from.variant()) {
        FlatWritingFieldVariant.Message -> WritingField.Message(field = field(from.field(writingFieldMessageField)))
        FlatWritingFieldVariant.Question -> WritingField.Question(
            question = QuestionId(from.question()),
            field = inQuestionField(from.questionField(writingFieldQuestionQuestionField)),
        )
        FlatWritingFieldVariant.Note -> WritingField.Note(
            document = inNotesDocument(from.document(writingFieldNoteDocument)),
            field = inNotesField(from.noteField(writingFieldNoteNoteField)),
        )
        else -> throw BadBytes("WritingField $variant")
    }

    fun inQuestionField(from: FlatInQuestionField): FieldOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionFieldVariant.Words -> FieldOfQuestion.Words
        FlatInQuestionFieldVariant.Question -> FieldOfQuestion.Question(question = from.question())
        FlatInQuestionFieldVariant.Own -> FieldOfQuestion.Own(question = from.question())
        FlatInQuestionFieldVariant.Reply -> FieldOfQuestion.Reply
        FlatInQuestionFieldVariant.Back -> FieldOfQuestion.Back
        FlatInQuestionFieldVariant.Note -> FieldOfQuestion.Note
        else -> throw BadBytes("FieldOfQuestion $variant")
    }

    fun inNotesField(from: FlatInNotesField): FieldOfNotes = when (val variant = from.variant()) {
        FlatInNotesFieldVariant.Words -> FieldOfNotes.Words(note = NoteKeyOfNotes(from.note()))
        FlatInNotesFieldVariant.Wording -> FieldOfNotes.Wording(note = NoteKeyOfNotes(from.note()))
        FlatInNotesFieldVariant.Answer -> FieldOfNotes.Answer(draft = DraftIdOfNotes(from.draft()))
        else -> throw BadBytes("FieldOfNotes $variant")
    }

    fun callNumber(from: FlatCallNumber): CallNumber = CallNumber(
        high = from.high(),
        low = from.low(),
    )

    private fun inCallCameraTrouble(number: Int) = CameraTroubleOfCall.entries[number]

    private fun inCallSide(number: Int) = SideOfCall.entries[number]

    private fun storageRow(number: Int) = StorageRow.entries[number]

    fun inProgramsProgram(from: FlatInProgramsProgram): ProgramOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsProgramVariant.ClaudeCode -> ProgramOfPrograms.ClaudeCode
        FlatInProgramsProgramVariant.Antigravity -> ProgramOfPrograms.Antigravity
        FlatInProgramsProgramVariant.OpenCode -> ProgramOfPrograms.OpenCode
        FlatInProgramsProgramVariant.Pi -> ProgramOfPrograms.Pi
        FlatInProgramsProgramVariant.Other -> ProgramOfPrograms.Other(word = from.word())
        else -> throw BadBytes("ProgramOfPrograms $variant")
    }

    private fun inProgramsButton(number: Int) = ButtonOfPrograms.entries[number]

    private fun inBudgetsShortList(number: Int) = ShortListOfBudgets.entries[number]

    fun inFeaturesSignInsAt(from: FlatInFeaturesSignInsAt): SignInsAtOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesSignInsAtVariant.List -> SignInsAtOfFeatures.List
        FlatInFeaturesSignInsAtVariant.Computers -> SignInsAtOfFeatures.Computers(place = inSigninsPlace(from.place(inFeaturesSignInsAtComputersPlace)))
        FlatInFeaturesSignInsAtVariant.One -> SignInsAtOfFeatures.One(place = inSigninsPlace(from.place(inFeaturesSignInsAtOnePlace)))
        FlatInFeaturesSignInsAtVariant.Access -> SignInsAtOfFeatures.Access(
            place = inSigninsPlace(from.place(inFeaturesSignInsAtAccessPlace)),
            grant = from.grant(),
        )
        FlatInFeaturesSignInsAtVariant.Credential -> SignInsAtOfFeatures.Credential(computer = ComputerKey(from.computer()), id = from.id())
        else -> throw BadBytes("SignInsAtOfFeatures $variant")
    }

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

    private fun inSigninsCost(number: Int) = CostOfSignins.entries[number]

    fun inConnectionsConnectionKey(from: FlatInConnectionsConnectionKey): ConnectionKeyOfConnections = ConnectionKeyOfConnections(
        computer = ComputerKey(from.computer()),
        id = from.id(),
    )

    fun inSecretsCardKey(from: FlatInSecretsCardKey): CardKeyOfSecrets = CardKeyOfSecrets(
        name = from.name(),
        incarnation = from.incarnation(),
        vault = ComputerKey(from.vault()),
    )

    private fun inSecretsSecretKind(number: Int) = SecretKindOfSecrets.entries[number]

    fun inSecretsRowKey(from: FlatInSecretsRowKey): RowKeyOfSecrets = RowKeyOfSecrets(
        id = from.id(),
        digest = from.digest(),
        on = from.on(),
        vault = ComputerKey(from.vault()),
    )

    private fun inSecretsPlaceKind(number: Int) = PlaceKindOfSecrets.entries[number]

    fun inSecretsField(from: FlatInSecretsField): FieldOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsFieldVariant.Key -> FieldOfSecrets.Key
        FlatInSecretsFieldVariant.User -> FieldOfSecrets.User
        FlatInSecretsFieldVariant.Password -> FieldOfSecrets.Password
        FlatInSecretsFieldVariant.Link -> FieldOfSecrets.Link
        FlatInSecretsFieldVariant.Sudo -> FieldOfSecrets.Sudo
        FlatInSecretsFieldVariant.Part -> FieldOfSecrets.Part(
            fieldName = inSecretsFieldName(from.fieldName(inSecretsFieldPartFieldName)),
        )
        else -> throw BadBytes("FieldOfSecrets $variant")
    }

    fun inSecretsFieldName(from: FlatInSecretsFieldName): FieldNameOfSecrets = FieldNameOfSecrets(
        name = from.name(),
        most = from.most(),
    )

    private fun inShellsChoice(number: Int) = ChoiceOfShells.entries[number]

    fun inFeaturesPart(from: FlatInFeaturesPart): PartOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesPartVariant.End -> PartOfFeatures.End
        FlatInFeaturesPartVariant.From -> PartOfFeatures.From(number = from.number())
        FlatInFeaturesPartVariant.Before -> PartOfFeatures.Before(number = from.number())
        else -> throw BadBytes("PartOfFeatures $variant")
    }

    private fun inHistoryWhose(number: Int) = WhoseOfHistory.entries[number]

    private fun inProfileTechnical(number: Int) = TechnicalOfProfile.entries[number]

    private fun inProfileReplyLength(number: Int) = ReplyLengthOfProfile.entries[number]

    fun inProfileScope(from: FlatInProfileScope): ScopeOfProfile = ScopeOfProfile(
        kind = inProfileScopeKind(from.kind()),
        id = from.id(),
    )

    private fun inProfileScopeKind(number: Int) = ScopeKindOfProfile.entries[number]

    fun inFeaturesReachAt(from: FlatInFeaturesReachAt): ReachAtOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesReachAtVariant.Services -> ReachAtOfFeatures.Services
        FlatInFeaturesReachAtVariant.Service -> ReachAtOfFeatures.Service(service = from.service())
        FlatInFeaturesReachAtVariant.Group -> ReachAtOfFeatures.Group(service = from.service(), group = from.group())
        else -> throw BadBytes("ReachAtOfFeatures $variant")
    }

    fun personaInfo(from: FlatPersonaInfo): PersonaInfo = PersonaInfo(
        title = from.title(),
        source = from.source(personaInfoSource)?.let { personaSource(it) },
    )

    fun personaSource(from: FlatPersonaSource): PersonaSource = when (val variant = from.variant()) {
        FlatPersonaSourceVariant.BuiltIn -> PersonaSource.BuiltIn
        FlatPersonaSourceVariant.Package -> PersonaSource.Package(name = from.name(), version = from.version())
        FlatPersonaSourceVariant.Workspace -> PersonaSource.Workspace
        else -> throw BadBytes("PersonaSource $variant")
    }

    fun inHiringPersonaPreview(from: FlatInHiringPersonaPreview): PersonaPreviewOfHiring = PersonaPreviewOfHiring(
        selector = from.selector(),
        info = from.info(inHiringPersonaPreviewInfo)?.let { personaInfo(it) },
    )

    private fun inSetupPlace(number: Int) = PlaceOfSetup.entries[number]

    fun inSetupModel(from: FlatInSetupModel): ModelOfSetup = ModelOfSetup(
        provider = from.provider(),
        model = from.model(),
        variant = from.variantIt(),
        serviceTier = from.serviceTier(),
    )

    private fun inSetupQuietKind(number: Int) = QuietKindOfSetup.entries[number]

    private fun inSetupUntil(number: Int) = UntilOfSetup.entries[number]

    private fun inSetupApplyButton(number: Int) = ApplyButtonOfSetup.entries[number]

    fun inAutomationsView(from: FlatInAutomationsView): ViewOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsViewVariant.Groups -> ViewOfAutomations.Groups(
            search = from.search(),
            filter = inAutomationsFilter(from.filter(inAutomationsViewGroupsFilter)),
        )
        FlatInAutomationsViewVariant.Group -> ViewOfAutomations.Group(
            group = inAutomationsGroupKey(from.group(inAutomationsViewGroupGroup)),
        )
        FlatInAutomationsViewVariant.Templates -> ViewOfAutomations.Templates(search = from.search())
        FlatInAutomationsViewVariant.Template -> ViewOfAutomations.Template(text = from.text())
        FlatInAutomationsViewVariant.Removed -> ViewOfAutomations.Removed
        else -> throw BadBytes("ViewOfAutomations $variant")
    }

    fun inAutomationsFilter(from: FlatInAutomationsFilter): FilterOfAutomations = FilterOfAutomations(
        which = inAutomationsWhich(from.which()),
        fonso = from.fonso()?.let { FonsoId(it) },
    )

    private fun inAutomationsWhich(number: Int) = WhichOfAutomations.entries[number]

    fun inAutomationsGroupKey(from: FlatInAutomationsGroupKey): GroupKeyOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsGroupKeyVariant.Persona -> GroupKeyOfAutomations.Persona(id = from.id(), `package` = from.packageIt())
        FlatInAutomationsGroupKeyVariant.Template -> GroupKeyOfAutomations.Template(template = from.template())
        FlatInAutomationsGroupKeyVariant.Single -> GroupKeyOfAutomations.Single(
            automation = inAutomationsAutomationKey(from.automation(inAutomationsGroupKeySingleAutomation)),
        )
        else -> throw BadBytes("GroupKeyOfAutomations $variant")
    }

    fun inAutomationsAutomationKey(from: FlatInAutomationsAutomationKey): AutomationKeyOfAutomations = AutomationKeyOfAutomations(
        computer = ComputerKey(from.computer()),
        id = from.id(),
    )

    private fun inAutomationsAction(number: Int) = ActionOfAutomations.entries[number]

    fun inProjectKind(from: FlatInProjectKind): KindOfProject = KindOfProject(
        id = from.id(),
        title = from.title(),
        summary = from.summary(),
    )

    fun inProjectPack(from: FlatInProjectPack): PackOfProject = PackOfProject(
        id = inProjectPackId(from.id(inProjectPackId)),
        title = from.title(),
        publisher = from.publisher(),
        mark = inProjectMark(from.mark()),
    )

    fun inProjectPackId(from: FlatInProjectPackId): PackIdOfProject = PackIdOfProject(
        name = from.name(),
        version = from.version(),
    )

    private fun inProjectMark(number: Int) = MarkOfProject.entries[number]

    fun inProjectSubject(from: FlatInProjectSubject): SubjectOfProject = when (val variant = from.variant()) {
        FlatInProjectSubjectVariant.Kind -> SubjectOfProject.Kind(kind = from.kind(inProjectSubjectKindKind)?.let { inProjectKind(it) })
        FlatInProjectSubjectVariant.Pack -> SubjectOfProject.Pack(pack = inProjectPack(from.pack(inProjectSubjectPackPack)))
        FlatInProjectSubjectVariant.DefaultPack -> SubjectOfProject.DefaultPack
        else -> throw BadBytes("SubjectOfProject $variant")
    }

    private fun inMakeupTab(number: Int) = TabOfMakeup.entries[number]

    private fun inMakeupWay(number: Int) = WayOfMakeup.entries[number]

    private fun inMakeupUse(number: Int) = UseOfMakeup.entries[number]

    private fun inMakeupPreviewTab(number: Int) = PreviewTabOfMakeup.entries[number]

    fun inNoticesNoticeKey(from: FlatInNoticesNoticeKey): NoticeKeyOfNotices = NoticeKeyOfNotices(
        computer = ComputerKey(from.computer()),
        id = from.id(),
    )

    fun inNoticesMuteKey(from: FlatInNoticesMuteKey): MuteKeyOfNotices = MuteKeyOfNotices(
        computer = ComputerKey(from.computer()),
        id = from.id(),
    )

    fun inQuotasAccountKey(from: FlatInQuotasAccountKey): AccountKeyOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasAccountKeyVariant.Shared -> AccountKeyOfQuotas.Shared(
            provider = from.provider(),
            account = from.account(),
            person = from.person(),
        )
        FlatInQuotasAccountKeyVariant.SameKey -> AccountKeyOfQuotas.SameKey(provider = from.provider(), key = from.key())
        FlatInQuotasAccountKeyVariant.Own -> AccountKeyOfQuotas.Own(
            computer = ComputerKey(from.computer()),
            provider = from.provider(),
            account = from.ownAccount(),
            person = from.person(),
            signIn = from.signIn(),
            number = from.number(),
        )
        else -> throw BadBytes("AccountKeyOfQuotas $variant")
    }

    fun inQuotasResetKind(from: FlatInQuotasResetKind): ResetKindOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasResetKindVariant.Session -> ResetKindOfQuotas.Session
        FlatInQuotasResetKindVariant.Weekly -> ResetKindOfQuotas.Weekly
        FlatInQuotasResetKindVariant.Full -> ResetKindOfQuotas.Full
        FlatInQuotasResetKindVariant.ModelWeekly -> ResetKindOfQuotas.ModelWeekly
        FlatInQuotasResetKindVariant.Other -> ResetKindOfQuotas.Other(word = from.word())
        else -> throw BadBytes("ResetKindOfQuotas $variant")
    }

    fun inPanelSpeed(from: FlatInPanelSpeed): SpeedOfPanel = when (val variant = from.variant()) {
        FlatInPanelSpeedVariant.Standard -> SpeedOfPanel.Standard
        FlatInPanelSpeedVariant.Fast -> SpeedOfPanel.Fast
        FlatInPanelSpeedVariant.Ultrafast -> SpeedOfPanel.Ultrafast
        FlatInPanelSpeedVariant.Other -> SpeedOfPanel.Other(word = from.word(), name = from.name())
        else -> throw BadBytes("SpeedOfPanel $variant")
    }

    fun inCatalogPackageId(from: FlatInCatalogPackageId): PackageIdOfCatalog = PackageIdOfCatalog(
        kind = from.kind(),
        name = from.name(),
    )

    fun inInstallAsked(from: FlatInInstallAsked): AskedOfInstall = AskedOfInstall(
        computer = from.computer(),
        what = inInstallWhat(from.what(inInstallAskedWhat)),
        kind = inInstallPackageKind(from.kind(inInstallAskedKind)),
        name = from.name(),
        version = from.version(),
        content = from.content(),
        title = from.title(),
    )

    fun inInstallWhat(from: FlatInInstallWhat): WhatOfInstall = when (val variant = from.variant()) {
        FlatInInstallWhatVariant.Add -> WhatOfInstall.Add
        FlatInInstallWhatVariant.Update -> WhatOfInstall.Update(from = from.from())
        FlatInInstallWhatVariant.ApproveHere -> WhatOfInstall.ApproveHere
        else -> throw BadBytes("WhatOfInstall $variant")
    }

    fun inInstallPackageKind(from: FlatInInstallPackageKind): PackageKindOfInstall = when (val variant = from.variant()) {
        FlatInInstallPackageKindVariant.Skill -> PackageKindOfInstall.Skill
        FlatInInstallPackageKindVariant.Persona -> PackageKindOfInstall.Persona
        FlatInInstallPackageKindVariant.Ability -> PackageKindOfInstall.Ability
        FlatInInstallPackageKindVariant.Flow -> PackageKindOfInstall.Flow
        FlatInInstallPackageKindVariant.Plugin -> PackageKindOfInstall.Plugin
        FlatInInstallPackageKindVariant.MemoryPack -> PackageKindOfInstall.MemoryPack
        FlatInInstallPackageKindVariant.Other -> PackageKindOfInstall.Other(word = from.word())
        else -> throw BadBytes("PackageKindOfInstall $variant")
    }

    fun inFeaturesConnectionsAt(from: FlatInFeaturesConnectionsAt): ConnectionsAtOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesConnectionsAtVariant.List -> ConnectionsAtOfFeatures.List
        FlatInFeaturesConnectionsAtVariant.One -> ConnectionsAtOfFeatures.One(
            openConnection = inFeaturesOpenConnection(from.openConnection(inFeaturesConnectionsAtOneOpenConnection)),
        )
        FlatInFeaturesConnectionsAtVariant.Tools -> ConnectionsAtOfFeatures.Tools(
            openConnection = inFeaturesOpenConnection(from.openConnection(inFeaturesConnectionsAtToolsOpenConnection)),
        )
        FlatInFeaturesConnectionsAtVariant.History -> ConnectionsAtOfFeatures.History(
            openConnection = inFeaturesOpenConnection(from.openConnection(inFeaturesConnectionsAtHistoryOpenConnection)),
        )
        else -> throw BadBytes("ConnectionsAtOfFeatures $variant")
    }

    fun inFeaturesOpenConnection(from: FlatInFeaturesOpenConnection): OpenConnectionOfFeatures = OpenConnectionOfFeatures(
        key = inConnectionsConnectionKey(from.key(inFeaturesOpenConnectionKey)),
        seen = from.seenAsByteBuffer()?.let { SeenOfConnections(bytes(it)) },
    )

    private fun inConnectionsEffect(number: Int) = EffectOfConnections.entries[number]

    private fun inConnectionsRuleEffect(number: Int) = RuleEffectOfConnections.entries[number]

    fun inConnectionsToolKey(from: FlatInConnectionsToolKey): ToolKeyOfConnections = ToolKeyOfConnections(
        name = from.name(),
        revision = from.revision(),
    )

    private fun inConnectionsTargetKind(number: Int) = TargetKindOfConnections.entries[number]

    fun inFeaturesOpenThread(from: FlatInFeaturesOpenThread): OpenThreadOfFeatures = OpenThreadOfFeatures(
        fonso = FonsoId(from.fonso()),
        other = FonsoId(from.other()),
        computer = ComputerKey(from.computer()),
        message = from.message(),
    )

    fun inMembersDraft(from: FlatInMembersDraft): DraftOfMembers = DraftOfMembers(
        title = from.title()?.let { WordsOfChanges(it) },
        joins = inMembersJoins(from.joins()),
        fonsos = list(from.fonsosLength()) { inMembersNamed(from.fonsos(inMembersDraftFonsos, it)) },
        computer = from.computer()?.let { ComputerKey(it) },
    )

    private fun inMembersJoins(number: Int) = JoinsOfMembers.entries[number]

    fun inMembersNamed(from: FlatInMembersNamed): NamedOfMembers = NamedOfMembers(
        fonso = from.fonso()?.let { FonsoId(it) },
        name = from.name(),
    )

    private fun inMembersLook(number: Int) = LookOfMembers.entries[number]

    fun inFeaturesOpenWorker(from: FlatInFeaturesOpenWorker): OpenWorkerOfFeatures = OpenWorkerOfFeatures(
        fonso = FonsoId(from.fonso()),
        work = inDetailsWorkKey(from.work(inFeaturesOpenWorkerWork)),
    )

    private fun inWorkerAction(number: Int) = ActionOfWorker.entries[number]

    fun inWorkerLoss(from: FlatInWorkerLoss): LossOfWorker = LossOfWorker(
        commits = from.commits(),
        uncommitted = from.uncommitted(),
    )

    fun inFeaturesOpen(from: FlatInFeaturesOpen): OpenOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOpenVariant.Programs -> OpenOfFeatures.Programs(
            openPrograms = inFeaturesOpenPrograms(from.openPrograms(inFeaturesOpenProgramsOpenPrograms)),
        )
        FlatInFeaturesOpenVariant.Run -> OpenOfFeatures.Run(openRun = inFeaturesOpenRun(from.openRun(inFeaturesOpenRunOpenRun)))
        FlatInFeaturesOpenVariant.Budgets -> OpenOfFeatures.Budgets
        FlatInFeaturesOpenVariant.SignIns -> OpenOfFeatures.SignIns(
            signInsAt = inFeaturesSignInsAt(from.signInsAt(inFeaturesOpenSignInsSignInsAt)),
        )
        FlatInFeaturesOpenVariant.Secrets -> OpenOfFeatures.Secrets(
            openSecrets = inFeaturesOpenSecrets(from.openSecrets(inFeaturesOpenSecretsOpenSecrets)),
        )
        FlatInFeaturesOpenVariant.Shells -> OpenOfFeatures.Shells(
            openShells = inFeaturesOpenShells(from.openShells(inFeaturesOpenShellsOpenShells)),
        )
        FlatInFeaturesOpenVariant.Verify -> OpenOfFeatures.Verify(
            openVerify = inFeaturesOpenVerify(from.openVerify(inFeaturesOpenVerifyOpenVerify)),
        )
        FlatInFeaturesOpenVariant.Folders -> OpenOfFeatures.Folders(computer = ComputerKey(from.computer()))
        FlatInFeaturesOpenVariant.History -> OpenOfFeatures.History(
            openHistory = inFeaturesOpenHistory(from.openHistory(inFeaturesOpenHistoryOpenHistory)),
        )
        FlatInFeaturesOpenVariant.Profile -> OpenOfFeatures.Profile(
            openProfile = inFeaturesOpenProfile(from.openProfile(inFeaturesOpenProfileOpenProfile)),
        )
        FlatInFeaturesOpenVariant.Reach -> OpenOfFeatures.Reach(
            openReach = inFeaturesOpenReach(from.openReach(inFeaturesOpenReachOpenReach)),
        )
        FlatInFeaturesOpenVariant.Hiring -> OpenOfFeatures.Hiring(
            openHiring = inFeaturesOpenHiring(from.openHiring(inFeaturesOpenHiringOpenHiring)),
        )
        FlatInFeaturesOpenVariant.Setup -> OpenOfFeatures.Setup(
            openSetup = inFeaturesOpenSetup(from.openSetup(inFeaturesOpenSetupOpenSetup)),
        )
        FlatInFeaturesOpenVariant.Journey -> OpenOfFeatures.Journey(
            openJourney = inFeaturesOpenJourney(from.openJourney(inFeaturesOpenJourneyOpenJourney)),
        )
        FlatInFeaturesOpenVariant.Automations -> OpenOfFeatures.Automations(view = inAutomationsView(from.view(inFeaturesOpenAutomationsView)))
        FlatInFeaturesOpenVariant.Project -> OpenOfFeatures.Project(
            openProject = inFeaturesOpenProject(from.openProject(inFeaturesOpenProjectOpenProject)),
        )
        FlatInFeaturesOpenVariant.Makeup -> OpenOfFeatures.Makeup(
            openMakeup = inFeaturesOpenMakeup(from.openMakeup(inFeaturesOpenMakeupOpenMakeup)),
        )
        FlatInFeaturesOpenVariant.MakeupPreview -> OpenOfFeatures.MakeupPreview(
            openMakeupPreview = inFeaturesOpenMakeupPreview(from.openMakeupPreview(inFeaturesOpenMakeupPreviewOpenMakeupPreview)),
        )
        FlatInFeaturesOpenVariant.Context -> OpenOfFeatures.Context(
            openContext = inFeaturesOpenContext(from.openContext(inFeaturesOpenContextOpenContext)),
        )
        FlatInFeaturesOpenVariant.Notices -> OpenOfFeatures.Notices(
            openNotices = inFeaturesOpenNotices(from.openNotices(inFeaturesOpenNoticesOpenNotices)),
        )
        FlatInFeaturesOpenVariant.Quotas -> OpenOfFeatures.Quotas(
            openQuotas = inFeaturesOpenQuotas(from.openQuotas(inFeaturesOpenQuotasOpenQuotas)),
        )
        FlatInFeaturesOpenVariant.Panel -> OpenOfFeatures.Panel(
            openPanel = inFeaturesOpenPanel(from.openPanel(inFeaturesOpenPanelOpenPanel)),
        )
        FlatInFeaturesOpenVariant.Catalog -> OpenOfFeatures.Catalog(
            openCatalog = inFeaturesOpenCatalog(from.openCatalog(inFeaturesOpenCatalogOpenCatalog)),
        )
        FlatInFeaturesOpenVariant.Connections -> OpenOfFeatures.Connections(
            connectionsAt = inFeaturesConnectionsAt(from.connectionsAt(inFeaturesOpenConnectionsConnectionsAt)),
        )
        FlatInFeaturesOpenVariant.Recovery -> OpenOfFeatures.Recovery(
            openRecovery = inFeaturesOpenRecovery(from.openRecovery(inFeaturesOpenRecoveryOpenRecovery)),
        )
        FlatInFeaturesOpenVariant.Threads -> OpenOfFeatures.Threads(
            openThread = inFeaturesOpenThread(from.openThread(inFeaturesOpenThreadsOpenThread)),
        )
        FlatInFeaturesOpenVariant.Artifacts -> OpenOfFeatures.Artifacts(
            openArtifacts = inFeaturesOpenArtifacts(from.openArtifacts(inFeaturesOpenArtifactsOpenArtifacts)),
        )
        FlatInFeaturesOpenVariant.Members -> OpenOfFeatures.Members(open = inMembersOpen(from.open(inFeaturesOpenMembersOpen)))
        FlatInFeaturesOpenVariant.Worker -> OpenOfFeatures.Worker(
            openWorker = inFeaturesOpenWorker(from.openWorker(inFeaturesOpenWorkerOpenWorker)),
        )
        else -> throw BadBytes("OpenOfFeatures $variant")
    }

    fun inFeaturesOpenPrograms(from: FlatInFeaturesOpenPrograms): OpenProgramsOfFeatures = OpenProgramsOfFeatures(
        refused = list(from.refusedLength()) { inFeaturesRefusedMessage(from.refused(inFeaturesOpenProgramsRefused, it)) },
        inSight = list(from.inSightLength()) { inProgramsShown(from.inSight(inFeaturesOpenProgramsInSight, it)) },
        sheet = from.sheet(inFeaturesOpenProgramsSheet)?.let { pairOfComputerKeyAndInProgramsProgram(it) },
    )

    fun inFeaturesRefusedMessage(from: FlatInFeaturesRefusedMessage): RefusedMessageOfFeatures = RefusedMessageOfFeatures(
        card = CardIdOfPrograms(from.card()),
        computer = ComputerKey(from.computer()),
        harness = from.harness(),
        isBroken = from.isBroken(),
    )

    fun inProgramsShown(from: FlatInProgramsShown): ShownOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsShownVariant.Card -> ShownOfPrograms.Card(card = CardIdOfPrograms(from.card()))
        FlatInProgramsShownVariant.SignIn -> ShownOfPrograms.SignIn(computer = ComputerKey(from.computer()), signIn = from.signIn())
        else -> throw BadBytes("ShownOfPrograms $variant")
    }

    fun inFeaturesOpenRun(from: FlatInFeaturesOpenRun): OpenRunOfFeatures = OpenRunOfFeatures(
        computer = ComputerKey(from.computer()),
        run = from.run(),
        fonso = from.fonso()?.let { FonsoId(it) },
        text = from.text(),
    )

    fun inFeaturesOpenSecrets(from: FlatInFeaturesOpenSecrets): OpenSecretsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOpenSecretsVariant.List -> OpenSecretsOfFeatures.List
        FlatInFeaturesOpenSecretsVariant.Service -> OpenSecretsOfFeatures.Service(
            computer = ComputerKey(from.computer()),
            provider = from.provider(),
            connection = from.connection(),
        )
        else -> throw BadBytes("OpenSecretsOfFeatures $variant")
    }

    fun inFeaturesOpenShells(from: FlatInFeaturesOpenShells): OpenShellsOfFeatures = OpenShellsOfFeatures(
        fonso = FonsoId(from.fonso()),
    )

    fun inFeaturesOpenVerify(from: FlatInFeaturesOpenVerify): OpenVerifyOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOpenVerifyVariant.ByItself -> OpenVerifyOfFeatures.ByItself
        FlatInFeaturesOpenVerifyVariant.Alert -> OpenVerifyOfFeatures.Alert(
            computer = ComputerKey(from.computer()),
            reference = from.reference(),
            expiresAtMs = from.expiresAtMs(),
        )
        else -> throw BadBytes("OpenVerifyOfFeatures $variant")
    }

    fun inFeaturesOpenHistory(from: FlatInFeaturesOpenHistory): OpenHistoryOfFeatures = OpenHistoryOfFeatures(
        fonso = from.fonso()?.let { FonsoId(it) },
    )

    fun inFeaturesOpenProfile(from: FlatInFeaturesOpenProfile): OpenProfileOfFeatures = OpenProfileOfFeatures(
        showsKnown = from.showsKnown(),
    )

    fun inFeaturesOpenReach(from: FlatInFeaturesOpenReach): OpenReachOfFeatures = OpenReachOfFeatures(
        computer = ComputerKey(from.computer()),
        at = inFeaturesReachAt(from.at(inFeaturesOpenReachAt)),
    )

    fun inFeaturesOpenHiring(from: FlatInFeaturesOpenHiring): OpenHiringOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOpenHiringVariant.Places -> OpenHiringOfFeatures.Places(fonso = from.fonso()?.let { FonsoId(it) })
        FlatInFeaturesOpenHiringVariant.ChangeFirst -> OpenHiringOfFeatures.ChangeFirst(
            computer = ComputerKey(from.computer()),
            question = QuestionId(from.question()),
        )
        FlatInFeaturesOpenHiringVariant.Hire -> OpenHiringOfFeatures.Hire(key = from.key())
        FlatInFeaturesOpenHiringVariant.Again -> OpenHiringOfFeatures.Again(
            computer = ComputerKey(from.computer()),
            saved = SavedForm(bytes(from.savedAsByteBuffer())),
        )
        else -> throw BadBytes("OpenHiringOfFeatures $variant")
    }

    fun inFeaturesOpenSetup(from: FlatInFeaturesOpenSetup): OpenSetupOfFeatures = OpenSetupOfFeatures(
        fonso = FonsoId(from.fonso()),
        place = inSetupPlace(from.place()),
        zone = inSetupZone(from.zone(inFeaturesOpenSetupZone)),
    )

    fun inSetupZone(from: FlatInSetupZone): ZoneOfSetup = ZoneOfSetup(
        offset = from.offset(),
        changes = list(from.changesLength()) { inSetupZoneChange(from.changes(inSetupZoneChanges, it)) },
    )

    fun inSetupZoneChange(from: FlatInSetupZoneChange): ZoneChangeOfSetup = ZoneChangeOfSetup(
        at = from.at(),
        offset = from.offset(),
    )

    fun inFeaturesOpenJourney(from: FlatInFeaturesOpenJourney): OpenJourneyOfFeatures = OpenJourneyOfFeatures(
        fonso = FonsoId(from.fonso()),
    )

    fun inFeaturesOpenProject(from: FlatInFeaturesOpenProject): OpenProjectOfFeatures = OpenProjectOfFeatures(
        computer = ComputerKey(from.computer()),
        project = from.project(),
    )

    fun inFeaturesOpenMakeup(from: FlatInFeaturesOpenMakeup): OpenMakeupOfFeatures = OpenMakeupOfFeatures(
        fonso = FonsoId(from.fonso()),
        tab = if (from.hasTab()) inMakeupTab(from.tab()) else null,
        draft = from.draftAsByteBuffer()?.let { bytes(it) },
    )

    fun inFeaturesOpenMakeupPreview(from: FlatInFeaturesOpenMakeupPreview): OpenMakeupPreviewOfFeatures = OpenMakeupPreviewOfFeatures(
        computer = ComputerKey(from.computer()),
        persona = inHiringPersonaPreview(from.persona(inFeaturesOpenMakeupPreviewPersona)),
        tab = inMakeupPreviewTab(from.tab()),
    )

    fun inFeaturesOpenContext(from: FlatInFeaturesOpenContext): OpenContextOfFeatures = OpenContextOfFeatures(
        fonso = FonsoId(from.fonso()),
        view = inFeaturesContextView(from.view()),
    )

    private fun inFeaturesContextView(number: Int) = ContextViewOfFeatures.entries[number]

    fun inFeaturesOpenNotices(from: FlatInFeaturesOpenNotices): OpenNoticesOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOpenNoticesVariant.List -> OpenNoticesOfFeatures.List
        FlatInFeaturesOpenNoticesVariant.One -> OpenNoticesOfFeatures.One(
            notice = inNoticesNoticeKey(from.notice(inFeaturesOpenNoticesOneNotice)),
        )
        else -> throw BadBytes("OpenNoticesOfFeatures $variant")
    }

    fun inFeaturesOpenQuotas(from: FlatInFeaturesOpenQuotas): OpenQuotasOfFeatures = OpenQuotasOfFeatures(
        account = from.account(inFeaturesOpenQuotasAccount)?.let { inQuotasAccountKey(it) },
    )

    fun inFeaturesOpenPanel(from: FlatInFeaturesOpenPanel): OpenPanelOfFeatures = OpenPanelOfFeatures(
        fonso = FonsoId(from.fonso()),
    )

    fun inFeaturesOpenCatalog(from: FlatInFeaturesOpenCatalog): OpenCatalogOfFeatures = OpenCatalogOfFeatures(
        view = inCatalogView(from.view(inFeaturesOpenCatalogView)),
        `package` = from.packageIt(inFeaturesOpenCatalogPackageIt)?.let { inCatalogPackageId(it) },
        sheet = from.sheet(inFeaturesOpenCatalogSheet)?.let { inInstallAsked(it) },
    )

    fun inCatalogView(from: FlatInCatalogView): ViewOfCatalog = ViewOfCatalog(
        filter = inCatalogFilter(from.filter()),
        search = from.search(),
        top = from.top(inCatalogViewTop)?.let { inCatalogPackageId(it) },
    )

    private fun inCatalogFilter(number: Int) = FilterOfCatalog.entries[number]

    fun inFeaturesOpenRecovery(from: FlatInFeaturesOpenRecovery): OpenRecoveryOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOpenRecoveryVariant.Card -> OpenRecoveryOfFeatures.Card(computer = ComputerKey(from.computer()), card = from.card())
        FlatInFeaturesOpenRecoveryVariant.File -> OpenRecoveryOfFeatures.File
        else -> throw BadBytes("OpenRecoveryOfFeatures $variant")
    }

    fun inFeaturesOpenArtifacts(from: FlatInFeaturesOpenArtifacts): OpenArtifactsOfFeatures = OpenArtifactsOfFeatures(
        fonso = FonsoId(from.fonso()),
        isInFront = from.isInFront(),
    )

    fun inMembersOpen(from: FlatInMembersOpen): OpenOfMembers = when (val variant = from.variant()) {
        FlatInMembersOpenVariant.NewRoom -> OpenOfMembers.NewRoom(draft = inMembersDraft(from.draft(inMembersOpenNewRoomDraft)))
        FlatInMembersOpenVariant.Room -> OpenOfMembers.Room(room = RoomId(from.room()))
        else -> throw BadBytes("OpenOfMembers $variant")
    }

    fun opening(from: FlatOpening): Opening = Opening(
        config = config(from.config(openingConfig)),
        alertsFolder = from.alertsFolder(),
        world = from.world(),
    )

    fun config(from: FlatConfig): Config = Config(
        computers = computers(from.computers()),
        phone = inJoinGivenNames(from.phone(configPhone)),
        folder = from.folder(),
        cacheFolder = from.cacheFolder(),
        sizes = sizes(from.sizes(configSizes)),
        appVersion = from.appVersion(),
        freshCache = from.freshCache(),
        front = from.front(),
        filesFolder = from.filesFolder(),
        voiceFolder = from.voiceFolder(),
        view = view(from.view(configView)),
        open = from.open(configOpen)?.let { openPage(it) },
        decimalMark = inQuestionDecimalMark(from.decimalMark()),
        hasMicrophone = from.hasMicrophone(),
        network = from.network(configNetwork)?.let { phoneNetwork(it) },
        seed = from.seed(),
        onScreen = list(from.onScreenLength()) { from.onScreen(it) },
    )

    private fun computers(number: Int) = Computers.entries[number]

    fun inJoinGivenNames(from: FlatInJoinGivenNames): GivenNamesOfJoin = GivenNamesOfJoin(
        byPerson = from.byPerson(),
        maker = from.maker(),
        model = from.model(),
    )

    fun sizes(from: FlatSizes): Sizes = Sizes(
        dock = from.dock(),
        sheet = from.sheet(),
        list = from.list(),
        call = from.call(),
    )

    fun openPage(from: FlatOpenPage): OpenPage = when (val variant = from.variant()) {
        FlatOpenPageVariant.Question -> OpenPage.Question(
            question = QuestionId(from.question()),
            sender = from.sender()?.let { ComputerKey(it) },
        )
        FlatOpenPageVariant.Approval -> OpenPage.Approval(approval = approvalKey(from.approval(openPageApprovalApproval)))
        FlatOpenPageVariant.Notes -> OpenPage.Notes(notes = openNotes(from.notes(openPageNotesNotes)))
        FlatOpenPageVariant.Document -> OpenPage.Document(document = openDocument(from.document(openPageDocumentDocument)))
        FlatOpenPageVariant.Card -> OpenPage.Card(card = inDevicesCardId(from.card(openPageCardCard)))
        FlatOpenPageVariant.Chat -> OpenPage.Chat(chat = openChat(from.chat(openPageChatChat)))
        FlatOpenPageVariant.Transcript -> OpenPage.Transcript(
            transcript = openTranscript(from.transcript(openPageTranscriptTranscript)),
        )
        FlatOpenPageVariant.Step -> OpenPage.Step(step = openStep(from.step(openPageStepStep)))
        FlatOpenPageVariant.Search -> OpenPage.Search(chat = from.searchChat())
        FlatOpenPageVariant.Permissions -> OpenPage.Permissions(form = permissionsForm(from.form(openPagePermissionsForm)))
        else -> throw BadBytes("OpenPage $variant")
    }

    fun openNotes(from: FlatOpenNotes): OpenNotes = when (val variant = from.variant()) {
        FlatOpenNotesVariant.On -> OpenNotes.On(document = inNotesDocument(from.document(openNotesOnDocument)))
        FlatOpenNotesVariant.Review -> OpenNotes.Review(
            review = ReviewIdOfNotes(from.review()),
            sender = from.sender()?.let { ComputerKey(it) },
        )
        else -> throw BadBytes("OpenNotes $variant")
    }

    fun openDocument(from: FlatOpenDocument): OpenDocument = when (val variant = from.variant()) {
        FlatOpenDocumentVariant.Named -> OpenDocument.Named(opening = inDocumentsOpening(from.opening(openDocumentNamedOpening)))
        FlatOpenDocumentVariant.Linked -> OpenDocument.Linked(
            from = linkIn(from.from(openDocumentLinkedFrom)),
            link = inDocumentsOpens(from.link(openDocumentLinkedLink)),
        )
        FlatOpenDocumentVariant.OnBoard -> OpenDocument.OnBoard(
            fonso = FonsoId(from.fonso()),
            target = inWordsTarget(from.target(openDocumentOnBoardTarget)),
        )
        FlatOpenDocumentVariant.Attached -> OpenDocument.Attached(
            question = QuestionId(from.question()),
            attachment = inQuestionAttachment(from.attachment(openDocumentAttachedAttachment)),
        )
        FlatOpenDocumentVariant.InChat -> OpenDocument.InChat(
            page = from.page(),
            file = inChatFileOpens(from.file(openDocumentInChatFile)),
        )
        FlatOpenDocumentVariant.Whole -> OpenDocument.Whole(
            page = from.page(),
            row = from.row(),
            what = inChatAllOf(from.what(openDocumentWholeWhat)),
        )
        FlatOpenDocumentVariant.QuestionWhole -> OpenDocument.QuestionWhole(
            page = from.page(),
            version = from.version(),
            text = inQuestionQuestionText(from.text(openDocumentQuestionWholeText)),
            block = from.block(),
            within = list(from.withinLength()) { from.within(it) },
        )
        FlatOpenDocumentVariant.RoomWhole -> OpenDocument.RoomWhole(
            room = RoomId(from.room()),
            seq = from.seq(),
            block = from.block(),
            within = list(from.withinLength()) { from.within(it) },
        )
        FlatOpenDocumentVariant.SentWhole -> OpenDocument.SentWhole(
            command = MessageIdOfOutbox(from.command()),
            block = from.block(),
            within = list(from.withinLength()) { from.within(it) },
        )
        FlatOpenDocumentVariant.ThreadWhole -> OpenDocument.ThreadWhole(
            page = from.page(),
            message = from.message(),
            block = from.block(),
            within = list(from.withinLength()) { from.within(it) },
        )
        FlatOpenDocumentVariant.Noted -> OpenDocument.Noted(document = inNotesDocument(from.document(openDocumentNotedDocument)))
        else -> throw BadBytes("OpenDocument $variant")
    }

    fun inChatAllOf(from: FlatInChatAllOf): AllOfOfChat = when (val variant = from.variant()) {
        FlatInChatAllOfVariant.Block -> AllOfOfChat.Block(
            block = from.block(),
            within = list(from.withinLength()) { from.within(it) },
        )
        FlatInChatAllOfVariant.Reply -> AllOfOfChat.Reply
        else -> throw BadBytes("AllOfOfChat $variant")
    }

    fun inQuestionQuestionText(from: FlatInQuestionQuestionText): QuestionTextOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionQuestionTextVariant.Question -> QuestionTextOfQuestion.Question
        FlatInQuestionQuestionTextVariant.Context -> QuestionTextOfQuestion.Context
        FlatInQuestionQuestionTextVariant.Why -> QuestionTextOfQuestion.Why
        FlatInQuestionQuestionTextVariant.Scope -> QuestionTextOfQuestion.Scope
        FlatInQuestionQuestionTextVariant.Thread -> QuestionTextOfQuestion.Thread(index = from.index())
        else -> throw BadBytes("QuestionTextOfQuestion $variant")
    }

    fun openChat(from: FlatOpenChat): OpenChat = OpenChat(
        fonso = FonsoId(from.fonso()),
        aim = inChatAim(from.aim(openChatAim)),
    )

    fun inChatAim(from: FlatInChatAim): AimOfChat = when (val variant = from.variant()) {
        FlatInChatAimVariant.Usual -> AimOfChat.Usual
        FlatInChatAimVariant.At -> AimOfChat.At(
            goal = inChatGoal(from.goal(inChatAimAtGoal)),
            sent = if (from.hasSent()) from.sent() else null,
        )
        FlatInChatAimVariant.End -> AimOfChat.End
        else -> throw BadBytes("AimOfChat $variant")
    }

    fun inChatGoal(from: FlatInChatGoal): GoalOfChat = when (val variant = from.variant()) {
        FlatInChatGoalVariant.Message -> GoalOfChat.Message(message = from.message())
        FlatInChatGoalVariant.Call -> GoalOfChat.Call(key = from.key())
        else -> throw BadBytes("GoalOfChat $variant")
    }

    fun openTranscript(from: FlatOpenTranscript): OpenTranscript = OpenTranscript(
        computer = ComputerKey(from.computer()),
        harness = from.harness(),
        session = from.session(),
        title = from.title(),
        fonso = FonsoId(from.fonso()),
    )

    fun openStep(from: FlatOpenStep): OpenStep = OpenStep(
        chat = from.chat(),
        call = from.call(),
    )

    fun permissionsForm(from: FlatPermissionsForm): PermissionsForm = when (val variant = from.variant()) {
        FlatPermissionsFormVariant.Holders -> PermissionsForm.Holders
        FlatPermissionsFormVariant.Holder -> PermissionsForm.Holder(
            holder = inPermissionsHolderKey(from.holder(permissionsFormHolderHolder)),
        )
        FlatPermissionsFormVariant.Search -> PermissionsForm.Search(text = from.text())
        FlatPermissionsFormVariant.Removal -> PermissionsForm.Removal(
            computer = ComputerKey(from.computer()),
            module = from.module(),
            id = from.id(),
        )
        else -> throw BadBytes("PermissionsForm $variant")
    }

    private fun inQuestionDecimalMark(number: Int) = DecimalMarkOfQuestion.entries[number]

    fun phoneNetwork(from: FlatPhoneNetwork): PhoneNetwork = PhoneNetwork(
        connections = list(from.connectionsLength()) { from.connections(it) }.toSet(),
        addresses = list(from.addressesLength()) { phoneAddress(from.addresses(phoneNetworkAddresses, it)) },
        proxy = from.proxy(phoneNetworkProxy)?.let { phoneProxy(it) },
    )

    fun phoneAddress(from: FlatPhoneAddress): PhoneAddress = PhoneAddress(
        address = bytes(from.addressAsByteBuffer()),
        prefix = from.prefix(),
    )

    fun phoneProxy(from: FlatPhoneProxy): PhoneProxy = PhoneProxy(
        host = from.host(),
        port = from.port(),
        exceptions = list(from.exceptionsLength()) { from.exceptions(it) },
    )

    fun command(from: FlatCommand): Command = Command(
        id = from.id(),
        again = from.again(),
        computer = from.computer()?.let { ComputerKey(it) },
        seenRevision = if (from.hasSeenRevision()) from.seenRevision() else null,
        kind = kind(from.kind(commandKind)),
    )

    fun kind(from: FlatKind): Kind = when (val variant = from.variant()) {
        FlatKindVariant.Show -> Kind.Show(view = view(from.view(kindShowView)))
        FlatKindVariant.CheckComputer -> Kind.CheckComputer
        FlatKindVariant.Open -> Kind.Open(page = openPage(from.page(kindOpenPage)))
        FlatKindVariant.OnPage -> Kind.OnPage(
            page = from.onPagePage(),
            input = pageInput(from.input(kindOnPageInput)),
        )
        FlatKindVariant.OnDetails -> Kind.OnDetails(
            fonso = FonsoId(from.fonso()),
            what = onDetails(from.what(kindOnDetailsWhat)),
        )
        FlatKindVariant.OnRoom -> Kind.OnRoom(
            room = RoomId(from.room()),
            what = onRoom(from.onRoomWhat(kindOnRoomOnRoomWhat)),
        )
        FlatKindVariant.Tap -> Kind.Tap(tap = inChangesTap(from.tap(kindTapTap)))
        FlatKindVariant.Owe -> Kind.Owe(owed = inChangesOwed(from.owed(kindOweOwed)))
        FlatKindVariant.Account -> Kind.Account(what = onAccount(from.accountWhat(kindAccountAccountWhat)))
        FlatKindVariant.Told -> Kind.Told(command = from.command())
        FlatKindVariant.Post -> Kind.Post(post = post(from.post(kindPostPost)))
        FlatKindVariant.Send -> Kind.Send(message = toFonso(from.message(kindSendMessage)))
        FlatKindVariant.OnMessage -> Kind.OnMessage(
            message = MessageIdOfOutbox(from.onMessageMessage()),
            what = onMessage(from.onMessageWhat()),
        )
        FlatKindVariant.Dock -> Kind.Dock(command = dockCommand(from.dockCommand(kindDockDockCommand)))
        FlatKindVariant.BellOrder -> Kind.BellOrder(order = bellOrder(from.order()))
        FlatKindVariant.Clear -> Kind.Clear(rows = list(from.rowsLength()) { storageRow(from.rows(it)) })
        FlatKindVariant.OnRecord -> Kind.OnRecord(
            page = from.onRecordPage(),
            what = onRecord(from.onRecordWhat(kindOnRecordOnRecordWhat)),
        )
        FlatKindVariant.AlertsOf -> Kind.AlertsOf(isOn = from.isOn())
        FlatKindVariant.Draft -> Kind.Draft(
            field = field(from.field(kindDraftField)),
            text = from.text(),
            edition = from.edition(),
            cursor = if (from.hasCursor()) from.cursor() else null,
            answers = if (from.hasAnswers()) from.answers() else null,
            urgent = from.urgent(),
        )
        FlatKindVariant.AddFile -> Kind.AddFile(
            field = fileField(from.addFileField(kindAddFileAddFileField)),
            file = inFilesFile(from.file(kindAddFileFile)),
        )
        FlatKindVariant.RemoveFile -> Kind.RemoveFile(
            field = fileField(from.removeFileField(kindRemoveFileRemoveFileField)),
            file = FileIdOfOutbox(from.removeFileFile()),
        )
        FlatKindVariant.Stage -> Kind.Stage(staged = from.staged(), file = inFilesFile(from.file(kindStageFile)))
        FlatKindVariant.Unstage -> Kind.Unstage(staged = from.staged())
        FlatKindVariant.ReadStaged -> Kind.ReadStaged(staged = from.staged())
        FlatKindVariant.Share -> Kind.Share(share = toShare(from.share(kindShareShare)))
        FlatKindVariant.ReadDraft -> Kind.ReadDraft(field = field(from.field(kindReadDraftField)))
        FlatKindVariant.Voice -> Kind.Voice(what = onVoice(from.voiceWhat(kindVoiceVoiceWhat)))
        FlatKindVariant.Call -> Kind.Call(
            call = callNumber(from.call(kindCallCall)),
            what = onCall(from.callWhat(kindCallCallWhat)),
        )
        FlatKindVariant.ForgetLost -> Kind.ForgetLost
        FlatKindVariant.Joining -> Kind.Joining(what = onJoining(from.joiningWhat(kindJoiningJoiningWhat)))
        FlatKindVariant.Leave -> Kind.Leave(step = onLeaving(from.step()))
        FlatKindVariant.Unpair -> Kind.Unpair(step = onLeaving(from.step()))
        FlatKindVariant.Feature -> Kind.Feature(what = onFeature(from.featureWhat(kindFeatureFeatureWhat)))
        FlatKindVariant.KeysAgain -> Kind.KeysAgain
        FlatKindVariant.SendWhatWaits -> Kind.SendWhatWaits
        FlatKindVariant.Answer -> Kind.Answer(
            question = from.question(),
            answer = answer(from.answer(kindAnswerAnswer)),
        )
        FlatKindVariant.Malformed -> Kind.Malformed
        FlatKindVariant.Layout -> Kind.Layout(layout = layout(from.layout(kindLayoutLayout)))
        else -> throw BadBytes("Kind $variant")
    }

    fun pageInput(from: FlatPageInput): PageInput = when (val variant = from.variant()) {
        FlatPageInputVariant.Question -> PageInput.Question(what = onQuestion(from.what(pageInputQuestionWhat)))
        FlatPageInputVariant.Approval -> PageInput.Approval(what = onApproval(from.approvalWhat(pageInputApprovalApprovalWhat)))
        FlatPageInputVariant.Notes -> PageInput.Notes(what = onNotes(from.notesWhat(pageInputNotesNotesWhat)))
        FlatPageInputVariant.Document -> PageInput.Document(what = onDocument(from.documentWhat(pageInputDocumentDocumentWhat)))
        FlatPageInputVariant.Card -> PageInput.Card(what = onCard(from.cardWhat(pageInputCardCardWhat)))
        FlatPageInputVariant.Chat -> PageInput.Chat(what = onChat(from.chatWhat(pageInputChatChatWhat)))
        FlatPageInputVariant.Commands -> PageInput.Commands(what = onCommands(from.commandsWhat(pageInputCommandsCommandsWhat)))
        FlatPageInputVariant.Step -> PageInput.Step(what = onStep(from.stepWhat(pageInputStepStepWhat)))
        FlatPageInputVariant.Search -> PageInput.Search(what = onSearch(from.searchWhat(pageInputSearchSearchWhat)))
        FlatPageInputVariant.Permissions -> PageInput.Permissions(
            what = onPermissions(from.permissionsWhat(pageInputPermissionsPermissionsWhat)),
        )
        else -> throw BadBytes("PageInput $variant")
    }

    fun onQuestion(from: FlatOnQuestion): OnQuestion = when (val variant = from.variant()) {
        FlatOnQuestionVariant.Typed -> OnQuestion.Typed(
            field = inQuestionField(from.field(onQuestionTypedField)),
            number = from.number(),
            text = from.text(),
        )
        FlatOnQuestionVariant.Chose -> OnQuestion.Chose(question = from.question(), option = from.option())
        FlatOnQuestionVariant.Ticked -> OnQuestion.Ticked(
            question = from.tickedQuestion(),
            option = from.option(),
            on = from.on(),
        )
        FlatOnQuestionVariant.OwnWords -> OnQuestion.OwnWords(question = from.question(), on = from.on())
        FlatOnQuestionVariant.Stepped -> OnQuestion.Stepped(question = from.steppedQuestion(), up = from.up())
        FlatOnQuestionVariant.Send -> OnQuestion.Send(page = from.page())
        FlatOnQuestionVariant.Approve -> OnQuestion.Approve(page = from.page())
        FlatOnQuestionVariant.Decline -> OnQuestion.Decline(page = from.page())
        FlatOnQuestionVariant.AskBack -> OnQuestion.AskBack(page = from.page())
        FlatOnQuestionVariant.Keep -> OnQuestion.Keep
        FlatOnQuestionVariant.TakeBack -> OnQuestion.TakeBack
        FlatOnQuestionVariant.Dismiss -> OnQuestion.Dismiss(page = from.page())
        FlatOnQuestionVariant.Recall -> OnQuestion.Recall
        FlatOnQuestionVariant.DeleteWords -> OnQuestion.DeleteWords(page = from.page())
        FlatOnQuestionVariant.WithoutNotes -> OnQuestion.WithoutNotes
        FlatOnQuestionVariant.TryNow -> OnQuestion.TryNow
        else -> throw BadBytes("OnQuestion $variant")
    }

    fun onApproval(from: FlatOnApproval): OnApproval = when (val variant = from.variant()) {
        FlatOnApprovalVariant.Tap -> OnApproval.Tap(tap = inApprovalTap(from.tap(onApprovalTapTap)))
        FlatOnApprovalVariant.FieldChanged -> OnApproval.FieldChanged(version = VersionOfApproval(from.version()), bytes = from.bytes())
        FlatOnApprovalVariant.Send -> OnApproval.Send(
            tap = inApprovalTap(from.tap(onApprovalSendTap)),
            typed = TypedSecret(bytes(from.typedAsByteBuffer())),
        )
        FlatOnApprovalVariant.Pick -> OnApproval.Pick(
            version = VersionOfApproval(from.version()),
            section = from.section(),
            thing = from.thing(),
            on = from.on(),
        )
        FlatOnApprovalVariant.Allow -> OnApproval.Allow(allow = inApprovalAllow(from.allow(onApprovalAllowAllow)))
        FlatOnApprovalVariant.Switch -> OnApproval.Switch(
            version = VersionOfApproval(from.version()),
            thing = from.thing(),
            on = from.on(),
        )
        FlatOnApprovalVariant.Length -> OnApproval.Length(version = VersionOfApproval(from.version()), length = from.length())
        FlatOnApprovalVariant.Worktrees -> OnApproval.Worktrees(version = VersionOfApproval(from.version()), on = from.on())
        FlatOnApprovalVariant.TextWasRead -> OnApproval.TextWasRead(text = TextIdOfApproval(from.text()))
        FlatOnApprovalVariant.RowsWereRead -> OnApproval.RowsWereRead(rows = RowsIdOfApproval(from.rows()))
        FlatOnApprovalVariant.LookAgain -> OnApproval.LookAgain
        else -> throw BadBytes("OnApproval $variant")
    }

    fun inApprovalTap(from: FlatInApprovalTap): TapOfApproval = TapOfApproval(
        version = VersionOfApproval(from.version()),
        choices = ChoicesVersionOfApproval(from.choices()),
        option = from.option(),
    )

    fun inApprovalAllow(from: FlatInApprovalAllow): AllowOfApproval = AllowOfApproval(
        version = VersionOfApproval(from.version()),
        length = from.length(),
        things = list(from.thingsLength()) { from.things(it) },
    )

    fun onNotes(from: FlatOnNotes): OnNotes = when (val variant = from.variant()) {
        FlatOnNotesVariant.Begin -> OnNotes.Begin(
            id = DraftIdOfNotes(from.id()),
            kind = inNotesWrites(from.kind()),
            on = selected(from.on(onNotesBeginOn)),
            version = from.version(),
        )
        FlatOnNotesVariant.Kind -> OnNotes.Kind(note = NoteKeyOfNotes(from.note()), kind = inNotesWrites(from.kind()))
        FlatOnNotesVariant.Answer -> OnNotes.Answer(id = DraftIdOfNotes(from.id()), note = NoteKeyOfNotes(from.note()))
        FlatOnNotesVariant.Mark -> OnNotes.Mark(note = NoteKeyOfNotes(from.note()), mark = inNotesMarks(from.mark()))
        FlatOnNotesVariant.Typed -> OnNotes.Typed(
            field = inNotesField(from.field(onNotesTypedField)),
            edition = from.edition(),
            text = from.text(),
        )
        FlatOnNotesVariant.Discard -> OnNotes.Discard(draft = inNotesDraft(from.draft(onNotesDiscardDraft)))
        FlatOnNotesVariant.SheetClosed -> OnNotes.SheetClosed
        FlatOnNotesVariant.Saw -> OnNotes.Saw(note = NoteKeyOfNotes(from.note()))
        FlatOnNotesVariant.Send -> OnNotes.Send
        FlatOnNotesVariant.TakeBack -> OnNotes.TakeBack(set = SetNumberOfNotes(from.set()))
        FlatOnNotesVariant.Delete -> OnNotes.Delete(set = SetNumberOfNotes(from.set()))
        FlatOnNotesVariant.TryNow -> OnNotes.TryNow
        FlatOnNotesVariant.OpenVersion -> OnNotes.OpenVersion(
            number = from.number(),
            shows = versionShows(from.shows()),
            line = if (from.hasLine()) from.line() else null,
        )
        FlatOnNotesVariant.CloseVersion -> OnNotes.CloseVersion
        FlatOnNotesVariant.VersionRows -> OnNotes.VersionRows(first = from.first())
        else -> throw BadBytes("OnNotes $variant")
    }

    private fun inNotesWrites(number: Int) = WritesOfNotes.entries[number]

    fun selected(from: FlatSelected): Selected = when (val variant = from.variant()) {
        FlatSelectedVariant.Between -> Selected.Between(
            one = inDocumentsSpot(from.one(selectedBetweenOne)),
            other = inDocumentsSpot(from.other(selectedBetweenOther)),
        )
        FlatSelectedVariant.Whole -> Selected.Whole
        else -> throw BadBytes("Selected $variant")
    }

    fun inDocumentsSpot(from: FlatInDocumentsSpot): SpotOfDocuments = SpotOfDocuments(
        piece = inDocumentsPiece(from.piece(inDocumentsSpotPiece)),
        letter = from.letter(),
    )

    private fun inNotesMarks(number: Int) = MarksOfNotes.entries[number]

    fun inNotesDraft(from: FlatInNotesDraft): DraftOfNotes = when (val variant = from.variant()) {
        FlatInNotesDraftVariant.Note -> DraftOfNotes.Note(note = NoteKeyOfNotes(from.note()))
        FlatInNotesDraftVariant.Answer -> DraftOfNotes.Answer(draft = DraftIdOfNotes(from.draft()))
        FlatInNotesDraftVariant.Mark -> DraftOfNotes.Mark(note = NoteKeyOfNotes(from.note()))
        else -> throw BadBytes("DraftOfNotes $variant")
    }

    fun onDocument(from: FlatOnDocument): OnDocument = when (val variant = from.variant()) {
        FlatOnDocumentVariant.Rows -> OnDocument.Rows(text = from.text(), from = rowsFrom(from.from(onDocumentRowsFrom)))
        FlatOnDocumentVariant.MoreAbove -> OnDocument.MoreAbove(number = from.number())
        FlatOnDocumentVariant.MoreBelow -> OnDocument.MoreBelow(number = from.number())
        FlatOnDocumentVariant.LoadAll -> OnDocument.LoadAll
        FlatOnDocumentVariant.TryAgain -> OnDocument.TryAgain
        FlatOnDocumentVariant.ShowNewer -> OnDocument.ShowNewer
        FlatOnDocumentVariant.ShowWeb -> OnDocument.ShowWeb
        FlatOnDocumentVariant.RunFully -> OnDocument.RunFully
        FlatOnDocumentVariant.Copy -> OnDocument.Copy
        FlatOnDocumentVariant.CopyText -> OnDocument.CopyText
        else -> throw BadBytes("OnDocument $variant")
    }

    fun rowsFrom(from: FlatRowsFrom): RowsFrom = when (val variant = from.variant()) {
        FlatRowsFromVariant.At -> RowsFrom.At(row = from.row())
        FlatRowsFromVariant.Before -> RowsFrom.Before(row = from.row())
        else -> throw BadBytes("RowsFrom $variant")
    }

    fun onCard(from: FlatOnCard): OnCard = when (val variant = from.variant()) {
        FlatOnCardVariant.Tap -> OnCard.Tap(tap = inDevicesTap(from.tap(onCardTapTap)))
        FlatOnCardVariant.CloseField -> OnCard.CloseField
        FlatOnCardVariant.Typed -> OnCard.Typed(
            version = VersionOfDevices(from.version()),
            text = TypedOfDevices(from.text()),
        )
        FlatOnCardVariant.Confirm -> OnCard.Confirm(version = VersionOfDevices(from.version()))
        else -> throw BadBytes("OnCard $variant")
    }

    fun inDevicesTap(from: FlatInDevicesTap): TapOfDevices = TapOfDevices(
        version = VersionOfDevices(from.version()),
        button = inDevicesButton(from.button()),
    )

    private fun inDevicesButton(number: Int) = ButtonOfDevices.entries[number]

    fun onChat(from: FlatOnChat): OnChat = when (val variant = from.variant()) {
        FlatOnChatVariant.Sees -> OnChat.Sees(window = inChatWindow(from.window(onChatSeesWindow)))
        FlatOnChatVariant.Near -> OnChat.Near(
            onScreen = list(from.onScreenLength()) { from.onScreen(it) },
            beside = list(from.besideLength()) { from.beside(it) },
        )
        FlatOnChatVariant.Folds -> OnChat.Folds(line = from.line(), open = from.open())
        FlatOnChatVariant.Shows -> OnChat.Shows(level = inChatLevel(from.level()))
        FlatOnChatVariant.LookFor -> OnChat.LookFor(
            goal = inChatGoal(from.goal(onChatLookForGoal)),
            sent = if (from.hasSent()) from.sent() else null,
        )
        FlatOnChatVariant.ToEnd -> OnChat.ToEnd
        FlatOnChatVariant.TakesBack -> OnChat.TakesBack(key = from.key())
        else -> throw BadBytes("OnChat $variant")
    }

    fun inChatWindow(from: FlatInChatWindow): WindowOfChat = WindowOfChat(
        first = from.first(),
        offset = from.offset(),
        last = from.last(),
        isAtEnd = from.isAtEnd(),
        byHand = from.byHand(),
    )

    fun onCommands(from: FlatOnCommands): OnCommands = when (val variant = from.variant()) {
        FlatOnCommandsVariant.Field -> OnCommands.Field(text = from.text(), hasMore = from.hasMore())
        FlatOnCommandsVariant.Pick -> OnCommands.Pick(command = inCommandsCommandKey(from.command(onCommandsPickCommand)))
        FlatOnCommandsVariant.Drop -> OnCommands.Drop
        FlatOnCommandsVariant.Set -> OnCommands.Set(
            key = from.key(),
            given = inCommandsGiven(from.given(onCommandsSetGiven)),
        )
        FlatOnCommandsVariant.Press -> OnCommands.Press(seen = PreviewIdOfCommands(from.seen()), held = from.held())
        FlatOnCommandsVariant.Dismiss -> OnCommands.Dismiss
        else -> throw BadBytes("OnCommands $variant")
    }

    fun inCommandsGiven(from: FlatInCommandsGiven): GivenOfCommands = when (val variant = from.variant()) {
        FlatInCommandsGivenVariant.Text -> GivenOfCommands.Text(text = from.text())
        FlatInCommandsGivenVariant.Choice -> GivenOfCommands.Choice(value = from.value())
        FlatInCommandsGivenVariant.Switch -> GivenOfCommands.Switch(isOn = from.isOn())
        else -> throw BadBytes("GivenOfCommands $variant")
    }

    fun onStep(from: FlatOnStep): OnStep = when (val variant = from.variant()) {
        FlatOnStepVariant.Next -> OnStep.Next
        FlatOnStepVariant.Before -> OnStep.Before
        FlatOnStepVariant.Again -> OnStep.Again
        FlatOnStepVariant.Lines -> OnStep.Lines(text = from.text(), from = rowsFrom(from.from(onStepLinesFrom)))
        FlatOnStepVariant.Follows -> OnStep.Follows(on = from.on())
        FlatOnStepVariant.Copy -> OnStep.Copy(number = from.number())
        FlatOnStepVariant.Share -> OnStep.Share(number = from.number())
        else -> throw BadBytes("OnStep $variant")
    }

    fun onSearch(from: FlatOnSearch): OnSearch = when (val variant = from.variant()) {
        FlatOnSearchVariant.Types -> OnSearch.Types(text = from.text())
        FlatOnSearchVariant.More -> OnSearch.More
        FlatOnSearchVariant.Again -> OnSearch.Again
        FlatOnSearchVariant.GoTo -> OnSearch.GoTo(text = from.text())
        else -> throw BadBytes("OnSearch $variant")
    }

    fun onPermissions(from: FlatOnPermissions): OnPermissions = when (val variant = from.variant()) {
        FlatOnPermissionsVariant.Look -> OnPermissions.Look(form = permissionsForm(from.form(onPermissionsLookForm)))
        FlatOnPermissionsVariant.Press -> OnPermissions.Press(row = RowKeyOfPermissions(from.row()))
        FlatOnPermissionsVariant.PressConfirm -> OnPermissions.PressConfirm(
            row = RowKeyOfPermissions(from.row()),
            computer = ComputerKey(from.computer()),
        )
        FlatOnPermissionsVariant.PressConfirmAll -> OnPermissions.PressConfirmAll(
            holder = inPermissionsHolderKey(from.holder(onPermissionsPressConfirmAllHolder)),
            computer = ComputerKey(from.computer()),
        )
        FlatOnPermissionsVariant.Again -> OnPermissions.Again
        FlatOnPermissionsVariant.Confirm -> OnPermissions.Confirm(
            question = QuestionIdOfPermissions(from.question()),
            computer = from.confirmComputer()?.let { ComputerKey(it) },
        )
        FlatOnPermissionsVariant.Sign -> OnPermissions.Sign(question = QuestionIdOfPermissions(from.question()))
        FlatOnPermissionsVariant.Dismiss -> OnPermissions.Dismiss
        FlatOnPermissionsVariant.PutAway -> OnPermissions.PutAway(said = from.said())
        FlatOnPermissionsVariant.DismissWentBack -> OnPermissions.DismissWentBack(computer = ComputerKey(from.computer()), number = from.number())
        else -> throw BadBytes("OnPermissions $variant")
    }

    fun onDetails(from: FlatOnDetails): OnDetails = when (val variant = from.variant()) {
        FlatOnDetailsVariant.ReadAnew -> OnDetails.ReadAnew
        FlatOnDetailsVariant.Older -> OnDetails.Older(tab = inDetailsTab(from.tab()))
        FlatOnDetailsVariant.Choose -> OnDetails.Choose(kind = from.kind(onDetailsChooseKind)?.let { inDetailsWorkKind(it) })
        FlatOnDetailsVariant.Card -> OnDetails.Card(work = from.work(onDetailsCardWork)?.let { inDetailsWorkKey(it) })
        FlatOnDetailsVariant.Work -> OnDetails.Work(id = from.id())
        else -> throw BadBytes("OnDetails $variant")
    }

    private fun inDetailsTab(number: Int) = TabOfDetails.entries[number]

    fun onRoom(from: FlatOnRoom): OnRoom = when (val variant = from.variant()) {
        FlatOnRoomVariant.Older -> OnRoom.Older(gap = from.gap())
        FlatOnRoomVariant.GoTo -> OnRoom.GoTo(post = from.post())
        FlatOnRoomVariant.Moved -> OnRoom.Moved
        FlatOnRoomVariant.Read -> OnRoom.Read(seq = from.seq())
        FlatOnRoomVariant.Near -> OnRoom.Near(
            onScreen = list(from.onScreenLength()) { inRoomsRowKey(from.onScreen(onRoomNearOnScreen, it)) },
            beside = list(from.besideLength()) { inRoomsRowKey(from.beside(onRoomNearBeside, it)) },
        )
        else -> throw BadBytes("OnRoom $variant")
    }

    fun inChangesTap(from: FlatInChangesTap): TapOfChanges = when (val variant = from.variant()) {
        FlatInChangesTapVariant.Answer -> TapOfChanges.Answer(
            answerQuestion = inChangesAnswerQuestion(from.answerQuestion(inChangesTapAnswerAnswerQuestion)),
        )
        FlatInChangesTapVariant.Clarify -> TapOfChanges.Clarify(clarify = inChangesClarify(from.clarify(inChangesTapClarifyClarify)))
        FlatInChangesTapVariant.KeepForLater -> TapOfChanges.KeepForLater(
            keepForLater = inChangesKeepForLater(from.keepForLater(inChangesTapKeepForLaterKeepForLater)),
        )
        FlatInChangesTapVariant.Dismiss -> TapOfChanges.Dismiss(dismiss = inChangesDismiss(from.dismiss(inChangesTapDismissDismiss)))
        FlatInChangesTapVariant.Approve -> TapOfChanges.Approve(approve = inChangesApprove(from.approve(inChangesTapApproveApprove)))
        FlatInChangesTapVariant.Stop -> TapOfChanges.Stop(stop = inChangesStop(from.stop(inChangesTapStopStop)))
        FlatInChangesTapVariant.SetDnd -> TapOfChanges.SetDnd(setDnd = inChangesSetDnd(from.setDnd(inChangesTapSetDndSetDnd)))
        FlatInChangesTapVariant.ClearDnd -> TapOfChanges.ClearDnd(
            clearDnd = inChangesClearDnd(from.clearDnd(inChangesTapClearDndClearDnd)),
        )
        FlatInChangesTapVariant.CreateRoom -> TapOfChanges.CreateRoom(
            createRoom = inChangesCreateRoom(from.createRoom(inChangesTapCreateRoomCreateRoom)),
        )
        FlatInChangesTapVariant.Invite -> TapOfChanges.Invite(invite = inChangesInvite(from.invite(inChangesTapInviteInvite)))
        FlatInChangesTapVariant.Remove -> TapOfChanges.Remove(remove = inChangesRemove(from.remove(inChangesTapRemoveRemove)))
        FlatInChangesTapVariant.Leave -> TapOfChanges.Leave(leave = inChangesLeave(from.leave(inChangesTapLeaveLeave)))
        FlatInChangesTapVariant.EndRoom -> TapOfChanges.EndRoom(endRoom = inChangesEndRoom(from.endRoom(inChangesTapEndRoomEndRoom)))
        FlatInChangesTapVariant.AgreeToPost -> TapOfChanges.AgreeToPost(
            agreeToPost = inChangesAgreeToPost(from.agreeToPost(inChangesTapAgreeToPostAgreeToPost)),
        )
        FlatInChangesTapVariant.RunCommand -> TapOfChanges.RunCommand(
            runCommand = inChangesRunCommand(from.runCommand(inChangesTapRunCommandRunCommand)),
        )
        FlatInChangesTapVariant.Unmute -> TapOfChanges.Unmute(unmute = inChangesUnmute(from.unmute(inChangesTapUnmuteUnmute)))
        FlatInChangesTapVariant.Revoke -> TapOfChanges.Revoke(revoke = inChangesRevoke(from.revoke(inChangesTapRevokeRevoke)))
        else -> throw BadBytes("TapOfChanges $variant")
    }

    fun inChangesAnswerQuestion(from: FlatInChangesAnswerQuestion): AnswerQuestionOfChanges = AnswerQuestionOfChanges(
        question = from.question(),
        revision = from.revision(),
        answer = inChangesAnswers(from.answer(inChangesAnswerQuestionAnswer)),
        photos = list(from.photosLength()) { inChangesPhoto(from.photos(inChangesAnswerQuestionPhotos, it)) },
        notes = from.notes()?.let { NotesOfChanges(it) },
    )

    fun inChangesAnswers(from: FlatInChangesAnswers): AnswersOfChanges = when (val variant = from.variant()) {
        FlatInChangesAnswersVariant.One -> AnswersOfChanges.One(words = WordsOfChanges(from.words()))
        FlatInChangesAnswersVariant.Proposal -> AnswersOfChanges.Proposal(yes = from.yes(), reply = from.reply()?.let { WordsOfChanges(it) })
        FlatInChangesAnswersVariant.Form -> AnswersOfChanges.Form(
            round = from.round(),
            answers = list(from.answersLength()) { pairOfTextAndInChangesFormAnswer(from.answers(inChangesAnswersFormAnswers, it)) },
        )
        else -> throw BadBytes("AnswersOfChanges $variant")
    }

    fun inChangesFormAnswer(from: FlatInChangesFormAnswer): FormAnswerOfChanges = when (val variant = from.variant()) {
        FlatInChangesFormAnswerVariant.One -> FormAnswerOfChanges.One(choice = inChangesChoice(from.choice(inChangesFormAnswerOneChoice)))
        FlatInChangesFormAnswerVariant.Several -> FormAnswerOfChanges.Several(
            choices = list(from.choicesLength()) { inChangesChoice(from.choices(inChangesFormAnswerSeveralChoices, it)) },
        )
        FlatInChangesFormAnswerVariant.Text -> FormAnswerOfChanges.Text(words = WordsOfChanges(from.words()))
        FlatInChangesFormAnswerVariant.Number -> FormAnswerOfChanges.Number(number = from.number())
        else -> throw BadBytes("FormAnswerOfChanges $variant")
    }

    fun inChangesChoice(from: FlatInChangesChoice): ChoiceOfChanges = when (val variant = from.variant()) {
        FlatInChangesChoiceVariant.Option -> ChoiceOfChanges.Option(text = from.text())
        FlatInChangesChoiceVariant.Own -> ChoiceOfChanges.Own(words = WordsOfChanges(from.words()))
        else -> throw BadBytes("ChoiceOfChanges $variant")
    }

    fun inChangesPhoto(from: FlatInChangesPhoto): PhotoOfChanges = PhotoOfChanges(
        file = from.file(),
        name = from.name(),
    )

    fun inChangesClarify(from: FlatInChangesClarify): ClarifyOfChanges = ClarifyOfChanges(
        question = from.question(),
        text = WordsOfChanges(from.text()),
        photos = list(from.photosLength()) { inChangesPhoto(from.photos(inChangesClarifyPhotos, it)) },
    )

    fun inChangesKeepForLater(from: FlatInChangesKeepForLater): KeepForLaterOfChanges = KeepForLaterOfChanges(
        question = from.question(),
        keep = inChangesKeep(from.keep(inChangesKeepForLaterKeep)),
    )

    fun inChangesKeep(from: FlatInChangesKeep): KeepOfChanges = when (val variant = from.variant()) {
        FlatInChangesKeepVariant.Yes -> KeepOfChanges.Yes(words = from.words()?.let { WordsOfChanges(it) })
        FlatInChangesKeepVariant.No -> KeepOfChanges.No
        else -> throw BadBytes("KeepOfChanges $variant")
    }

    fun inChangesDismiss(from: FlatInChangesDismiss): DismissOfChanges = DismissOfChanges(
        question = from.question(),
        revision = from.revision(),
        words = from.words()?.let { WordsOfChanges(it) },
    )

    fun inChangesApprove(from: FlatInChangesApprove): ApproveOfChanges = ApproveOfChanges(
        params = Json(from.params()),
    )

    fun inChangesStop(from: FlatInChangesStop): StopOfChanges = StopOfChanges(
        harness = from.harness(),
        session = from.session(),
        run = from.run(),
    )

    fun inChangesSetDnd(from: FlatInChangesSetDnd): SetDndOfChanges = SetDndOfChanges(
        whom = inChangesWhom(from.whom(inChangesSetDndWhom)),
        until = if (from.hasUntil()) from.until() else null,
    )

    fun inChangesWhom(from: FlatInChangesWhom): WhomOfChanges = when (val variant = from.variant()) {
        FlatInChangesWhomVariant.All -> WhomOfChanges.All
        FlatInChangesWhomVariant.Fonso -> WhomOfChanges.Fonso(fonso = from.fonso())
        FlatInChangesWhomVariant.Asleep -> WhomOfChanges.Asleep(text = from.text())
        else -> throw BadBytes("WhomOfChanges $variant")
    }

    fun inChangesClearDnd(from: FlatInChangesClearDnd): ClearDndOfChanges = ClearDndOfChanges(
        whom = inChangesWhom(from.whom(inChangesClearDndWhom)),
    )

    fun inChangesCreateRoom(from: FlatInChangesCreateRoom): CreateRoomOfChanges = CreateRoomOfChanges(
        title = WordsOfChanges(from.title()),
        members = list(from.membersLength()) { inChangesMember(from.members(inChangesCreateRoomMembers, it)) },
        open = from.open(),
    )

    fun inChangesMember(from: FlatInChangesMember): MemberOfChanges = when (val variant = from.variant()) {
        FlatInChangesMemberVariant.Id -> MemberOfChanges.Id(text = from.text())
        FlatInChangesMemberVariant.Name -> MemberOfChanges.Name(text = from.text())
        else -> throw BadBytes("MemberOfChanges $variant")
    }

    fun inChangesInvite(from: FlatInChangesInvite): InviteOfChanges = InviteOfChanges(
        room = from.room(),
        member = inChangesMember(from.member(inChangesInviteMember)),
    )

    fun inChangesRemove(from: FlatInChangesRemove): RemoveOfChanges = RemoveOfChanges(
        room = from.room(),
        member = inChangesMember(from.member(inChangesRemoveMember)),
    )

    fun inChangesLeave(from: FlatInChangesLeave): LeaveOfChanges = LeaveOfChanges(
        room = from.room(),
    )

    fun inChangesEndRoom(from: FlatInChangesEndRoom): EndRoomOfChanges = EndRoomOfChanges(
        room = from.room(),
    )

    fun inChangesAgreeToPost(from: FlatInChangesAgreeToPost): AgreeToPostOfChanges = AgreeToPostOfChanges(
        room = from.room(),
        post = from.post(),
    )

    fun inChangesRunCommand(from: FlatInChangesRunCommand): RunCommandOfChanges = RunCommandOfChanges(
        module = from.module(),
        command = from.command(),
        subject = Json(from.subject()),
        args = Json(from.args()),
        preview = from.preview(),
    )

    fun inChangesUnmute(from: FlatInChangesUnmute): UnmuteOfChanges = UnmuteOfChanges(
        mute = from.mute(),
    )

    fun inChangesRevoke(from: FlatInChangesRevoke): RevokeOfChanges = RevokeOfChanges(
        params = Json(from.params()),
    )

    fun onAccount(from: FlatOnAccount): OnAccount = when (val variant = from.variant()) {
        FlatOnAccountVariant.AlertTapped -> OnAccount.AlertTapped
        FlatOnAccountVariant.LookAgain -> OnAccount.LookAgain
        FlatOnAccountVariant.SetUp -> OnAccount.SetUp
        FlatOnAccountVariant.LeaveSetUp -> OnAccount.LeaveSetUp
        FlatOnAccountVariant.CancelDeletion -> OnAccount.CancelDeletion(
            deletion = inDevicesCardId(from.deletion(onAccountCancelDeletionDeletion)),
        )
        FlatOnAccountVariant.Delete -> OnAccount.Delete(what = onDeleting(from.what(onAccountDeleteWhat)))
        else -> throw BadBytes("OnAccount $variant")
    }

    fun onDeleting(from: FlatOnDeleting): OnDeleting = when (val variant = from.variant()) {
        FlatOnDeletingVariant.Open -> OnDeleting.Open
        FlatOnDeletingVariant.Continue -> OnDeleting.Continue
        FlatOnDeletingVariant.SignIn -> OnDeleting.SignIn(way = inJoinSignInWith(from.way(onDeletingSignInWay)))
        FlatOnDeletingVariant.EnterCode -> OnDeleting.EnterCode(code = SecretOfJoin(from.code()))
        FlatOnDeletingVariant.SendAgain -> OnDeleting.SendAgain
        FlatOnDeletingVariant.Held -> OnDeleting.Held(hold = HoldIdOfDeletion(from.hold()))
        FlatOnDeletingVariant.LookAgain -> OnDeleting.LookAgain
        FlatOnDeletingVariant.Back -> OnDeleting.Back
        else -> throw BadBytes("OnDeleting $variant")
    }

    fun inJoinSignInWith(from: FlatInJoinSignInWith): SignInWithOfJoin = when (val variant = from.variant()) {
        FlatInJoinSignInWithVariant.Email -> SignInWithOfJoin.Email(address = AddressOfJoin(from.address()))
        FlatInJoinSignInWithVariant.Passkey -> SignInWithOfJoin.Passkey
        FlatInJoinSignInWithVariant.GitHub -> SignInWithOfJoin.GitHub
        FlatInJoinSignInWithVariant.Google -> SignInWithOfJoin.Google
        FlatInJoinSignInWithVariant.Apple -> SignInWithOfJoin.Apple
        else -> throw BadBytes("SignInWithOfJoin $variant")
    }

    fun post(from: FlatPost): Post = Post(
        room = RoomId(from.room()),
        text = from.text(),
        edition = from.edition(),
        urgent = from.urgent(),
        answers = if (from.hasAnswers()) from.answers() else null,
    )

    fun toFonso(from: FlatToFonso): ToFonso = ToFonso(
        fonso = FonsoId(from.fonso()),
        text = from.text(),
        edition = from.edition(),
        files = list(from.filesLength()) { FileIdOfOutbox(from.files(it)) },
    )

    private fun onMessage(number: Int) = OnMessage.entries[number]

    fun dockCommand(from: FlatDockCommand): DockCommand = when (val variant = from.variant()) {
        FlatDockCommandVariant.Touched -> DockCommand.Touched(on = from.on())
        FlatDockCommandVariant.Passes -> DockCommand.Passes(fonso = FonsoId(from.fonso()))
        FlatDockCommandVariant.Chosen -> DockCommand.Chosen(fonso = FonsoId(from.fonso()))
        FlatDockCommandVariant.Filter -> DockCommand.Filter(
            value = filterValue(from.value(dockCommandFilterValue)),
            isChosen = from.isChosen(),
        )
        FlatDockCommandVariant.ClearFilter -> DockCommand.ClearFilter
        else -> throw BadBytes("DockCommand $variant")
    }

    fun onRecord(from: FlatOnRecord): OnRecord = when (val variant = from.variant()) {
        FlatOnRecordVariant.Piece -> OnRecord.Piece(number = from.number())
        FlatOnRecordVariant.Share -> OnRecord.Share
        else -> throw BadBytes("OnRecord $variant")
    }

    fun fileField(from: FlatFileField): FileField = when (val variant = from.variant()) {
        FlatFileFieldVariant.Draft -> FileField.Draft(field = field(from.field(fileFieldDraftField)))
        FlatFileFieldVariant.Question -> FileField.Question(
            question = QuestionId(from.question()),
            of = inQuestionPhotosOf(from.of()),
        )
        else -> throw BadBytes("FileField $variant")
    }

    private fun inQuestionPhotosOf(number: Int) = PhotosOfOfQuestion.entries[number]

    fun toShare(from: FlatToShare): ToShare = ToShare(
        staged = from.staged(),
        note = from.note(),
        given = shared(from.given(toShareGiven)),
        to = list(from.toLength()) { shareTo(from.to(toShareTo, it)) },
    )

    fun shared(from: FlatShared): Shared = Shared(
        title = from.title(),
        texts = list(from.textsLength()) { from.texts(it) },
        files = list(from.filesLength()) { FileIdOfOutbox(from.files(it)) },
    )

    fun onVoice(from: FlatOnVoice): OnVoice = when (val variant = from.variant()) {
        FlatOnVoiceVariant.Begin -> OnVoice.Begin(
            recording = RecordingIdOfVoice(from.recording()),
            field = writingField(from.field(onVoiceBeginField)),
            cursor = if (from.hasCursor()) from.cursor() else null,
        )
        FlatOnVoiceVariant.LetGo -> OnVoice.LetGo(recording = RecordingIdOfVoice(from.recording()))
        FlatOnVoiceVariant.CutOff -> OnVoice.CutOff(recording = RecordingIdOfVoice(from.recording()))
        FlatOnVoiceVariant.NoMicrophone -> OnVoice.NoMicrophone(recording = RecordingIdOfVoice(from.recording()))
        FlatOnVoiceVariant.IsOff -> OnVoice.IsOff(recording = RecordingIdOfVoice(from.recording()))
        FlatOnVoiceVariant.Discard -> OnVoice.Discard(recording = RecordingIdOfVoice(from.recording()))
        FlatOnVoiceVariant.Use -> OnVoice.Use(recording = RecordingIdOfVoice(from.recording()))
        else -> throw BadBytes("OnVoice $variant")
    }

    fun onCall(from: FlatOnCall): OnCall = when (val variant = from.variant()) {
        FlatOnCallVariant.Begin -> OnCall.Begin(fonso = FonsoId(from.fonso()))
        FlatOnCallVariant.HangUp -> OnCall.HangUp
        FlatOnCallVariant.Mute -> OnCall.Mute(on = from.on())
        FlatOnCallVariant.Resume -> OnCall.Resume
        FlatOnCallVariant.Camera -> OnCall.Camera(on = from.on())
        FlatOnCallVariant.TurnCamera -> OnCall.TurnCamera
        FlatOnCallVariant.Close -> OnCall.Close
        else -> throw BadBytes("OnCall $variant")
    }

    fun onJoining(from: FlatOnJoining): OnJoining = when (val variant = from.variant()) {
        FlatOnJoiningVariant.SignIn -> OnJoining.SignIn(way = inJoinSignInWith(from.way(onJoiningSignInWay)))
        FlatOnJoiningVariant.SecondAccount -> OnJoining.SecondAccount
        FlatOnJoiningVariant.EnterCode -> OnJoining.EnterCode(code = SecretOfJoin(from.code()))
        FlatOnJoiningVariant.SendAgain -> OnJoining.SendAgain
        FlatOnJoiningVariant.TryAgain -> OnJoining.TryAgain
        FlatOnJoiningVariant.StopWaiting -> OnJoining.StopWaiting
        FlatOnJoiningVariant.Scanned -> OnJoining.Scanned(text = SecretOfJoin(from.text()))
        FlatOnJoiningVariant.PairItToo -> OnJoining.PairItToo
        FlatOnJoiningVariant.Accepted -> OnJoining.Accepted(yes = from.yes())
        FlatOnJoiningVariant.Confirm -> OnJoining.Confirm(computer = ComputerKey(from.computer()))
        FlatOnJoiningVariant.Compared -> OnJoining.Compared(code = from.code(), same = from.same())
        FlatOnJoiningVariant.Stop -> OnJoining.Stop
        FlatOnJoiningVariant.LookAgain -> OnJoining.LookAgain(computer = ComputerKey(from.computer()))
        FlatOnJoiningVariant.Rename -> OnJoining.Rename(name = from.name())
        FlatOnJoiningVariant.AcceptOffer -> OnJoining.AcceptOffer(
            offer = OfferIdOfJoin(from.offer()),
            computers = list(from.computersLength()) { ComputerKey(from.computers(it)) },
        )
        FlatOnJoiningVariant.CloseOffer -> OnJoining.CloseOffer(offer = OfferIdOfJoin(from.offer()))
        FlatOnJoiningVariant.Close -> OnJoining.Close
        FlatOnJoiningVariant.Returned -> OnJoining.Returned(address = SecretOfJoin(from.address()))
        else -> throw BadBytes("OnJoining $variant")
    }

    private fun onLeaving(number: Int) = OnLeaving.entries[number]

    fun onFeature(from: FlatOnFeature): OnFeature = when (val variant = from.variant()) {
        FlatOnFeatureVariant.Open -> OnFeature.Open(page = inFeaturesOpen(from.page(onFeatureOpenPage)))
        FlatOnFeatureVariant.Waits -> OnFeature.Waits(waits = waitsKey(from.waits(onFeatureWaitsWaits)))
        FlatOnFeatureVariant.Input -> OnFeature.Input(
            page = from.inputPage(),
            input = inFeaturesInput(from.input(onFeatureInputInput)),
        )
        FlatOnFeatureVariant.Close -> OnFeature.Close(page = from.closePage())
        FlatOnFeatureVariant.OnTop -> OnFeature.OnTop(page = if (from.hasOnTopPage()) from.onTopPage() else null)
        else -> throw BadBytes("OnFeature $variant")
    }

    fun inFeaturesInput(from: FlatInFeaturesInput): InputOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesInputVariant.Programs -> InputOfFeatures.Programs(
            onPrograms = inFeaturesOnPrograms(from.onPrograms(inFeaturesInputProgramsOnPrograms)),
        )
        FlatInFeaturesInputVariant.Run -> InputOfFeatures.Run(onRun = inFeaturesOnRun(from.onRun(inFeaturesInputRunOnRun)))
        FlatInFeaturesInputVariant.Budgets -> InputOfFeatures.Budgets(
            onBudgets = inFeaturesOnBudgets(from.onBudgets(inFeaturesInputBudgetsOnBudgets)),
        )
        FlatInFeaturesInputVariant.SignIns -> InputOfFeatures.SignIns(
            onSignIns = inFeaturesOnSignIns(from.onSignIns(inFeaturesInputSignInsOnSignIns)),
        )
        FlatInFeaturesInputVariant.Secrets -> InputOfFeatures.Secrets(
            onSecrets = inFeaturesOnSecrets(from.onSecrets(inFeaturesInputSecretsOnSecrets)),
        )
        FlatInFeaturesInputVariant.Shells -> InputOfFeatures.Shells(
            onShells = inFeaturesOnShells(from.onShells(inFeaturesInputShellsOnShells)),
        )
        FlatInFeaturesInputVariant.Verify -> InputOfFeatures.Verify(
            onVerify = inFeaturesOnVerify(from.onVerify(inFeaturesInputVerifyOnVerify)),
        )
        FlatInFeaturesInputVariant.Folders -> InputOfFeatures.Folders(
            onFolders = inFeaturesOnFolders(from.onFolders(inFeaturesInputFoldersOnFolders)),
        )
        FlatInFeaturesInputVariant.History -> InputOfFeatures.History(
            onHistory = inFeaturesOnHistory(from.onHistory(inFeaturesInputHistoryOnHistory)),
        )
        FlatInFeaturesInputVariant.Profile -> InputOfFeatures.Profile(
            onProfile = inFeaturesOnProfile(from.onProfile(inFeaturesInputProfileOnProfile)),
        )
        FlatInFeaturesInputVariant.Reach -> InputOfFeatures.Reach(
            onReach = inFeaturesOnReach(from.onReach(inFeaturesInputReachOnReach)),
        )
        FlatInFeaturesInputVariant.Hiring -> InputOfFeatures.Hiring(
            onHiring = inFeaturesOnHiring(from.onHiring(inFeaturesInputHiringOnHiring)),
        )
        FlatInFeaturesInputVariant.Setup -> InputOfFeatures.Setup(
            onSetup = inFeaturesOnSetup(from.onSetup(inFeaturesInputSetupOnSetup)),
        )
        FlatInFeaturesInputVariant.Journey -> InputOfFeatures.Journey(
            onJourney = inFeaturesOnJourney(from.onJourney(inFeaturesInputJourneyOnJourney)),
        )
        FlatInFeaturesInputVariant.Automations -> InputOfFeatures.Automations(
            onAutomations = inFeaturesOnAutomations(from.onAutomations(inFeaturesInputAutomationsOnAutomations)),
        )
        FlatInFeaturesInputVariant.Project -> InputOfFeatures.Project(
            onProject = inFeaturesOnProject(from.onProject(inFeaturesInputProjectOnProject)),
        )
        FlatInFeaturesInputVariant.Makeup -> InputOfFeatures.Makeup(
            onMakeup = inFeaturesOnMakeup(from.onMakeup(inFeaturesInputMakeupOnMakeup)),
        )
        FlatInFeaturesInputVariant.MakeupPreview -> InputOfFeatures.MakeupPreview(
            onMakeupPreview = inFeaturesOnMakeupPreview(from.onMakeupPreview(inFeaturesInputMakeupPreviewOnMakeupPreview)),
        )
        FlatInFeaturesInputVariant.Context -> InputOfFeatures.Context(onContext = inFeaturesOnContext(from.onContext()))
        FlatInFeaturesInputVariant.Notices -> InputOfFeatures.Notices(does = inNoticesDoes(from.does(inFeaturesInputNoticesDoes)))
        FlatInFeaturesInputVariant.Quotas -> InputOfFeatures.Quotas(
            onQuotas = inFeaturesOnQuotas(from.onQuotas(inFeaturesInputQuotasOnQuotas)),
        )
        FlatInFeaturesInputVariant.Panel -> InputOfFeatures.Panel(onPanel = inPanelOnPanel(from.onPanel(inFeaturesInputPanelOnPanel)))
        FlatInFeaturesInputVariant.Catalog -> InputOfFeatures.Catalog(
            onCatalog = inFeaturesOnCatalog(from.onCatalog(inFeaturesInputCatalogOnCatalog)),
        )
        FlatInFeaturesInputVariant.Connections -> InputOfFeatures.Connections(
            onConnections = inFeaturesOnConnections(from.onConnections(inFeaturesInputConnectionsOnConnections)),
        )
        FlatInFeaturesInputVariant.Recovery -> InputOfFeatures.Recovery(
            onRecovery = inFeaturesOnRecovery(from.onRecovery(inFeaturesInputRecoveryOnRecovery)),
        )
        FlatInFeaturesInputVariant.Threads -> InputOfFeatures.Threads(
            onThread = inThreadsOnThread(from.onThread(inFeaturesInputThreadsOnThread)),
        )
        FlatInFeaturesInputVariant.Artifacts -> InputOfFeatures.Artifacts(
            onArtifacts = inFeaturesOnArtifacts(from.onArtifacts(inFeaturesInputArtifactsOnArtifacts)),
        )
        FlatInFeaturesInputVariant.Members -> InputOfFeatures.Members(did = inMembersDid(from.did(inFeaturesInputMembersDid)))
        FlatInFeaturesInputVariant.Worker -> InputOfFeatures.Worker(
            onWorker = inFeaturesOnWorker(from.onWorker(inFeaturesInputWorkerOnWorker)),
        )
        else -> throw BadBytes("InputOfFeatures $variant")
    }

    fun inFeaturesOnPrograms(from: FlatInFeaturesOnPrograms): OnProgramsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnProgramsVariant.Refused -> OnProgramsOfFeatures.Refused(
            refusedMessage = inFeaturesRefusedMessage(from.refusedMessage(inFeaturesOnProgramsRefusedRefusedMessage)),
        )
        FlatInFeaturesOnProgramsVariant.CardGone -> OnProgramsOfFeatures.CardGone(card = CardIdOfPrograms(from.card()))
        FlatInFeaturesOnProgramsVariant.InSight -> OnProgramsOfFeatures.InSight(
            list = list(from.listLength()) { inProgramsShown(from.list(inFeaturesOnProgramsInSightList, it)) },
        )
        FlatInFeaturesOnProgramsVariant.LookAgain -> OnProgramsOfFeatures.LookAgain
        FlatInFeaturesOnProgramsVariant.OpenSheet -> OnProgramsOfFeatures.OpenSheet(
            computer = ComputerKey(from.computer()),
            program = inProgramsProgram(from.program(inFeaturesOnProgramsOpenSheetProgram)),
        )
        FlatInFeaturesOnProgramsVariant.Press -> OnProgramsOfFeatures.Press(
            page = PageIdOfPrograms(from.page()),
            button = inProgramsButton(from.button()),
        )
        else -> throw BadBytes("OnProgramsOfFeatures $variant")
    }

    fun inFeaturesOnRun(from: FlatInFeaturesOnRun): OnRunOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnRunVariant.Finger -> OnRunOfFeatures.Finger(on = from.on())
        FlatInFeaturesOnRunVariant.TextSize -> OnRunOfFeatures.TextSize(percent = from.percent())
        else -> throw BadBytes("OnRunOfFeatures $variant")
    }

    fun inFeaturesOnBudgets(from: FlatInFeaturesOnBudgets): OnBudgetsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnBudgetsVariant.Read -> OnBudgetsOfFeatures.Read
        FlatInFeaturesOnBudgetsVariant.Unfold -> OnBudgetsOfFeatures.Unfold(shortList = inBudgetsShortList(from.shortList()), on = from.on())
        FlatInFeaturesOnBudgetsVariant.CheckFonso -> OnBudgetsOfFeatures.CheckFonso(fonso = from.fonso()?.let { FonsoId(it) })
        FlatInFeaturesOnBudgetsVariant.CheckProject -> OnBudgetsOfFeatures.CheckProject(project = from.project())
        FlatInFeaturesOnBudgetsVariant.OpenApproval -> OnBudgetsOfFeatures.OpenApproval(computer = ComputerKey(from.computer()), approval = from.approval())
        FlatInFeaturesOnBudgetsVariant.OpenSignIn -> OnBudgetsOfFeatures.OpenSignIn(computer = ComputerKey(from.computer()), id = from.id())
        else -> throw BadBytes("OnBudgetsOfFeatures $variant")
    }

    fun inFeaturesOnSignIns(from: FlatInFeaturesOnSignIns): OnSignInsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnSignInsVariant.Read -> OnSignInsOfFeatures.Read
        FlatInFeaturesOnSignInsVariant.Search -> OnSignInsOfFeatures.Search(text = from.text())
        FlatInFeaturesOnSignInsVariant.Goes -> OnSignInsOfFeatures.Goes(
            signInsAt = inFeaturesSignInsAt(from.signInsAt(inFeaturesOnSignInsGoesSignInsAt)),
        )
        FlatInFeaturesOnSignInsVariant.Does -> OnSignInsOfFeatures.Does(
            seen = inSigninsSeen(from.seen(inFeaturesOnSignInsDoesSeen)),
            action = inSigninsAction(from.action(inFeaturesOnSignInsDoesAction)),
        )
        FlatInFeaturesOnSignInsVariant.OpenPlans -> OnSignInsOfFeatures.OpenPlans(seen = inSigninsSeen(from.seen(inFeaturesOnSignInsOpenPlansSeen)))
        FlatInFeaturesOnSignInsVariant.OpenCost -> OnSignInsOfFeatures.OpenCost(seen = inSigninsSeen(from.seen(inFeaturesOnSignInsOpenCostSeen)))
        FlatInFeaturesOnSignInsVariant.OpenVersions -> OnSignInsOfFeatures.OpenVersions(seen = inSigninsSeen(from.seen(inFeaturesOnSignInsOpenVersionsSeen)))
        FlatInFeaturesOnSignInsVariant.CloseSheet -> OnSignInsOfFeatures.CloseSheet
        FlatInFeaturesOnSignInsVariant.ChoosePlan -> OnSignInsOfFeatures.ChoosePlan(sheet = SheetIdOfSignins(from.sheet()), plan = from.plan())
        FlatInFeaturesOnSignInsVariant.ChooseCost -> OnSignInsOfFeatures.ChooseCost(
            sheet = SheetIdOfSignins(from.sheet()),
            cost = inSigninsCost(from.cost()),
        )
        FlatInFeaturesOnSignInsVariant.ChooseVersion -> OnSignInsOfFeatures.ChooseVersion(sheet = SheetIdOfSignins(from.sheet()), version = from.version())
        FlatInFeaturesOnSignInsVariant.OpenService -> OnSignInsOfFeatures.OpenService(
            key = inConnectionsConnectionKey(from.key(inFeaturesOnSignInsOpenServiceKey)),
            seen = SeenOfConnections(bytes(from.openServiceSeenAsByteBuffer())),
        )
        else -> throw BadBytes("OnSignInsOfFeatures $variant")
    }

    fun inFeaturesOnSecrets(from: FlatInFeaturesOnSecrets): OnSecretsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnSecretsVariant.Read -> OnSecretsOfFeatures.Read
        FlatInFeaturesOnSecretsVariant.Search -> OnSecretsOfFeatures.Search(text = from.text())
        FlatInFeaturesOnSecretsVariant.PutAway -> OnSecretsOfFeatures.PutAway(number = from.number())
        FlatInFeaturesOnSecretsVariant.Revoke -> OnSecretsOfFeatures.Revoke(row = inSecretsRowKey(from.row(inFeaturesOnSecretsRevokeRow)))
        FlatInFeaturesOnSecretsVariant.Delete -> OnSecretsOfFeatures.Delete(card = inSecretsCardKey(from.card(inFeaturesOnSecretsDeleteCard)))
        FlatInFeaturesOnSecretsVariant.Keep -> OnSecretsOfFeatures.Keep(card = inSecretsCardKey(from.card(inFeaturesOnSecretsKeepCard)))
        FlatInFeaturesOnSecretsVariant.KeepOn -> OnSecretsOfFeatures.KeepOn(
            card = inSecretsCardKey(from.card(inFeaturesOnSecretsKeepOnCard)),
            computer = ComputerKey(from.computer()),
        )
        FlatInFeaturesOnSecretsVariant.Pick -> OnSecretsOfFeatures.Pick(
            sheet = SheetIdOfSecrets(from.sheet()),
            computer = ComputerKey(from.computer()),
        )
        FlatInFeaturesOnSecretsVariant.KeepPicked -> OnSecretsOfFeatures.KeepPicked(
            sheet = SheetIdOfSecrets(from.sheet()),
            computer = ComputerKey(from.computer()),
        )
        FlatInFeaturesOnSecretsVariant.Share -> OnSecretsOfFeatures.Share(card = inSecretsCardKey(from.card(inFeaturesOnSecretsShareCard)))
        FlatInFeaturesOnSecretsVariant.Add -> OnSecretsOfFeatures.Add
        FlatInFeaturesOnSecretsVariant.Confirm -> OnSecretsOfFeatures.Confirm(sheet = SheetIdOfSecrets(from.sheet()))
        FlatInFeaturesOnSecretsVariant.Dismiss -> OnSecretsOfFeatures.Dismiss(sheet = SheetIdOfSecrets(from.sheet()))
        FlatInFeaturesOnSecretsVariant.Edits -> OnSecretsOfFeatures.Edits(
            sheet = SheetIdOfSecrets(from.sheet()),
            edit = inSecretsEdit(from.edit(inFeaturesOnSecretsEditsEdit)),
        )
        FlatInFeaturesOnSecretsVariant.Types -> OnSecretsOfFeatures.Types(
            sheet = SheetIdOfSecrets(from.sheet()),
            field = inSecretsField(from.field(inFeaturesOnSecretsTypesField)),
            typed = TypedSecret(bytes(from.typedAsByteBuffer())),
        )
        FlatInFeaturesOnSecretsVariant.Save -> OnSecretsOfFeatures.Save(sheet = SheetIdOfSecrets(from.sheet()))
        FlatInFeaturesOnSecretsVariant.TryAgain -> OnSecretsOfFeatures.TryAgain(saving = SavingIdOfSecrets(from.saving()))
        FlatInFeaturesOnSecretsVariant.StartOver -> OnSecretsOfFeatures.StartOver(saving = SavingIdOfSecrets(from.saving()))
        FlatInFeaturesOnSecretsVariant.AskAgain -> OnSecretsOfFeatures.AskAgain(sheet = SheetIdOfSecrets(from.sheet()))
        FlatInFeaturesOnSecretsVariant.GetKey -> OnSecretsOfFeatures.GetKey(sheet = SheetIdOfSecrets(from.sheet()))
        else -> throw BadBytes("OnSecretsOfFeatures $variant")
    }

    fun inSecretsEdit(from: FlatInSecretsEdit): EditOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsEditVariant.Kind -> EditOfSecrets.Kind(secretKind = inSecretsSecretKind(from.secretKind()))
        FlatInSecretsEditVariant.Name -> EditOfSecrets.Name(text = from.text())
        FlatInSecretsEditVariant.Address -> EditOfSecrets.Address(number = from.number(), text = from.text())
        FlatInSecretsEditVariant.Path -> EditOfSecrets.Path(number = from.number(), text = from.text())
        FlatInSecretsEditVariant.LeftAddress -> EditOfSecrets.LeftAddress(number = from.number())
        FlatInSecretsEditVariant.AddAddress -> EditOfSecrets.AddAddress
        FlatInSecretsEditVariant.RemoveAddress -> EditOfSecrets.RemoveAddress(number = from.number())
        FlatInSecretsEditVariant.Place -> EditOfSecrets.Place(placeKind = inSecretsPlaceKind(from.placeKind()))
        FlatInSecretsEditVariant.PlaceName -> EditOfSecrets.PlaceName(text = from.text())
        FlatInSecretsEditVariant.Site -> EditOfSecrets.Site(number = from.number(), text = from.text())
        FlatInSecretsEditVariant.LeftSite -> EditOfSecrets.LeftSite(number = from.number())
        FlatInSecretsEditVariant.AddSite -> EditOfSecrets.AddSite
        FlatInSecretsEditVariant.RemoveSite -> EditOfSecrets.RemoveSite(number = from.number())
        else -> throw BadBytes("EditOfSecrets $variant")
    }

    fun inFeaturesOnShells(from: FlatInFeaturesOnShells): OnShellsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnShellsVariant.InFront -> OnShellsOfFeatures.InFront(on = from.on())
        FlatInFeaturesOnShellsVariant.Choose -> OnShellsOfFeatures.Choose(choice = inShellsChoice(from.choice()))
        FlatInFeaturesOnShellsVariant.Open -> OnShellsOfFeatures.Open(command = from.command())
        FlatInFeaturesOnShellsVariant.Close -> OnShellsOfFeatures.Close
        FlatInFeaturesOnShellsVariant.Stop -> OnShellsOfFeatures.Stop
        FlatInFeaturesOnShellsVariant.LookAt -> OnShellsOfFeatures.LookAt(part = inFeaturesPart(from.part(inFeaturesOnShellsLookAtPart)))
        FlatInFeaturesOnShellsVariant.Copy -> OnShellsOfFeatures.Copy
        FlatInFeaturesOnShellsVariant.Share -> OnShellsOfFeatures.Share
        else -> throw BadBytes("OnShellsOfFeatures $variant")
    }

    fun inFeaturesOnVerify(from: FlatInFeaturesOnVerify): OnVerifyOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnVerifyVariant.Touch -> OnVerifyOfFeatures.Touch(
            sheet = SheetIdOfVerify(from.sheet()),
            touch = inVerifyTouch(from.touch()),
        )
        FlatInFeaturesOnVerifyVariant.WasRead -> OnVerifyOfFeatures.WasRead(sheet = SheetIdOfVerify(from.sheet()))
        else -> throw BadBytes("OnVerifyOfFeatures $variant")
    }

    private fun inVerifyTouch(number: Int) = TouchOfVerify.entries[number]

    fun inFeaturesOnFolders(from: FlatInFeaturesOnFolders): OnFoldersOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnFoldersVariant.Look -> OnFoldersOfFeatures.Look
        FlatInFeaturesOnFoldersVariant.Press -> OnFoldersOfFeatures.Press(row = RowKeyOfFolders(from.row()))
        FlatInFeaturesOnFoldersVariant.Approve -> OnFoldersOfFeatures.Approve(sheet = SheetIdOfFolders(from.sheet()))
        FlatInFeaturesOnFoldersVariant.Dismiss -> OnFoldersOfFeatures.Dismiss
        else -> throw BadBytes("OnFoldersOfFeatures $variant")
    }

    fun inFeaturesOnHistory(from: FlatInFeaturesOnHistory): OnHistoryOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnHistoryVariant.Refresh -> OnHistoryOfFeatures.Refresh
        FlatInFeaturesOnHistoryVariant.More -> OnHistoryOfFeatures.More
        FlatInFeaturesOnHistoryVariant.ChooseBy -> OnHistoryOfFeatures.ChooseBy(whose = inHistoryWhose(from.whose()))
        FlatInFeaturesOnHistoryVariant.ChooseFonso -> OnHistoryOfFeatures.ChooseFonso(fonso = from.fonso()?.let { FonsoId(it) })
        FlatInFeaturesOnHistoryVariant.ShowAll -> OnHistoryOfFeatures.ShowAll
        FlatInFeaturesOnHistoryVariant.Open -> OnHistoryOfFeatures.Open(row = RowKeyOfPermissions(from.row()))
        FlatInFeaturesOnHistoryVariant.Close -> OnHistoryOfFeatures.Close
        FlatInFeaturesOnHistoryVariant.PressDelete -> OnHistoryOfFeatures.PressDelete(computer = ComputerKey(from.computer()))
        FlatInFeaturesOnHistoryVariant.Delete -> OnHistoryOfFeatures.Delete(question = QuestionIdOfHistory(from.question()))
        FlatInFeaturesOnHistoryVariant.Dismiss -> OnHistoryOfFeatures.Dismiss
        FlatInFeaturesOnHistoryVariant.PutAway -> OnHistoryOfFeatures.PutAway(computer = ComputerKey(from.computer()))
        else -> throw BadBytes("OnHistoryOfFeatures $variant")
    }

    fun inFeaturesOnProfile(from: FlatInFeaturesOnProfile): OnProfileOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnProfileVariant.ShowsKnown -> OnProfileOfFeatures.ShowsKnown(on = from.on())
        FlatInFeaturesOnProfileVariant.Save -> OnProfileOfFeatures.Save(change = inProfileChange(from.change(inFeaturesOnProfileSaveChange)))
        else -> throw BadBytes("OnProfileOfFeatures $variant")
    }

    fun inProfileChange(from: FlatInProfileChange): ChangeOfProfile = when (val variant = from.variant()) {
        FlatInProfileChangeVariant.Name -> ChangeOfProfile.Name(text = from.text())
        FlatInProfileChangeVariant.Called -> ChangeOfProfile.Called(text = from.text())
        FlatInProfileChangeVariant.Pronouns -> ChangeOfProfile.Pronouns(text = from.text())
        FlatInProfileChangeVariant.Technical -> ChangeOfProfile.Technical(technical = inProfileTechnical(from.technical()))
        FlatInProfileChangeVariant.ReplyLength -> ChangeOfProfile.ReplyLength(replyLength = inProfileReplyLength(from.replyLength()))
        FlatInProfileChangeVariant.TimeZone -> ChangeOfProfile.TimeZone(text = from.timeZoneText())
        FlatInProfileChangeVariant.Knows -> ChangeOfProfile.Knows(
            scope = inProfileScope(from.scope(inProfileChangeKnowsScope)),
            text = from.text(),
        )
        else -> throw BadBytes("ChangeOfProfile $variant")
    }

    fun inFeaturesOnReach(from: FlatInFeaturesOnReach): OnReachOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnReachVariant.GoTo -> OnReachOfFeatures.GoTo(
            reachAt = inFeaturesReachAt(from.reachAt(inFeaturesOnReachGoToReachAt)),
        )
        FlatInFeaturesOnReachVariant.Look -> OnReachOfFeatures.Look
        else -> throw BadBytes("OnReachOfFeatures $variant")
    }

    fun inFeaturesOnHiring(from: FlatInFeaturesOnHiring): OnHiringOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnHiringVariant.Look -> OnHiringOfFeatures.Look
        FlatInFeaturesOnHiringVariant.Choose -> OnHiringOfFeatures.Choose(
            computer = ComputerKey(from.computer()),
            isWorkspace = from.isWorkspace(),
            place = from.place(),
        )
        FlatInFeaturesOnHiringVariant.ToPlaces -> OnHiringOfFeatures.ToPlaces
        FlatInFeaturesOnHiringVariant.Typed -> OnHiringOfFeatures.Typed(
            field = inHiringField(from.field()),
            number = from.number(),
            text = WordsOfHiring(from.text()),
        )
        FlatInFeaturesOnHiringVariant.Persona -> OnHiringOfFeatures.Persona(id = from.id())
        FlatInFeaturesOnHiringVariant.ProposedPersona -> OnHiringOfFeatures.ProposedPersona
        FlatInFeaturesOnHiringVariant.ReportsTo -> OnHiringOfFeatures.ReportsTo(fonso = from.fonso()?.let { FonsoId(it) })
        FlatInFeaturesOnHiringVariant.Runner -> OnHiringOfFeatures.Runner(id = from.id())
        FlatInFeaturesOnHiringVariant.Model -> OnHiringOfFeatures.Model(provider = from.provider(), model = from.model())
        FlatInFeaturesOnHiringVariant.Another -> OnHiringOfFeatures.Another
        FlatInFeaturesOnHiringVariant.Hire -> OnHiringOfFeatures.Hire(page = from.page())
        FlatInFeaturesOnHiringVariant.TryAgain -> OnHiringOfFeatures.TryAgain
        FlatInFeaturesOnHiringVariant.Back -> OnHiringOfFeatures.Back
        FlatInFeaturesOnHiringVariant.Seen -> OnHiringOfFeatures.Seen
        else -> throw BadBytes("OnHiringOfFeatures $variant")
    }

    private fun inHiringField(number: Int) = FieldOfHiring.entries[number]

    fun inFeaturesOnSetup(from: FlatInFeaturesOnSetup): OnSetupOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnSetupVariant.Turn -> OnSetupOfFeatures.Turn(place = inSetupPlace(from.place()))
        FlatInFeaturesOnSetupVariant.Zone -> OnSetupOfFeatures.Zone(zone = inSetupZone(from.zone(inFeaturesOnSetupZoneZone)))
        FlatInFeaturesOnSetupVariant.ReadAnew -> OnSetupOfFeatures.ReadAnew
        FlatInFeaturesOnSetupVariant.OpenPlan -> OnSetupOfFeatures.OpenPlan
        FlatInFeaturesOnSetupVariant.ClosePlan -> OnSetupOfFeatures.ClosePlan
        FlatInFeaturesOnSetupVariant.Apply -> OnSetupOfFeatures.Apply(
            generation = from.generation(),
            button = inSetupApplyButton(from.button()),
        )
        FlatInFeaturesOnSetupVariant.OpenMove -> OnSetupOfFeatures.OpenMove
        FlatInFeaturesOnSetupVariant.CloseMove -> OnSetupOfFeatures.CloseMove
        FlatInFeaturesOnSetupVariant.ChooseHarness -> OnSetupOfFeatures.ChooseHarness(harness = from.harness())
        FlatInFeaturesOnSetupVariant.ChooseModel -> OnSetupOfFeatures.ChooseModel(model = inSetupModel(from.model(inFeaturesOnSetupChooseModelModel)))
        FlatInFeaturesOnSetupVariant.BackInMove -> OnSetupOfFeatures.BackInMove
        FlatInFeaturesOnSetupVariant.NoticeShown -> OnSetupOfFeatures.NoticeShown(question = QuestionIdOfSetup(from.question()))
        FlatInFeaturesOnSetupVariant.Confirm -> OnSetupOfFeatures.Confirm(question = QuestionIdOfSetup(from.question()))
        FlatInFeaturesOnSetupVariant.TryAgain -> OnSetupOfFeatures.TryAgain(switch = from.switchIt())
        FlatInFeaturesOnSetupVariant.StopMove -> OnSetupOfFeatures.StopMove(switch = from.switchIt())
        FlatInFeaturesOnSetupVariant.Quieten -> OnSetupOfFeatures.Quieten(
            quietKind = inSetupQuietKind(from.quietKind()),
            until = inSetupUntil(from.until()),
        )
        FlatInFeaturesOnSetupVariant.EndQuiet -> OnSetupOfFeatures.EndQuiet(quietKind = inSetupQuietKind(from.quietKind()))
        else -> throw BadBytes("OnSetupOfFeatures $variant")
    }

    fun inFeaturesOnJourney(from: FlatInFeaturesOnJourney): OnJourneyOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnJourneyVariant.InFront -> OnJourneyOfFeatures.InFront(on = from.on())
        FlatInFeaturesOnJourneyVariant.OpenSheet -> OnJourneyOfFeatures.OpenSheet
        FlatInFeaturesOnJourneyVariant.CloseSheet -> OnJourneyOfFeatures.CloseSheet
        FlatInFeaturesOnJourneyVariant.ReadAgain -> OnJourneyOfFeatures.ReadAgain
        FlatInFeaturesOnJourneyVariant.Pick -> OnJourneyOfFeatures.Pick(member = from.member())
        FlatInFeaturesOnJourneyVariant.Start -> OnJourneyOfFeatures.Start(stamp = StampOfJourney(from.stamp()))
        FlatInFeaturesOnJourneyVariant.Stop -> OnJourneyOfFeatures.Stop(cut = from.cut())
        else -> throw BadBytes("OnJourneyOfFeatures $variant")
    }

    fun inFeaturesOnAutomations(from: FlatInFeaturesOnAutomations): OnAutomationsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnAutomationsVariant.Look -> OnAutomationsOfFeatures.Look(view = inAutomationsView(from.view(inFeaturesOnAutomationsLookView)))
        FlatInFeaturesOnAutomationsVariant.MoreRemoved -> OnAutomationsOfFeatures.MoreRemoved(computer = ComputerKey(from.computer()))
        FlatInFeaturesOnAutomationsVariant.OpenSheet -> OnAutomationsOfFeatures.OpenSheet(
            automation = inAutomationsAutomationKey(from.automation(inFeaturesOnAutomationsOpenSheetAutomation)),
        )
        FlatInFeaturesOnAutomationsVariant.CloseSheet -> OnAutomationsOfFeatures.CloseSheet
        FlatInFeaturesOnAutomationsVariant.ReadAgain -> OnAutomationsOfFeatures.ReadAgain
        FlatInFeaturesOnAutomationsVariant.Press -> OnAutomationsOfFeatures.Press(
            automation = inAutomationsAutomationKey(from.automation(inFeaturesOnAutomationsPressAutomation)),
            action = inAutomationsAction(from.action()),
        )
        FlatInFeaturesOnAutomationsVariant.Confirm -> OnAutomationsOfFeatures.Confirm(question = QuestionIdOfAutomations(from.question()))
        FlatInFeaturesOnAutomationsVariant.Dismiss -> OnAutomationsOfFeatures.Dismiss
        else -> throw BadBytes("OnAutomationsOfFeatures $variant")
    }

    fun inFeaturesOnProject(from: FlatInFeaturesOnProject): OnProjectOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnProjectVariant.Choose -> OnProjectOfFeatures.Choose(
            subject = inProjectSubject(from.subject(inFeaturesOnProjectChooseSubject)),
        )
        FlatInFeaturesOnProjectVariant.Confirm -> OnProjectOfFeatures.Confirm(question = QuestionIdOfProject(from.question()))
        FlatInFeaturesOnProjectVariant.Dismiss -> OnProjectOfFeatures.Dismiss
        FlatInFeaturesOnProjectVariant.CheckStatus -> OnProjectOfFeatures.CheckStatus
        else -> throw BadBytes("OnProjectOfFeatures $variant")
    }

    fun inFeaturesOnMakeup(from: FlatInFeaturesOnMakeup): OnMakeupOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnMakeupVariant.Opens -> OnMakeupOfFeatures.Opens(tab = inMakeupTab(from.tab()))
        FlatInFeaturesOnMakeupVariant.Leaves -> OnMakeupOfFeatures.Leaves
        FlatInFeaturesOnMakeupVariant.Shows -> OnMakeupOfFeatures.Shows(tab = inMakeupTab(from.tab()))
        FlatInFeaturesOnMakeupVariant.OpensTool -> OnMakeupOfFeatures.OpensTool(tag = from.tag())
        FlatInFeaturesOnMakeupVariant.Changes -> OnMakeupOfFeatures.Changes(tap = inMakeupTap(from.tap(inFeaturesOnMakeupChangesTap)))
        FlatInFeaturesOnMakeupVariant.OpensAbility -> OnMakeupOfFeatures.OpensAbility(id = from.id(), isOpen = from.isOpen())
        FlatInFeaturesOnMakeupVariant.Searches -> OnMakeupOfFeatures.Searches(
            ability = from.ability(),
            section = from.section(),
            text = from.text(),
        )
        FlatInFeaturesOnMakeupVariant.Save -> OnMakeupOfFeatures.Save
        FlatInFeaturesOnMakeupVariant.Signs -> OnMakeupOfFeatures.Signs(question = QuestionIdOfPermissions(from.question()))
        FlatInFeaturesOnMakeupVariant.ClosesSheet -> OnMakeupOfFeatures.ClosesSheet(question = QuestionIdOfPermissions(from.question()))
        FlatInFeaturesOnMakeupVariant.Discard -> OnMakeupOfFeatures.Discard
        else -> throw BadBytes("OnMakeupOfFeatures $variant")
    }

    fun inMakeupTap(from: FlatInMakeupTap): TapOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupTapVariant.Tool -> TapOfMakeup.Tool(tag = from.tag(), on = from.on())
        FlatInMakeupTapVariant.Way -> TapOfMakeup.Way(tag = from.tag(), way = inMakeupWay(from.way()))
        FlatInMakeupTapVariant.ServedBy -> TapOfMakeup.ServedBy(tag = from.tag(), service = from.service())
        FlatInMakeupTapVariant.Single -> TapOfMakeup.Single(tag = from.tag(), name = from.name(), on = from.on())
        FlatInMakeupTapVariant.Flow -> TapOfMakeup.Flow(`package` = from.packageIt(), on = from.on())
        FlatInMakeupTapVariant.Skill -> TapOfMakeup.Skill(
            id = from.id(),
            wish = inMakeupSkillWish(from.wish(inMakeupTapSkillWish)),
            list = from.list(),
        )
        FlatInMakeupTapVariant.Plugin -> TapOfMakeup.Plugin(`package` = from.packageIt(), on = from.on())
        FlatInMakeupTapVariant.Ability -> TapOfMakeup.Ability(id = from.id(), on = from.on())
        FlatInMakeupTapVariant.Pick -> TapOfMakeup.Pick(ability = from.ability(), section = from.section(), id = from.id())
        else -> throw BadBytes("TapOfMakeup $variant")
    }

    fun inMakeupSkillWish(from: FlatInMakeupSkillWish): SkillWishOfMakeup = when (val variant = from.variant()) {
        FlatInMakeupSkillWishVariant.Default -> SkillWishOfMakeup.Default
        FlatInMakeupSkillWishVariant.To -> SkillWishOfMakeup.To(use = inMakeupUse(from.useIt()))
        else -> throw BadBytes("SkillWishOfMakeup $variant")
    }

    fun inFeaturesOnMakeupPreview(from: FlatInFeaturesOnMakeupPreview): OnMakeupPreviewOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnMakeupPreviewVariant.Shows -> OnMakeupPreviewOfFeatures.Shows(tab = inMakeupPreviewTab(from.tab()))
        FlatInFeaturesOnMakeupPreviewVariant.TryAgain -> OnMakeupPreviewOfFeatures.TryAgain
        else -> throw BadBytes("OnMakeupPreviewOfFeatures $variant")
    }

    private fun inFeaturesOnContext(number: Int) = OnContextOfFeatures.entries[number]

    fun inNoticesDoes(from: FlatInNoticesDoes): DoesOfNotices = when (val variant = from.variant()) {
        FlatInNoticesDoesVariant.Open -> DoesOfNotices.Open(notice = inNoticesNoticeKey(from.notice(inNoticesDoesOpenNotice)))
        FlatInNoticesDoesVariant.Back -> DoesOfNotices.Back
        FlatInNoticesDoesVariant.Dismiss -> DoesOfNotices.Dismiss(notice = inNoticesNoticeKey(from.notice(inNoticesDoesDismissNotice)))
        FlatInNoticesDoesVariant.Mute -> DoesOfNotices.Mute(
            notice = inNoticesNoticeKey(from.notice(inNoticesDoesMuteNotice)),
            scope = inChangesMuteScope(from.scope()),
            time = inChangesMuteTime(from.time()),
        )
        FlatInNoticesDoesVariant.Unmute -> DoesOfNotices.Unmute(mute = inNoticesMuteKey(from.mute(inNoticesDoesUnmuteMute)))
        FlatInNoticesDoesVariant.More -> DoesOfNotices.More
        else -> throw BadBytes("DoesOfNotices $variant")
    }

    fun inFeaturesOnQuotas(from: FlatInFeaturesOnQuotas): OnQuotasOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnQuotasVariant.Open -> OnQuotasOfFeatures.Open(
            account = inQuotasAccountKey(from.account(inFeaturesOnQuotasOpenAccount)),
        )
        FlatInFeaturesOnQuotasVariant.Close -> OnQuotasOfFeatures.Close
        FlatInFeaturesOnQuotasVariant.Refresh -> OnQuotasOfFeatures.Refresh
        FlatInFeaturesOnQuotasVariant.Touched -> OnQuotasOfFeatures.Touched(on = from.on())
        FlatInFeaturesOnQuotasVariant.Held -> OnQuotasOfFeatures.Held(
            account = inQuotasAccountKey(from.account(inFeaturesOnQuotasHeldAccount)),
            kind = from.kind(inFeaturesOnQuotasHeldKind)?.let { inQuotasResetKind(it) },
        )
        else -> throw BadBytes("OnQuotasOfFeatures $variant")
    }

    fun inPanelOnPanel(from: FlatInPanelOnPanel): OnPanelOfPanel = when (val variant = from.variant()) {
        FlatInPanelOnPanelVariant.OpensList -> OnPanelOfPanel.OpensList
        FlatInPanelOnPanelVariant.ClosesList -> OnPanelOfPanel.ClosesList
        FlatInPanelOnPanelVariant.Searches -> OnPanelOfPanel.Searches(text = from.text())
        FlatInPanelOnPanelVariant.TapsRow -> OnPanelOfPanel.TapsRow(provider = from.provider(), model = from.model())
        FlatInPanelOnPanelVariant.TapsEffort -> OnPanelOfPanel.TapsEffort(
            provider = from.provider(),
            model = from.model(),
            effort = from.effort(),
        )
        FlatInPanelOnPanelVariant.TapsSpeed -> OnPanelOfPanel.TapsSpeed(
            provider = from.provider(),
            model = from.model(),
            speed = inPanelSpeed(from.speed(inPanelOnPanelTapsSpeedSpeed)),
        )
        FlatInPanelOnPanelVariant.TriesAgain -> OnPanelOfPanel.TriesAgain
        else -> throw BadBytes("OnPanelOfPanel $variant")
    }

    fun inFeaturesOnCatalog(from: FlatInFeaturesOnCatalog): OnCatalogOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnCatalogVariant.Looks -> OnCatalogOfFeatures.Looks(view = inCatalogView(from.view(inFeaturesOnCatalogLooksView)))
        FlatInFeaturesOnCatalogVariant.InSight -> OnCatalogOfFeatures.InSight(
            packages = list(from.packagesLength()) { inCatalogPackageId(from.packages(inFeaturesOnCatalogInSightPackages, it)) },
        )
        FlatInFeaturesOnCatalogVariant.TryAgain -> OnCatalogOfFeatures.TryAgain
        FlatInFeaturesOnCatalogVariant.OpenPackage -> OnCatalogOfFeatures.OpenPackage(
            `package` = inCatalogPackageId(from.packageIt(inFeaturesOnCatalogOpenPackagePackageIt)),
        )
        FlatInFeaturesOnCatalogVariant.ClosePackage -> OnCatalogOfFeatures.ClosePackage
        FlatInFeaturesOnCatalogVariant.TapSwitch -> OnCatalogOfFeatures.TapSwitch(seen = SwitchIdOfCatalog(from.seen()), on = from.on())
        FlatInFeaturesOnCatalogVariant.Review -> OnCatalogOfFeatures.Review(asked = inInstallAsked(from.asked(inFeaturesOnCatalogReviewAsked)))
        FlatInFeaturesOnCatalogVariant.CloseSheet -> OnCatalogOfFeatures.CloseSheet
        FlatInFeaturesOnCatalogVariant.Yes -> OnCatalogOfFeatures.Yes(drawn = inFeaturesDrawn(from.drawn(inFeaturesOnCatalogYesDrawn)))
        FlatInFeaturesOnCatalogVariant.Choose -> OnCatalogOfFeatures.Choose(
            version = VersionOfInstall(from.version()),
            list = from.list(),
            choice = from.choice(),
            on = from.on(),
        )
        FlatInFeaturesOnCatalogVariant.TickAccess -> OnCatalogOfFeatures.TickAccess(
            version = VersionOfInstall(from.version()),
            `package` = from.tickAccessPackageIt(),
            on = from.on(),
        )
        FlatInFeaturesOnCatalogVariant.RowsWereRead -> OnCatalogOfFeatures.RowsWereRead(rows = RowsIdOfApproval(from.rows()))
        FlatInFeaturesOnCatalogVariant.ReadTicksAgain -> OnCatalogOfFeatures.ReadTicksAgain
        FlatInFeaturesOnCatalogVariant.CheckAgain -> OnCatalogOfFeatures.CheckAgain
        FlatInFeaturesOnCatalogVariant.OpenSource -> OnCatalogOfFeatures.OpenSource(
            version = VersionOfInstall(from.version()),
            `package` = from.openSourcePackageIt(),
        )
        FlatInFeaturesOnCatalogVariant.OpenFiles -> OnCatalogOfFeatures.OpenFiles(
            version = VersionOfInstall(from.version()),
            `package` = from.openFilesPackageIt(),
        )
        FlatInFeaturesOnCatalogVariant.ReadAgain -> OnCatalogOfFeatures.ReadAgain
        FlatInFeaturesOnCatalogVariant.CloseText -> OnCatalogOfFeatures.CloseText
        else -> throw BadBytes("OnCatalogOfFeatures $variant")
    }

    fun inFeaturesDrawn(from: FlatInFeaturesDrawn): DrawnOfFeatures = DrawnOfFeatures(
        version = VersionOfInstall(from.version()),
        choices = ChoicesVersionOfInstall(from.choices()),
        review = from.review(),
        digest = from.digest(),
    )

    fun inFeaturesOnConnections(from: FlatInFeaturesOnConnections): OnConnectionsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnConnectionsVariant.Goes -> OnConnectionsOfFeatures.Goes(
            connectionsAt = inFeaturesConnectionsAt(from.connectionsAt(inFeaturesOnConnectionsGoesConnectionsAt)),
        )
        FlatInFeaturesOnConnectionsVariant.Pull -> OnConnectionsOfFeatures.Pull
        FlatInFeaturesOnConnectionsVariant.Set -> OnConnectionsOfFeatures.Set(
            action = from.action(),
            stamp = StampOfConnections(from.stamp()),
            effect = inConnectionsEffect(from.effect()),
        )
        FlatInFeaturesOnConnectionsVariant.RemoveRule -> OnConnectionsOfFeatures.RemoveRule(rule = from.rule(), stamp = StampOfConnections(from.stamp()))
        FlatInFeaturesOnConnectionsVariant.AskForAccess -> OnConnectionsOfFeatures.AskForAccess(on = from.on())
        FlatInFeaturesOnConnectionsVariant.OpenCard -> OnConnectionsOfFeatures.OpenCard(card = from.card())
        FlatInFeaturesOnConnectionsVariant.StartRule -> OnConnectionsOfFeatures.StartRule
        FlatInFeaturesOnConnectionsVariant.Draft -> OnConnectionsOfFeatures.Draft(edit = inConnectionsEdit(from.edit(inFeaturesOnConnectionsDraftEdit)))
        FlatInFeaturesOnConnectionsVariant.AddRule -> OnConnectionsOfFeatures.AddRule(stamp = StampOfConnections(from.stamp()))
        FlatInFeaturesOnConnectionsVariant.EndRule -> OnConnectionsOfFeatures.EndRule
        FlatInFeaturesOnConnectionsVariant.Choose -> OnConnectionsOfFeatures.Choose(
            tool = inConnectionsToolKey(from.tool(inFeaturesOnConnectionsChooseTool)),
            on = from.on(),
        )
        FlatInFeaturesOnConnectionsVariant.Approve -> OnConnectionsOfFeatures.Approve(stamp = StampOfConnections(from.stamp()))
        FlatInFeaturesOnConnectionsVariant.SwitchTool -> OnConnectionsOfFeatures.SwitchTool(
            tool = inConnectionsToolKey(from.tool(inFeaturesOnConnectionsSwitchToolTool)),
            on = from.on(),
        )
        FlatInFeaturesOnConnectionsVariant.MoreUses -> OnConnectionsOfFeatures.MoreUses(use = if (from.hasUseIt()) UseIdOfConnections(from.useIt()) else null)
        FlatInFeaturesOnConnectionsVariant.HistoryAnew -> OnConnectionsOfFeatures.HistoryAnew
        FlatInFeaturesOnConnectionsVariant.OpenUse -> OnConnectionsOfFeatures.OpenUse(use = UseIdOfConnections(from.openUseUseIt()))
        FlatInFeaturesOnConnectionsVariant.CloseUse -> OnConnectionsOfFeatures.CloseUse
        else -> throw BadBytes("OnConnectionsOfFeatures $variant")
    }

    fun inConnectionsEdit(from: FlatInConnectionsEdit): EditOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsEditVariant.Effect -> EditOfConnections.Effect(ruleEffect = inConnectionsRuleEffect(from.ruleEffect()))
        FlatInConnectionsEditVariant.AnyFonso -> EditOfConnections.AnyFonso
        FlatInConnectionsEditVariant.Fonso -> EditOfConnections.Fonso(id = from.id())
        FlatInConnectionsEditVariant.Action -> EditOfConnections.Action(id = from.id())
        FlatInConnectionsEditVariant.Kind -> EditOfConnections.Kind(targetKind = inConnectionsTargetKind(from.targetKind()))
        FlatInConnectionsEditVariant.Text -> EditOfConnections.Text(text = from.text())
        FlatInConnectionsEditVariant.WholeDomain -> EditOfConnections.WholeDomain(on = from.on())
        else -> throw BadBytes("EditOfConnections $variant")
    }

    fun inFeaturesOnRecovery(from: FlatInFeaturesOnRecovery): OnRecoveryOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnRecoveryVariant.Touch -> OnRecoveryOfFeatures.Touch(
            page = PageIdOfRecovery(from.page()),
            touch = inRecoveryTouch(from.touch()),
        )
        FlatInFeaturesOnRecoveryVariant.Choose -> OnRecoveryOfFeatures.Choose
        FlatInFeaturesOnRecoveryVariant.Back -> OnRecoveryOfFeatures.Back
        else -> throw BadBytes("OnRecoveryOfFeatures $variant")
    }

    private fun inRecoveryTouch(number: Int) = TouchOfRecovery.entries[number]

    fun inThreadsOnThread(from: FlatInThreadsOnThread): OnThreadOfThreads = when (val variant = from.variant()) {
        FlatInThreadsOnThreadVariant.Older -> OnThreadOfThreads.Older
        FlatInThreadsOnThreadVariant.Newer -> OnThreadOfThreads.Newer
        FlatInThreadsOnThreadVariant.AtEnd -> OnThreadOfThreads.AtEnd(on = from.on())
        FlatInThreadsOnThreadVariant.RetryOlder -> OnThreadOfThreads.RetryOlder
        FlatInThreadsOnThreadVariant.Retry -> OnThreadOfThreads.Retry
        else -> throw BadBytes("OnThreadOfThreads $variant")
    }

    fun inFeaturesOnArtifacts(from: FlatInFeaturesOnArtifacts): OnArtifactsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnArtifactsVariant.InFront -> OnArtifactsOfFeatures.InFront(on = from.on())
        FlatInFeaturesOnArtifactsVariant.Older -> OnArtifactsOfFeatures.Older
        FlatInFeaturesOnArtifactsVariant.TryAgain -> OnArtifactsOfFeatures.TryAgain
        else -> throw BadBytes("OnArtifactsOfFeatures $variant")
    }

    fun inMembersDid(from: FlatInMembersDid): DidOfMembers = when (val variant = from.variant()) {
        FlatInMembersDidVariant.Title -> DidOfMembers.Title(words = WordsOfChanges(from.words()))
        FlatInMembersDidVariant.Joins -> DidOfMembers.Joins(joins = inMembersJoins(from.joins()))
        FlatInMembersDidVariant.Choose -> DidOfMembers.Choose(fonso = FonsoId(from.fonso()))
        FlatInMembersDidVariant.On -> DidOfMembers.On(computer = ComputerKey(from.computer()))
        FlatInMembersDidVariant.Create -> DidOfMembers.Create
        FlatInMembersDidVariant.Search -> DidOfMembers.Search(words = WordsOfChanges(from.words()))
        FlatInMembersDidVariant.Look -> DidOfMembers.Look(look = inMembersLook(from.look()))
        FlatInMembersDidVariant.Invite -> DidOfMembers.Invite(fonso = FonsoId(from.fonso()))
        FlatInMembersDidVariant.Remove -> DidOfMembers.Remove(fonso = FonsoId(from.fonso()))
        FlatInMembersDidVariant.Leave -> DidOfMembers.Leave
        FlatInMembersDidVariant.End -> DidOfMembers.End
        FlatInMembersDidVariant.Repair -> DidOfMembers.Repair
        FlatInMembersDidVariant.Dismiss -> DidOfMembers.Dismiss(sendId = from.sendId())
        else -> throw BadBytes("DidOfMembers $variant")
    }

    fun inFeaturesOnWorker(from: FlatInFeaturesOnWorker): OnWorkerOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnWorkerVariant.Press -> OnWorkerOfFeatures.Press(action = inWorkerAction(from.action()), mark = from.mark())
        FlatInFeaturesOnWorkerVariant.Dismiss -> OnWorkerOfFeatures.Dismiss
        FlatInFeaturesOnWorkerVariant.Confirm -> OnWorkerOfFeatures.Confirm(
            mark = from.mark(),
            loss = from.loss(inFeaturesOnWorkerConfirmLoss)?.let { inWorkerLoss(it) },
        )
        else -> throw BadBytes("OnWorkerOfFeatures $variant")
    }

    fun answer(from: FlatAnswer): Answer = when (val variant = from.variant()) {
        FlatAnswerVariant.Key -> Answer.Key(key = bytes(from.keyAsByteBuffer()))
        FlatAnswerVariant.Failed -> Answer.Failed
        FlatAnswerVariant.Gone -> Answer.Gone
        FlatAnswerVariant.Checked -> Answer.Checked(checked = inApprovalChecked(from.checked(answerCheckedChecked)))
        FlatAnswerVariant.SignIn -> Answer.SignIn(answer = inJoinAndroidAnswer(from.answer(answerSignInAnswer)))
        FlatAnswerVariant.Proof -> Answer.Proof(answer = proofAnswer(from.proofAnswer(answerProofProofAnswer)))
        FlatAnswerVariant.Deleted -> Answer.Deleted
        FlatAnswerVariant.Smaller -> Answer.Smaller(file = from.file(answerSmallerFile)?.let { inFilesFile(it) })
        FlatAnswerVariant.ApprovalKey -> Answer.ApprovalKey(
            key = approvalKeyIs(from.approvalKeyKey(answerApprovalKeyApprovalKeyKey)),
        )
        FlatAnswerVariant.Signed -> Answer.Signed(signature = bytes(from.signatureAsByteBuffer()))
        FlatAnswerVariant.Cancelled -> Answer.Cancelled
        FlatAnswerVariant.ForAFeature -> Answer.ForAFeature(end = androidEnd(from.end(answerForAFeatureEnd)))
        else -> throw BadBytes("Answer $variant")
    }

    fun inApprovalChecked(from: FlatInApprovalChecked): CheckedOfApproval = when (val variant = from.variant()) {
        FlatInApprovalCheckedVariant.Verified -> CheckedOfApproval.Verified
        FlatInApprovalCheckedVariant.Cancelled -> CheckedOfApproval.Cancelled
        FlatInApprovalCheckedVariant.NotPossible -> CheckedOfApproval.NotPossible(why = inApprovalNoCheck(from.why()))
        else -> throw BadBytes("CheckedOfApproval $variant")
    }

    fun inJoinAndroidAnswer(from: FlatInJoinAndroidAnswer): AndroidAnswerOfJoin = when (val variant = from.variant()) {
        FlatInJoinAndroidAnswerVariant.Passkey -> AndroidAnswerOfJoin.Passkey(json = SecretOfJoin(from.json()))
        FlatInJoinAndroidAnswerVariant.Google -> AndroidAnswerOfJoin.Google(token = SecretOfJoin(from.token()))
        FlatInJoinAndroidAnswerVariant.Cancelled -> AndroidAnswerOfJoin.Cancelled
        FlatInJoinAndroidAnswerVariant.NotAvailable -> AndroidAnswerOfJoin.NotAvailable
        else -> throw BadBytes("AndroidAnswerOfJoin $variant")
    }

    fun proofAnswer(from: FlatProofAnswer): ProofAnswer = when (val variant = from.variant()) {
        FlatProofAnswerVariant.Signature -> ProofAnswer.Signature(signature = bytes(from.signatureAsByteBuffer()))
        FlatProofAnswerVariant.Chain -> ProofAnswer.Chain(
            certificates = list(from.certificatesLength()) { bytes(from.certificates(proofAnswerChainCertificates, it).bytesAsByteBuffer()) },
        )
        else -> throw BadBytes("ProofAnswer $variant")
    }

    fun approvalKeyIs(from: FlatApprovalKeyIs): ApprovalKeyIs = when (val variant = from.variant()) {
        FlatApprovalKeyIsVariant.There -> ApprovalKeyIs.There(
            key = bytes(from.keyAsByteBuffer()),
            chain = list(from.chainLength()) { bytes(from.chain(approvalKeyIsThereChain, it).bytesAsByteBuffer()) },
        )
        FlatApprovalKeyIsVariant.Missing -> ApprovalKeyIs.Missing
        FlatApprovalKeyIsVariant.NoScreenLock -> ApprovalKeyIs.NoScreenLock
        else -> throw BadBytes("ApprovalKeyIs $variant")
    }

    fun androidEnd(from: FlatAndroidEnd): AndroidEnd = when (val variant = from.variant()) {
        FlatAndroidEndVariant.Passkey -> AndroidEnd.Passkey(
            credential = bytes(from.credentialAsByteBuffer()),
            gave = passkeyGave(from.gave(androidEndPasskeyGave)),
        )
        FlatAndroidEndVariant.NoneThere -> AndroidEnd.NoneThere
        FlatAndroidEndVariant.NotOnThisPhone -> AndroidEnd.NotOnThisPhone
        FlatAndroidEndVariant.Saved -> AndroidEnd.Saved
        FlatAndroidEndVariant.Opened -> AndroidEnd.Opened(bytes = WipedBytes(bytes(from.bytesAsByteBuffer())))
        FlatAndroidEndVariant.Cancelled -> AndroidEnd.Cancelled
        FlatAndroidEndVariant.Failed -> AndroidEnd.Failed
        else -> throw BadBytes("AndroidEnd $variant")
    }

    fun passkeyGave(from: FlatPasskeyGave): PasskeyGave = when (val variant = from.variant()) {
        FlatPasskeyGaveVariant.Value -> PasskeyGave.Value(bytes = WipedBytes(bytes(from.bytesAsByteBuffer())))
        FlatPasskeyGaveVariant.Nothing -> PasskeyGave.Nothing
        FlatPasskeyGaveVariant.CannotLock -> PasskeyGave.CannotLock
        else -> throw BadBytes("PasskeyGave $variant")
    }

    fun layout(from: FlatLayout): Layout = when (val variant = from.variant()) {
        FlatLayoutVariant.One -> Layout.One
        FlatLayoutVariant.Desk -> Layout.Desk(atChat = from.atChat())
        else -> throw BadBytes("Layout $variant")
    }

    fun signal(from: FlatSignal): Signal = when (val variant = from.variant()) {
        FlatSignalVariant.Front -> Signal.Front(onScreen = list(from.onScreenLength()) { from.onScreen(it) })
        FlatSignalVariant.Back -> Signal.Back
        FlatSignalVariant.Network -> Signal.Network(
            network = from.network(signalNetworkNetwork)?.let { phoneNetwork(it) },
        )
        FlatSignalVariant.Metered -> Signal.Metered(isMetered = from.isMetered())
        FlatSignalVariant.TimeChanged -> Signal.TimeChanged
        FlatSignalVariant.LocalNetwork -> Signal.LocalNetwork(isAllowed = from.isAllowed())
        FlatSignalVariant.Alerts -> Signal.Alerts(how = alertsAre(from.how(signalAlertsHow)))
        FlatSignalVariant.AccountAlert -> Signal.AccountAlert
        FlatSignalVariant.ReviewAlert -> Signal.ReviewAlert(review = ReviewIdOfNotes(from.review()))
        FlatSignalVariant.WorkEnds -> Signal.WorkEnds
        FlatSignalVariant.LowMemory -> Signal.LowMemory
        FlatSignalVariant.Locked -> Signal.Locked
        FlatSignalVariant.Unlocked -> Signal.Unlocked
        FlatSignalVariant.Sizes -> Signal.Sizes(sizes = sizes(from.sizes(signalSizesSizes)))
        FlatSignalVariant.PictureGone -> Signal.PictureGone(file = from.file())
        FlatSignalVariant.DocumentGone -> Signal.DocumentGone(name = from.name())
        FlatSignalVariant.Call -> Signal.Call(report = callReport(from.report(signalCallReport)))
        else -> throw BadBytes("Signal $variant")
    }

    fun alertsAre(from: FlatAlertsAre): AlertsAre = when (val variant = from.variant()) {
        FlatAlertsAreVariant.Address -> AlertsAre.Address(address = PushAddress(from.address()))
        FlatAlertsAreVariant.NotAllowed -> AlertsAre.NotAllowed
        FlatAlertsAreVariant.NotAvailable -> AlertsAre.NotAvailable
        else -> throw BadBytes("AlertsAre $variant")
    }

    fun callReport(from: FlatCallReport): CallReport = when (val variant = from.variant()) {
        FlatCallReportVariant.Shown -> CallReport.Shown(on = from.on())
        FlatCallReportVariant.Ready -> CallReport.Ready(call = callNumber(from.call(callReportReadyCall)))
        FlatCallReportVariant.NotReady -> CallReport.NotReady(
            call = callNumber(from.call(callReportNotReadyCall)),
            hindrance = inCallHindrance(from.hindrance()),
        )
        FlatCallReportVariant.Offer -> CallReport.Offer(
            call = callNumber(from.call(callReportOfferCall)),
            sdp = from.sdp()?.let { SdpOfCall(it) },
        )
        FlatCallReportVariant.Active -> CallReport.Active(call = callNumber(from.call(callReportActiveCall)))
        FlatCallReportVariant.OnHold -> CallReport.OnHold(call = callNumber(from.call(callReportOnHoldCall)))
        FlatCallReportVariant.Lost -> CallReport.Lost(call = callNumber(from.call(callReportLostCall)))
        FlatCallReportVariant.SoundFailed -> CallReport.SoundFailed(call = callNumber(from.call(callReportSoundFailedCall)))
        FlatCallReportVariant.Provider -> CallReport.Provider(
            call = callNumber(from.call(callReportProviderCall)),
            message = MessageOfCall(bytes(from.messageAsByteBuffer())),
        )
        FlatCallReportVariant.Closed -> CallReport.Closed(close = CloseIdOfCall(from.close()))
        FlatCallReportVariant.Told -> CallReport.Told(say = SayIdOfCall(from.say()))
        FlatCallReportVariant.Heard -> CallReport.Heard(
            call = callNumber(from.call(callReportHeardCall)),
            side = inCallSide(from.side()),
        )
        FlatCallReportVariant.CameraOn -> CallReport.CameraOn(camera = CameraIdOfCall(from.camera()))
        FlatCallReportVariant.CameraOff -> CallReport.CameraOff(
            camera = CameraIdOfCall(from.camera()),
            why = inCallCameraTrouble(from.why()),
        )
        FlatCallReportVariant.Mute -> CallReport.Mute(call = callNumber(from.call(callReportMuteCall)), on = from.on())
        FlatCallReportVariant.HangUp -> CallReport.HangUp(call = callNumber(from.call(callReportHangUpCall)))
        else -> throw BadBytes("CallReport $variant")
    }

    private fun inCallHindrance(number: Int) = HindranceOfCall.entries[number]

    fun arrived(from: FlatArrived): Arrived = Arrived(
        what = came(from.what(arrivedWhat)),
        onScreen = list(from.onScreenLength()) { from.onScreen(it) },
    )

    fun came(from: FlatCame): Came = when (val variant = from.variant()) {
        FlatCameVariant.Message -> Came.Message(
            fields = list(from.fieldsLength()) { pairOfTextAndText(from.fields(cameMessageFields, it)) },
        )
        FlatCameVariant.Dropped -> Came.Dropped
        else -> throw BadBytes("Came $variant")
    }

    private fun pairOfComputerKeyAndInProgramsProgram(from: FlatPairOfComputerKeyAndInProgramsProgram) = Pair(ComputerKey(from.first()), inProgramsProgram(from.second(pairOfComputerKeyAndInProgramsProgramSecond)))

    private fun pairOfTextAndInChangesFormAnswer(from: FlatPairOfTextAndInChangesFormAnswer) = Pair(from.first(), inChangesFormAnswer(from.second(pairOfTextAndInChangesFormAnswerSecond)))

    private fun pairOfTextAndText(from: FlatPairOfTextAndText) = Pair(from.first(), from.second())

    private fun pairOfU32AndU32(from: FlatPairOfU32AndU32) = Pair(from.first(), from.second())
}
