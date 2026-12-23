package org.aprilwebview.demo

import android.annotation.SuppressLint
import android.app.AlertDialog
import android.app.DownloadManager
import android.content.Intent
import android.net.Uri
import android.os.Environment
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
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.draw.shadow
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.graphics.Color
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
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
    /** The browser UI must remain launchable even if the optional Rust JNI library is absent. */
    val available: Boolean = try {
        System.loadLibrary("awv_platform")
        true
    } catch (_: UnsatisfiedLinkError) {
        false
    } catch (_: SecurityException) {
        false
    }

    external fun open(html: String, base: String, width: Int, minHeight: Int, density: Float): Int
    external fun tile(top: Int, height: Int): ByteArray?
    external fun fetch(url: String): String?
    external fun visit(input: String): String?
    external fun step(direction: Int): String?
    external fun redirected(url: String)
    external fun flags(): Int
    private external fun commandNative(name: String, argument: String): String?

    /** Safe bridge used by the Android browser shell. */
    fun command(name: String, argument: String): String? {
        if (!available) return when (name) {
            "level" -> "1"
            "blocks" -> "0"
            else -> null
        }
        return try { commandNative(name, argument) } catch (_: UnsatisfiedLinkError) { null }
    }
    external fun tabs(operation: Int, index: Int): String?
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

/** Asks first, then hands the file to Android's download manager. */
private fun confirmDownload(context: Context, url: String, type: String) {
    val uri = Uri.parse(url)
    val name = uri.lastPathSegment?.takeIf { it.isNotBlank() && !it.startsWith(".") } ?: "download"
    AlertDialog.Builder(context)
        .setTitle("تنزيل الملف؟")
        .setMessage("$name\n$type\n${uri.host}")
        .setPositiveButton(android.R.string.ok) { _, _ ->
            val request = DownloadManager.Request(uri)
                .setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED)
                .setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, name.takeLast(100))
            context.getSystemService(DownloadManager::class.java).enqueue(request)
        }
        .setNegativeButton(android.R.string.cancel, null)
        .show()
}

@Composable
private fun Item(close: () -> Unit, label: String, action: () -> Unit) {
    DropdownMenuItem(text = { Text(label) }, onClick = { close(); action() })
}

