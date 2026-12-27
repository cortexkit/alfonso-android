// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InNotesDocument as FlatInNotesDocument
import io.cortexkit.alfonso.bridge.flat.InNotesDocumentVariant as FlatInNotesDocumentVariant
import io.cortexkit.alfonso.bridge.flat.InNotesDraft as FlatInNotesDraft
import io.cortexkit.alfonso.bridge.flat.InNotesDraftVariant as FlatInNotesDraftVariant
import io.cortexkit.alfonso.bridge.flat.InNotesField as FlatInNotesField
import io.cortexkit.alfonso.bridge.flat.InNotesFieldVariant as FlatInNotesFieldVariant
import io.cortexkit.alfonso.bridge.notes.Document as DocumentOfNotes
import io.cortexkit.alfonso.bridge.notes.Draft as DraftOfNotes
import io.cortexkit.alfonso.bridge.notes.Field as FieldOfNotes

/** Each function puts one value into the buffer and returns its place there. */
internal class NotesWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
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
}
