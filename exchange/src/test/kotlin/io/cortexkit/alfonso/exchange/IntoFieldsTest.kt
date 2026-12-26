package io.cortexkit.alfonso.exchange

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FileField
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.SmallerPhoto
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.files.Limits
import io.cortexkit.alfonso.bridge.outbox.FileId
import io.cortexkit.alfonso.bridge.outbox.FileTrouble
import io.cortexkit.alfonso.bridge.question.NoPhoto
import io.cortexkit.alfonso.bridge.question.PhotosOf
import io.cortexkit.alfonso.files.KeptFile
import io.cortexkit.alfonso.files.Trouble
import kotlin.random.Random
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

private val STUDIO = ComputerKey("studio")
private val ADA = FileField.Draft(Field.Fonso(FonsoId("ada")))
private val ANSWER = FileField.Question(QuestionId("q"), PhotosOf.Answer)

class IntoFieldsTest {
    private var world = PlayedWorld()
    private var fields = IntoFields(world, world, OUR_PACKAGE)

    private fun begin(random: Random? = null) {
        world = PlayedWorld(random)
        fields = IntoFields(world, world, OUR_PACKAGE)
    }

    private fun picks(vararg files: Theirs, field: FileField = ADA): List<Address> {
        val addresses = files.mapIndexed { place, file -> from("$place-${world.theirs.size}").also { world.theirs[it] = file } }
        fields.addAll(field, STUDIO.takeIf { field is FileField.Draft }, addresses)
        return addresses
    }

    private fun states() = fields.files.value.map { it.state }
    private fun whyNot() = states().map { ((it as? Added.State.Not)?.why) }

    @Test
    fun `a photo is made anew, and only the new one is ever told to the core`() {
        picks(Theirs("image/jpeg", name = "fox.jpg"))
        assertEquals(listOf(Added.State.Coming), states())
        world.settles()
        val file = world.fields.getValue(ADA).single()
        assertEquals(listOf(Added.State.There(file, onlyFirstPicture = false)), states())
        assertEquals("the new one", "file2", file.storedAs)
        assertEquals("fox.jpg", file.name)
        assertEquals(4_000L, file.longSide)
        world.nothingIsLeftBehind()
    }

    @Test
    fun `a drawn picture takes the place of its photo, also when no other one would fit`() {
        picks(*Array(4) { Theirs("image/jpeg", name = "$it.jpg") })
        world.settles()
        val old = world.fields.getValue(ADA)[1]
        world.draws("drawn")
        fields.addDrawn(ADA, STUDIO, "drawn", old)
        world.settles()
        val now = world.fields.getValue(ADA)
        assertEquals(listOf("0.jpg", "2.jpg", "3.jpg", "1.jpg"), now.map { it.name })
        assertEquals(old.id, (states().last() as Added.State.There).instead)
        world.nothingIsLeftBehind()
        // An empty sheet is one more, and there's no room for it.
        world.draws("sheet")
        fields.addDrawn(ADA, STUDIO, "sheet", null)
        world.settles()
        assertEquals(NotThere.Core(Refused.Files(FileTrouble.TooMany)), whyNot().last())
        world.nothingIsLeftBehind()
    }

    @Test
    fun `when the core doesn't take what was drawn, the photo stays`() {
        picks(Theirs("image/jpeg", name = "fox.jpg"))
        world.settles()
        val old = world.fields.getValue(ADA).single()
        world.refuses = { if (it is Kind.AddFile) End.Refused(Refused.StorageFull) else null }
        world.draws("drawn")
        fields.addDrawn(ADA, STUDIO, "drawn", old)
        world.settles()
        assertEquals(listOf(old), world.fields.getValue(ADA))
        world.nothingIsLeftBehind()
    }

    /** Somebody can also pick a photo with the tile "File". */
    @Test
    fun `other files go as they are, and those that move`() {
        picks(Theirs("application/pdf"), Theirs("image/gif"), Theirs("image/tiff"))
        world.settles()
        assertEquals(listOf("application/pdf", "image/gif", "image/tiff"), world.fields.getValue(ADA).map { it.mime })
        assertNull(world.fields.getValue(ADA).first().longSide)
        world.nothingIsLeftBehind()
    }

    @Test
    fun `they get into the field in the order of picking, whichever is copied first`() {
        val (first, second, third) = picks(Theirs("image/jpeg", name = "1"), Theirs("text/plain", name = "2"), Theirs("text/plain", name = "3"))
        world.copies(third)
        world.copies(second)
        assertEquals("nobody overtakes the first", emptyList<Kind>(), world.commands)
        world.copies(first)
        world.settles()
        assertEquals(listOf("1", "2", "3"), world.fields.getValue(ADA).map { it.name })
    }

