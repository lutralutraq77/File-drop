package filedrop.screens

import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Bitmap
import android.graphics.BitmapShader
import android.graphics.Canvas
import android.graphics.DashPathEffect
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Shader
import android.graphics.Typeface
import android.graphics.drawable.Drawable
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.StateListDrawable
import android.text.InputType
import android.text.SpannableString
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.text.TextWatcher
import android.text.style.AbsoluteSizeSpan
import android.text.style.LineHeightSpan
import android.text.style.TypefaceSpan
import android.view.Gravity
import android.view.View
import android.view.View.MeasureSpec
import android.view.ViewGroup
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import io.github.lutralutraq77.filedrop.screens.R
import org.json.JSONArray
import org.json.JSONObject
import kotlin.math.roundToInt

private const val PAPER = 0xFF121211.toInt()
private const val PANEL = 0xFF1A1A18.toInt()
private const val LINE = 0xFF6E6B63.toInt()
private const val DIM = 0xFFA9A69C.toInt()
private const val INK = 0xFFE8E5DA.toInt()

private val PRESSED = intArrayOf(android.R.attr.state_pressed)
private val OTHERWISE = intArrayOf()

private fun Context.dp(n: Number): Int = (n.toFloat() * resources.displayMetrics.density).roundToInt()

private fun JSONArray.all(): List<JSONObject> = (0 until length()).map(::getJSONObject)

/** Turns a screen from [Core] into Android's views. All of it is in nami-ink: six colours, square corners. */
class Draw(private val context: Context) {
    private val regular = context.resources.getFont(R.font.inter_regular)
    private val medium = context.resources.getFont(R.font.inter_medium)
    private val bold = context.resources.getFont(R.font.inter_semibold)
    private val mono = context.resources.getFont(R.font.mono)

    private fun dp(n: Number) = context.dp(n)

