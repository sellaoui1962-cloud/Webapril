package org.aprilwebview.demo

import android.app.Activity
import android.content.ActivityNotFoundException
import android.graphics.Bitmap
import android.speech.RecognizerIntent
import androidx.webkit.ProfileStore
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import com.google.zxing.BarcodeFormat
import com.google.zxing.WriterException
import com.google.zxing.qrcode.QRCodeWriter
import org.json.JSONArray
import org.json.JSONObject
import org.json.JSONTokener
import android.app.AlertDialog
import android.app.DownloadManager
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Bundle
import android.os.Environment
import android.text.TextUtils
import android.view.View
import android.view.ViewGroup
import android.view.Window
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.webkit.*
import android.widget.*
import java.io.ByteArrayInputStream

private const val START = "https://awv.home/"
private const val LIVE_TABS = 3
private val ENGINES = listOf(
    "Google" to "https://www.google.com/search?q=",
    "DuckDuckGo" to "https://duckduckgo.com/?q=",
    "Bing" to "https://www.bing.com/search?q=",
)
private class Tab(var url: String, var group: String = "", val secret: Boolean = false) {
    var title = ""
    val console = ArrayDeque<String>()
    val requests = ArrayDeque<String>()
    var web: WebView? = null
    var state: Bundle? = null
}

/** Daily browser on Android System WebView. The AWV engine stays in MainActivity. */
class WebActivity : Activity() {
    private val tabs = mutableListOf<Tab>()
    private val recent = mutableListOf<Tab>()
    private var current = 0
    private val closed = mutableListOf<Tab>()
    @Volatile private var developer = false
    private var desktop = false
    private var noHistory = false
    private var immersive = false

    private lateinit var root: FrameLayout
    private lateinit var page: LinearLayout
    private lateinit var holder: FrameLayout
    private lateinit var top: LinearLayout
    private lateinit var bottom: LinearLayout
    private lateinit var address: EditText
    private lateinit var progress: ProgressBar
    private lateinit var tabButton: Button
    private var video: View? = null
    private var videoDone: WebChromeClient.CustomViewCallback? = null

    private val prefs by lazy { getSharedPreferences("awv", Context.MODE_PRIVATE) }
    private val dark get() =
        resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES

    private fun hex(light: String, night: String) = if (dark) night else light
    private fun color(light: String, night: String) = Color.parseColor(hex(light, night))
    private fun dp(value: Int) = (value * resources.displayMetrics.density).toInt()

    override fun onCreate(savedInstanceState: Bundle?) {
        setTheme(android.R.style.Theme_DeviceDefault_DayNight)
        requestWindowFeature(Window.FEATURE_NO_TITLE)
        super.onCreate(savedInstanceState)
        developer = prefs.getBoolean("developer", false)
        Native.command("init", filesDir.absolutePath)
        // A private profile left over from a killed process is removed.
        dropPrivateProfile()
        buildUi()
        val saved = prefs.getString("tabs", "").orEmpty().lines().filter { it.isNotBlank() }
        saved.forEach { tabs.add(Tab(it.substringBefore('\t'), it.substringAfter('\t', ""))) }
        if (tabs.isEmpty()) tabs.add(Tab(START))
        show(prefs.getInt("current", 0).coerceIn(0, tabs.size - 1))
        intent?.dataString?.let { open(it) }
    }