    @Test
    fun `each one hears by itself why it isn't there`() {
        picks(Theirs("image/jpeg", trouble = Trouble.Gone), Theirs("image/bad"), Theirs("image/png"), Theirs("text/plain", trouble = Trouble.NoSpace))
        world.settles()
        val expected = listOf(NotThere.Phone(Trouble.Gone), NotThere.Phone(Trouble.SaysPlace), null, NotThere.Core(Refused.StorageFull))
        assertEquals(expected, whyNot())
        assertEquals(1, world.fields.getValue(ADA).size)
        world.nothingIsLeftBehind()
    }

    @Test
    fun `what the core refuses is deleted`() {
        val no = Refused.Photo(NoPhoto.Enough)
        world.refuses = { if (it is Kind.AddFile) End.Refused(no) else null }
        picks(Theirs("image/jpeg"), Theirs("image/gif"), field = ANSWER)
        world.settles()
        assertEquals(listOf(NotThere.Core(no), NotThere.Core(no)), whyNot())
        assertEquals(emptyMap<String, KeptFile>(), world.folder)
    }

    @Test
    fun `the numbers of the core decide what still fits`() {
        world.limits = Limits(photos = 2, files = 2, filesBytes = 2_000, photoBytes = 300, photoSide = 1_024)
        picks(
            Theirs("image/jpeg"), Theirs("image/jpeg"), Theirs("image/jpeg"),
            Theirs("text/plain", size = 2_001), Theirs("text/plain", size = 1_500), Theirs("text/plain", size = 501), Theirs("text/plain", size = 500),
            Theirs("text/plain", size = 0),
        )
        world.settles()
        fun no(why: FileTrouble) = NotThere.Core(Refused.Files(why))
        val tooMany = no(FileTrouble.TooMany)
        assertEquals(
            listOf(null, null, tooMany, no(FileTrouble.TooLarge(2_000)), null, no(FileTrouble.TooLargeTogether(2_000)), null, tooMany),
            whyNot(),
        )
        val photo = world.fields.getValue(ADA).first()
        assertEquals("made for this chat", listOf(1_024L, 300L), listOf(photo.longSide, photo.size))
        world.nothingIsLeftBehind()
    }

    /** Then the core looks at "Send". */
    @Test
    fun `without an answer about the limits it goes on`() {
        world.refuses = { if (it is Kind.ReadDraft) End.Refused(Refused.Storage) else null }
        picks(Theirs("image/jpeg"))
        world.settles()
        assertEquals(1, world.fields.getValue(ADA).size)
    }

    @Test
    fun `nobody gets one of our own files in this way`() {
        fields.addAll(
            ADA, STUDIO,
            listOf(
                Address("file:///data/data/$OUR_PACKAGE/no_backup/core/store", "file", ""),
                Address("content://$OUR_PACKAGE.camera/camera/a.jpg", "content", "$OUR_PACKAGE.camera"),
                Address("content://0@$OUR_PACKAGE.out/1/a.jpg", "content", "0@$OUR_PACKAGE.out"),
            ),
        )
        world.settles()
        assertEquals(List(3) { NotThere.Phone(Trouble.NotAllowed) }, whyNot())
        assertEquals("nothing was read", emptyMap<Address, Int>(), world.reads)
    }

    @Test
    fun `the photo of the camera app is ours, and only that`() {
        val photo = Address("content://$OUR_PACKAGE.camera/camera/a.jpg", "content", "$OUR_PACKAGE.camera")
        val other = Address("content://$OUR_PACKAGE.out/1/a.jpg", "content", "$OUR_PACKAGE.out")
        world.theirs[photo] = Theirs("image/jpeg")
        fields.addAll(ADA, STUDIO, listOf(photo, other), fromCamera = true)
        world.settles()
        assertEquals(listOf(null, NotThere.Phone(Trouble.NotAllowed)), whyNot())
        assertEquals(setOf(photo), world.reads.keys)
    }

    @Test
    fun `a room takes none`() {
        fields.addAll(FileField.Draft(Field.Room(RoomId("kitchen"))), STUDIO, listOf(from("a")))
        assertEquals(emptyList<Added>(), fields.files.value)
        assertEquals(emptyMap<Address, Int>(), world.reads)
    }

