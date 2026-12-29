package filedrop

import android.graphics.Rect
import android.os.Looper
import android.view.View
import android.view.ViewGroup
import android.widget.TextView
import org.junit.Assert.assertFalse
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34], qualifiers = "w411dp-h891dp-420dpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class ScreenTest {
    private fun all(view: View): List<View> =
        listOf(view) + if (view is ViewGroup) (0 until view.childCount).flatMap { all(view.getChildAt(it)) } else emptyList()

    private fun place(root: View, text: String): Rect {
        val view = all(root).first { it is TextView && it.text.toString() == text }
        return Rect(0, 0, view.width, view.height).also { (root as ViewGroup).offsetDescendantRectToMyCoords(view, it) }
    }

    /** The question can run out while someone taps Accept. The tap must not stop receiving. */
    @Test
    fun `Stop never moves to where Accept was`() {
        State.receiving = true
        State.offer = Offer("0", "Laptop", 5_000_000, "photo.jpg")
        val screen = Robolectric.buildActivity(MainActivity::class.java).setup().get()
        shadowOf(Looper.getMainLooper()).idle()
        val root = screen.window.decorView
        val accept = place(root, "Accept")
        State.post { offer = null }
        shadowOf(Looper.getMainLooper()).idle()
        val stop = place(root, "Stop receiving")
        assertFalse("Accept was at $accept, Stop is at $stop", Rect.intersects(accept, stop))
    }
}
