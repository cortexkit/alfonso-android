// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.flat.InNotesDocument as FlatInNotesDocument
import io.cortexkit.alfonso.bridge.flat.InNotesDocumentVariant as FlatInNotesDocumentVariant
import io.cortexkit.alfonso.bridge.flat.InNotesDraft as FlatInNotesDraft
import io.cortexkit.alfonso.bridge.flat.InNotesDraftVariant as FlatInNotesDraftVariant
import io.cortexkit.alfonso.bridge.flat.InNotesField as FlatInNotesField
import io.cortexkit.alfonso.bridge.flat.InNotesFieldVariant as FlatInNotesFieldVariant
import io.cortexkit.alfonso.bridge.notes.Document as DocumentOfNotes
import io.cortexkit.alfonso.bridge.notes.Draft as DraftOfNotes
import io.cortexkit.alfonso.bridge.notes.DraftId as DraftIdOfNotes
import io.cortexkit.alfonso.bridge.notes.Field as FieldOfNotes
import io.cortexkit.alfonso.bridge.notes.Marks as MarksOfNotes
import io.cortexkit.alfonso.bridge.notes.NoteKey as NoteKeyOfNotes
import io.cortexkit.alfonso.bridge.notes.Writes as WritesOfNotes

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class NotesUpReader(private val all: UpReader) {

    fun inNotesDocument(from: FlatInNotesDocument): DocumentOfNotes = when (val variant = from.variant()) {
        FlatInNotesDocumentVariant.File -> DocumentOfNotes.File(fonso = FonsoId(from.fonso()), path = from.path())
        FlatInNotesDocumentVariant.Attachment -> DocumentOfNotes.Attachment(question = QuestionId(from.question()), artifact = from.artifact())
        else -> throw BadBytes("DocumentOfNotes $variant")
    }

    fun inNotesField(from: FlatInNotesField): FieldOfNotes = when (val variant = from.variant()) {
        FlatInNotesFieldVariant.Words -> FieldOfNotes.Words(note = NoteKeyOfNotes(from.note()))
        FlatInNotesFieldVariant.Wording -> FieldOfNotes.Wording(note = NoteKeyOfNotes(from.note()))
        FlatInNotesFieldVariant.Answer -> FieldOfNotes.Answer(draft = DraftIdOfNotes(from.draft()))
        else -> throw BadBytes("FieldOfNotes $variant")
    }

    fun inNotesWrites(number: Int): WritesOfNotes = WritesOfNotes.entries[number]

    fun inNotesMarks(number: Int): MarksOfNotes = MarksOfNotes.entries[number]

    fun inNotesDraft(from: FlatInNotesDraft): DraftOfNotes = when (val variant = from.variant()) {
        FlatInNotesDraftVariant.Note -> DraftOfNotes.Note(note = NoteKeyOfNotes(from.note()))
        FlatInNotesDraftVariant.Answer -> DraftOfNotes.Answer(draft = DraftIdOfNotes(from.draft()))
        FlatInNotesDraftVariant.Mark -> DraftOfNotes.Mark(note = NoteKeyOfNotes(from.note()))
        else -> throw BadBytes("DraftOfNotes $variant")
    }
}
