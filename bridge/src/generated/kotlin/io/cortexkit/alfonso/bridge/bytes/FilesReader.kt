// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.files.File as FileOfFiles
import io.cortexkit.alfonso.bridge.files.Limits as LimitsOfFiles
import io.cortexkit.alfonso.bridge.flat.InFilesFile as FlatInFilesFile
import io.cortexkit.alfonso.bridge.flat.InFilesLimits as FlatInFilesLimits
import io.cortexkit.alfonso.bridge.outbox.FileId as FileIdOfOutbox

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class FilesReader(private val all: DownReader) {

    fun inFilesFile(from: FlatInFilesFile): FileOfFiles = FileOfFiles(
        id = FileIdOfOutbox(from.id()),
        storedAs = from.storedAs(),
        name = from.name(),
        mime = from.mime(),
        size = from.size(),
        sha256 = from.sha256(),
        longSide = if (from.hasLongSide()) from.longSide() else null,
    )

    fun inFilesLimits(from: FlatInFilesLimits): LimitsOfFiles = LimitsOfFiles(
        photos = from.photos(),
        files = from.files(),
        filesBytes = if (from.hasFilesBytes()) from.filesBytes() else null,
        photoBytes = if (from.hasPhotoBytes()) from.photoBytes() else null,
        photoSide = if (from.hasPhotoSide()) from.photoSide() else null,
    )
}
