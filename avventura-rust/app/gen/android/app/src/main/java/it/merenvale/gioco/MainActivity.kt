package it.merenvale.gioco

import android.content.pm.ActivityInfo
import android.content.res.Configuration
import android.graphics.Color
import android.os.Bundle
import android.system.Os
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  private var voce: Voce? = null
  private var pagina: WebView? = null
  /** Si apre sempre dal launcher, che sta di traverso (AndroidManifest.xml). Poi lo dice la pagina. */
  private var launcher = true

  override fun onCreate(savedInstanceState: Bundle?) {
    // solo nelle prove (avventura-rust/app/prove/android.mjs): le stesse variabili che su Windows si danno al programma
    if (BuildConfig.DEBUG) for (n in listOf("MERENVALE_APP_GITHUB", "MERENVALE_APP_CONTENUTI")) intent.getStringExtra(n)?.let { Os.setenv(n, it, true) }
    Risorse.copia(this) // prima di super, che avvia la parte in Rust
    enableEdgeToEdge(SystemBarStyle.dark(Color.TRANSPARENT), SystemBarStyle.dark(Color.TRANSPARENT))
    super.onCreate(savedInstanceState)
    // la pagina sta fra le barre, lontana dalla tacca e sopra la tastiera; nel launcher arriva ai bordi, e sa quanto starne lontana (avventura/launcher.css)
    val tutto = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(tutto) { v, i ->
      val m = i.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
      if (launcher) v.setPadding(0, 0, 0, 0) else v.setPadding(m.left, m.top, m.right, m.bottom)
      if (launcher) bordi(m)
      WindowInsetsCompat.CONSUMED
    }
    barre(resources.configuration)
  }

  override fun onConfigurationChanged(newConfig: Configuration) {
    super.onConfigurationChanged(newConfig)
    barre(newConfig)
  }

  override fun onDestroy() {
    voce?.chiudi()
    super.onDestroy()
  }

  /** Col telefono di traverso l'altezza è poca: l'ora e le notifiche si tolgono, e tornano trascinando dal bordo. */
  private fun barre(c: Configuration) {
    val b = WindowCompat.getInsetsController(window, window.decorView)
    if (c.orientation == Configuration.ORIENTATION_LANDSCAPE) b.hide(WindowInsetsCompat.Type.statusBars()) else b.show(WindowInsetsCompat.Type.statusBars())
  }

  private fun bordi(m: Insets) {
    val d = resources.displayMetrics.density
    val lati = listOf("su" to m.top, "dx" to m.right, "giu" to m.bottom, "sx" to m.left).joinToString("") { (n, px) -> "s.setProperty('--$n','${px / d}px');" }
    pagina?.evaluateJavascript("{const s=document.body.style;$lati}", null)
  }

  /** Il launcher sta solo di traverso, in tutti e due i versi; il gioco segue il telefono. Lo chiama avventura/telefono.js. */
  private inner class Schermo {
    @JavascriptInterface
    fun orizzontale(si: Boolean) = runOnUiThread {
      launcher = si
      requestedOrientation = if (si) ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE else ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
      ViewCompat.requestApplyInsets(findViewById(android.R.id.content))
    }
  }

  /** «Indietro» lo decide la pagina (avventura/telefono.js). Se non ha niente da chiudere il gioco va dietro alle altre app, senza uscire. */
  override fun onWebViewCreate(webView: WebView) {
    pagina = webView
    webView.addJavascriptInterface(Schermo(), "SchermoTelefono")
    voce = Voce(webView).also { webView.addJavascriptInterface(it, "VoceTelefono") }
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() = webView.evaluateJavascript("globalThis.tastoIndietro?.() === true") { if (it != "true") moveTaskToBack(true) }
    })
  }
}
