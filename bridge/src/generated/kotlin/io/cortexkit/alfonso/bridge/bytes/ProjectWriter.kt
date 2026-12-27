// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InProjectKind as FlatInProjectKind
import io.cortexkit.alfonso.bridge.flat.InProjectPack as FlatInProjectPack
import io.cortexkit.alfonso.bridge.flat.InProjectPackId as FlatInProjectPackId
import io.cortexkit.alfonso.bridge.flat.InProjectSubject as FlatInProjectSubject
import io.cortexkit.alfonso.bridge.flat.InProjectSubjectVariant as FlatInProjectSubjectVariant
import io.cortexkit.alfonso.bridge.project.Kind as KindOfProject
import io.cortexkit.alfonso.bridge.project.Pack as PackOfProject
import io.cortexkit.alfonso.bridge.project.PackId as PackIdOfProject
import io.cortexkit.alfonso.bridge.project.Subject as SubjectOfProject

/** Each function puts one value into the buffer and returns its place there. */
internal class ProjectWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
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
}
