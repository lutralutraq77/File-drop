package filedrop

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.OpenableColumns
import android.text.format.Formatter
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import java.io.File
import java.io.IOException
import kotlin.concurrent.thread

/** A plain screen for trying it out. The real one comes from the mock-up. */
class MainActivity : Activity() {
    private lateinit var page: LinearLayout
    private var file: File? = null
    private var devices = emptyList<Pair<String, String>>()
    private var busy: String? = null

    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        val gap = (16 * resources.displayMetrics.density).toInt()
        page = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(gap, gap, gap, gap)
        }
        setContentView(ScrollView(this).apply {
            fitsSystemWindows = true
            addView(page)
        })
        if (Build.VERSION.SDK_INT >= 33) requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 0)
        if (saved == null) shared(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        shared(intent)
    }

    override fun onStart() {
        super.onStart()
        State.changed = ::draw
        draw()
    }

    override fun onStop() {
        State.changed = null
        super.onStop()
    }

    private fun draw() {
        page.removeAllViews()
        text("This phone is called \"${Program.name(this)}\".")
        if (State.receiving) {
            text("Ready to receive, also when the app is closed.")
            button("Stop receiving") { startService(ReceiveService.order(this, ReceiveService.STOP)) }
        } else {
            button("Start receiving") { startForegroundService(ReceiveService.order(this, ReceiveService.START)) }
        }
        // Below Stop: when a question runs out while someone taps Accept, the tap must not land on Stop.
        State.offer?.let { offer ->
            text("${offer.from} wants to send ${offer.file} (${Formatter.formatFileSize(this, offer.size)})")
            button("Accept") { startService(ReceiveService.order(this, ReceiveService.YES, offer.number)) }
            button("Decline") { startService(ReceiveService.order(this, ReceiveService.NO, offer.number)) }
        }
        button("Choose a file to send") {
            val open = Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*")
            startActivityForResult(open, CHOOSE)
        }
        file?.let { chosen ->
            text("To send: ${chosen.name}")
            devices.forEach { (at, name) -> button("Send to $name") { send(chosen, at, name) } }
            button("Look for devices") { look() }
        }
        button("Test: look for devices 10 times") { check() }
        busy?.let { text(it) }
        State.news.forEach { text(it) }
    }

    private fun text(shown: String) = page.addView(TextView(this).apply {
        text = shown
        textSize = 16f
        setPadding(0, 12, 0, 12)
    })

    private fun button(shown: String, tapped: (View) -> Unit) = page.addView(Button(this).apply {
        text = shown
        isAllCaps = false
        isEnabled = busy == null
        setOnClickListener(tapped)
    })

    override fun onActivityResult(request: Int, result: Int, data: Intent?) {
        super.onActivityResult(request, result, data)
        if (request == CHOOSE && result == RESULT_OK) data?.data?.let(::take)
    }

    private fun shared(intent: Intent) {
        if (intent.action != Intent.ACTION_SEND) return
        @Suppress("DEPRECATION") // The new way is only in Android 13 and later.
        val from = intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM)
        if (from == null) State.tell("Only files can be sent so far, not text") else take(from)
    }

    /** Copies the file, as the Rust program can't read what another app shares. */
    private fun take(from: Uri) = work("Reading the file...") {
        val name = contentResolver.query(from, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
            ?.use { if (it.moveToFirst()) it.getString(0) else null }
        val folder = File(cacheDir, "out")
        folder.deleteRecursively()
        folder.mkdirs()
        // The name comes from another app, and must not lead to another folder.
        val safe = name?.substringAfterLast('/')?.takeUnless { it.isBlank() || it == "." || it == ".." } ?: "file"
        val copy = File(folder, safe)
        val input = contentResolver.openInputStream(from) ?: throw IOException("the file can't be opened")
        input.use { data -> copy.outputStream().use { data.copyTo(it) } }
        State.post { file = copy }
        find()
    }

    private fun look() = work("Looking for devices...", ::find)

    private fun find() {
        State.post { busy = "Looking for devices..." }
        val found = Program.start(this, "find", "--app").inputStream.bufferedReader().readLines()
            .map { it.split('\t') }.filter { it[0] == "FOUND" }.map { it[1] to it[2] }
        if (found.isEmpty()) State.tell("Nobody is ready. Is the other device on the same Wi-Fi, and receiving?")
        State.post { devices = found }
    }

    private fun send(what: File, at: String, name: String) = work("Waiting for $name to accept...") {
        val sending = Program.start(this, "send", what.path, "--at", at, "--app", "--name", Program.name(this))
        sending.inputStream.bufferedReader().forEachLine { line ->
            val words = line.split('\t')
            when (words[0]) {
                "PROGRESS" -> State.post { busy = "Sending: ${words[1].toLong() * 100 / words[2].toLong().coerceAtLeast(1)}%" }
                "ARRIVED" -> State.tell("${what.name} arrived at $name")
                "DECLINED" -> State.tell("$name declined it")
                else -> State.tell(line)
            }
        }
    }

    private fun check() = work("Looking 10 times. This takes half a minute...") {
        Program.start(this, "check", "10").inputStream.bufferedReader().forEachLine(State::tell)
    }

    /** Does this beside the screen, with the buttons off until it is done. */
    private fun work(shown: String, what: () -> Unit) {
        busy = shown
        draw()
        thread {
            try {
                what()
            } catch (e: Exception) {
                State.tell("It didn't work: ${e.message}")
            }
            State.post { busy = null }
        }
    }

    private companion object {
        const val CHOOSE = 1
    }
}
