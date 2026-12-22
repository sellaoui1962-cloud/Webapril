package org.aprilwebview.demo

import android.app.Activity
import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.os.Bundle
import android.view.View
import android.widget.ScrollView
import java.nio.ByteBuffer

object Native {
    init {
        System.loadLibrary("awv_platform")
    }

    external fun open(html: String, width: Int, minHeight: Int, density: Float): Int
    external fun tile(top: Int, height: Int): ByteArray?
}

private const val TILE = 1024

/** Shows a page painted by the Rust engine. No Android WebView is involved. */
class PageView(context: Context, private val html: String) : View(context) {
    private val tiles = mutableListOf<Bitmap>()
    private var renderedWidth = 0
    private var pageHeight = 0

    override fun onMeasure(widthSpec: Int, heightSpec: Int) {
        val width = MeasureSpec.getSize(widthSpec).coerceAtMost(4096)
        if (width > 0 && width != renderedWidth) {
            load(width, MeasureSpec.getSize(heightSpec))
        }
        setMeasuredDimension(width, resolveSize(pageHeight, heightSpec))
    }

    private fun load(width: Int, minHeight: Int) {
        renderedWidth = width
        tiles.clear()
        val density = resources.displayMetrics.density
        pageHeight = Native.open(html, width, minHeight, density).coerceAtLeast(0)
        for (top in 0 until pageHeight step TILE) {
            val height = minOf(TILE, pageHeight - top)
            val pixels = Native.tile(top, height) ?: break
            val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
            bitmap.copyPixelsFromBuffer(ByteBuffer.wrap(pixels))
            tiles.add(bitmap)
        }
    }

    override fun onDraw(canvas: Canvas) {
        tiles.forEachIndexed { index, bitmap ->
            canvas.drawBitmap(bitmap, 0f, (index * TILE).toFloat(), null)
        }
    }
}

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val html = assets.open("index.html").bufferedReader().use { it.readText() }
        val scroll = ScrollView(this)
        scroll.isFillViewport = true
        scroll.addView(PageView(this, html))
        setContentView(scroll)
    }
}
