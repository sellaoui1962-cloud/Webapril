package org.aprilwebview.demo

import android.app.Activity
import android.content.ActivityNotFoundException
import android.graphics.Bitmap
import android.speech.RecognizerIntent
import androidx.webkit.ProfileStore
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import androidx.webkit.WebSettingsCompat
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
import android.os.Handler
import android.os.Looper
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
    private var fullscreenLocked = false
    private var controlsVisible = true
    private val controlsHandler = Handler(Looper.getMainLooper())
    private val hideControlsTask = Runnable { hideBrowserControls() }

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
    private val dark get() = when (prefs.getInt("theme_mode", 0)) {
        1 -> false
        2 -> true
        else -> resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
    }

    private fun hex(light: String, night: String) = if (dark) night else light
    private fun color(light: String, night: String) = Color.parseColor(hex(light, night))
    private fun dp(value: Int) = (value * resources.displayMetrics.density).toInt()

    override fun onCreate(savedInstanceState: Bundle?) {
        val savedTheme = getSharedPreferences("awv", Context.MODE_PRIVATE).getInt("theme_mode", 0)
        setTheme(when (savedTheme) {
            1 -> android.R.style.Theme_DeviceDefault_Light_NoActionBar
            2 -> android.R.style.Theme_DeviceDefault_NoActionBar
            else -> android.R.style.Theme_DeviceDefault_DayNight
        })
        requestWindowFeature(Window.FEATURE_NO_TITLE)
        super.onCreate(savedInstanceState)
        developer = prefs.getBoolean("developer", false)
        noHistory = prefs.getBoolean("no_history", false)
        desktop = prefs.getBoolean("desktop_mode", false)
        fullscreenLocked = prefs.getBoolean("fullscreen_locked", false)
        immersive = fullscreenLocked
        Native.command("init", filesDir.absolutePath)
        // A private profile left over from a killed process is removed.
        dropPrivateProfile()
        buildUi()
        val saved = prefs.getString("tabs", "").orEmpty().lines().filter { it.isNotBlank() }
        saved.forEach { tabs.add(Tab(it.substringBefore('\t'), it.substringAfter('\t', ""))) }
        if (tabs.isEmpty()) tabs.add(Tab(START))
        show(prefs.getInt("current", 0).coerceIn(0, tabs.size - 1))
        intent?.dataString?.let { open(it) }
        if (fullscreenLocked) systemBars(false)
        scheduleControlsHide()
    }

    private fun buildUi() {
        val background = color("#F7F8FC", "#090B16")
        val text = color("#151827", "#F3F5FF")

        address = EditText(this).apply {
            hint = "ابحث أو اكتب عنواناً"
            setSingleLine()
            setSelectAllOnFocus(true)
            setTextColor(text)
            setHintTextColor(color("#7481A8", "#B8C1E5"))
            textSize = 15f
            imeOptions = EditorInfo.IME_ACTION_GO
            this.background = GradientDrawable(
                GradientDrawable.Orientation.LEFT_RIGHT,
                intArrayOf(color("#FFFFFF", "#CC101A40"), color("#E8EDFF", "#CC151C48"))
            ).apply {
                cornerRadius = dp(13).toFloat()
                setStroke(dp(1), color("#9CB7FF", "#4C8BFF"))
            }
            setPadding(dp(18), dp(10), dp(18), dp(10))
            onFocusChangeListener = View.OnFocusChangeListener { _, hasFocus ->
                if (hasFocus) showBrowserControls(false) else scheduleControlsHide()
            }
            setOnEditorActionListener { _, _, _ ->
                open(this.text.toString())
                true
            }
        }
        progress = ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal)

        val header = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutDirection = View.LAYOUT_DIRECTION_LTR
            gravity = android.view.Gravity.CENTER_VERTICAL
            setPadding(dp(5), dp(4), dp(5), dp(4))
            setBackground(GradientDrawable(GradientDrawable.Orientation.LEFT_RIGHT,
                intArrayOf(color("#E7EDFF", "#CC18265B"), color("#DCE5FF", "#CC101638"))).apply {
                cornerRadius = dp(13).toFloat()
                setStroke(dp(1), color("#B8C9FF", "#536DDB"))
            })
        }
        fun headerButton(label: String, description: String, accent: Boolean = false, action: (View) -> Unit): Button {
            val b = Button(this, null, android.R.attr.borderlessButtonStyle)
            b.text = label
            b.contentDescription = description
            b.textSize = if (label.contains("Tabs")) 13f else 19f
            b.isAllCaps = false
            b.minWidth = 0
            b.minimumWidth = 0
            b.setPadding(0, 0, 0, 0)
            b.setTextColor(if (accent) Color.parseColor("#35E4B5") else color("#3156B8", "#EAF0FF"))
            val buttonShape = GradientDrawable().apply {
                setColor(if (accent) color("#E5FFF8", "#123D4B") else color("#F9FAFF", "#202A62"))
                cornerRadius = dp(12).toFloat()
                setStroke(dp(1), if (accent) Color.parseColor("#27DDB1") else color("#C7D4FF", "#687EE8"))
            }
            b.background = android.graphics.drawable.RippleDrawable(
                android.content.res.ColorStateList.valueOf(Color.parseColor("#557C9DFF")), buttonShape, buttonShape
            )
            b.setOnClickListener { action(it) }
            header.addView(b, LinearLayout.LayoutParams(if (label.contains("Tabs")) dp(112) else dp(42), dp(40)).apply {
                leftMargin = dp(3); rightMargin = dp(3)
            })
            return b
        }
        headerButton("☰", "القائمة") { showMenu(it) }
        header.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        tabButton = headerButton("${tabs.size} Tabs", "التبويبات") { showTabs() }
        header.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        headerButton("⬡", "April Shield", true) {
            Native.command("level", ((level() + 1) % 3).toString())
            toast("مستوى April Shield: ${listOf("متوقف", "عادي", "صارم")[level()]}")
            web()?.reload()
        }
        headerButton("⋮", "المزيد") { showMenu(it) }

        val mic = ImageButton(this).apply {
            contentDescription = "البحث الصوتي"
            setImageResource(R.drawable.ic_april_mic)
            scaleType = ImageView.ScaleType.CENTER_INSIDE
            setPadding(dp(10), dp(10), dp(10), dp(10))
            background = android.graphics.drawable.RippleDrawable(
                android.content.res.ColorStateList.valueOf(Color.parseColor("#557C9DFF")),
                GradientDrawable().apply {
                    setColor(color("#E5E9FF", "#182653"))
                    cornerRadius = dp(12).toFloat()
                    setStroke(dp(1), color("#AABEFF", "#596FE0"))
                }, null
            )
            setOnClickListener { voice() }
        }
        val searchRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = android.view.Gravity.CENTER_VERTICAL
            setPadding(0, dp(8), 0, 0)
            addView(address, LinearLayout.LayoutParams(0, dp(46), 1f))
            addView(mic, LinearLayout.LayoutParams(dp(42), dp(42)).apply { leftMargin = dp(8); rightMargin = dp(3) })
        }
        top = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(7), dp(5), dp(7), dp(5))
            setBackgroundColor(color("#F1F3FF", "#080D24"))
            addView(header, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(48)))
            addView(searchRow, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(60)))
        }

        // The floating bottom dock must exist before buttons are added to it.
        bottom = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutDirection = View.LAYOUT_DIRECTION_LTR
            gravity = android.view.Gravity.CENTER_VERTICAL
            setPadding(dp(5), dp(4), dp(5), dp(4))
            elevation = dp(10).toFloat()
            setBackground(GradientDrawable(GradientDrawable.Orientation.LEFT_RIGHT,
                intArrayOf(color("#E7EDFF", "#111A40"), color("#DCE5FF", "#0C1230"))).apply {
                cornerRadius = dp(14).toFloat()
                setStroke(dp(1), color("#B8C9FF", "#536DDB"))
            })
        }

        fun button(label: String, action: (View) -> Unit): Button {
            val b = Button(this, null, android.R.attr.borderlessButtonStyle)
            b.text = label
            b.contentDescription = when (label) {
                "‹" -> "رجوع"
                "›" -> "تقدم"
                "⌂" -> "الرئيسية"
                "▢" -> "التبويبات"
                else -> "القائمة"
            }
            b.isAllCaps = false
            b.minWidth = 0
            b.minimumWidth = 0
            b.setPadding(0, 0, 0, 0)
            b.textSize = if (label == "⌂") 27f else 21f
            b.setTextColor(color("#245FE5", "#DCE8FF"))
            val dockShape = GradientDrawable(GradientDrawable.Orientation.TL_BR,
                if (label == "⌂") intArrayOf(color("#338EFF", "#2857D9"), color("#8254F4", "#6538CB"))
                else intArrayOf(color("#FFFFFF", "#1C2858"), color("#E7ECFF", "#111A40"))).apply {
                cornerRadius = dp(if (label == "⌂") 16 else 12).toFloat()
                setStroke(dp(1), if (label == "⌂") color("#A5C6FF", "#A06BFF") else color("#D3DCFF", "#5368B8"))
            }
            b.background = android.graphics.drawable.RippleDrawable(
                android.content.res.ColorStateList.valueOf(Color.parseColor("#557C9DFF")), dockShape, dockShape
            )
            b.setOnClickListener { action(it) }
            bottom.addView(b, LinearLayout.LayoutParams(0, dp(46), 1f))
            return b
        }
        button("‹") { web()?.let { if (it.canGoBack()) it.goBack() } }
        button("›") { web()?.let { if (it.canGoForward()) it.goForward() } }
        button("⌂") { open(START) }
        button("▢") { showTabs() }
        button("⋮") { showMenu(it) }

        holder = FrameLayout(this)
        page = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(background)
            addView(this@WebActivity.top)
            addView(this@WebActivity.progress, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(3)))
            addView(this@WebActivity.holder, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
            addView(this@WebActivity.bottom, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(54)).apply {
                leftMargin = dp(5); rightMargin = dp(5); topMargin = dp(3); bottomMargin = dp(4)
            })
        }
        root = FrameLayout(this)
        root.addView(page)
        setContentView(root)
        // The web page gets the full available area; browser chrome is transient.
        showBrowserControls(true)
    }

    private fun showBrowserControls(scheduleHide: Boolean = true) {
        controlsHandler.removeCallbacks(hideControlsTask)
        controlsVisible = true
        if (::top.isInitialized) top.visibility = View.VISIBLE
        if (::bottom.isInitialized) bottom.visibility = View.VISIBLE
        if (::progress.isInitialized && progress.progress >= 100) progress.visibility = View.GONE
        if (scheduleHide) scheduleControlsHide()
    }

    private fun hideBrowserControls() {
        if (address.hasFocus() || video != null) return
        controlsVisible = false
        top.visibility = View.GONE
        bottom.visibility = View.GONE
        progress.visibility = View.GONE
    }

    private fun scheduleControlsHide() {
        controlsHandler.removeCallbacks(hideControlsTask)
        if (!controlsVisible || address.hasFocus() || video != null) return
        controlsHandler.postDelayed(hideControlsTask, 2600L)
    }

    private fun web(): WebView? = tabs.getOrNull(current)?.web

    private fun createWeb(tab: Tab): WebView {
        val web = WebView(this)
        // A touch anywhere on the page briefly reveals the browser controls.
        // Returning false preserves the website's own taps, scrolling and gestures.
        web.setOnTouchListener { _, event ->
            when (event.actionMasked) {
                android.view.MotionEvent.ACTION_DOWN,
                android.view.MotionEvent.ACTION_MOVE -> showBrowserControls(true)
                android.view.MotionEvent.ACTION_UP,
                android.view.MotionEvent.ACTION_CANCEL -> scheduleControlsHide()
            }
            false
        }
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
                WebSettingsCompat.setSafeBrowsingEnabled(web.settings, true)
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
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val uri = request.url
                if (uri.scheme == "awv") {
                    when (uri.host) {
                        "tabs" -> showTabs()
                        "bookmarks" -> showList("المفضلة", "bookmarks")
                        "history" -> showList("سجل التصفح", "history")
                        "downloads" -> openDownloads()
                        "settings" -> showSettings()
                        "voice" -> voice()
                        "private" -> newPrivateTab()
                        "shield" -> {
                            Native.command("level", ((level() + 1) % 3).toString())
                            toast("مستوى April Shield: ${listOf("متوقف", "عادي", "صارم")[level()]}")
                        }
                        "clear" -> showMenu(top)
                    }
                    return true
                }
                if (uri.scheme == "awvsearch") {
                    val query = Uri.decode(uri.schemeSpecificPart).trim()
                    if (query.isNotEmpty()) open(query) else {
                        address.requestFocus()
                        address.setSelection(address.text.length)
                        getSystemService(InputMethodManager::class.java)
                            .showSoftInput(address, InputMethodManager.SHOW_IMPLICIT)
                    }
                    return true
                }
                return uri.scheme != "https" && uri.scheme != "http"
            }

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

            override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
                // Returning false here (the default) would kill the whole app.
                val visible = tab === tabs.getOrNull(current)
                if (visible) leaveVideo()
                holder.removeView(view)
                view.destroy()
                tab.web = null
                tab.state = null
                recent.remove(tab)
                if (visible) {
                    // After a real crash, do not reload the page that caused it.
                    if (detail.didCrash()) tab.url = START
                    show(current)
                    toast("أُعيد تشغيل عارض الصفحة")
                }
                return true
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
                progress.visibility = if (value < 100 && controlsVisible) View.VISIBLE else View.GONE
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
        tabButton.text = "${tabs.size} Tabs"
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
        fun links(list: List<Pair<String, String>>) = list.joinToString("") { (url, title) ->
            val safeUrl = TextUtils.htmlEncode(url)
            val safeTitle = TextUtils.htmlEncode(title.ifBlank { url })
            val host = Uri.parse(url).host.orEmpty()
            val favicon = if (host.isNotBlank())
                "https://www.google.com/s2/favicons?domain=${Uri.encode(host)}&sz=128" else ""
            val initial = TextUtils.htmlEncode(title.firstOrNull()?.uppercaseChar()?.toString() ?: "A")
            """<a class="site pressable" href="$safeUrl"><span class="site-icon"><img src="$favicon" alt="" loading="lazy" onerror="this.style.display='none';this.parentElement.classList.add('fallback')"><i>$initial</i></span><span class="site-name">$safeTitle</span></a>"""
        }
        val shortcuts = listOf(
            "https://www.google.com/" to "Google", "https://www.youtube.com/" to "YouTube",
            "https://x.com/" to "X", "https://ar.wikipedia.org/" to "Wikipedia",
        )
        val shieldEnabled = level() > 0
        val shieldLabel = if (shieldEnabled) "Active" else "Paused"
        val html = """<!doctype html><html lang="ar" dir="rtl"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no"><meta name="theme-color" content="#080D25"><title>April Web View</title>
        <style>
        :root{color-scheme:${if (dark) "dark" else "light"};--bg:${hex("#F2F5FF", "#070B1B")};--panel:${hex("#FFFFFF", "#111A38")};--panel2:${hex("#E8EDFF", "#0C1430")};--line:${hex("#D0DAFF", "#344B9A")};--text:${hex("#172044", "#F2F5FF")};--muted:${hex("#7481A8", "#9AA9D8")}}
        *{box-sizing:border-box;-webkit-tap-highlight-color:transparent}html{scroll-behavior:smooth}body{margin:0;padding:8px 8px 20px;background:radial-gradient(ellipse at 10% 0%,#293b9b44,transparent 38%),radial-gradient(ellipse at 100% 50%,#4d25a522,transparent 35%),var(--bg);color:var(--text);font-family:system-ui,"Noto Sans Arabic",sans-serif;overscroll-behavior-y:contain}
        .topline{height:32px;display:flex;align-items:center;justify-content:space-between;margin:0 4px 12px;color:var(--muted);font-size:11px;letter-spacing:1.1px}.brand-mini{display:flex;align-items:center;gap:8px;font-weight:800}.mini-logo{width:24px;height:24px}
        .hero{position:relative;overflow:hidden;margin:0 0 18px;padding:27px 16px 23px;text-align:center;border-radius:14px;background:radial-gradient(ellipse at 50% 0%,#536bff55,transparent 58%),linear-gradient(145deg,#17285f,#080f2b 72%);border:1px solid #5c78ee;box-shadow:0 14px 38px #0007,0 0 24px #416dff33,inset 0 1px 0 #ffffff2c}
        .hero:before,.hero:after{content:"";position:absolute;border:1px solid #8296ff2c;border-radius:50%;pointer-events:none}.hero:before{width:210px;height:210px;left:-120px;top:-145px;box-shadow:0 0 0 18px #8296ff10,0 0 0 38px #8296ff09}.hero:after{width:180px;height:180px;right:-125px;bottom:-135px;box-shadow:0 0 0 18px #8296ff0c}
        .logo{position:relative;z-index:1;width:100px;height:100px;margin:0 auto 10px;border-radius:18px;background:radial-gradient(circle at 35% 20%,#344a91,#0a1232 70%);display:grid;place-items:center;box-shadow:0 12px 34px #0009,0 0 24px #416dff55,inset 0 1px 0 #ffffff44}.logo svg{width:100px;height:100px;filter:drop-shadow(0 5px 10px #0009)}
        .brand{position:relative;z-index:1;font-size:27px;font-weight:850;letter-spacing:-1px;color:#f6f7ff}.brand em{font-style:normal;background:linear-gradient(100deg,#28baff,#6580ff 55%,#d05bff);-webkit-background-clip:text;background-clip:text;color:transparent}.tag{position:relative;z-index:1;font-size:11px;color:#bac7ff;margin-top:9px;letter-spacing:2px;font-weight:650}
        .search{display:flex;align-items:center;gap:11px;backdrop-filter:blur(16px);-webkit-backdrop-filter:blur(16px);margin:0 0 24px;padding:10px 12px 10px 15px;border-radius:14px;text-decoration:none;background:linear-gradient(120deg,#111b43dd,#0b1234ee);border:1px solid #4f9cff;color:#d5ddff;box-shadow:0 0 0 1px #9d55ff44,0 0 22px #277fff55,0 8px 24px #0006,inset 0 1px 0 #ffffff28;font-size:14px;min-height:60px}.search-icon{width:38px;height:38px;flex:none;display:grid;place-items:center;border-radius:11px;background:linear-gradient(140deg,#198fff,#854cf6);color:white;font-size:23px;box-shadow:0 0 18px #526dff88}.search-copy{flex:1}.voice-link{width:38px;height:38px;display:grid;place-items:center;border-radius:11px;border:1px solid #637bdf;color:#e7eaff;text-decoration:none;background:#202a5d;font-size:13px;font-weight:800}
        .section-head{display:flex;align-items:center;justify-content:space-between;margin:22px 3px 12px}h3{font-size:17px;margin:0;color:var(--text);font-weight:800}.caption{font-size:9px;color:var(--muted);letter-spacing:1px}
        .grid{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:9px}.site{backdrop-filter:blur(16px);-webkit-backdrop-filter:blur(16px);min-width:0;text-decoration:none;color:var(--text);text-align:center;padding:12px 3px 11px;border-radius:12px;background:linear-gradient(155deg,var(--panel),var(--panel2));border:1px solid var(--line);box-shadow:0 8px 20px #0002,inset 0 1px 0 #ffffff14;transition:transform .16s cubic-bezier(.2,.8,.2,1),border-color .16s,box-shadow .16s}.site:active{transform:scale(.93);border-color:#8c83ff;box-shadow:0 0 20px #5a6eff66}.site-icon{position:relative;display:grid;place-items:center;width:52px;height:52px;margin:0 auto 8px;border-radius:11px;background:linear-gradient(145deg,#288fff,#7650ef);box-shadow:0 7px 18px #365cda66;overflow:hidden}.site-icon img{width:35px;height:35px;object-fit:contain;border-radius:8px;background:#fff;padding:4px;z-index:1}.site-icon i{display:none;font-style:normal;color:white;font-size:21px;font-weight:800}.site-icon.fallback i{display:block}.site-name{display:block;font-size:11px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
        .card{backdrop-filter:blur(16px);-webkit-backdrop-filter:blur(16px);position:relative;overflow:hidden;padding:12px;border-radius:14px;background:linear-gradient(125deg,#132653eF,#10163beF);border:1px solid #4e72d8;margin:9px 0;box-shadow:0 9px 26px #0005,0 0 18px #365dff22,inset 0 1px 0 #ffffff22}.shield-row{display:flex;align-items:center;gap:12px}.shield-icon{width:44px;height:44px;flex:none;border-radius:11px;display:grid;place-items:center;background:linear-gradient(145deg,#0bd6ad,#087fca);box-shadow:0 0 20px #0ccca477}.card strong{display:block;color:#e2eaff;font-size:14px}.muted{font-size:11px;color:#aab7df;line-height:1.7;margin-top:4px}.shield-action{margin-right:auto;border:1px solid #627bda;border-radius:20px;padding:7px 11px;color:#d9e2ff;text-decoration:none;font-size:11px;background:#293d82}.protection-state{display:block;color:#35e4b4;font-size:11px;font-weight:800;margin-top:3px}.toggle{width:50px;height:28px;flex:none;border-radius:99px;padding:3px;background:#3a4268;border:1px solid #6675c9}.toggle:after{content:"";display:block;width:20px;height:20px;border-radius:50%;background:#eef4ff;box-shadow:0 1px 7px #0008;transition:transform .2s}.toggle.on{background:linear-gradient(90deg,#087fc9,#7b4cff);border-color:#44d5ff}.toggle.on:after{transform:translateX(-21px)}
        .tools{display:grid;grid-template-columns:repeat(4,1fr);gap:8px}.tool{backdrop-filter:blur(16px);-webkit-backdrop-filter:blur(16px);display:flex;min-height:88px;flex-direction:column;align-items:center;justify-content:center;gap:8px;border-radius:12px;text-decoration:none;color:var(--text);font-size:10px;background:linear-gradient(145deg,#1a2857dd,#101638ee);border:1px solid #5369c2;box-shadow:0 7px 18px #0004,0 0 14px #5a65ff18,inset 0 1px 0 #ffffff20;transition:transform .15s,box-shadow .15s}.tool:active{transform:translateY(2px) scale(.94);box-shadow:0 0 20px #596dff77}.tool svg{width:25px;height:25px;stroke:#55cfff;fill:none;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
        .empty{padding:13px;text-align:center;border:1px dashed var(--line);border-radius:11px;color:var(--muted);font-size:12px;grid-column:1/-1}.footer{text-align:center;margin:27px 0 4px;color:#7889c5;font-size:10px;letter-spacing:1px}
        @media(max-width:360px){body{padding-left:7px;padding-right:7px}.grid{gap:6px}.site{padding-left:1px;padding-right:1px}.brand{font-size:24px}.logo{width:88px;height:88px}}
        @media(prefers-reduced-motion:reduce){*{transition:none!important;scroll-behavior:auto!important}}
        </style></head><body>
        <div class="topline"><span class="brand-mini"><svg class="mini-logo" viewBox="0 0 100 100"><path d="M19 72 45 18Q51 5 61 22L84 73" fill="none" stroke="#eaf0ff" stroke-width="13" stroke-linecap="round"/><path d="M10 68Q40 91 81 43" fill="none" stroke="#168fff" stroke-width="12" stroke-linecap="round"/><path d="M53 19 79 76" fill="none" stroke="#b45aff" stroke-width="10" stroke-linecap="round"/></svg> APRIL / START</span><span>تصفّح بحرية</span></div>
        <div class="hero"><div class="logo"><svg viewBox="0 0 100 100" aria-label="April Web View"><defs><linearGradient id="orbit" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#24d9ff"/><stop offset=".55" stop-color="#477bff"/><stop offset="1" stop-color="#d64dff"/></linearGradient></defs><ellipse cx="50" cy="55" rx="43" ry="15" transform="rotate(-20 50 55)" fill="none" stroke="url(#orbit)" stroke-width="7"/><path d="M19 72 45 18Q51 5 61 22L84 73" fill="none" stroke="#EAF0FF" stroke-width="13" stroke-linecap="round" stroke-linejoin="round"/><path d="M10 68Q40 91 81 43" fill="none" stroke="#168FFF" stroke-width="12" stroke-linecap="round"/><path d="M53 19 79 76" fill="none" stroke="#B45AFF" stroke-width="10" stroke-linecap="round"/></svg></div><div class="brand">April <em>Web View</em></div><div class="tag">FAST · PRIVATE · AD-FREE</div></div>
        <div class="search"><a class="search-icon" href="awvsearch://" aria-label="بحث">⌕</a><a class="search-copy" href="awvsearch://">ابحث أو اكتب عنواناً</a><a class="voice-link" href="awv://voice" aria-label="البحث الصوتي"><svg viewBox="0 0 24 24" width="21" height="21" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><rect x="9" y="3" width="6" height="12" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3m-4 0h8"/></svg></a></div>
        <div class="section-head"><h3>مواقع سريعة</h3><span class="caption">QUICK ACCESS</span></div><div class="grid">${links(shortcuts)}</div>
        <div class="section-head"><h3>الحماية والخصوصية</h3><span class="caption">APRIL SHIELD</span></div><a class="card pressable" href="awv://shield" style="display:block;text-decoration:none;color:inherit"><div class="shield-row"><span class="shield-icon"><svg viewBox="0 0 24 24" width="28" height="28" fill="none" stroke="white" stroke-width="2.3"><path d="M12 2 20 5v6c0 5-3.5 8.5-8 11-4.5-2.5-8-6-8-11V5z"/><path d="m8 12 2.5 2.5L16 9"/></svg></span><div style="flex:1"><strong>Tracking Protection</strong><span class="protection-state">${shieldLabel}</span><div class="muted">حماية الإعلانات وأدوات التتبع</div></div><span class="toggle ${if (shieldEnabled) "on" else ""}"></span></div></a>
        <div class="section-head"><h3>أدوات سريعة</h3><span class="caption">QUICK TOOLS</span></div><div class="tools">
        <a class="tool" href="awv://private"><svg viewBox="0 0 24 24"><path d="M3 9h18l-2 10H5zM7 9l2-5h6l2 5"/><path d="M9 13h6"/></svg><span>التصفح الخاص</span></a>
        <a class="tool" href="awv://clear"><svg viewBox="0 0 24 24"><path d="M4 7h16M10 11v7m4-7v7M6 7l1 14h10l1-14M9 7V4h6v3"/></svg><span>مسح البيانات</span></a>
        <a class="tool" href="awv://settings"><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M19 13.5a7.5 7.5 0 0 0 0-3l2-1.5-2-3.5-2.4 1a8 8 0 0 0-2.6-1.5L13.5 2h-4L9 5a8 8 0 0 0-2.6 1.5L4 5.5 2 9l2 1.5a7.5 7.5 0 0 0 0 3L2 15l2 3.5 2.4-1A8 8 0 0 0 9 19l.5 3h4l.5-3a8 8 0 0 0 2.6-1.5l2.4 1 2-3.5z"/></svg><span>الإعدادات</span></a>
        <a class="tool" href="awv://settings"><svg viewBox="0 0 24 24"><path d="M4 5h16M4 12h16M4 19h16"/><circle cx="9" cy="5" r="2"/><circle cx="15" cy="12" r="2"/><circle cx="8" cy="19" r="2"/></svg><span>الثيمات</span></a>
        </div>
        <div class="section-head"><h3>المفضلة</h3><a class="caption" href="awv://bookmarks">عرض الكل ›</a></div><div class="grid">${links(entries("bookmarks").take(4)).ifEmpty { "<div class=empty>المواقع التي تحفظها ستظهر هنا</div>" }}</div>
        <div class="section-head"><h3>زرتها مؤخرًا</h3><a class="caption" href="awv://history">عرض السجل ›</a></div><div class="grid">${links(entries("history").take(4)).ifEmpty { "<div class=empty>لا توجد صفحات حديثة بعد</div>" }}</div>
        <div class="section-head"><h3>التنزيلات</h3><a class="caption" href="awv://downloads">فتح التنزيلات ›</a></div>
        <div class="footer">APRIL WEB VIEW · BROWSE SMARTER</div>
        <script>document.querySelectorAll('.pressable,.site,.tool').forEach(el=>{el.addEventListener('touchstart',()=>el.classList.add('pressed'),{passive:true});['touchend','touchcancel'].forEach(e=>el.addEventListener(e,()=>el.classList.remove('pressed'),{passive:true}));});</script>
        </body></html>"""
        web.loadDataWithBaseURL(START, html, "text/html", "utf-8", START)
    }

    private fun newTab() {
        val limit = if (prefs.getBoolean("keep_tabs", true)) 30 else 5
        if (tabs.size >= limit) { toast("وصلت إلى الحد الأقصى: $limit تبويبات"); return }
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
        val order = tabs.indices.sortedBy { tabs[it].group }
        val panel = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(10), dp(16), dp(10))
            setBackgroundColor(color("#F5F7FF", "#0B1022"))
        }
        var tabsDialog: AlertDialog? = null
        val summary = TextView(this).apply {
            text = "${tabs.size} تبويب مفتوح  ·  April Web View"
            textSize = 13f
            setTextColor(color("#5367A8", "#A7B6FF"))
            setPadding(dp(4), dp(4), dp(4), dp(12))
        }
        panel.addView(summary)
        val list = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        order.forEach { index ->
            val tab = tabs[index]
            val card = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = android.view.Gravity.CENTER_VERTICAL
                setPadding(dp(12), dp(10), dp(8), dp(10))
                setBackground(GradientDrawable().apply {
                    setColor(color(if (index == this@WebActivity.current) "#E9EDFF" else "#FFFFFF", if (index == this@WebActivity.current) "#20294B" else "#171D35"))
                    cornerRadius = dp(16).toFloat()
                    setStroke(dp(1), color(if (index == this@WebActivity.current) "#7775F5" else "#DCE3FF", if (index == this@WebActivity.current) "#7775F5" else "#303A69"))
                })
            }
            val details = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
            details.addView(TextView(this).apply {
                text = (if (tab.secret) "خاص · " else "") + tab.title.ifBlank { if (tab.url == START) "الرئيسية" else tab.url }
                textSize = 14f; typeface = android.graphics.Typeface.DEFAULT_BOLD
                setTextColor(color("#151B35", "#F2F4FF")); maxLines = 1; ellipsize = TextUtils.TruncateAt.END
            })
            details.addView(TextView(this).apply {
                text = tab.url; textSize = 10f; setTextColor(color("#68718F", "#A5AECF"))
                maxLines = 1; ellipsize = TextUtils.TruncateAt.END
            })
            card.addView(details, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            val close = Button(this, null, android.R.attr.borderlessButtonStyle).apply {
                text = "×"; textSize = 20f; setTextColor(color("#6552D9", "#B6A8FF"))
                setOnClickListener { tabsDialog?.dismiss(); closeTab(index); showTabs() }
            }
            card.addView(close, LinearLayout.LayoutParams(dp(42), dp(42)))
            card.setOnClickListener { tabsDialog?.dismiss(); show(index) }
            val lp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
            lp.bottomMargin = dp(8); list.addView(card, lp)
        }
        val scroll = ScrollView(this).apply { addView(list) }
        panel.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(340)))
        tabsDialog = AlertDialog.Builder(this)
            .setTitle("التبويبات")
            .setView(panel)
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
        val panel = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(8), dp(16), dp(8))
            setBackgroundColor(color("#F5F7FF", "#0B1022"))
        }
        panel.addView(TextView(this).apply {
            text = "إضافات المستخدم · User Scripts"
            textSize = 13f; setTextColor(color("#5367A8", "#A7B6FF"))
            setPadding(dp(4), dp(4), dp(4), dp(12))
        })
        var extensionsDialog: AlertDialog? = null
        val items = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        for (i in 0 until list.length()) {
            val item = list.getJSONObject(i)
            val card = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(dp(14), dp(12), dp(14), dp(10))
                setBackground(GradientDrawable().apply {
                    setColor(color("#FFFFFF", "#171D35")); cornerRadius = dp(16).toFloat()
                    setStroke(dp(1), color("#DCE3FF", "#303A69"))
                })
            }
            card.addView(TextView(this).apply {
                text = (if (item.optBoolean("on")) "●  " else "○  ") + item.optString("name", "إضافة")
                textSize = 15f; typeface = android.graphics.Typeface.DEFAULT_BOLD
                setTextColor(color("#151B35", "#F2F4FF"))
            })
            card.addView(TextView(this).apply {
                text = "تعمل على: " + item.optString("match")
                textSize = 11f; setTextColor(color("#68718F", "#A5AECF"))
                maxLines = 1; ellipsize = TextUtils.TruncateAt.END
            })
            val actions = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
            fun action(label: String, callback: () -> Unit) {
                actions.addView(Button(this@WebActivity, null, android.R.attr.borderlessButtonStyle).apply {
                    text = label; textSize = 11f; setTextColor(color("#5542D4", "#B6A8FF"))
                    setOnClickListener { callback() }
                }, LinearLayout.LayoutParams(0, dp(42), 1f))
            }
            action(if (item.optBoolean("on")) "إيقاف" else "تشغيل") {
                item.put("on", !item.optBoolean("on")); saveScripts(list); extensionsDialog?.dismiss(); showExtensions()
            }
            action("تعديل") { extensionsDialog?.dismiss(); prompt("كود الإضافة", item.optString("code")) { item.put("code", it); saveScripts(list); showExtensions() } }
            action("حذف") { list.remove(i); saveScripts(list); extensionsDialog?.dismiss(); showExtensions() }
            card.addView(actions)
            val lp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
            lp.bottomMargin = dp(8); items.addView(card, lp)
        }
        if (list.length() == 0) items.addView(TextView(this).apply {
            text = "لا توجد إضافات بعد. يمكنك إضافة سكربت موثوق يعمل على مواقع تحددها."
            textSize = 13f; setTextColor(color("#68718F", "#A5AECF")); setPadding(dp(8), dp(18), dp(8), dp(18))
        })
        panel.addView(ScrollView(this).apply { addView(items) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(300)))
        extensionsDialog = AlertDialog.Builder(this)
            .setTitle("April · الإضافات")
            .setView(panel)
            .setPositiveButton("إضافة") { _, _ -> addExtension() }
            .setNegativeButton("إغلاق", null)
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

    private fun openDownloads() {
        try {
            startActivity(Intent(DownloadManager.ACTION_VIEW_DOWNLOADS))
        } catch (e: ActivityNotFoundException) {
            toast("لا يوجد تطبيق لعرض التنزيلات")
        }
    }

    private fun level() = (Native.command("level", "")?.toIntOrNull() ?: 1).coerceIn(0, 2)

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
            "التنزيلات" to { openDownloads() },
            "مشاركة الرابط" to {
                val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, tabs[current].url)
                startActivity(Intent.createChooser(send, null))
            },
            "نسخ الرابط" to {
                getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText("url", tabs[current].url))
            },
            (if (desktop) "وضع الهاتف" else "وضع سطح المكتب") to {
                desktop = !desktop
                prefs.edit().putBoolean("desktop_mode", desktop).apply()
                tabs.forEach { t -> t.web?.let { applyMode(it) } }
                web()?.reload()
                Unit
            },
            (if (fullscreenLocked) "إلغاء قفل ملء الشاشة" else "قفل ملء الشاشة") to {
                fullscreenLocked = !fullscreenLocked
                immersive = fullscreenLocked
                prefs.edit().putBoolean("fullscreen_locked", fullscreenLocked).apply()
                if (fullscreenLocked) {
                    systemBars(false)
                    hideBrowserControls()
                    toast("تم قفل ملء الشاشة؛ المس الصفحة لإظهار الأدوات مؤقتاً")
                } else {
                    systemBars(true)
                    showBrowserControls(true)
                    toast("تم إلغاء قفل ملء الشاشة")
                }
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
            "الإعدادات" to { showSettings() },
            "الإضافات" to { showExtensions() },
            "أدوات المطوّر" to {
                if (developer) developerTools() else toast("فعّل وضع المطوّر أولًا")
            },
            (if (developer) "إيقاف وضع المطوّر" else "تفعيل وضع المطوّر") to {
                developer = !developer
                prefs.edit().putBoolean("developer", developer).apply()
            },
            (if (noHistory) "تشغيل السجل" else "إيقاف حفظ السجل") to {
                noHistory = !noHistory
                prefs.edit().putBoolean("no_history", noHistory).apply()
            },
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

    /** Full-height April settings surface with compact geometry and live controls. */
    private fun showSettings() {
        val dialog = android.app.Dialog(this)
        val shell = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(color("#F3F5FC", "#070B19"))
        }
        val header = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = android.view.Gravity.CENTER_VERTICAL
            setPadding(dp(14), dp(12), dp(14), dp(12))
            setBackground(GradientDrawable(GradientDrawable.Orientation.LEFT_RIGHT,
                intArrayOf(color("#E7EDFF", "#14265A"), color("#DCE4FF", "#101633"))))
        }
        val back = TextView(this).apply {
            text = "‹"; textSize = 30f; gravity = android.view.Gravity.CENTER
            setTextColor(color("#3156B8", "#DDE7FF"))
            background = GradientDrawable().apply {
                setColor(color("#FFFFFF", "#202D60")); cornerRadius = dp(10).toFloat()
                setStroke(dp(1), color("#CAD6FF", "#526BD0"))
            }
        }
        header.addView(back, LinearLayout.LayoutParams(dp(40), dp(40)))
        val brand = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(11), 0, 0, 0) }
        brand.addView(TextView(this).apply {
            text = "APRIL  /  WEB VIEW"; textSize = 10f; letterSpacing = 1.5f
            setTextColor(color("#5367A8", "#9CB6FF")); typeface = android.graphics.Typeface.DEFAULT_BOLD
        })
        brand.addView(TextView(this).apply {
            text = "الإعدادات"; textSize = 21f; setTextColor(color("#111A39", "#F4F6FF"))
            typeface = android.graphics.Typeface.DEFAULT_BOLD
        })
        header.addView(brand, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        val logo = TextView(this).apply {
            text = "A"; textSize = 24f; gravity = android.view.Gravity.CENTER
            setTextColor(Color.WHITE)
            background = GradientDrawable(GradientDrawable.Orientation.TL_BR,
                intArrayOf(Color.parseColor("#16BFFF"), Color.parseColor("#7954F6"))).apply { cornerRadius = dp(11).toFloat() }
        }
        header.addView(logo, LinearLayout.LayoutParams(dp(42), dp(42)))
        shell.addView(header)

        val scroll = ScrollView(this).apply { isFillViewport = true; clipToPadding = false }
        val content = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(11), dp(12), dp(11), dp(22))
        }
        fun section(title: String, hint: String) {
            val row = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL; gravity = android.view.Gravity.CENTER_VERTICAL
                setPadding(dp(2), dp(13), dp(2), dp(7))
            }
            row.addView(TextView(this).apply {
                text = title; textSize = 14f; typeface = android.graphics.Typeface.DEFAULT_BOLD
                setTextColor(color("#344A8B", "#AFC0FF"))
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            row.addView(TextView(this).apply {
                text = hint.uppercase(); textSize = 8f; letterSpacing = 1.1f
                setTextColor(color("#8995B8", "#6678B6"))
            })
            content.addView(row)
        }
        fun cardBase(): LinearLayout = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL; gravity = android.view.Gravity.CENTER_VERTICAL
            setPadding(dp(11), dp(9), dp(9), dp(9))
            background = GradientDrawable(GradientDrawable.Orientation.LEFT_RIGHT,
                intArrayOf(color("#FFFFFF", "#151F40"), color("#F0F3FF", "#101831"))).apply {
                cornerRadius = dp(12).toFloat()
                setStroke(dp(1), color("#D8E0FA", "#334B91"))
            }
        }
        fun addRow(icon: String, title: String, subtitle: String, checked: Boolean? = null, action: ((Boolean) -> Unit)? = null) {
            val line = cardBase()
            val badge = TextView(this).apply {
                text = icon; textSize = 19f; gravity = android.view.Gravity.CENTER
                setTextColor(color("#3C8DFF", "#61CFFF"))
                background = GradientDrawable(GradientDrawable.Orientation.TL_BR,
                    intArrayOf(color("#E5EDFF", "#25366D"), color("#F2E8FF", "#30205E"))).apply { cornerRadius = dp(9).toFloat() }
            }
            line.addView(badge, LinearLayout.LayoutParams(dp(37), dp(37)))
            val labels = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(10), 0, dp(6), 0) }
            labels.addView(TextView(this).apply {
                text = title; textSize = 13f; typeface = android.graphics.Typeface.DEFAULT_BOLD
                setTextColor(color("#18203C", "#F1F4FF"))
            })
            labels.addView(TextView(this).apply {
                text = subtitle; textSize = 10f; setTextColor(color("#7480A2", "#9BAAD2")); maxLines = 2
            })
            line.addView(labels, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            if (checked != null && action != null) {
                line.addView(Switch(this).apply {
                    isChecked = checked
                    setOnCheckedChangeListener { _, value -> action(value) }
                })
            } else {
                line.addView(TextView(this).apply { text = "›"; textSize = 23f; setTextColor(color("#788BCC", "#8DA8FF")) })
                line.setOnClickListener { action?.invoke(false) }
            }
            val lp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
            lp.bottomMargin = dp(7); content.addView(line, lp)
        }
        fun actionCard(icon: String, title: String, subtitle: String, callback: () -> Unit) {
            addRow(icon, title, subtitle, null) { callback() }
        }
        section("المظهر والتخصيص", "APPEARANCE")
        val themeCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; setPadding(dp(12), dp(11), dp(12), dp(10))
            background = GradientDrawable().apply {
                setColor(color("#FFFFFF", "#151F40")); cornerRadius = dp(12).toFloat()
                setStroke(dp(1), color("#D8E0FA", "#334B91"))
            }
        }
        themeCard.addView(TextView(this).apply {
            text = "نمط الألوان"; textSize = 13f; typeface = android.graphics.Typeface.DEFAULT_BOLD
            setTextColor(color("#18203C", "#F1F4FF"))
        })
        val themes = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; setPadding(0, dp(9), 0, 0) }
        val themeNames = listOf("حسب النظام", "فاتح", "داكن")
        themeNames.forEachIndexed { index, name ->
            val selected = prefs.getInt("theme_mode", 0) == index
            val button = TextView(this).apply {
                text = name; textSize = 11f; gravity = android.view.Gravity.CENTER
                setTextColor(if (selected) Color.WHITE else color("#53648E", "#B9C7F2"))
                background = GradientDrawable().apply {
                    setColor(if (selected) Color.parseColor("#6552D9") else color("#EDF1FF", "#202A50"))
                    cornerRadius = dp(9).toFloat()
                }
                setOnClickListener {
                    prefs.edit().putInt("theme_mode", index).apply()
                    toast("تم حفظ المظهر؛ أعد فتح التطبيق لتحديث ألوان النظام")
                    dialog.dismiss(); showSettings()
                }
            }
            themes.addView(button, LinearLayout.LayoutParams(0, dp(38), 1f).apply { if (index > 0) leftMargin = dp(6) })
        }
        themeCard.addView(themes); content.addView(themeCard)

        section("الخصوصية والأمان", "PRIVACY")
        addRow("◈", "حفظ سجل التصفح", "إيقافه يمنع تسجيل الصفحات الجديدة", !noHistory) {
            noHistory = !it; prefs.edit().putBoolean("no_history", noHistory).apply()
        }
        addRow("⬡", "April Shield", "حماية الإعلانات وأدوات التتبع", level() > 0) {
            Native.command("level", if (it) "2" else "0"); web()?.reload()
        }
        addRow("⌑", "قفل ملء الشاشة", "إخفاء شريط النظام مع بقاء أدوات المتصفح عند اللمس", fullscreenLocked) {
            fullscreenLocked = it; immersive = it; prefs.edit().putBoolean("fullscreen_locked", it).apply()
            systemBars(!it)
            if (it) { hideBrowserControls(); toast("ملء الشاشة مفعّل") } else showBrowserControls(true)
        }

        section("إعدادات التصفح", "BROWSER")
        addRow("▣", "وضع سطح المكتب", "طلب نسخة سطح المكتب من المواقع", desktop) {
            desktop = it; prefs.edit().putBoolean("desktop_mode", it).apply()
            tabs.forEach { tab -> tab.web?.let(::applyMode) }; web()?.reload()
        }
        addRow("⌘", "أدوات المطوّر", "إظهار أدوات التشخيص وسجل الشبكة", developer) {
            developer = it; prefs.edit().putBoolean("developer", it).apply()
        }
        actionCard("⌕", "محرك البحث", "الحالي: ${ENGINES[prefs.getInt("engine", 0)].first} · اضغط للتغيير") {
            val next = (prefs.getInt("engine", 0) + 1) % ENGINES.size
            prefs.edit().putInt("engine", next).apply(); toast("محرك البحث: ${ENGINES[next].first}")
        }
        addRow("▢", "إدارة التبويبات", "السماح حتى 30 تبويباً بدلاً من 5", prefs.getBoolean("keep_tabs", true)) {
            prefs.edit().putBoolean("keep_tabs", it).apply()
        }
        addRow("◉", "الإضافات", "إدارة سكربتات المستخدم للمواقع", null) { showExtensions() }

        section("البيانات والتخزين", "STORAGE")
        actionCard("⌫", "مسح بيانات التصفح", "السجل وملفات الارتباط وذاكرة التخزين المؤقت") {
            AlertDialog.Builder(this).setTitle("مسح بيانات التصفح؟")
                .setMessage("سيتم مسح السجل وملفات الارتباط وبيانات المواقع وذاكرة التخزين المؤقت.")
                .setNegativeButton("إلغاء", null).setPositiveButton("مسح") { _, _ ->
                    save("history", emptyList()); CookieManager.getInstance().removeAllCookies(null)
                    WebStorage.getInstance().deleteAllData(); tabs.forEach { it.web?.clearCache(true) }
                    toast("تم مسح بيانات التصفح")
                }.show()
        }
        section("حول التطبيق", "ABOUT")
        val about = TextView(this).apply {
            text = "APRIL WEB VIEW  ·  0.19.0\nFAST  •  PRIVATE  •  AD-FREE\n\nمحرك التصفح اليومي يستخدم Android System WebView، ومحرك April Rust ما زال تجريبياً."
            textSize = 10f; setLineSpacing(dp(3).toFloat(), 1f)
            setTextColor(color("#7480A2", "#9BAAD2")); setPadding(dp(3), dp(8), dp(3), dp(12))
        }
        content.addView(about)
        scroll.addView(content)
        shell.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        back.setOnClickListener { dialog.dismiss() }
        dialog.setContentView(shell)
        dialog.window?.apply {
            setBackgroundDrawableResource(android.R.color.transparent)
            setLayout(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)
            setStatusBarColor(color("#14265A", "#101633"))
            setNavigationBarColor(color("#070B19", "#070B19"))
        }
        dialog.show()
        dialog.window?.setLayout(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)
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
                fullscreenLocked = false
                prefs.edit().putBoolean("fullscreen_locked", false).apply()
                systemBars(true)
                showBrowserControls(true)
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
        if (fullscreenLocked) systemBars(false)
        web()?.onResume()
        scheduleControlsHide()
    }

    override fun onDestroy() {
        controlsHandler.removeCallbacks(hideControlsTask)
        holder.removeAllViews()
        tabs.forEach { it.web?.destroy() }
        super.onDestroy()
    }
}