    private fun buildUi() {
        val background = color("#F7F8FC", "#090B16")
        val text = color("#151827", "#F3F5FF")

        address = EditText(this).apply {
            hint = "ابحث أو اكتب عنوانًا"
            setSingleLine()
            setSelectAllOnFocus(true)
            setTextColor(text)
            setHintTextColor(Color.GRAY)
            textSize = 15f
            imeOptions = EditorInfo.IME_ACTION_GO
            this.background = GradientDrawable().apply {
                setColor(color("#EDF0FA", "#1D2335"))
                cornerRadius = dp(24).toFloat()
            }
            setPadding(dp(18), dp(10), dp(18), dp(10))
            setOnEditorActionListener { _, _, _ ->
                open(this.text.toString())
                true
            }
        }
        progress = ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal)
        val mic = Button(this, null, android.R.attr.borderlessButtonStyle).apply {
            this.text = "🎤"
            setOnClickListener { voice() }
        }
        top = LinearLayout(this).apply {
            setPadding(dp(8), dp(6), dp(8), dp(4))
            addView(address, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(mic, LinearLayout.LayoutParams(dp(52), ViewGroup.LayoutParams.WRAP_CONTENT))
        }
        bottom = LinearLayout(this)
        fun button(label: String, action: (View) -> Unit): Button {
            val b = Button(this, null, android.R.attr.borderlessButtonStyle)
            b.text = label
            b.textSize = 20f
            b.setTextColor(color("#2878FF", "#398BFF"))
            b.setOnClickListener { action(it) }
            bottom.addView(b, LinearLayout.LayoutParams(0, dp(52), 1f))
            return b
        }
        button("❮") { web()?.let { if (it.canGoBack()) it.goBack() } }
        button("❯") { web()?.let { if (it.canGoForward()) it.goForward() } }
        button("⌂") { open(START) }
        tabButton = button("❐") { showTabs() }
        button("⋮") { showMenu(it) }

        holder = FrameLayout(this)
        page = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(background)
            addView(top)
            addView(progress, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(3)))
            addView(holder, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
            addView(bottom)
        }
        root = FrameLayout(this)
        root.addView(page)
        setContentView(root)
    }

    private fun web(): WebView? = tabs.getOrNull(current)?.web

    private fun createWeb(tab: Tab): WebView {
        val web = WebView(this)
        // Must happen before the WebView loads anything.
        if (tab.secret) WebViewCompat.setProfile(web, "private")
        // Keep the platform renderer on its normal accelerated path. Avoid
        // experimental flags that can increase memory or break site rendering.
        web.setLayerType(View.LAYER_TYPE_HARDWARE, null)
        web.settings.apply {
            javaScriptEnabled = true // Required by modern sites; keep file access disabled.
            domStorageEnabled = true
            allowFileAccess = false
            allowContentAccess = false
            builtInZoomControls = true
            displayZoomControls = false
            loadsImagesAutomatically = true
            blockNetworkImage = false
            cacheMode = WebSettings.LOAD_DEFAULT
            mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
            javaScriptCanOpenWindowsAutomatically = false
            setSupportMultipleWindows(false)
            // Keep media and popup behavior conservative; the platform renderer
            // manages its own connection pool and resource cache.
            mediaPlaybackRequiresUserGesture = true
            if (android.os.Build.VERSION.SDK_INT >= 26) offscreenPreRaster = false
            if (WebViewFeature.isFeatureSupported(WebViewFeature.SAFE_BROWSING_ENABLE)) {
                WebViewCompat.setSafeBrowsingEnabled(web, true)
            }
        }
        // Bound renderer priority: Android may reclaim a background renderer
        // under memory pressure instead of allowing it to destabilize the app.
        if (android.os.Build.VERSION.SDK_INT >= 26) {
            web.setRendererPriorityPolicy(WebView.RENDERER_PRIORITY_BOUND, true)
        }
        applyMode(web)
        CookieManager.getInstance().setAcceptThirdPartyCookies(web, false)

        web.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean =
                request.url.scheme != "https" && request.url.scheme != "http"

            override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? {
                val url = request.url.toString()
                if (developer) log(tab.requests, "${request.method} $url")
                if (request.isForMainFrame) return null
                val path = request.url.path.orEmpty()
                val kind = when {
                    path.endsWith(".js") -> "script"
                    path.endsWith(".css") -> "stylesheet"
                    else -> "other"
                }
                if (Native.command("blocks", "$url\n${tab.url}\n$kind") != "1") return null
                return WebResourceResponse("text/plain", "utf-8", ByteArrayInputStream(ByteArray(0)))
            }

            override fun doUpdateVisitedHistory(view: WebView, url: String, isReload: Boolean) {
                tab.url = url
                if (tab === tabs.getOrNull(current) && !address.hasFocus()) {
                    address.setText(if (url == START) "" else url)
                }
            }

            override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
                if (request.isForMainFrame && view === web()) {
                    toast("تعذّر تحميل الصفحة: ${error.description}")
                }
            }

            override fun onReceivedHttpError(view: WebView, request: WebResourceRequest, response: WebResourceResponse) {
                if (request.isForMainFrame && view === web() && response.statusCode >= 500) {
                    toast("خطأ من الخادم: HTTP ${response.statusCode}")
                }
            }

            override fun onPageFinished(view: WebView, url: String) {
                tab.title = view.title.orEmpty()
                if (!noHistory && !tab.secret && !isReserved(url)) remember("history", url, tab.title)
                runScripts(view, url)
            }
        }
        web.webChromeClient = object : WebChromeClient() {
            override fun onProgressChanged(view: WebView, value: Int) {
                if (view !== web()) return
                progress.progress = value
                progress.visibility = if (value < 100) View.VISIBLE else View.INVISIBLE
            }

            override fun onConsoleMessage(message: ConsoleMessage): Boolean {
                if (developer) log(tab.console, "${message.messageLevel()}: ${message.message()}")
                return true
            }

            override fun onShowCustomView(view: View, callback: CustomViewCallback) {
                video = view
                videoDone = callback
                page.visibility = View.GONE
                root.addView(view)
                systemBars(false)
            }

            override fun onHideCustomView() = leaveVideo()
        }
        web.setDownloadListener { url, _, disposition, type, _ -> confirmDownload(url, disposition, type) }
        return web
    }

    private fun applyMode(web: WebView) {
        val mobile = WebSettings.getDefaultUserAgent(this)
        web.settings.userAgentString = if (desktop) {
            mobile.replace(Regex("\\(Linux;[^)]*\\)"), "(X11; Linux x86_64)").replace("Mobile ", "")
        } else {
            mobile
        }
        web.settings.useWideViewPort = true
        web.settings.loadWithOverviewMode = desktop
    }

    /** Shows a tab, keeping only a few WebViews alive to save memory. */
    private fun show(index: Int) {
        current = index
        val tab = tabs[index]
        val existing = tab.web
        val web = existing ?: createWeb(tab)
        if (existing == null) {
            tab.web = web
            if (tab.url == START) loadHome(web) else if (tab.state?.let { web.restoreState(it) } == null) web.loadUrl(tab.url)
        }
        holder.removeAllViews()
        holder.addView(web)
        recent.remove(tab)
        recent.add(0, tab)
        while (recent.size > LIVE_TABS) suspend(recent.removeAt(recent.size - 1))
        address.setText(if (tab.url == START) "" else tab.url)
        progress.visibility = View.INVISIBLE
        tabButton.text = "❐ ${tabs.size}"
    }

    private fun suspend(tab: Tab) {
        val web = tab.web ?: return
        tab.state = Bundle().also { web.saveState(it) }
        web.destroy()
        tab.web = null
    }

    private fun open(input: String) {
        val text = input.trim()
        if (text.isEmpty()) return
        address.clearFocus()
        getSystemService(InputMethodManager::class.java).hideSoftInputFromWindow(address.windowToken, 0)
        val web = web() ?: return
        if (text == START) {
            tabs[current].url = START
            address.setText("")
            loadHome(web)
            return
        }
        val url = when {
            text.startsWith("https://") || text.startsWith("http://") -> text
            text.contains('.') && !text.contains(' ') -> "https://$text"
            else -> ENGINES[prefs.getInt("engine", 0)].second + Uri.encode(text)
        }
        address.setText(url)
        web.loadUrl(url)
    }

    private fun isReserved(url: String) = url.startsWith(START) || url.startsWith("data:") || url == "about:blank"

    private fun entries(key: String): List<Pair<String, String>> =
        prefs.getString(key, "").orEmpty().lines().filter { it.isNotBlank() }
            .map { it.substringBefore('\t') to it.substringAfter('\t', "") }

    private fun save(key: String, list: List<Pair<String, String>>) =
        prefs.edit().putString(key, list.joinToString("\n") { "${it.first}\t${it.second}" }).apply()

    private fun remember(key: String, url: String, title: String) {
        val clean = title.replace('\n', ' ').replace('\t', ' ')
        save(key, (listOf(url to clean) + entries(key).filter { it.first != url }).take(500))
    }

    private fun loadHome(web: WebView) {
        fun links(list: List<Pair<String, String>>) = list.joinToString("") {
            "<a class=c href=\"${TextUtils.htmlEncode(it.first)}\">${TextUtils.htmlEncode(it.second.ifEmpty { it.first })}</a>"
        }
        val shortcuts = listOf(
            "https://m.youtube.com/" to "YouTube", "https://www.google.com/" to "Google",
            "https://ar.wikipedia.org/" to "ويكيبيديا", "https://github.com/" to "GitHub",
        )
        val html = """<!doctype html><html dir=rtl><meta name=viewport content="width=device-width,initial-scale=1">
            <style>body{font-family:sans-serif;margin:0;padding:24px;background:${hex("#F7F8FC", "#090B16")};color:${hex("#151827", "#F3F5FF")}}
            h1{text-align:center;background:linear-gradient(90deg,#2878FF,#8057F5);-webkit-background-clip:text;color:transparent}
            input{width:100%;box-sizing:border-box;padding:14px 20px;border:0;border-radius:28px;background:${hex("#FFFFFF", "#151927")};color:inherit;font-size:16px}
            .c{display:block;padding:14px;margin:8px 0;border-radius:16px;background:${hex("#FFFFFF", "#151927")};color:inherit;text-decoration:none;overflow:hidden;white-space:nowrap;text-overflow:ellipsis}</style>
            <h1>April</h1><form action="https://www.google.com/search"><input name=q placeholder="ابحث في Google"></form>
            <h3>اختصارات</h3>${links(shortcuts)}<h3>المفضلة</h3>${links(entries("bookmarks").take(8))}
            <h3>زرتها مؤخرًا</h3>${links(entries("history").take(6))}</html>"""
        web.loadDataWithBaseURL(START, html, "text/html", "utf-8", START)
    }

    private fun newTab() {
        if (tabs.size >= 30) return
        tabs.add(Tab(START))
        show(tabs.size - 1)
    }

    private fun closeTab(index: Int) {
        val tab = tabs.removeAt(index)
        recent.remove(tab)
        holder.removeAllViews()
        tab.web?.destroy()
        tab.web = null
        tab.state = null
        if (!tab.secret) closed.add(tab) else if (tabs.none { it.secret }) dropPrivateProfile()
        if (tabs.isEmpty()) tabs.add(Tab(START))
        show((if (index < current) current - 1 else current).coerceIn(0, tabs.size - 1))
    }

    private fun showTabs() {
        // Grouped tabs are listed together.
        val order = tabs.indices.sortedBy { tabs[it].group }
        val names = order.map { i ->
            val t = tabs[i]
            val mark = (if (i == current) "● " else "") + (if (t.secret) "🕶 " else "") +
                (if (t.group.isNotEmpty()) "[${t.group}] " else "")
            mark + t.title.ifEmpty { if (t.url == START) "الرئيسية" else t.url }
        }
        AlertDialog.Builder(this)
            .setTitle("التبويبات")
            .setItems(names.toTypedArray()) { _, i -> show(order[i]) }
            .setPositiveButton("تبويب جديد") { _, _ -> newTab() }
            .setNeutralButton("خيارات") { _, _ -> tabOptions() }
            .setNegativeButton("إغلاق الحالي") { _, _ -> closeTab(current) }
            .show()
    }

    private fun choose(title: String, actions: List<Pair<String, () -> Unit>>) {
        AlertDialog.Builder(this)
            .setTitle(title)
            .setItems(actions.map { it.first }.toTypedArray()) { _, i -> actions[i].second() }
            .show()
    }

    private fun prompt(title: String, initial: String, done: (String) -> Unit) {
        val field = EditText(this)
        field.setText(initial)
        AlertDialog.Builder(this)
            .setTitle(title)
            .setView(field)
            .setPositiveButton(android.R.string.ok) { _, _ -> done(field.text.toString()) }
            .setNegativeButton(android.R.string.cancel, null)
            .show()
    }

    private fun tabOptions() = choose("خيارات التبويب", listOf(
        "تبويب خاص جديد" to { newPrivateTab() },
        "تكرار" to {
            val tab = tabs[current]
            if (!tab.secret) {
                tabs.add(Tab(tab.url, tab.group))
                show(tabs.size - 1)
            }
        },
        "تعيين مجموعة" to { prompt("اسم المجموعة", tabs[current].group) { tabs[current].group = it.replace('\t', ' ').trim() } },
        "إغلاق التبويبات الأخرى" to {
            val keep = tabs[current]
            tabs.filter { it !== keep }.forEach { closeTab(tabs.indexOf(it)) }
        },
        "استعادة آخر تبويب مغلق" to {
            val tab = closed.removeLastOrNull()
            if (tab == null) toast("لا يوجد") else {
                tabs.add(tab)
                show(tabs.size - 1)
            }
        },
    ))

    private fun newPrivateTab() {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)) {
            toast("WebView على جهازك لا يدعم العزل الخاص. حدّث Android System WebView")
            return
        }
        tabs.add(Tab(START, secret = true))
        show(tabs.size - 1)
    }

    private fun dropPrivateProfile() {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE)) return
        try {
            ProfileStore.getInstance().deleteProfile("private")
        } catch (e: IllegalStateException) {
            // Still in use; it is deleted at the next start.
        }
    }

    private fun voice() {
        val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH)
            .putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
        try {
            startActivityForResult(intent, 1)
        } catch (e: ActivityNotFoundException) {
            toast("لا يوجد تطبيق للتعرف على الصوت")
        }
    }

    @Deprecated("Deprecated in Java")
    @Suppress("DEPRECATION")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != 1 || resultCode != RESULT_OK) return
        data?.getStringArrayListExtra(RecognizerIntent.EXTRA_RESULTS)?.firstOrNull()?.let { open(it) }
    }

    private fun showQr(url: String) {
        val size = 600
        val matrix = try {
            QRCodeWriter().encode(url, BarcodeFormat.QR_CODE, size, size)
        } catch (e: WriterException) {
            toast("الرابط طويل جدًا")
            return
        }
        val bitmap = Bitmap.createBitmap(size, size, Bitmap.Config.RGB_565)
        for (x in 0 until size) for (y in 0 until size) {
            bitmap.setPixel(x, y, if (matrix[x, y]) Color.BLACK else Color.WHITE)
        }
        val image = ImageView(this)
        image.setImageBitmap(bitmap)
        image.adjustViewBounds = true
        AlertDialog.Builder(this).setView(image).setPositiveButton(android.R.string.ok, null).show()
    }

    // Extensions: user scripts run in the page, on addresses containing "match".
    private fun scripts(): JSONArray = JSONArray(prefs.getString("scripts", "[]"))

    private fun saveScripts(list: JSONArray) = prefs.edit().putString("scripts", list.toString()).apply()

    private fun runScripts(web: WebView, url: String) {
        if (isReserved(url)) return
        val list = scripts()
        for (i in 0 until list.length()) {
            val script = list.getJSONObject(i)
            if (script.getBoolean("on") && url.contains(script.getString("match"))) {
                web.evaluateJavascript("(function(){${script.getString("code")}\n})()", null)
            }
        }
    }

    private fun showExtensions() {
        val list = scripts()
        val names = (0 until list.length()).map {
            val x = list.getJSONObject(it)
            (if (x.getBoolean("on")) "✓ " else "✗ ") + x.getString("name")
        }
        AlertDialog.Builder(this)
            .setTitle("الإضافات (سكربتات)")
            .setItems(names.toTypedArray()) { _, i ->
                val x = list.getJSONObject(i)
                choose(x.getString("name"), listOf(
                    "تشغيل/إيقاف" to { saveScripts(list.also { x.put("on", !x.getBoolean("on")) }) },
                    "تعديل الكود" to { prompt("الكود", x.getString("code")) { x.put("code", it); saveScripts(list) } },
                    "حذف" to { list.remove(i); saveScripts(list) },
                ))
            }
            .setPositiveButton("إضافة") { _, _ -> addExtension() }
            .show()
    }

    private fun addExtension() = prompt("اسم الإضافة", "") { name ->
        prompt("تعمل على العناوين التي تحتوي", "https://") { match ->
            prompt("كود JavaScript", "") { code ->
                AlertDialog.Builder(this)
                    .setTitle("تأكيد التثبيت")
                    .setMessage("سيقرأ هذا الكود ويغيّر كل ما في الصفحات المطابقة، بما فيها ما تكتبه. ثبّت فقط ما تفهمه.")
                    .setPositiveButton("تثبيت") { _, _ ->
                        val script = JSONObject().put("name", name).put("match", match).put("code", code).put("on", true)
                        if (match.isNotBlank()) saveScripts(scripts().put(script))
                    }
                    .setNegativeButton(android.R.string.cancel, null)
                    .show()
            }
        }
    }

    // Developer tools. Requests and console lines are recorded only in developer mode.
    private fun log(list: ArrayDeque<String>, line: String) = synchronized(list) {
        list.addLast(line.take(500))
        if (list.size > 200) list.removeFirst()
    }

    private fun showText(title: String, body: String) {
        val view = TextView(this)
        view.text = body.ifEmpty { "لا شيء" }
        view.textDirection = View.TEXT_DIRECTION_LTR
        view.setTextIsSelectable(true)
        view.setPadding(dp(16), dp(8), dp(16), dp(8))
        val scroll = ScrollView(this)
        scroll.addView(view)
        AlertDialog.Builder(this).setTitle(title).setView(scroll).setPositiveButton(android.R.string.ok, null).show()
    }

    /** Runs JavaScript in the page and shows the result as text. */
    private fun evaluate(title: String, code: String) {
        web()?.evaluateJavascript(code) { json ->
            val value = JSONTokener(json ?: "null").nextValue()
            showText(title, value.toString().take(50000))
        }
    }

    private fun developerTools() {
        val tab = tabs[current]
        choose("أدوات المطوّر", listOf(
            "Console" to { showText("Console", synchronized(tab.console) { tab.console.joinToString("\n") }) },
            "تنفيذ JavaScript" to { prompt("JavaScript", "") { evaluate("النتيجة", it) } },
            "طلبات الشبكة" to { showText("الشبكة", synchronized(tab.requests) { tab.requests.joinToString("\n\n") }) },
            "شجرة DOM" to {
                evaluate("DOM", "(function w(n,d){if(d>6)return '';var s='  '.repeat(d)+n.tagName.toLowerCase()+(n.id?'#'+n.id:'')+'\\n';for(var c of n.children)s+=w(c,d+1);return s})(document.documentElement,0)")
            },
            "مصدر الصفحة" to { evaluate("المصدر", "document.documentElement.outerHTML") },
            "معلومات الصفحة" to {
                evaluate("معلومات", "[location.href,document.title,document.characterSet,innerWidth+'x'+innerHeight,'load ms: '+Math.round(performance.timing.loadEventEnd-performance.timing.navigationStart),navigator.userAgent].join('\\n')")
            },
        ))
    }

    private fun showList(title: String, key: String) {
        val list = entries(key)
        AlertDialog.Builder(this)
            .setTitle(title)
            .setItems(list.map { it.second.ifEmpty { it.first } }.toTypedArray()) { _, i ->
                AlertDialog.Builder(this)
                    .setMessage(list[i].first)
                    .setPositiveButton("فتح") { _, _ -> open(list[i].first) }
                    .setNegativeButton("حذف") { _, _ -> save(key, list.filterIndexed { n, _ -> n != i }) }
                    .show()
            }
            .setNegativeButton("مسح الكل") { _, _ -> save(key, emptyList()) }
            .show()
    }

    private fun findInPage() {
        val field = EditText(this).apply {
            hint = "ابحث داخل الصفحة"
            setSingleLine()
        }
        AlertDialog.Builder(this)
            .setTitle("بحث في الصفحة")
            .setView(field)
            .setPositiveButton("التالي") { _, _ ->
                web()?.findAllAsync(field.text.toString())
                web()?.setFindListener { active, total, _ ->
                    if (total > 0) toast("النتيجة $active من $total") else toast("لا توجد نتائج")
                }
            }
            .setNeutralButton("السابق") { _, _ -> web()?.findNext(false) }
            .setNegativeButton("إغلاق") { _, _ -> web()?.clearMatches() }
            .show()
    }

    private fun toggleReaderMode() {
        val script = """(function(){
          const old=document.getElementById('__awv_reader');
          if(old){old.remove();document.documentElement.style.overflow='';return 'تم إيقاف وضع القراءة';}
          const article=document.querySelector('article')||document.querySelector('main')||document.body;
          const clone=article.cloneNode(true);
          clone.querySelectorAll('script,style,nav,header,footer,button,form,iframe,video,svg').forEach(e=>e.remove());
          const box=document.createElement('div');box.id='__awv_reader';
          Object.assign(box.style,{position:'fixed',inset:'0',zIndex:'2147483647',overflow:'auto',background:'#faf8f2',color:'#202124',padding:'min(7vw,32px)',font:'19px/1.8 sans-serif'});
          const title=document.createElement('h2');title.textContent=document.title;box.append(title,clone);document.body.append(box);return 'تم تفعيل وضع القراءة';
        })()"""
        web()?.evaluateJavascript(script) { result ->
            toast(if (result?.contains("إيقاف") == true) "وضع القراءة" else "وضع القراءة")
        }
    }

    private fun saveOfflineCopy() {
        val currentWeb = web() ?: return
        val safeName = (tabs[current].title.ifBlank { "april-page" })
            .replace(Regex("[^A-Za-z0-9._-]"), "_").take(48).ifBlank { "april-page" }
        val directory = getExternalFilesDir(Environment.DIRECTORY_DOCUMENTS) ?: filesDir
        val target = java.io.File(directory, "$safeName-${System.currentTimeMillis()}.mhtml")
        currentWeb.saveWebArchive(target.absolutePath, false) { path ->
            runOnUiThread {
                if (path != null) toast("حُفظت نسخة الصفحة داخل ملفات April")
                else toast("تعذّر حفظ الصفحة")
            }
        }
    }

    private fun level() = Native.command("level", "")?.toIntOrNull() ?: 1

    private fun toast(message: String) = Toast.makeText(this, message, Toast.LENGTH_SHORT).show()

    private fun showMenu(anchor: View) {
        val actions = listOf<Pair<String, () -> Unit>>(
            "تحديث" to { if (tabs[current].url == START) open(START) else web()?.reload() ?: Unit },
            "إيقاف التحميل" to { web()?.stopLoading() ?: Unit },
            "بحث داخل الصفحة" to { findInPage() },
            "وضع القراءة" to { toggleReaderMode() },
            "حفظ الصفحة دون اتصال" to { saveOfflineCopy() },
            "إضافة للمفضلة" to {
                val tab = tabs[current]
                if (!isReserved(tab.url)) {
                    remember("bookmarks", tab.url, tab.title)
                    toast("أُضيفت")
                }
            },
            "المفضلة" to { showList("المفضلة", "bookmarks") },
            "السجل" to { showList("السجل", "history") },
            "التنزيلات" to { startActivity(Intent(DownloadManager.ACTION_VIEW_DOWNLOADS)) },
            "مشاركة الرابط" to {
                val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, tabs[current].url)
                startActivity(Intent.createChooser(send, null))
            },
            "نسخ الرابط" to {
                getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText("url", tabs[current].url))
            },
            (if (desktop) "وضع الهاتف" else "وضع سطح المكتب") to {
                desktop = !desktop
                tabs.forEach { t -> t.web?.let { applyMode(it) } }
                web()?.reload()
                Unit
            },
            "ملء الشاشة" to {
                immersive = true
                top.visibility = View.GONE
                bottom.visibility = View.GONE
                systemBars(false)
                toast("زر الرجوع للخروج")
            },
            "الحماية: " + listOf("متوقفة", "عادية", "صارمة")[level()] to {
                Native.command("level", ((level() + 1) % 3).toString())
                web()?.reload()
                Unit
            },
            "استثناء هذا الموقع (محظور: ${Native.command("blocked", "")})" to {
                Native.command("allow", tabs[current].url)
                web()?.reload()
                Unit
            },
            "تحديث قوائم الحظر" to {
                toast("جارٍ التحديث…")
                Thread {
                    val message = Native.command("update", "").orEmpty()
                    runOnUiThread { toast(message) }
                }.start()
            },
            "رمز QR" to { showQr(tabs[current].url) },
            "الإضافات" to { showExtensions() },
            "أدوات المطوّر" to {
                if (developer) developerTools() else toast("فعّل وضع المطوّر أولًا")
            },
            (if (developer) "إيقاف وضع المطوّر" else "تفعيل وضع المطوّر") to {
                developer = !developer
                prefs.edit().putBoolean("developer", developer).apply()
            },
            (if (noHistory) "تشغيل السجل" else "إيقاف حفظ السجل") to { noHistory = !noHistory },
            "محرك البحث: " + ENGINES[prefs.getInt("engine", 0)].first to {
                prefs.edit().putInt("engine", (prefs.getInt("engine", 0) + 1) % ENGINES.size).apply()
            },
            "مسح بيانات التصفح" to {
                save("history", emptyList())
                CookieManager.getInstance().removeAllCookies(null)
                WebStorage.getInstance().deleteAllData()
                web()?.clearCache(true)
                toast("تم المسح")
            },
            "محرّك AWV" to { startActivity(Intent(this, MainActivity::class.java)) },
        )
        val menu = PopupMenu(this, anchor)
        actions.forEachIndexed { i, action -> menu.menu.add(0, i, i, action.first) }
        menu.setOnMenuItemClickListener {
            actions[it.itemId].second()
            true
        }
        menu.show()
    }

    private fun confirmDownload(url: String, disposition: String?, type: String?) {
        val uri = Uri.parse(url)
        if (uri.scheme != "https" && uri.scheme != "http") return
        val name = URLUtil.guessFileName(url, disposition, type)
        AlertDialog.Builder(this)
            .setTitle("تنزيل الملف؟")
            .setMessage("$name\n${uri.host}")
            .setPositiveButton(android.R.string.ok) { _, _ ->
                val request = DownloadManager.Request(uri)
                    .setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED)
                    .setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, name)
                getSystemService(DownloadManager::class.java).enqueue(request)
            }
            .setNegativeButton(android.R.string.cancel, null)
            .show()
    }

    @Suppress("DEPRECATION")
    private fun systemBars(visible: Boolean) {
        window.decorView.systemUiVisibility = if (visible) View.SYSTEM_UI_FLAG_VISIBLE else
            View.SYSTEM_UI_FLAG_FULLSCREEN or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
    }

    private fun leaveVideo() {
        val view = video ?: return
        video = null
        root.removeView(view)
        page.visibility = View.VISIBLE
        systemBars(!immersive)
        videoDone?.onCustomViewHidden()
    }

    @Deprecated("Deprecated in Java")
    @Suppress("DEPRECATION")
    override fun onBackPressed() {
        val web = web()
        when {
            video != null -> leaveVideo()
            immersive -> {
                immersive = false
                top.visibility = View.VISIBLE
                bottom.visibility = View.VISIBLE
                systemBars(true)
            }
            web != null && web.canGoBack() -> web.goBack()
            else -> super.onBackPressed()
        }
    }

    override fun onPause() {
        if (!noHistory) {
            val kept = tabs.filter { !it.secret }
            val index = kept.indexOf(tabs.getOrNull(current)).coerceAtLeast(0)
            prefs.edit().putString("tabs", kept.joinToString("\n") { "${it.url}\t${it.group}" })
                .putInt("current", index).apply()
        }
        web()?.onPause()
        super.onPause()
    }

    override fun onResume() {
        super.onResume()
        web()?.onResume()
    }

    override fun onDestroy() {
        holder.removeAllViews()
        tabs.forEach { it.web?.destroy() }
        super.onDestroy()
    }
}
