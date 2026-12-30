package filedrop.screens

import android.graphics.Bitmap
import android.graphics.Canvas
import android.os.Looper
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.TextView
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.android.controller.ActivityController
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import org.robolectric.shadows.ShadowInstrumentation
import java.io.File
import java.nio.file.Files

/** Taps through the screens with the real Rust program behind them. Needs `cargo build -p screens` first. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34], qualifiers = "w406dp-h812dp-mdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class ScreensTest {
    private lateinit var controller: ActivityController<ScreenActivity>
    private val root: View get() = controller.get().window.decorView

    @Before
    fun open() {
        val program = File("../../target/debug/screens").canonicalFile
        assertTrue("Run cargo build -p screens first", program.canExecute())
        val libraries = Files.createTempDirectory("libraries")
        Files.createSymbolicLink(libraries.resolve("libscreens.so"), program.toPath())
        RuntimeEnvironment.getApplication().applicationInfo.nativeLibraryDir = libraries.toString()
        controller = Robolectric.buildActivity(ScreenActivity::class.java).setup()
        until("Pick a device")
    }

    @After
    fun close() {
        controller.pause().stop().destroy()
        Core.stop()
    }

    private fun all(view: View = root): List<View> =
        listOf(view) + if (view is ViewGroup) (0 until view.childCount).flatMap { all(view.getChildAt(it)) } else emptyList()

    private fun find(text: String) = all().firstOrNull { it is TextView && it.text.toString() == text }

    /** Waits for what the program sends. */
    private fun until(what: String, seconds: Int = 15, there: () -> Boolean) {
        val end = System.nanoTime() + seconds * 1_000_000_000L
        while (true) {
            shadowOf(Looper.getMainLooper()).idle()
            if (there()) return
            val texts = all().filterIsInstance<TextView>().map { it.text }
            check(System.nanoTime() < end) { "No $what, but $texts" }
            Thread.sleep(5)
        }
    }

    private fun until(text: String) = until(text) { find(text) != null }

    private fun tap(tag: String) {
        until(tag) { root.findViewWithTag<View>(tag) != null }
        assertTrue("$tag can be tapped", root.findViewWithTag<View>(tag).performClick())
    }

    @Test
    fun `a file is sent from the first tap to the last`() {
        tap("to:laptop")
        until("a list of files") { root.findViewWithTag<View>("picked") != null }
        assertFalse("Send waits for a file", root.findViewWithTag<View>("picked").isEnabled)
        tap("file:Lake at dusk.jpg")
        until("a Send button") { root.findViewWithTag<View>("picked").isEnabled }
        assertTrue(root.findViewWithTag<View>("file:Lake at dusk.jpg").isSelected)
        tap("picked")
        until("Sending to Old laptop")
        val blocks = root.findViewWithTag<View>("progress")
        val first = (all(blocks).last() as TextView).text.toString()
        until("progress") { (all(blocks).last() as TextView).text.toString() != first }
        assertTrue("only the progress is drawn again", root.findViewWithTag<View>("progress") === blocks)
        until("Sent to Old laptop")
    }

    @Test
    fun `the back button leaves a dialog, then the page, then the app`() {
        tap("page:settings")
        tap("folder")
        until("Choose a folder")
        back()
        until("no dialog") { find("Choose a folder") == null }
        assertNotNull(find("Device name"))
        back()
        until("Pick a device")
        assertFalse(controller.get().isFinishing)
        back()
        assertTrue(controller.get().isFinishing)
    }

    @Suppress("DEPRECATION")
    private fun back() = controller.get().onBackPressed()

    @Test
    fun `a new name is kept, and what is typed for a folder too`() {
        tap("page:settings")
        until("Device name")
        val name = root.findViewWithTag<EditText>("field:name")
        name.requestFocus()
        name.setText("Kitchen phone")
        name.clearFocus()
        tap("folder")
        until("New folder")
        val entry = root.findViewWithTag<EditText>("field:new-folder")
        entry.requestFocus()
        entry.setText("Work")
        assertTrue("typing doesn't draw the field again", entry === root.findViewWithTag<View>("field:new-folder"))
        tap("create")
        until("Downloads/Work")
        assertEquals("Kitchen phone", root.findViewWithTag<EditText>("field:name").text.toString())
    }

    @Test
    fun `nothing behind a dialog can be reached`() {
        tap("page:settings")
        tap("folder")
        until("Choose a folder")
        ShadowInstrumentation.getInstrumentation().setInTouchMode(false) // As with a keyboard
        openAgain()
        until("Choose a folder")
        val behind = root.findViewWithTag<View>("page:send")
        assertFalse("no keyboard focus", behind.requestFocus())
        assertEquals(View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS, (behind.parent.parent as View).importantForAccessibility)
        assertTrue(root.findViewWithTag<View>("leave").requestFocus())
    }

    @Test
    fun `turning the phone or leaving the app forgets nothing`() {
        tap("page:received")
        until("Received files")
        openAgain()
        until("Received files")
    }

    private fun openAgain() {
        controller.pause().stop().destroy()
        controller = Robolectric.buildActivity(ScreenActivity::class.java).setup()
    }

    @Test
    fun `typing goes on when the page is drawn again or the app was left`() {
        for (act in "to:laptop;file:Bread, first try.jpg;picked;page:settings".split(';')) Core.tap(act)
        until("Send (busy)")
        val name = root.findViewWithTag<EditText>("field:name")
        name.requestFocus()
        name.setText("Kitch")
        name.setSelection(3)
        until("Send")
        val again = root.findViewWithTag<EditText>("field:name")
        assertFalse("it was drawn again", again === name)
        assertEquals("Kitch", again.text.toString())
        assertTrue(again.isFocused)
        assertEquals(3, again.selectionEnd)
        openAgain()
        until("Device name")
        assertEquals("Kitch", root.findViewWithTag<EditText>("field:name").text.toString())
    }

    @Test
    fun `when Android ends the program, it starts again`() {
        tap("page:received")
        until("Received files")
        Core.crash()
        until("Pick a device")
        tap("page:settings")
        until("Device name")
    }

    @Test
    fun `everything to tap is big enough and nothing sticks out`() {
        for (page in listOf("page:send", "page:received", "page:settings", "folder")) {
            tap(page)
            shadowOf(Looper.getMainLooper()).idle()
            Thread.sleep(100)
            shadowOf(Looper.getMainLooper()).idle()
            for (view in all().filter { it.isClickable && it.tag != null }) {
                // On and Off are lower in the design.
                val least = if ("${view.tag}".startsWith("receive:")) 34 else 42
                assertTrue("${view.tag} is ${view.height} high", view.height >= least)
                val place = android.graphics.Rect(0, 0, view.width, view.height)
                (root as ViewGroup).offsetDescendantRectToMyCoords(view, place)
                assertTrue("${view.tag} is at $place", place.left >= 0 && place.right <= root.width)
            }
        }
    }

    /** Pictures to lay over the mock-up: FILE_DROP_PICTURES=<a folder>. */
    @Test
    fun `pictures of every screen`() {
        val folder = System.getenv("FILE_DROP_PICTURES") ?: return
        val two = "file:Lake at dusk.jpg;file:Tram stop.jpg"
        val states = listOf(
            Triple("p3", "choose;$two;picked", "2 files"),
            Triple("p4", "to:pc;$two;picked", "Same symbols on both screens?"),
            Triple("p5", "try:Silent;page:send;to:laptop;$two;picked", "Waiting for Old laptop"),
            Triple("p6", "try:get;match", "Saves to Downloads."),
            Triple("p7", "to:laptop;$two;picked", "Sending to Old laptop"),
            Triple("p8", "to:laptop;$two;picked", "Sent to Old laptop"),
            Triple("p9", "try:get;match;=Accept;yes", "Saved to Downloads."),
            Triple("p10", "try:Breaks;page:send;to:laptop;$two;picked", "It didn’t arrive"),
            Triple("p11", "to:pc;$two;picked;differ", "Not connected"),
            Triple("p14", "try:Nobody;page:send", "No device found"),
            Triple("p15", "try:Offline;page:send", "No network"),
            Triple("p16", "try:Tailscale;page:send", "Hidden on your home network."),
            Triple("p17", "page:received", "Received files"),
            Triple("p18", "page:received;clear", "Nothing received yet"),
            Triple("p19", "page:settings", "Device name"),
            Triple("p20", "page:settings;folder;up;into:Pictures", "Up one folder"),
            Triple("choose", "to:laptop;$two", "Choose files"),
            Triple("remove", "page:settings;remove:laptop", "Cancel"),
            Triple("vpn", "try:Vpn;page:send", "Look again"),
        )
        for ((name, taps, seen) in states) {
            Core.tap("try:again")
            Core.tap("page:send")
            for (t in taps.split(';')) if (t.startsWith("=")) until(t.drop(1)) else Core.tap(t)
            // The last screen is the one that stays.
            until(name) { find(seen) != null }
            repeat(if (name == "p7") 60 else 15) { shadowOf(Looper.getMainLooper()).idle(); Thread.sleep(20) }
            until(name) { find(seen) != null }
            val picture = Bitmap.createBitmap(root.width, root.height, Bitmap.Config.ARGB_8888)
            root.draw(Canvas(picture))
            File(folder, "$name.png").outputStream().use { picture.compress(Bitmap.CompressFormat.PNG, 100, it) }
        }
    }
}