    fun screen(screen: JSONObject): View {
        val page = down()
        page.addView(choice(screen.getJSONArray("tabs"), true), wide().apply { setMargins(dp(14), dp(14), dp(14), 0) })
        val body = parts(screen.getJSONArray("body")).apply { setPadding(dp(14), dp(14), dp(14), dp(14)) }
        page.addView(scroll(body, "scroll"), LinearLayout.LayoutParams(MATCH_PARENT, 0, 1f))
        screen.optJSONObject("foot")?.let { page.addView(foot(it), wide()) }

        val dialog = screen.optJSONObject("dialog") ?: return page
        page.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
        page.descendantFocusability = ViewGroup.FOCUS_BLOCK_DESCENDANTS
        return FrameLayout(context).apply {
            addView(page)
            addView(View(context).apply {
                background = Dots(context)
                isClickable = true // Nothing behind it can be tapped.
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            })
            addView(dialog(dialog), FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.CENTER).apply {
                setMargins(dp(14), dp(14), dp(14), dp(14))
            })
        }
    }

    private fun down() = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }

    private fun across() = LinearLayout(context).apply { gravity = Gravity.CENTER_VERTICAL }

    private fun wide() = LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT)

    private fun share() = LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f)

    private fun scroll(inside: View, name: String) = ScrollView(context).apply {
        tag = name
        isVerticalScrollBarEnabled = false
        overScrollMode = View.OVER_SCROLL_NEVER
        addView(inside)
    }

    private fun LinearLayout.add(view: View, gap: Int, how: LinearLayout.LayoutParams = wide()) {
        if (childCount > 0) if (orientation == LinearLayout.VERTICAL) how.topMargin = dp(gap) else how.leftMargin = dp(gap)
        addView(view, how)
    }

    private fun text(shown: CharSequence, size: Int = 15, font: Typeface = regular, high: Float = size * 1.45f) =
        TextView(context).apply {
            // As the text grows with the phone's own setting, so do its lines.
            val line = LineHigh((high * resources.displayMetrics.scaledDensity).roundToInt())
            text = SpannableString(shown).apply { setSpan(line, 0, length, Spanned.SPAN_INCLUSIVE_INCLUSIVE) }
            textSize = size.toFloat()
            typeface = font
            setTextColor(INK)
            includeFontPadding = false
            paintFlags = paintFlags or Paint.SUBPIXEL_TEXT_FLAG // Letters as far apart as the font says
            isDuplicateParentStateEnabled = true
        }

    /** Words with the file sizes in a typewriter font. */
    private fun words(all: JSONArray): CharSequence = SpannableStringBuilder().apply {
        for (word in all.all()) {
            val start = length
            append(word.getString("text"))
            if (word.getBoolean("mono")) {
                setSpan(TypefaceSpan(mono), start, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                setSpan(AbsoluteSizeSpan(13, true), start, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            }
        }
    }

    private fun box(fill: Int?, line: Int?, width: Int = 1, dashed: Boolean = false) = GradientDrawable().apply {
        fill?.let(::setColor)
        if (line != null) {
            if (dashed) setStroke(dp(width), line, dp(3).toFloat(), dp(2).toFloat()) else setStroke(dp(width), line)
        }
    }

    /** Solid while it is pressed or has a keyboard's focus. */
    private fun pressable(normal: Drawable) = StateListDrawable().apply {
        setEnterFadeDuration(0)
        addState(PRESSED, box(INK, INK))
        addState(intArrayOf(android.R.attr.state_focused), box(PANEL, INK, 2))
        addState(OTHERWISE, normal)
    }

    private fun inkUnless(pressed: Int, otherwise: Int) = ColorStateList(arrayOf(PRESSED, OTHERWISE), intArrayOf(pressed, otherwise))

    private fun View.does(act: String) {
        tag = act
        isClickable = true
        isFocusable = true
        setOnClickListener { Core.tap(act) }
    }

    /** A button's words and what it does, without a look. */
    private fun press(b: JSONObject) = text(b.getString("label"), font = medium).apply {
        gravity = Gravity.CENTER
        isDuplicateParentStateEnabled = false
        minimumHeight = dp(44)
        does(b.getString("act"))
        isEnabled = b.getBoolean("enabled")
        accessibilityDelegate = object : View.AccessibilityDelegate() {
            override fun onInitializeAccessibilityNodeInfo(host: View, info: android.view.accessibility.AccessibilityNodeInfo) {
                super.onInitializeAccessibilityNodeInfo(host, info)
                info.className = "android.widget.Button"
            }
        }
    }

    private fun button(b: JSONObject) = press(b).apply {
        setPadding(dp(16), dp(6), dp(16), dp(6))
        when {
            !isEnabled -> {
                background = box(null, LINE, dashed = true)
                setTextColor(DIM)
            }
            b.getBoolean("solid") -> {
                background = box(INK, INK)
                setTextColor(PAPER)
            }
            else -> {
                background = pressable(box(PANEL, LINE))
                setTextColor(inkUnless(PAPER, INK))
            }
        }
    }

    /** Joined buttons, one of them chosen. */
    private fun choice(all: JSONArray, wide: Boolean): View = across().apply {
        background = box(PANEL, LINE)
        setPadding(dp(1), dp(1), dp(1), dp(1))
        val high = if (wide) 44 else 34
        for (b in all.all()) {
            if (childCount > 0) addView(View(context).apply { setBackgroundColor(LINE) }, LinearLayout.LayoutParams(dp(1), MATCH_PARENT))
            val chosen = b.getBoolean("solid")
            val button = press(b).apply {
                setPadding(dp(if (wide) 6 else 14), dp(4), dp(if (wide) 6 else 14), dp(4))
                minimumHeight = dp(high)
                background = if (chosen) box(INK, null) else pressable(box(PANEL, null))
                if (chosen) setTextColor(PAPER) else setTextColor(inkUnless(PAPER, INK))
                isSelected = chosen
            }
            addView(button, if (wide) share() else LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
        }
    }

    private fun foot(foot: JSONObject): View = down().apply {
        setBackgroundColor(PANEL)
        addView(View(context).apply { setBackgroundColor(LINE) }, LinearLayout.LayoutParams(MATCH_PARENT, dp(1)))
        val inside = down().apply { setPadding(dp(14), dp(14), dp(14), dp(14)) }
        val about = foot.getJSONArray("about").all()
        if (about.isNotEmpty()) {
            val line = across()
            for (w in about) {
                val one = if (w.getBoolean("mono")) text(w.getString("text"), 13, mono).apply { setTextColor(DIM) } else text(w.getString("text"), font = bold)
                line.add(one, 4, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
            }
            inside.add(line, 0)
        }
        val buttons = across()
        foot.getJSONArray("buttons").all().forEach { buttons.add(button(it), 14, share()) }
        inside.add(buttons, 14)
        addView(inside)
    }

    private fun dialog(dialog: JSONObject): View = object : LinearLayout(context) {
        override fun onMeasure(width: Int, height: Int) {
            val most = minOf(MeasureSpec.getSize(width), dp(440))
            super.onMeasure(MeasureSpec.makeMeasureSpec(most, MeasureSpec.EXACTLY), height)
        }
    }.apply {
        orientation = LinearLayout.VERTICAL
        background = box(PANEL, INK, 2)
        setPadding(dp(22), dp(22), dp(22), dp(22))
        isClickable = true
        val title = text(dialog.getString("title"), 20, bold, 26f)
        title.isAccessibilityHeading = true
        if (android.os.Build.VERSION.SDK_INT >= 28) accessibilityPaneTitle = title.text
        add(title, 0)
        // It scrolls when it doesn't fit.
        add(scroll(parts(dialog.getJSONArray("body")), "dialog scroll"), 20, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, 1f))
        val all = dialog.getJSONArray("buttons").all()
        val buttons = across()
        all.forEachIndexed { n, b ->
            // The last one gets the most room.
            buttons.add(button(b), 14, LinearLayout.LayoutParams(0, WRAP_CONTENT, if (n + 1 == all.size) 2f else 1f))
        }
        add(buttons, 20)
        (layoutParams as? FrameLayout.LayoutParams)?.gravity = Gravity.CENTER
    }

    private fun parts(all: JSONArray, gap: Int? = null): LinearLayout = down().apply {
        val list = all.all()
        val between = gap ?: if (list.all { it.getString("kind") == "group" }) 20 else 14
        for (p in list) {
            val kind = p.getString("kind")
            // In a group, buttons stand a little apart from what they belong to.
            val apart = if (gap != null && kind == "buttons") 14 else between
            val how = if (kind == "choice") LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT) else wide()
            add(part(kind, p), apart, how)
        }
    }

    private fun part(kind: String, p: JSONObject): View = when (kind) {
        "heading" -> text(p.getString("text"), 20, bold, 26f).apply { isAccessibilityHeading = true }
        "label" -> text(p.getString("text"), font = bold)
        "dim" -> text(p.getString("text")).apply { setTextColor(DIM) }
        "problem" -> text(p.getString("text")).apply { accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_ASSERTIVE }
        "cards" -> down().apply { p.getJSONArray("all").all().forEach { add(card(it), 14) } }
        "list" -> list(p.getJSONArray("all"))
        "buttons" -> Flow(context, dp(14)).apply { p.getJSONArray("all").all().forEach { addView(button(it)) } }
        "choice" -> choice(p.getJSONArray("all"), false)
        "field" -> field(p)
        "symbols" -> symbols(p.getJSONArray("all"))
        "progress" -> Blocks(context) { text(it, 13, mono) }.apply {
            tag = "progress"
            set(p.getInt("full"), p.getString("text"))
        }
        "group" -> parts(p.getJSONArray("all"), 6)
        else -> text(p.getString("text"))
    }

    private fun card(c: JSONObject): View = down().apply {
        background = pressable(box(PANEL, LINE))
        setPadding(dp(15), dp(15), dp(15), dp(15))
        minimumHeight = dp(104)
        val name = across()
        name.isDuplicateParentStateEnabled = true
        name.addView(Art(context, c.getJSONObject("art"), inkUnless(PAPER, INK)), LinearLayout.LayoutParams(dp(32), dp(32)))
        name.add(text(c.getString("name"), 18, bold, 23.4f).apply { setTextColor(inkUnless(PAPER, INK)) }, 14, share())
        add(name, 0)
        addView(View(context), LinearLayout.LayoutParams(0, 0, 1f))
        add(text(c.getString("note"), 14).apply { setTextColor(inkUnless(PAPER, DIM)) }, 14)
        does(c.getString("act"))
        contentDescription = "${c.getString("name")}, ${c.getString("note")}"
    }

    private fun list(rows: JSONArray): View = down().apply {
        background = box(PANEL, LINE)
        setPadding(dp(1), dp(1), dp(1), dp(1))
        for (r in rows.all()) {
            if (childCount > 0) addView(View(context).apply { setBackgroundColor(LINE) }, LinearLayout.LayoutParams(MATCH_PARENT, dp(1)))
            addView(row(r), wide())
        }
    }

    private fun row(r: JSONObject): View = across().apply {
        val chosen = r.getBoolean("chosen")
        val colour = if (chosen) ColorStateList.valueOf(PAPER) else inkUnless(PAPER, INK)
        val note = r.getJSONArray("note")
        val button = r.optJSONObject("button")
        minimumHeight = dp(if (note.length() == 0 && button == null) 42 else 52)
        setPadding(dp(14), dp(4), dp(14), dp(4))
        r.optJSONObject("art")?.let { drawing ->
            if (r.getBoolean("boxed")) {
                val photo = drawing.getInt("size") != 24
                val thumb = FrameLayout(context).apply {
                    background = box(null, LINE)
                    isDuplicateParentStateEnabled = true
                    val size = dp(if (photo) 38 else 16)
                    addView(Art(context, drawing, colour), FrameLayout.LayoutParams(size, size, Gravity.CENTER))
                }
                add(thumb, 14, LinearLayout.LayoutParams(dp(40), dp(40)))
            } else {
                add(Art(context, drawing, colour), 14, LinearLayout.LayoutParams(dp(16), dp(16)))
            }
        }
        val about = down().apply { isDuplicateParentStateEnabled = true }
        about.addView(text(r.getString("title"), font = medium).apply { setTextColor(colour) })
        if (note.length() > 0) {
            about.addView(text(words(note)).apply { setTextColor(if (chosen) colour else inkUnless(PAPER, DIM)) })
        }
        add(about, 14, share())
        r.getString("end").takeIf(String::isNotEmpty)?.let { end ->
            add(text(end).apply { setTextColor(colour) }, 14, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
        }
        if (button != null) {
            val b = button(button).apply { contentDescription = "$text: ${r.getString("title")}" }
            add(b, 14, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
        }
        if (!r.isNull("act")) {
            does(r.getString("act"))
            background = if (chosen) box(INK, null) else pressable(box(PANEL, null))
            isSelected = chosen
        }
    }

    private fun symbols(all: JSONArray): View = across().apply {
        background = box(null, INK, 2)
        setPadding(dp(2), dp(2), dp(2), dp(2))
        for (s in all.all()) {
            if (childCount > 0) addView(View(context).apply { setBackgroundColor(LINE) }, LinearLayout.LayoutParams(dp(1), MATCH_PARENT))
            val one = down().apply {
                gravity = Gravity.CENTER_HORIZONTAL
                setPadding(dp(4), dp(20), dp(4), dp(14))
                add(Art(context, s.getJSONObject("art"), ColorStateList.valueOf(INK)), 0, LinearLayout.LayoutParams(dp(48), dp(48)))
                add(text(s.getString("name"), font = bold), 8, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
            }
            addView(one, share())
        }
    }

    private fun field(p: JSONObject): View = down().apply {
        val id = p.getString("id")
        val beside = p.optJSONObject("button")
        val label = text(p.getString("label"), font = bold)
        val entry = EditText(context).apply {
            this.id = View.generateViewId()
            tag = "field:$id"
            setText(p.getString("value"))
            textSize = 16f
            typeface = regular
            setTextColor(INK)
            setPadding(dp(13), 0, dp(13), 0)
            background = StateListDrawable().apply {
                addState(intArrayOf(android.R.attr.state_focused), box(PANEL, INK, 2))
                addState(OTHERWISE, box(PANEL, LINE))
            }
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
            imeOptions = EditorInfo.IME_ACTION_DONE or EditorInfo.IME_FLAG_NO_EXTRACT_UI
            minHeight = dp(42) // After the lines above, which would undo it
        }
        label.labelFor = entry.id
        entry.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(text: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(text: CharSequence?, start: Int, before: Int, count: Int) = Unit
            override fun afterTextChanged(text: android.text.Editable) = Core.typing(id, text.toString())
        })
        entry.setOnFocusChangeListener { _, inside -> if (!inside) Core.enter() }
        entry.setOnEditorActionListener { _, _, _ ->
            if (beside == null) entry.clearFocus() else Core.tap(beside.getString("act"))
            false // Android puts the keyboard away.
        }
        add(label, 0)
        val line = across()
        line.add(entry, 0, share())
        if (beside != null) line.add(button(beside).apply { minimumHeight = dp(42) }, 14, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
        add(line, 6)
    }
}

/** Every line this high, with the letters in the middle of it. */
private class LineHigh(private val high: Int) : LineHeightSpan {
    override fun chooseHeight(text: CharSequence, start: Int, end: Int, spanStart: Int, y: Int, line: Paint.FontMetricsInt) {
        val spare = high - (line.descent - line.ascent)
        line.ascent -= spare / 2
        line.descent = high + line.ascent
        line.top = line.ascent
        line.bottom = line.descent
    }
}

/** A line drawing in the text's colour, or shapes in colours of their own. */
class Art(context: Context, art: JSONObject, private val ink: ColorStateList) : View(context) {
    private val size = art.getInt("size").toFloat()
    private val shapes = art.getJSONArray("shapes").let { all ->
        (0 until all.length()).map { all.getJSONArray(it).let { shape -> shape.getInt(0) to path(shape.getString(1)) } }
    }
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG)

    init {
        isDuplicateParentStateEnabled = true
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    private fun path(strokes: String) = Path().apply {
        val words = strokes.split(' ').iterator()
        fun next() = words.next().toFloat()
        while (words.hasNext()) when (words.next()) {
            "M" -> moveTo(next(), next())
            "L" -> lineTo(next(), next())
            "C" -> cubicTo(next(), next(), next(), next(), next(), next())
            "Z" -> close()
        }
    }

    override fun drawableStateChanged() {
        super.drawableStateChanged()
        invalidate()
    }

    override fun onDraw(canvas: Canvas) {
        val scale = width / size
        canvas.clipRect(0, 0, width, height)
        canvas.scale(scale, scale)
        for ((colour, path) in shapes) {
            paint.style = if (colour < 0) Paint.Style.STROKE else Paint.Style.FILL
            paint.color = if (colour < 0) ink.getColorForState(drawableState, ink.defaultColor) else colour or 0xFF000000.toInt()
            paint.strokeWidth = 1.5f * resources.displayMetrics.density / scale
            canvas.drawPath(path, paint)
        }
    }
}

/** Whole blocks instead of a sliding bar, with the amount in words below. */
class Blocks(context: Context, private val words: (String) -> TextView) : LinearLayout(context) {
    private var full = 0
    private val bar = object : View(context) {
        private val paint = Paint()
        private val dashes = DashPathEffect(floatArrayOf(context.dp(3).toFloat(), context.dp(2).toFloat()), 0f)

        override fun onDraw(canvas: Canvas) {
            val gap = context.dp(3)
            val thin = context.dp(1).toFloat()
            val each = (width + gap) / 20f
            for (n in 0 until 20) {
                val left = (n * each).roundToInt().toFloat()
                val right = ((n + 1) * each - gap).roundToInt().toFloat()
                paint.color = if (n <= full) INK else LINE
                paint.style = if (n < full) Paint.Style.FILL else Paint.Style.STROKE
                paint.strokeWidth = thin
                paint.pathEffect = if (n == full) dashes else null
                val inset = if (n < full) 0f else thin / 2
                canvas.drawRect(left + inset, inset, right - inset, height - inset, paint)
            }
        }
    }

    init {
        orientation = VERTICAL
        addView(bar, LayoutParams(MATCH_PARENT, context.dp(18)))
    }

    fun set(full: Int, text: String) {
        this.full = full
        if (childCount > 1) removeViewAt(1)
        addView(words(text), LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { topMargin = context.dp(14) })
        bar.invalidate()
    }
}

/** Buttons side by side, and on the next line when they don't fit. */
class Flow(context: Context, private val gap: Int) : ViewGroup(context) {
    private fun place(width: Int, put: (View, Int, Int) -> Unit): Int {
        var (x, y, high) = Triple(0, 0, 0)
        for (n in 0 until childCount) {
            val child = getChildAt(n)
            if (x > 0 && x + child.measuredWidth > width) {
                x = 0
                y += high + gap
                high = 0
            }
            put(child, x, y)
            x += child.measuredWidth + gap
            high = maxOf(high, child.measuredHeight)
        }
        return y + high
    }

    override fun onMeasure(width: Int, height: Int) {
        val most = MeasureSpec.getSize(width)
        for (n in 0 until childCount) {
            getChildAt(n).measure(MeasureSpec.makeMeasureSpec(most, MeasureSpec.AT_MOST), MeasureSpec.UNSPECIFIED)
        }
        setMeasuredDimension(most, place(most) { _, _, _ -> })
    }

    override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
        place(right - left) { child, x, y -> child.layout(x, y, x + child.measuredWidth, y + child.measuredHeight) }
    }
}

/** Fine dots that push what is behind a dialog into the background. */
private class Dots(context: Context) : Drawable() {
    private val paint = Paint().apply {
        val one = maxOf(1, context.dp(1))
        val tile = Bitmap.createBitmap(4 * one, 4 * one, Bitmap.Config.ARGB_8888)
        for (x in 0 until 4 * one) for (y in 0 until 4 * one) {
            val (a, b) = x / one to y / one
            if (a / 2 == b / 2 || a == 2 && b == 0 || a == 0 && b == 2) tile.setPixel(x, y, PAPER)
        }
        shader = BitmapShader(tile, Shader.TileMode.REPEAT, Shader.TileMode.REPEAT)
    }

    override fun draw(canvas: Canvas) = canvas.drawRect(bounds, paint)

    override fun setAlpha(alpha: Int) = Unit

    override fun setColorFilter(filter: android.graphics.ColorFilter?) = Unit

    @Deprecated("Android doesn't use it any more, but it still has to be here.")
    override fun getOpacity() = android.graphics.PixelFormat.TRANSLUCENT
}