    @Test
    fun `one that is taken out at any moment is gone, and the others come`() {
        var steps = 0
        do {
            begin()
            picks(Theirs("text/plain", name = "1"), Theirs("image/jpeg", name = "2"), Theirs("text/plain", name = "3"))
            var goesOn = true
            repeat(steps) { goesOn = world.step() }
            fields.takeOut(2)
            assertEquals("after $steps steps", listOf(1L, 3L), fields.files.value.map { it.number })
            world.settles()
            assertEquals("after $steps steps", listOf("1", "3"), world.fields.getValue(ADA).map { it.name })
            assertTrue("after $steps steps", states().all { it is Added.State.There })
            world.nothingIsLeftBehind("after $steps steps")
            steps++
        } while (goesOn)
        assertTrue("only $steps steps", steps > 8)
    }

    @Test
    fun `leaving the account at any moment leaves nothing`() {
        var steps = 0
        do {
            begin()
            picks(Theirs("image/jpeg"), Theirs("text/plain"))
            picks(Theirs("image/jpeg"), field = ANSWER)
            var goesOn = true
            repeat(steps) { goesOn = world.step() }
            world.leaves()
            fields.left()
            world.settles()
            assertEquals("after $steps steps", emptyMap<String, KeptFile>(), world.folder)
            assertEquals(emptyList<Added>(), fields.files.value)
            // The next account begins as if nothing had been.
            picks(Theirs("image/jpeg"))
            world.settles()
            assertEquals("after $steps steps", 1, world.fields.getValue(ADA).size)
            steps++
        } while (goesOn)
    }

    @Test
    fun `whatever comes in whichever order, each file is there or nowhere`() {
        val types = listOf("image/jpeg", "image/gif", "image/tiff", "image/bad", "text/plain")
        repeat(2_000) { seed ->
            val random = Random(seed)
            begin(random)
            world.refuses = { if (it is Kind.AddFile && random.nextInt(6) == 0) End.Refused(Refused.StorageFull) else null }
            val wanted = HashMap<FileField, MutableList<String>>()
            repeat(random.nextInt(1, 6)) { round ->
                val field = if (random.nextBoolean()) ADA else ANSWER
                val files = List(random.nextInt(1, 4)) { place ->
                    val name = "$round-$place"
                    wanted.getOrPut(field, ::ArrayList) += name
                    Theirs(types.random(random), name = name, trouble = Trouble.Gone.takeIf { random.nextInt(6) == 0 })
                }
                picks(*files.toTypedArray(), field = field)
                repeat(random.nextInt(12)) { world.step() }
                if (random.nextInt(3) == 0) fields.files.value.randomOrNull(random)?.let { fields.takeOut(it.number) }
            }
            world.settles()
            world.nothingIsLeftBehind("seed $seed")
            for ((field, names) in wanted) {
                val there = world.fields[field].orEmpty()
                val said = fields.files.value.filter { it.field == field }.mapNotNull { (it.state as? Added.State.There)?.file }
                assertEquals("seed $seed: the pages know exactly these", there, said)
                assertEquals("seed $seed: in the order of picking", names.filter { name -> there.any { it.name == name } }, there.map { it.name })
            }
            assertTrue("seed $seed: all have an end", states().none { it == Added.State.Coming })
        }
    }

    @Test
    fun `a photo is made smaller under the same id`() {
        world.folder["old"] = KeptFile("old", "fox.jpg", "image/jpeg", 5_000, "00", null, null)
        val old = File(FileId("id"), "old", "fox.jpg", "image/jpeg", 5_000, "00", 4_000)
        val answers = ArrayList<File?>()
        SmallerPhotos(world).make(SmallerPhoto(old, maxBytes = 300, maxSide = 1_000), answers::add)
        world.settles()
        val made = answers.single()!!
        assertEquals(listOf("id", "fox.jpg", 300L, 1_000L), listOf(made.id.text, made.name, made.size, made.longSide))
        assertEquals("the old one is the core's", setOf("old", made.storedAs), world.folder.keys)
    }

    /** It goes as it is then, as a file. */
    @Test
    fun `a picture that moves isn't made smaller, and neither is one that is gone`() {
        world.folder["old"] = KeptFile("old", "fox.gif", "image/gif", 5_000, "00", null, null)
        val answers = ArrayList<File?>()
        for (name in listOf("old", "gone")) {
            SmallerPhotos(world).make(SmallerPhoto(File(FileId("id"), name, "fox.gif", "image/gif", 5_000, "00", null), 300, null), answers::add)
        }
        world.settles()
        assertEquals(listOf(null, null), answers)
        assertEquals(setOf("old"), world.folder.keys)
    }
}
