package filedrop.screens

import android.content.Context
import android.os.Handler
import android.os.Looper
import org.json.JSONObject
import java.io.File
import java.io.IOException
import java.util.concurrent.Executors
import kotlin.concurrent.thread

/** The Rust program that decides what every screen shows. It goes on while Android makes the screen again. */
object Core {
    private val main = Handler(Looper.getMainLooper())
    private val writer = Executors.newSingleThreadExecutor()
    private var program: Process? = null

    /** Gets every new screen, or only the new progress. */
    private var draw: ((JSONObject) -> Unit)? = null

    /** Starts the program if it isn't there, and draws what it says until [leave]. */
    fun show(context: Context, how: (JSONObject) -> Unit) {
        draw = how
        if (program == null) start(context.applicationContext) else say("show")
    }

    fun leave() {
        draw = null
    }

    private fun start(context: Context) {
        val path = File(context.applicationInfo.nativeLibraryDir, "libscreens.so").path
        val started = ProcessBuilder(path).start()
        program = started
        thread {
            var said = false
            try {
                started.inputStream.bufferedReader().forEachLine { line ->
                    said = true
                    main.post { if (program == started) draw?.invoke(JSONObject(line)) }
                }
            } catch (_: IOException) {
                // It was stopped while being read.
            }
            main.post {
                if (program == started) {
                    program = null
                    // Android can end it at any time. Without this, no button would do anything.
                    if (said && draw != null) start(context)
                }
            }
        }
    }

    /** For the tests, which start afresh each time. */
    fun stop() {
        program?.destroy()
        program = null
    }

    /** For the tests: the program ends by itself. */
    fun crash() {
        program?.destroy()
    }

    fun tap(act: String) = say("tap\t$act")

    /** What is in a field so far. It counts after [enter] or the next tap. */
    fun typing(id: String, text: String) = say("typing\t$id\t${text.replace('\n', ' ')}")

    fun enter() = say("enter")

    private fun say(line: String) {
        val typing = program?.outputStream ?: return
        writer.execute {
            try {
                typing.write("$line\n".toByteArray())
                typing.flush()
            } catch (_: IOException) {
                // It has ended. The next start makes a new one.
            }
        }
    }
}
