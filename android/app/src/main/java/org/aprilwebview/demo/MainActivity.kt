package org.aprilwebview.demo

import android.annotation.SuppressLint
import android.app.AlertDialog
import android.widget.EditText
import android.widget.Toast
import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.os.Bundle
import android.view.GestureDetector
import android.view.MotionEvent
import android.view.View
import android.widget.ScrollView
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import java.nio.ByteBuffer
import kotlin.concurrent.thread

object Native {
    init {
        System.loadLibrary("awv_platform")
    }

    external fun open(html: String, base: String, width: Int, minHeight: Int, density: Float): Int
    external fun tile(top: Int, height: Int): ByteArray?
    external fun fetch(url: String): String?
    external fun visit(input: String): String?
    external fun step(direction: Int): String?
    external fun redirected(url: String)
    external fun flags(): Int
    external fun tap(x: Float, y: Float): String?
    external fun input(id: Int, value: String): String?
    external fun pending(): String?
    external fun alertText(): String?
}

private const val TILE = 1024
private const val HOME = "awv:home"

/** Shows a page painted by the Rust engine. */
class PageView(context: Context, private val onLink: (String) -> Unit) : View(context) {
    private val tiles = mutableListOf<Bitmap>()
    private var html = ""
    private var base = HOME
    private var renderedWidth = 0
    private var pageHeight = 0

    private val taps = GestureDetector(context, object : GestureDetector.SimpleOnGestureListener() {
        override fun onDown(e: MotionEvent) = true
        override fun onSingleTapUp(e: MotionEvent): Boolean {
            handle(Native.tap(e.x, e.y))
            return true
        }
    })

    /** Acts on a result from the engine: navigate, edit a field or repaint. */
    private fun handle(result: String?) {
        Native.alertText()?.let { Toast.makeText(context, it, Toast.LENGTH_LONG).show() }
        if (result.isNullOrEmpty()) return
        val rest = result.substring(1)
        when (result[0]) {
            'N' -> onLink(rest)
            'R' -> {
                paint(rest.toIntOrNull() ?: 0)
                requestLayout()
                invalidate()
            }
            'I' -> {
                val id = rest.substringBefore('\n').toIntOrNull() ?: return
                val field = EditText(context).apply { setText(rest.substringAfter('\n')) }
                AlertDialog.Builder(context)
                    .setView(field)
                    .setPositiveButton(android.R.string.ok) { _, _ -> handle(Native.input(id, field.text.toString())) }
                    .setNegativeButton(android.R.string.cancel, null)
                    .show()
            }
        }
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent) = taps.onTouchEvent(event)

    fun show(newHtml: String, newBase: String) {
        if (newHtml == html && newBase == base) return
        html = newHtml
        base = newBase
        renderedWidth = 0
        (parent as? ScrollView)?.scrollTo(0, 0)
        requestLayout()
        invalidate()
    }

    override fun onMeasure(widthSpec: Int, heightSpec: Int) {
        val width = MeasureSpec.getSize(widthSpec).coerceAtMost(4096)
        if (width > 0 && width != renderedWidth) load(width, MeasureSpec.getSize(heightSpec))
        setMeasuredDimension(width, resolveSize(pageHeight, heightSpec))
    }

    private fun load(width: Int, minHeight: Int) {
        renderedWidth = width
        val density = resources.displayMetrics.density
        paint(Native.open(html, base, width, minHeight, density))
        // Scripts may have asked to leave the page while loading.
        post { handle(Native.pending()) }
    }

    private fun paint(newHeight: Int) {
        tiles.clear()
        pageHeight = newHeight.coerceAtLeast(0)
        val width = renderedWidth
        for (top in 0 until pageHeight step TILE) {
            val height = minOf(TILE, pageHeight - top)
            val pixels = Native.tile(top, height) ?: break
            val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
            bitmap.copyPixelsFromBuffer(ByteBuffer.wrap(pixels))
            tiles.add(bitmap)
        }
    }

    override fun onDraw(canvas: Canvas) {
        tiles.forEachIndexed { i, bitmap -> canvas.drawBitmap(bitmap, 0f, (i * TILE).toFloat(), null) }
    }
}

@Composable
fun Browser(home: String) {
    var url by remember { mutableStateOf(HOME) }
    var html by remember { mutableStateOf(home) }
    var address by remember { mutableStateOf("") }
    var loading by remember { mutableStateOf(false) }
    var flags by remember { mutableIntStateOf(0) }
    // Results of older or stopped requests are ignored.
    var request by remember { mutableIntStateOf(0) }
    val focus = LocalFocusManager.current
    val view = LocalContext.current as ComponentActivity

    fun load(target: String) {
        val id = ++request
        address = if (target == HOME) "" else target
        flags = Native.flags()
        focus.clearFocus()
        if (target == HOME) {
            url = HOME
            html = home
            loading = false
            return
        }
        loading = true
        thread {
            val result = Native.fetch(target)
            view.runOnUiThread {
                if (id != request) return@runOnUiThread
                loading = false
                if (result != null) {
                    val finalUrl = result.substringBefore('\n')
                    if (finalUrl != target) Native.redirected(finalUrl)
                    url = finalUrl
                    html = result.substringAfter('\n')
                    address = finalUrl
                }
            }
        }
    }

    fun go(input: String) {
        Native.visit(input)?.let { load(it) }
    }
    fun step(direction: Int) {
        Native.step(direction)?.let { load(it) }
    }
    LaunchedEffect(Unit) { go(HOME) }
    BackHandler(enabled = flags and 1 != 0) { step(-1) }

    Scaffold(
        topBar = {
            Column(Modifier.padding(8.dp)) {
                OutlinedTextField(
                    value = address,
                    onValueChange = { address = it },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                    placeholder = { Text("ابحث أو اكتب عنوانًا") },
                    prefix = { if (url.startsWith("http:")) Text("غير آمن  ") },
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Go),
                    keyboardActions = KeyboardActions(onGo = { go(address) })
                )
                if (loading) LinearProgressIndicator(Modifier.fillMaxWidth())
            }
        },
        bottomBar = {
            Row(Modifier.fillMaxWidth(), Arrangement.SpaceEvenly, Alignment.CenterVertically) {
                TextButton({ step(-1) }, enabled = flags and 1 != 0) { Text("◀", fontSize = 22.sp) }
                TextButton({ step(1) }, enabled = flags and 2 != 0) { Text("▶", fontSize = 22.sp) }
                TextButton({ go(HOME) }) { Text("⌂", fontSize = 26.sp) }
                if (loading) {
                    TextButton({ request++; loading = false }) { Text("✕", fontSize = 22.sp) }
                } else {
                    TextButton({ load(url) }) { Text("↻", fontSize = 26.sp) }
                }
            }
        }
    ) { padding ->
        AndroidView(
            modifier = Modifier.padding(padding).fillMaxSize().clipToBounds(),
            factory = { context ->
                ScrollView(context).apply {
                    isFillViewport = true
                    addView(PageView(context) { go(it) })
                }
            },
            update = { (it.getChildAt(0) as PageView).show(html, url) }
        )
    }
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val home = assets.open("index.html").bufferedReader().use { it.readText() }
        setContent {
            val colors = if (isSystemInDarkTheme()) darkColorScheme() else lightColorScheme()
            MaterialTheme(colors) { Browser(home) }
        }
    }
}
