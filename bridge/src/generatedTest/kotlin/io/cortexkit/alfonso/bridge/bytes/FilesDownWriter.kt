// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.files.File as FileOfFiles
import io.cortexkit.alfonso.bridge.files.Limits as LimitsOfFiles
import io.cortexkit.alfonso.bridge.flat.InFilesFile as FlatInFilesFile
import io.cortexkit.alfonso.bridge.flat.InFilesLimits as FlatInFilesLimits

/** Each function puts one value into the buffer and returns its place there. */
internal class FilesDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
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

    fun inFilesLimits(from: LimitsOfFiles): Int {
        FlatInFilesLimits.startInFilesLimits(to)
        FlatInFilesLimits.addPhotos(to, from.photos)
        FlatInFilesLimits.addFiles(to, from.files)
        from.filesBytes?.let { present { FlatInFilesLimits.addFilesBytes(to, it) } }
        from.photoBytes?.let { present { FlatInFilesLimits.addPhotoBytes(to, it) } }
        from.photoSide?.let { present { FlatInFilesLimits.addPhotoSide(to, it) } }
        return FlatInFilesLimits.endInFilesLimits(to)
    }
}
