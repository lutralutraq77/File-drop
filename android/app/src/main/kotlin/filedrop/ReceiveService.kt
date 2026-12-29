package filedrop

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.wifi.WifiManager
import android.os.Environment
import android.provider.MediaStore
import android.text.format.Formatter
import android.webkit.MimeTypeMap
import io.github.lutralutraq77.filedrop.R
import java.io.File
import java.io.IOException
import kotlin.concurrent.thread

/** Keeps the phone ready to receive, also when the app isn't on screen. */
class ReceiveService : Service() {
    private val manager by lazy { getSystemService(NotificationManager::class.java) }
    private var program: Process? = null
    private var lock: WifiManager.MulticastLock? = null

    override fun onBind(intent: Intent?) = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            YES, NO -> answer(intent.action == YES, intent.getStringExtra("number") ?: "")
            STOP -> stopSelf()
            else -> if (program == null) begin()
        }
        return START_NOT_STICKY
    }

    private fun begin() {
        manager.createNotificationChannel(NotificationChannel(READY, "Ready to receive", NotificationManager.IMPORTANCE_LOW))
        manager.createNotificationChannel(NotificationChannel(FILES, "Files", NotificationManager.IMPORTANCE_HIGH))
        val ready = note(READY, "Ready to receive").setOngoing(true).addAction(action("Stop", STOP, "")).build()
        startForeground(1, ready, ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE)
        // Without this, the phone ignores questions that go to the whole network.
        lock = getSystemService(WifiManager::class.java).createMulticastLock("file-drop").apply { acquire() }
        val folder = File(cacheDir, "in")
        folder.deleteRecursively()
        val started = try {
            Program.start(this, "listen", "--app", "--name", Program.name(this), "--folder", folder.path)
        } catch (e: IOException) {
            State.tell("Can't start: ${e.message}")
            return stopSelf()
        }
        program = started
        thread {
            try {
                started.inputStream.bufferedReader().forEachLine(::heard)
            } catch (_: IOException) {
                // It was stopped while being read.
            }
            stopSelf()
        }
    }

    private fun heard(line: String) {
        val words = line.split('\t')
        when (words[0]) {
            "READY" -> State.post { receiving = true }
            "ASK" -> ask(Offer(words[1], words[2], words[3].toLong(), words[4]))
            "PROGRESS" -> {}
            "SAVED" -> {
                val text = try {
                    "Saved ${keep(File(words[1]))} in Downloads"
                } catch (e: IOException) {
                    "It arrived, but couldn't be saved: ${e.message}"
                }
                over(text)
            }
            "DECLINED" -> over("Declined")
            "FAILED" -> over("It didn't work: ${words.last()}")
            else -> State.tell(line)
        }
    }

    private fun ask(offer: Offer) {
        State.post { this.offer = offer }
        val note = note(FILES, "${offer.from} wants to send a file")
            .setContentText("${offer.file} (${Formatter.formatFileSize(this, offer.size)})")
            .addAction(action("Decline", NO, offer.number))
            .addAction(action("Accept", YES, offer.number))
            .setTimeoutAfter(60_000)
            .build()
        manager.notify(2, note)
    }

    private fun over(text: String) {
        State.post { offer = null }
        State.tell(text)
        manager.notify(2, note(FILES, text).setAutoCancel(true).build())
    }

    private fun answer(yes: Boolean, number: String) {
        manager.cancel(2)
        State.post { offer = null }
        val typing = program?.outputStream ?: return stopSelf()
        thread {
            try {
                typing.write("${if (yes) "yes" else "no"} $number\n".toByteArray())
                typing.flush()
            } catch (_: IOException) {
                State.tell("That came too late")
            }
        }
    }

    /** Moves the file to Downloads, and gives the name that it got there. */
    private fun keep(file: File): String {
        val kind = MimeTypeMap.getSingleton().getMimeTypeFromExtension(file.extension.lowercase())
        val about = ContentValues().apply {
            put(MediaStore.Downloads.DISPLAY_NAME, file.name)
            put(MediaStore.Downloads.MIME_TYPE, kind ?: "application/octet-stream")
            put(MediaStore.Downloads.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS)
        }
        val place = contentResolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, about) ?: throw IOException("no place for it")
        val out = contentResolver.openOutputStream(place) ?: throw IOException("can't write there")
        out.use { to -> file.inputStream().use { it.copyTo(to) } }
        file.delete()
        return file.name
    }

    override fun onDestroy() {
        program?.destroy()
        lock?.release()
        manager.cancel(2)
        State.post {
            receiving = false
            offer = null
        }
        super.onDestroy()
    }

    private fun note(channel: String, title: String): Notification.Builder {
        val open = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE)
        return Notification.Builder(this, channel).setSmallIcon(R.drawable.status).setContentTitle(title).setContentIntent(open)
    }

    private fun action(text: String, what: String, number: String): Notification.Action {
        val flags = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
        return Notification.Action.Builder(null, text, PendingIntent.getService(this, 0, order(this, what, number), flags)).build()
    }

    companion object {
        const val YES = "yes"
        const val NO = "no"
        const val STOP = "stop"
        const val START = "start"
        private const val READY = "ready"
        private const val FILES = "files"

        fun order(context: Context, what: String, number: String = ""): Intent =
            Intent(context, ReceiveService::class.java).setAction(what).putExtra("number", number)
    }
}
