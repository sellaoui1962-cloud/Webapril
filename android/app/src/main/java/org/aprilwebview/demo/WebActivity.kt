package org.aprilwebview.demo

import android.app.Activity
import android.app.AlertDialog
import android.app.DownloadManager
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.os.Environment
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.webkit.CookieManager
import android.webkit.URLUtil
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Button
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ProgressBar

private const val WEB_HOME = "https://www.google.com/"

/** Full web compatibility through Android System WebView (Chromium). */
class WebActivity : Activity() {
    private lateinit var web: WebView
    private lateinit var address: EditText
    private lateinit var progress: ProgressBar
    private lateinit var page: LinearLayout
    private lateinit var root: FrameLayout
    private var fullscreen: View? = null
    private var fullscreenDone: WebChromeClient.CustomViewCallback? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        web = WebView(this)
        web.settings.javaScriptEnabled = true
        web.settings.domStorageEnabled = true
        web.settings.allowFileAccess = false
        web.settings.allowContentAccess = false
        CookieManager.getInstance().setAcceptThirdPartyCookies(web, false)

        address = EditText(this).apply {
            hint = "ابحث أو اكتب عنوانًا"
            setSingleLine()
            imeOptions = EditorInfo.IME_ACTION_GO
            setOnEditorActionListener { _, _, _ ->
                open(text.toString())
                true
            }
        }
        progress = ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal)

        web.webViewClient = object : WebViewClient() {
            // Only web links are followed; app and file schemes are ignored.
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean =
                request.url.scheme != "https" && request.url.scheme != "http"

            override fun doUpdateVisitedHistory(view: WebView, url: String, isReload: Boolean) {
                if (!address.hasFocus()) address.setText(url)
            }
        }
        web.webChromeClient = object : WebChromeClient() {
            override fun onProgressChanged(view: WebView, value: Int) {
                progress.progress = value
                progress.visibility = if (value < 100) View.VISIBLE else View.GONE
            }

            // Full screen video.
            override fun onShowCustomView(view: View, callback: CustomViewCallback) {
                fullscreen = view
                fullscreenDone = callback
                page.visibility = View.GONE
                root.addView(view)
                window.decorView.systemUiVisibility =
                    View.SYSTEM_UI_FLAG_FULLSCREEN or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or
                        View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
            }

            override fun onHideCustomView() {
                leaveFullscreen()
            }
        }
        web.setDownloadListener { url, _, disposition, type, _ -> confirmDownload(url, disposition, type) }

        val buttons = LinearLayout(this)
        fun button(label: String, action: () -> Unit) {
            val b = Button(this)
            b.text = label
            b.setOnClickListener { action() }
            buttons.addView(b, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        }
        button("◀") { if (web.canGoBack()) web.goBack() }
        button("▶") { if (web.canGoForward()) web.goForward() }
        button("⌂") { open(WEB_HOME) }
        button("↻") { web.reload() }
        button("AWV") { startActivity(Intent(this, MainActivity::class.java)) }

        page = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            addView(address)
            addView(progress, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 8))
            addView(web, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
            addView(buttons)
        }
        root = FrameLayout(this)
        root.addView(page)
        setContentView(root)
        open(WEB_HOME)
    }

    private fun open(input: String) {
        val text = input.trim()
        val url = when {
            text.startsWith("https://") || text.startsWith("http://") -> text
            text.contains('.') && !text.contains(' ') -> "https://$text"
            else -> "https://www.google.com/search?q=" + Uri.encode(text)
        }
        address.clearFocus()
        getSystemService(InputMethodManager::class.java).hideSoftInputFromWindow(address.windowToken, 0)
        address.setText(url)
        web.loadUrl(url)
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

    private fun leaveFullscreen() {
        val view = fullscreen ?: return
        fullscreen = null
        root.removeView(view)
        page.visibility = View.VISIBLE
        window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_VISIBLE
        fullscreenDone?.onCustomViewHidden()
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        when {
            fullscreen != null -> leaveFullscreen()
            web.canGoBack() -> web.goBack()
            else -> super.onBackPressed()
        }
    }

    override fun onPause() {
        web.onPause()
        super.onPause()
    }

    override fun onResume() {
        super.onResume()
        web.onResume()
    }

    override fun onDestroy() {
        web.destroy()
        super.onDestroy()
    }
}
