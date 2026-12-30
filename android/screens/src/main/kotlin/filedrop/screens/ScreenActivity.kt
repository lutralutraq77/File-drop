package filedrop.screens

import android.app.Activity
import android.os.Bundle
import android.view.View
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ScrollView
import org.json.JSONObject

/** Shows what [Core] says, and tells it what was tapped. */
class ScreenActivity : Activity() {
    private lateinit var root: FrameLayout
    private var shown: JSONObject? = null

    /** What had the focus before a dialog opened. */
    private var backTo: Any? = null

    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        root = FrameLayout(this)
        // Out of the way of the clock, the camera and the keyboard
        root.setOnApplyWindowInsetsListener { view, bars ->
            @Suppress("DEPRECATION") // The new way is only in Android 11 and later.
            view.setPadding(bars.systemWindowInsetLeft, bars.systemWindowInsetTop, bars.systemWindowInsetRight, bars.systemWindowInsetBottom)
            bars
        }
        setContentView(root)
    }

    override fun onStart() {
        super.onStart()
        Core.show(this, ::draw)
    }

    override fun onStop() {
        Core.leave()
        super.onStop()
    }

    private fun draw(screen: JSONObject) {
        if (screen.has("full")) {
            root.findViewWithTag<Blocks>("progress")?.set(screen.getInt("full"), screen.getString("text"))
            return
        }
        val before = shown
        shown = screen
        val focused = root.findFocus()
        var focus = focused?.tag
        val cursor = (focused as? EditText)?.selectionEnd ?: 0
        val scrolled = root.findViewWithTag<View>("scroll")?.scrollY ?: 0
        val inDialog = root.findViewWithTag<View>("dialog scroll")?.scrollY ?: 0

        // The old field goes away, but nobody left it.
        (focused as? EditText)?.onFocusChangeListener = null
        root.removeAllViews()
        root.addView(Draw(this).screen(screen))
        if (before == null) return
        if (page(before) == page(screen)) scroll("scroll", scrolled)
        if (title(before) == title(screen)) scroll("dialog scroll", inDialog)
        if (title(before) == null && title(screen) != null) backTo = focus
        if (title(before) != null && title(screen) == null) focus = backTo
        val again = focus?.let { root.findViewWithTag<View>(it) } ?: return
        again.requestFocus()
        if (again is EditText) again.setSelection(minOf(cursor, again.length()))
    }

    private fun scroll(name: String, to: Int) {
        root.findViewWithTag<ScrollView>(name)?.let { it.post { it.scrollY = to } }
    }

    private fun page(screen: JSONObject): Int {
        val tabs = screen.getJSONArray("tabs")
        return (0 until tabs.length()).first { tabs.getJSONObject(it).getBoolean("solid") }
    }

    private fun title(screen: JSONObject) = screen.optJSONObject("dialog")?.getString("title")

    @Deprecated("Android's newer way needs Android 13.")
    override fun onBackPressed() {
        val now = shown
        when {
            now == null -> finish()
            title(now) != null -> Core.tap("leave")
            page(now) != 0 -> Core.tap("page:send")
            else -> finish()
        }
    }
}
