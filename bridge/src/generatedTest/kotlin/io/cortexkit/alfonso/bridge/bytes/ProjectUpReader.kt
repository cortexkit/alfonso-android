// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InProjectKind as FlatInProjectKind
import io.cortexkit.alfonso.bridge.flat.InProjectPack as FlatInProjectPack
import io.cortexkit.alfonso.bridge.flat.InProjectPackId as FlatInProjectPackId
import io.cortexkit.alfonso.bridge.flat.InProjectSubject as FlatInProjectSubject
import io.cortexkit.alfonso.bridge.flat.InProjectSubjectVariant as FlatInProjectSubjectVariant
import io.cortexkit.alfonso.bridge.project.Kind as KindOfProject
import io.cortexkit.alfonso.bridge.project.Mark as MarkOfProject
import io.cortexkit.alfonso.bridge.project.Pack as PackOfProject
import io.cortexkit.alfonso.bridge.project.PackId as PackIdOfProject
import io.cortexkit.alfonso.bridge.project.Subject as SubjectOfProject

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ProjectUpReader(private val all: UpReader) {
    private val inProjectPackId = FlatInProjectPackId()
    private val inProjectSubjectKindKind = FlatInProjectKind()
    private val inProjectSubjectPackPack = FlatInProjectPack()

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

    fun inProjectMark(number: Int): MarkOfProject = MarkOfProject.entries[number]

    fun inProjectSubject(from: FlatInProjectSubject): SubjectOfProject = when (val variant = from.variant()) {
        FlatInProjectSubjectVariant.Kind -> SubjectOfProject.Kind(kind = from.kind(inProjectSubjectKindKind)?.let { inProjectKind(it) })
        FlatInProjectSubjectVariant.Pack -> SubjectOfProject.Pack(pack = inProjectPack(from.pack(inProjectSubjectPackPack)))
        FlatInProjectSubjectVariant.DefaultPack -> SubjectOfProject.DefaultPack
        else -> throw BadBytes("SubjectOfProject $variant")
    }
}