@Composable
fun Browser(home: String, themeMode: String, onThemeModeChange: (String) -> Unit) {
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
                    val body = result.substringAfter('\n')
                    if (body.startsWith("awv:download\n")) {
                        confirmDownload(view, finalUrl, body.substringAfter('\n'))
                        address = url.takeIf { it != HOME } ?: ""
                        return@runOnUiThread
                    }
                    Native.command("record", finalUrl)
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
    // Active index, then one address per tab.
    var tabList by remember { mutableStateOf(listOf("0", HOME)) }
    var showTabs by remember { mutableStateOf(false) }
    var showSettings by remember { mutableStateOf(false) }
    fun tabs(operation: Int, index: Int = 0) {
        val before = tabList.getOrNull(1 + (tabList[0].toIntOrNull() ?: 0))
        tabList = Native.tabs(operation, index)?.split('\n') ?: return
        val active = tabList[0].toIntOrNull() ?: 0
        val now = tabList.getOrNull(1 + active) ?: HOME
        // Show the newly selected tab; a new one has no history yet.
        if (operation == 1) {
            go(HOME)
        } else if (operation == 2 || (operation == 3 && now != before)) {
            load(now)
        }
    }
    var menu by remember { mutableStateOf(false) }
    var listed by remember { mutableStateOf<Pair<String, List<String>>?>(null) }
    fun ask(name: String, argument: String = "") = Native.command(name, argument) ?: ""
    fun toast(message: String) = Toast.makeText(view, message, Toast.LENGTH_LONG).show()
    fun list(title: String, name: String) {
        listed = title to ask(name).lines().filter { it.isNotEmpty() }
    }
    LaunchedEffect(Unit) { go(HOME) }
    BackHandler(enabled = flags and 1 != 0) { step(-1) }

    if (showTabs) {
        androidx.compose.material3.AlertDialog(
            onDismissRequest = { showTabs = false },
            title = { Text("التبويبات") },
            text = {
                LazyColumn {
                    items(tabList.size - 1) { i ->
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            val mark = if (tabList[0] == i.toString()) "● " else ""
                            TextButton({ showTabs = false; tabs(2, i) }, Modifier.weight(1f)) {
                                Text(mark + tabList[i + 1].let { if (it == HOME) "الرئيسية" else it }, maxLines = 1)
                            }
                            TextButton({ tabs(3, i) }) { Text("✕") }
                        }
                    }
                }
            },
            confirmButton = { TextButton({ showTabs = false; tabs(1) }) { Text("تبويب جديد") } }
        )
    }

    listed?.let { (title, entries) ->
        androidx.compose.material3.AlertDialog(
            onDismissRequest = { listed = null },
            title = { Text(title) },
            text = {
                LazyColumn {
                    items(entries.size) { i ->
                        TextButton({ listed = null; go(entries[i]) }) { Text(entries[i], maxLines = 2) }
                    }
                }
            },
            confirmButton = { TextButton({ listed = null }) { Text("إغلاق") } }
        )
    }



    Scaffold(
        topBar = {
            if (!showSettings) Column(Modifier.fillMaxWidth().background(MaterialTheme.colorScheme.surface).padding(horizontal = 12.dp, vertical = 10.dp)) {
                OutlinedTextField(
                    value = address,
                    onValueChange = { address = it },
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(28.dp),
                    singleLine = true,
                    colors = OutlinedTextFieldDefaults.colors(
                        focusedBorderColor = Color(0xFF8D78FF),
                        unfocusedBorderColor = Color(0xFF3C559D),
                        focusedContainerColor = Color(0xFF151F43),
                        unfocusedContainerColor = Color(0xFF111B3A),
                        focusedTextColor = Color(0xFFF2F4FF),
                        unfocusedTextColor = Color(0xFFF2F4FF),
                        cursorColor = Color(0xFF42B9FF)
                    ),
                    placeholder = { Text("ابحث أو اكتب عنوانًا") },
                    prefix = { if (url.startsWith("http:")) Text("غير آمن  ") },
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Go),
                    keyboardActions = KeyboardActions(onGo = { go(address) })
                )
                if (loading) LinearProgressIndicator(Modifier.fillMaxWidth())
            }
        },
        bottomBar = {
            Row(
                Modifier.fillMaxWidth().background(Color(0xFF080D22)).padding(horizontal = 7.dp, vertical = 7.dp),
                horizontalArrangement = Arrangement.spacedBy(5.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                @Composable
                fun NavButton(symbol: String, label: String, enabled: Boolean = true, action: () -> Unit) {
                    Surface(
                        onClick = action,
                        enabled = enabled,
                        modifier = Modifier.weight(1f).height(54.dp),
                        shape = RoundedCornerShape(19.dp),
                        color = Color(0xFF151F43),
                        border = androidx.compose.foundation.BorderStroke(1.dp, Color(0xFF344A8D))
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Text(symbol, color = if (enabled) Color(0xFF9DB7FF) else Color(0xFF526080), fontSize = 25.sp)
                        }
                    }
                }
                NavButton("‹", "رجوع", flags and 1 != 0) { step(-1) }
                NavButton("›", "تقدم", flags and 2 != 0) { step(1) }
                NavButton("⌂", "الرئيسية") { go(HOME) }
                NavButton("▢ ${tabList.size - 1}", "التبويبات") { tabs(0); showTabs = true }
                Box(Modifier.weight(1f)) {
                    Surface(
                        onClick = { menu = true },
                        modifier = Modifier.fillMaxWidth().height(54.dp),
                        shape = RoundedCornerShape(19.dp),
                        color = Color(0xFF151F43),
                        border = androidx.compose.foundation.BorderStroke(1.dp, Color(0xFF344A8D))
                    ) { Box(contentAlignment = Alignment.Center) { Text("⋮", color = Color(0xFF9DB7FF), fontSize = 25.sp) } }
                    DropdownMenu(menu, { menu = false }) {
                        val level = ask("level").toIntOrNull() ?: 1
                        val incognito = ask("private") == "1"
                        Item({ menu = false }, "إضافة/حذف من المفضلة") {
                            if (url != HOME) toast(if (ask("bookmark", url) == "1") "أُضيفت" else "حُذفت")
                        }
                        Item({ menu = false }, "المفضلة") { list("المفضلة", "bookmarks") }
                        Item({ menu = false }, "السجل") { list("السجل", "history") }
                        Item({ menu = false }, "مسح السجل") { ask("clear"); toast("مُسح السجل") }
                        Item({ menu = false }, "الحماية: " + listOf("متوقفة", "عادية", "صارمة")[level]) {
                            ask("level", ((level + 1) % 3).toString()); load(url)
                        }
                        Item({ menu = false }, "استثناء هذا الموقع (محظور: ${ask("blocked")})") {
                            if (url != HOME) { ask("allow", url); load(url) }
                        }
                        Item({ menu = false }, "تحديث قوائم الحظر") {
                            toast("جارٍ التحديث…")
                            thread {
                                val message = ask("update")
                                view.runOnUiThread { toast(message) }
                            }
                        }
                        Item({ menu = false }, if (incognito) "إيقاف التصفح الخاص" else "تصفح خاص") {
                            ask("private", if (incognito) "0" else "1")
                            toast(if (incognito) "السجل مفعّل" else "لن يُحفظ السجل")
                        }
                        Item({ menu = false }, "التنزيلات") { view.startActivity(Intent(DownloadManager.ACTION_VIEW_DOWNLOADS)) }
                        Item({ menu = false }, "الإعدادات") { showSettings = true }
                    }
                }
                if (loading) {
                    TextButton({ request++; loading = false }) { Text("✕", fontSize = 22.sp) }
                } else {
                    TextButton({ load(url) }) { Text("↻", fontSize = 26.sp) }
                }
            }
        }
    ) { padding ->
        if (showSettings) {
            SettingsPage(
                modifier = Modifier.padding(padding).fillMaxSize(),
                themeMode = themeMode,
                onThemeModeChange = onThemeModeChange,
                onBack = { showSettings = false },
                onClear = { ask("clear"); toast("تم طلب مسح سجل التصفح") },
                onInfo = { toast(it) }
            )
        } else {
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
}


@Composable
private fun SettingsPage(
    modifier: Modifier = Modifier,
    themeMode: String,
    onThemeModeChange: (String) -> Unit,
    onBack: () -> Unit,
    onClear: () -> Unit,
    onInfo: (String) -> Unit
) {
    val navy = Color(0xFF080D25)
    val card = Color(0xFF101B43)
    val line = Color(0xFF354B9A)
    val cyan = Color(0xFF35C8FF)
    val violet = Color(0xFF9B62FF)
    var expanded by remember { mutableStateOf("") }

    @Composable
    fun SettingRow(icon: String, title: String, subtitle: String, accent: Color, action: () -> Unit) {
        Surface(
            onClick = action,
            modifier = Modifier.fillMaxWidth().shadow(7.dp, RoundedCornerShape(20.dp)),
            shape = RoundedCornerShape(20.dp),
            color = card,
            border = androidx.compose.foundation.BorderStroke(1.dp, line)
        ) {
            Row(
                Modifier.fillMaxWidth().padding(horizontal = 13.dp, vertical = 12.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Box(
                    Modifier.size(43.dp).background(
                        Brush.linearGradient(listOf(accent.copy(alpha = .30f), violet.copy(alpha = .17f))),
                        RoundedCornerShape(14.dp)
                    ), contentAlignment = Alignment.Center
                ) { Text(icon, color = accent, fontSize = 23.sp) }
                Spacer(Modifier.width(13.dp))
                Column(Modifier.weight(1f)) {
                    Text(title, color = Color(0xFFF5F6FF), fontSize = 15.sp)
                    Spacer(Modifier.height(3.dp))
                    Text(subtitle, color = Color(0xFF9DAEDB), fontSize = 11.sp, maxLines = 1)
                }
                Text("‹", color = Color(0xFFB6C8FF), fontSize = 26.sp)
            }
        }
    }

    Column(
        modifier.background(Brush.verticalGradient(listOf(Color(0xFF101B49), navy, Color(0xFF080B1C))))
    ) {
        Row(
            Modifier.fillMaxWidth().padding(start = 18.dp, end = 18.dp, top = 13.dp, bottom = 8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Surface(onClick = onBack, shape = RoundedCornerShape(14.dp), color = Color(0xFF18285A), border = androidx.compose.foundation.BorderStroke(1.dp, line)) {
                Box(Modifier.size(42.dp), contentAlignment = Alignment.Center) { Text("‹", color = cyan, fontSize = 28.sp) }
            }
            Spacer(Modifier.width(12.dp))
            Column(Modifier.weight(1f)) {
                Text("إعدادات التطبيق", color = Color.White, fontSize = 20.sp)
                Text("April Web View  •  التحكم والتخصيص", color = Color(0xFFAAB9E8), fontSize = 11.sp)
            }
            Text("A", color = Color.White, fontSize = 25.sp, modifier = Modifier
                .background(Brush.linearGradient(listOf(cyan, violet)), RoundedCornerShape(14.dp))
                .padding(horizontal = 13.dp, vertical = 7.dp))
        }

        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 22.dp),
            verticalArrangement = Arrangement.spacedBy(11.dp)
        ) {
            item {
                Box(
                    Modifier.fillMaxWidth().height(150.dp)
                        .background(Brush.linearGradient(listOf(Color(0xFF152A70), Color(0xFF11143B), Color(0xFF29165C))), RoundedCornerShape(25.dp))
                        .padding(17.dp)
                ) {
                    Column(Modifier.align(Alignment.CenterStart)) {
                        Text("APRIL WEB VIEW", color = Color(0xFFB7C9FF), fontSize = 10.sp, letterSpacing = 2.sp)
                        Spacer(Modifier.height(7.dp))
                        Text("تجربة تصفح أكثر\nخصوصية وذكاء", color = Color.White, fontSize = 21.sp, lineHeight = 28.sp)
                        Spacer(Modifier.height(6.dp))
                        Text("FAST  •  PRIVATE  •  AD-FREE", color = cyan, fontSize = 9.sp, letterSpacing = 1.2.sp)
                    }
                    Box(Modifier.align(Alignment.CenterEnd).size(105.dp).background(
                        Brush.radialGradient(listOf(Color(0xFF7D5CFF).copy(alpha = .42f), Color.Transparent)), RoundedCornerShape(60.dp)
                    ), contentAlignment = Alignment.Center) {
                        Text("⚙", color = Color(0xFFB7DFFF), fontSize = 68.sp)
                    }
                }
            }
            item { Text("التفضيلات", color = Color(0xFF9DB7FF), fontSize = 12.sp, letterSpacing = 1.sp) }
            item {
                SettingRow("⚙", "عام", "اللغة، الصفحة الرئيسية، وسلوك التطبيق", cyan) {
                    expanded = if (expanded == "عام") "" else "عام"
                }
            }
            if (expanded == "عام") item {
                Surface(Modifier.fillMaxWidth(), color = Color(0xFF0C1535), shape = RoundedCornerShape(16.dp), border = androidx.compose.foundation.BorderStroke(1.dp, line)) {
                    Column(Modifier.padding(14.dp)) {
                        Text("الصفحة الرئيسية", color = Color.White)
                        Text("صفحة April Web View الرئيسية", color = Color(0xFFAAB9E8), fontSize = 12.sp)
                        Spacer(Modifier.height(8.dp))
                        Text("اللغة الحالية: العربية", color = Color(0xFFAAB9E8), fontSize = 12.sp)
                    }
                }
            }
            item {
                SettingRow("◉", "المظهر", "الثيم، الألوان، والوضع الليلي", violet) {
                    expanded = if (expanded == "المظهر") "" else "المظهر"
                }
            }
            if (expanded == "المظهر") item {
                Surface(Modifier.fillMaxWidth(), color = Color(0xFF0C1535), shape = RoundedCornerShape(16.dp), border = androidx.compose.foundation.BorderStroke(1.dp, line)) {
                    Column(Modifier.padding(13.dp)) {
                        Text("اختر مظهر التطبيق", color = Color.White, fontSize = 14.sp)
                        listOf("system" to "حسب النظام", "light" to "فاتح", "dark" to "داكن").forEach { option ->
                            Row(Modifier.fillMaxWidth().clickable { onThemeModeChange(option.first) }.padding(vertical = 5.dp), verticalAlignment = Alignment.CenterVertically) {
                                RadioButton(selected = themeMode == option.first, onClick = { onThemeModeChange(option.first) })
                                Text(option.second, color = Color(0xFFE6EAFF), fontSize = 13.sp)
                            }
                        }
                    }
                }
            }
            item {
                SettingRow("⬡", "الخصوصية والأمان", "حماية التتبع، الإعلانات، ومستوى الحماية", Color(0xFF31DDB0)) {
                    expanded = if (expanded == "الأمان") "" else "الأمان"
                }
            }
            if (expanded == "الأمان") item {
                Surface(Modifier.fillMaxWidth(), color = Color(0xFF0C1535), shape = RoundedCornerShape(16.dp), border = androidx.compose.foundation.BorderStroke(1.dp, line)) {
                    Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(9.dp)) {
                        Text("مستوى الحماية يُدار من قائمة المتصفح حالياً.", color = Color(0xFFE1E8FF), fontSize = 12.sp)
                        Text("التصفح الخاص لا يحفظ سجل الزيارات.", color = Color(0xFFAAB9E8), fontSize = 12.sp)
                    }
                }
            }
            item { SettingRow("⌕", "المتصفح", "محرك البحث، التنزيلات، وسلوك الصفحات", cyan) { onInfo("إعدادات المتصفح المتقدمة ستتوفر في تحديث لاحق") } }
            item { SettingRow("✣", "الإضافات", "إدارة إضافات April Web View", violet) { onInfo("مدير الإضافات قيد التطوير") } }
            item { SettingRow("‹/›", "أدوات المطوّر", "أدوات الفحص وشريط المطور", Color(0xFFB58BFF)) { onInfo("أدوات المطور قيد التطوير") } }
            item { SettingRow("◎", "اللغة والمنطقة", "اللغة، التاريخ، والوقت", Color(0xFF4FC8FF)) { onInfo("الواجهة الحالية باللغة العربية") } }
            item { SettingRow("ⓘ", "حول التطبيق", "الإصدار 0.18.11 ومعلومات April Web View", violet) { expanded = if (expanded == "حول") "" else "حول" } }
            if (expanded == "حول") item {
                Surface(Modifier.fillMaxWidth(), color = Color(0xFF0C1535), shape = RoundedCornerShape(16.dp), border = androidx.compose.foundation.BorderStroke(1.dp, line)) {
                    Column(Modifier.padding(14.dp)) {
                        Text("April Web View", color = Color.White, fontSize = 16.sp)
                        Text("الإصدار 0.18.11", color = cyan, fontSize = 12.sp)
                        Text("Fast • Private • Ad-Free", color = Color(0xFFAAB9E8), fontSize = 11.sp)
                    }
                }
            }
            item { SettingRow("⌑", "البيانات والتخزين", "مسح بيانات التصفح والسجل", Color(0xFFFFA66B), onClear) }
            item {
                Text("APRIL WEB VIEW  •  BROWSE SMARTER", modifier = Modifier.fillMaxWidth().padding(top = 12.dp), color = Color(0xFF7588C4), fontSize = 10.sp, letterSpacing = 1.4.sp)
            }
        }
    }
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val home = assets.open("index.html").bufferedReader().use { it.readText() }
        Native.command("init", filesDir.absolutePath)
        val prefs = getSharedPreferences("awv_preferences", Context.MODE_PRIVATE)
        setContent {
            var themeMode by remember { mutableStateOf(prefs.getString("theme_mode", "system") ?: "system") }
            val dark = when (themeMode) { "dark" -> true; "light" -> false; else -> isSystemInDarkTheme() }
            val scheme = if (dark) darkColorScheme(
                primary = Color(0xFF9B8CFF), secondary = Color(0xFF39BDF8),
                tertiary = Color(0xFF35D6B0), background = Color(0xFF080D22),
                surface = Color(0xFF101936)
            ) else lightColorScheme(
                primary = Color(0xFF4058D6), secondary = Color(0xFF168FD0),
                tertiary = Color(0xFF009F83), background = Color(0xFFF3F5FF),
                surface = Color(0xFFFFFFFF)
            )
            MaterialTheme(colorScheme = scheme) {
                Browser(home, themeMode) { mode ->
                    themeMode = mode
                    prefs.edit().putString("theme_mode", mode).apply()
                }
            }
        }
    }
}
