package tech.fuku3d.randomdex

import android.annotation.SuppressLint
import android.app.AlertDialog
import android.content.ContentValues
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.provider.MediaStore
import android.provider.Settings
import android.util.Base64
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.core.content.FileProvider
import androidx.webkit.WebViewAssetLoader
import org.json.JSONObject
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import java.util.Locale
import kotlin.math.max
import kotlin.math.roundToInt

class MainActivity : ComponentActivity() {

    private lateinit var webView: WebView
    private val assetDomain = "app.fuku3d.tech"
    private val prefsName = "randomdex_prefs"
    private val prefOfflineImg = "offline_img_cache"
    private val versionUrl = "https://fuku3d.tech/version.json"
    private val maxCacheBytes = 150L * 1024L * 1024L // 150 MB LRU cap
    private val allowedImageHosts = setOf(
        "raw.githubusercontent.com",
        "wikimon.net",
        "randomdex-ygo-proxy.r2-ygo-proxy.workers.dev",
        "static.wikia.nocookie.net",
        "images.ygoprodeck.com"
    )

    @Volatile
    private var offlineImageCacheEnabled = false

    private val imgCacheDir: File by lazy {
        File(filesDir, "img_cache").apply { if (!exists()) mkdirs() }
    }

    private fun isSpanish(): Boolean =
        Locale.getDefault().language.lowercase(Locale.ROOT).startsWith("es")

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val prefs = getSharedPreferences(prefsName, MODE_PRIVATE)
        offlineImageCacheEnabled = prefs.getBoolean(prefOfflineImg, false)

        // Clean any leftover update APK downloads from previous sessions
        try {
            File(cacheDir, "updates").deleteRecursively()
        } catch (_: Exception) {
        }

        val assetLoader = WebViewAssetLoader.Builder()
            .setDomain(assetDomain)
            .addPathHandler("/assets/", WebViewAssetLoader.AssetsPathHandler(this))
            .build()

        webView = WebView(this).apply {
            setBackgroundColor(Color.parseColor("#07090f"))
            isHorizontalScrollBarEnabled = false
            overScrollMode = View.OVER_SCROLL_NEVER
            settings.apply {
                javaScriptEnabled = true
                domStorageEnabled = true
                databaseEnabled = true
                mediaPlaybackRequiresUserGesture = false
                useWideViewPort = true
                loadWithOverviewMode = false
                builtInZoomControls = false
                displayZoomControls = false
                setSupportZoom(false)
                textZoom = 100
                mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
                cacheMode = WebSettings.LOAD_NO_CACHE
            }
            // Purge WebView's own uncontrolled cache (preserves localStorage & optional img_cache).
            clearCache(true)
            addJavascriptInterface(AndroidBridge(), "AndroidBridge")
            webViewClient = object : WebViewClient() {
                override fun shouldInterceptRequest(
                    view: WebView,
                    request: WebResourceRequest
                ): WebResourceResponse? {
                    val uri = request.url
                    if (uri.host == assetDomain) {
                        return assetLoader.shouldInterceptRequest(uri)
                    }
                    if (offlineImageCacheEnabled
                        && request.method.equals("GET", ignoreCase = true)
                        && uri.host != null
                        && allowedImageHosts.contains(uri.host!!.lowercase(Locale.ROOT))
                    ) {
                        return handleCachedImageRequest(uri.toString())
                    }
                    return null
                }

                override fun shouldOverrideUrlLoading(
                    view: WebView,
                    request: WebResourceRequest
                ): Boolean {
                    val uri = request.url
                    return if (uri.host == assetDomain) {
                        false
                    } else {
                        try {
                            startActivity(Intent(Intent.ACTION_VIEW, uri))
                        } catch (_: Exception) {
                        }
                        true
                    }
                }
            }
        }

