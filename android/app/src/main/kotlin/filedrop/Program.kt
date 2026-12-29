package filedrop

import android.content.Context
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import java.io.File

/** Runs the Rust program, which does all the finding and sending. */
object Program {
    fun start(context: Context, vararg words: String): Process {
        val program = File(context.applicationInfo.nativeLibraryDir, "libfile_drop.so").path
        return ProcessBuilder(program, *words).redirectErrorStream(true).start()
    }

    /** What the phone is called in its settings. */
    fun name(context: Context): String =
        Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME)?.ifBlank { null } ?: Build.MODEL
}

/** Someone wants to send a file. */
class Offer(val number: String, val from: String, val size: Long, val file: String)

/** What the screen shows. Only used on the main thread, except for [post]. */
object State {
    private val main = Handler(Looper.getMainLooper())
    var receiving = false
    var offer: Offer? = null
    val news = ArrayDeque<String>()
    var changed: (() -> Unit)? = null

    fun post(change: State.() -> Unit) {
        main.post {
            change()
            changed?.invoke()
        }
    }

    fun tell(text: String) = post {
        news.addFirst(text)
        if (news.size > 30) news.removeLast()
    }
}