        setContentView(webView)
        webView.loadUrl("https://$assetDomain/assets/www/index.html")

        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                if (webView.canGoBack()) {
                    webView.goBack()
                } else {
                    finish()
                }
            }
        })

        // Non-intrusive background update check
        checkForUpdates(manual = false)
    }

    override fun onStop() {
        webView.clearCache(true)
        super.onStop()
    }

    override fun onDestroy() {
        webView.clearCache(true)
        webView.destroy()
        super.onDestroy()
    }

    private fun sha256(input: String): String {
        val digest = MessageDigest.getInstance("SHA-256").digest(input.toByteArray(Charsets.UTF_8))
        return buildString(digest.size * 2) {
            for (b in digest) append(String.format("%02x", b))
        }
    }

    private fun corsHeaders(): Map<String, String> = mapOf(
        "Access-Control-Allow-Origin" to "*",
        "Cache-Control" to "public, max-age=31536000, immutable"
    )

    private fun handleCachedImageRequest(urlStr: String): WebResourceResponse? {
        return try {
            val hash = sha256(urlStr)
            val webpFile = File(imgCacheDir, "$hash.webp")
            if (webpFile.exists() && webpFile.length() > 0) {
                webpFile.setLastModified(System.currentTimeMillis())
                return WebResourceResponse(
                    "image/webp",
                    null,
                    200,
                    "OK",
                    corsHeaders(),
                    FileInputStream(webpFile)
                )
            }
            val binFile = File(imgCacheDir, "$hash.bin")
            val mimeFile = File(imgCacheDir, "$hash.mime")
            if (binFile.exists() && binFile.length() > 0) {
                binFile.setLastModified(System.currentTimeMillis())
                val mime = if (mimeFile.exists()) mimeFile.readText().trim().ifEmpty { "image/png" } else "image/png"
                return WebResourceResponse(
                    mime,
                    null,
                    200,
                    "OK",
                    corsHeaders(),
                    FileInputStream(binFile)
                )
            }

            // Fetch from network
            val conn = (URL(urlStr).openConnection() as HttpURLConnection).apply {
                connectTimeout = 8000
                readTimeout = 8000
                instanceFollowRedirects = true
                setRequestProperty("Referer", "https://$assetDomain/")
                setRequestProperty("User-Agent", "RandomDex-Android/2.4")
            }
            try {
                val code = conn.responseCode
                if (code !in 200..299) return null
                val contentType = (conn.contentType ?: "").substringBefore(';').trim().lowercase(Locale.ROOT)
                if (!contentType.startsWith("image/")) return null

                val rawBytes = conn.inputStream.use { it.readBytes() }
                if (rawBytes.isEmpty() || rawBytes.size > 2 * 1024 * 1024) return null

                // Try optimizing static images to compact WebP (<=512px)
                if (contentType != "image/gif") {
                    val decoded = BitmapFactory.decodeByteArray(rawBytes, 0, rawBytes.size)
                    if (decoded != null) {
                        val maxDim = max(decoded.width, decoded.height)
                        val scaled = if (maxDim > 512) {
                            val ratio = 512f / maxDim.toFloat()
                            val tw = (decoded.width * ratio).roundToInt().coerceAtLeast(1)
                            val th = (decoded.height * ratio).roundToInt().coerceAtLeast(1)
                            Bitmap.createScaledBitmap(decoded, tw, th, true).also {
                                if (it !== decoded) decoded.recycle()
                            }
                        } else {
                            decoded
                        }
                        val out = ByteArrayOutputStream()
                        val fmt = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                            Bitmap.CompressFormat.WEBP_LOSSY
                        } else {
                            @Suppress("DEPRECATION")
                            Bitmap.CompressFormat.WEBP
                        }
                        scaled.compress(fmt, 78, out)
                        scaled.recycle()
                        val webpBytes = out.toByteArray()
                        if (webpBytes.isNotEmpty()) {
                            val tmp = File(imgCacheDir, "$hash.webp.tmp")
                            FileOutputStream(tmp).use { it.write(webpBytes) }
                            tmp.renameTo(webpFile)
                            trimImageCacheLru()
                            return WebResourceResponse(
                                "image/webp",
                                null,
                                200,
                                "OK",
                                corsHeaders(),
                                ByteArrayInputStream(webpBytes)
                            )
                        }
                    }
                }

                // Fallback raw storage for GIFs or undecodable formats (<1.5MB)
                if (rawBytes.size <= 1_500_000) {
                    val tmp = File(imgCacheDir, "$hash.bin.tmp")
                    FileOutputStream(tmp).use { it.write(rawBytes) }
                    tmp.renameTo(binFile)
                    mimeFile.writeText(contentType)
                    trimImageCacheLru()
                }
                WebResourceResponse(
                    contentType,
                    null,
                    200,
                    "OK",
                    corsHeaders(),
                    ByteArrayInputStream(rawBytes)
                )
            } finally {
                conn.disconnect()
            }
        } catch (_: Exception) {
            null
        }
    }

    private fun trimImageCacheLru() {
        try {
            val files = imgCacheDir.listFiles()?.filter { it.isFile && !it.name.endsWith(".tmp") } ?: return
            var total = files.sumOf { it.length() }
            if (total <= maxCacheBytes) return
            val sorted = files.filter { !it.name.endsWith(".mime") }.sortedBy { it.lastModified() }
            for (f in sorted) {
                if (total <= maxCacheBytes) break
                val sz = f.length()
                if (f.delete()) {
                    total -= sz
                    val mimeSibling = File(imgCacheDir, f.nameWithoutExtension + ".mime")
                    if (mimeSibling.exists()) {
                        total -= mimeSibling.length()
                        mimeSibling.delete()
                    }
                }
            }
        } catch (_: Exception) {
        }
    }

    @Suppress("DEPRECATION")
    private fun currentVersionCode(): Long {
        return try {
            val info = packageManager.getPackageInfo(packageName, 0)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) info.longVersionCode else info.versionCode.toLong()
        } catch (_: Exception) {
            0L
        }
    }

    private fun checkForUpdates(manual: Boolean) {
        Thread {
            try {
                val conn = (URL(versionUrl).openConnection() as HttpURLConnection).apply {
                    connectTimeout = 5000
                    readTimeout = 5000
                    useCaches = false
                    setRequestProperty("Cache-Control", "no-cache")
                }
                val text = try {
                    if (conn.responseCode !in 200..299) {
                        if (manual) {
                            runOnUiThread {
                                Toast.makeText(
                                    this,
                                    if (isSpanish()) "No se pudo comprobar actualizaciones" else "Could not check for updates",
                                    Toast.LENGTH_SHORT
                                ).show()
                            }
                        }
                        return@Thread
                    }
                    conn.inputStream.bufferedReader().use { it.readText() }
                } finally {
                    conn.disconnect()
                }

                val json = JSONObject(text)
                val remoteCode = json.optLong("versionCode", 0L)
                val remoteName = json.optString("versionName", "")
                val apkUrl = json.optString(
                    "apkUrl",
                    "https://github.com/Rio77/RandomDex/releases/latest/download/RandomDex-V2.apk"
                )
                val notes = if (isSpanish()) {
                    json.optString("notesEs", "")
                } else {
                    json.optString("notesEn", "")
                }
                val installedCode = currentVersionCode()

                if (remoteCode > installedCode) {
                    runOnUiThread {
                        if (isFinishing || isDestroyed) return@runOnUiThread
                        val title = if (isSpanish()) {
                            "Nueva versión disponible ($remoteName)"
                        } else {
                            "New version available ($remoteName)"
                        }
                        val body = if (notes.isNotBlank()) {
                            notes
                        } else if (isSpanish()) {
                            "Hay una actualización de RandomDex lista para instalar."
                        } else {
                            "A RandomDex update is ready to install."
                        }
                        AlertDialog.Builder(this)
                            .setTitle(title)
                            .setMessage(body)
                            .setPositiveButton(if (isSpanish()) "Actualizar" else "Update") { _, _ ->
                                startApkUpdate(apkUrl)
                            }
                            .setNegativeButton(if (isSpanish()) "Más tarde" else "Later", null)
                            .show()
                    }
                } else if (manual) {
                    runOnUiThread {
                        Toast.makeText(
                            this,
                            if (isSpanish()) "Ya tienes la última versión" else "You are on the latest version",
                            Toast.LENGTH_SHORT
                        ).show()
                    }
                }
            } catch (_: Exception) {
                if (manual) {
                    runOnUiThread {
                        Toast.makeText(
                            this,
                            if (isSpanish()) "Sin conexión para buscar actualizaciones" else "Offline — cannot check updates",
                            Toast.LENGTH_SHORT
                        ).show()
                    }
                }
            }
        }.start()
    }

    private fun startApkUpdate(apkUrl: String) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && !packageManager.canRequestPackageInstalls()) {
            Toast.makeText(
                this,
                if (isSpanish()) "Permite instalar apps desconocidas y vuelve a tocar Actualizar"
                else "Allow unknown app installs, then tap Update again",
                Toast.LENGTH_LONG
            ).show()
            try {
                val intent = Intent(
                    Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                    Uri.parse("package:$packageName")
                )
                startActivity(intent)
            } catch (_: Exception) {
            }
            return
        }

        Toast.makeText(
            this,
            if (isSpanish()) "Descargando actualización..." else "Downloading update...",
            Toast.LENGTH_SHORT
        ).show()

        Thread {
            try {
                val updatesDir = File(cacheDir, "updates").apply { if (!exists()) mkdirs() }
                val outFile = File(updatesDir, "RandomDex-V2.apk")
                if (outFile.exists()) outFile.delete()

                val conn = (URL(apkUrl).openConnection() as HttpURLConnection).apply {
                    connectTimeout = 15000
                    readTimeout = 30000
                    instanceFollowRedirects = true
                }
                try {
                    if (conn.responseCode !in 200..299) {
                        throw IllegalStateException("HTTP ${conn.responseCode}")
                    }
                    conn.inputStream.use { input ->
                        FileOutputStream(outFile).use { output ->
                            input.copyTo(output)
                        }
                    }
                } finally {
                    conn.disconnect()
                }

                runOnUiThread {
                    val uri = FileProvider.getUriForFile(
                        this,
                        "$packageName.fileprovider",
                        outFile
                    )
                    val installIntent = Intent(Intent.ACTION_VIEW).apply {
                        setDataAndType(uri, "application/vnd.android.package-archive")
                        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
                    }
                    startActivity(installIntent)
                }
            } catch (e: Exception) {
                runOnUiThread {
                    Toast.makeText(
                        this,
                        if (isSpanish()) "Error al descargar APK: ${e.message}" else "APK download failed: ${e.message}",
                        Toast.LENGTH_LONG
                    ).show()
                }
            }
        }.start()
    }

    inner class AndroidBridge {
        @JavascriptInterface
        fun setOfflineImageCache(enabled: Boolean) {
            offlineImageCacheEnabled = enabled
            getSharedPreferences(prefsName, MODE_PRIVATE)
                .edit()
                .putBoolean(prefOfflineImg, enabled)
                .apply()
        }

        @JavascriptInterface
        fun isOfflineImageCacheEnabled(): Boolean = offlineImageCacheEnabled

        @JavascriptInterface
        fun getImageCacheStatsJson(): String {
            return try {
                val files = imgCacheDir.listFiles()?.filter { it.isFile && !it.name.endsWith(".tmp") }
                    ?: emptyList()
                val count = files.count { !it.name.endsWith(".mime") }
                val bytes = files.sumOf { it.length() }
                "{\"count\":$count,\"bytes\":$bytes}"
            } catch (_: Exception) {
                "{\"count\":0,\"bytes\":0}"
            }
        }

        @JavascriptInterface
        fun clearOfflineImageCache() {
            try {
                imgCacheDir.listFiles()?.forEach { it.delete() }
                runOnUiThread {
                    Toast.makeText(
                        this@MainActivity,
                        if (isSpanish()) "Caché de imágenes vaciada" else "Image cache cleared",
                        Toast.LENGTH_SHORT
                    ).show()
                }
            } catch (_: Exception) {
            }
        }

        @JavascriptInterface
        fun checkForUpdatesManual() {
            checkForUpdates(manual = true)
        }

        @JavascriptInterface
        fun savePngBase64(filename: String, dataUrl: String) {
            try {
                val safeName = filename.replace(Regex("[^a-zA-Z0-9._-]"), "-")
                    .ifBlank { "randomdex-blueprint.png" }
                val base64 = dataUrl.substringAfter("base64,", dataUrl)
                val bytes = Base64.decode(base64, Base64.DEFAULT)

                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                    val values = ContentValues().apply {
                        put(MediaStore.Downloads.DISPLAY_NAME, safeName)
                        put(MediaStore.Downloads.MIME_TYPE, "image/png")
                        put(MediaStore.Downloads.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS)
                    }
                    val uri: Uri? = contentResolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
                    if (uri != null) {
                        contentResolver.openOutputStream(uri)?.use { it.write(bytes) }
                    } else {
                        throw IllegalStateException("Cannot create download entry")
                    }
                } else {
                    @Suppress("DEPRECATION")
                    val dir = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS)
                    if (!dir.exists()) dir.mkdirs()
                    FileOutputStream(File(dir, safeName)).use { it.write(bytes) }
                }

                runOnUiThread {
                    Toast.makeText(
                        this@MainActivity,
                        "PNG saved to Downloads/$safeName",
                        Toast.LENGTH_LONG
                    ).show()
                }
            } catch (e: Exception) {
                runOnUiThread {
                    Toast.makeText(
                        this@MainActivity,
                        "Failed to save PNG: ${e.message}",
                        Toast.LENGTH_LONG
                    ).show()
                }
            }
        }
    }
}
