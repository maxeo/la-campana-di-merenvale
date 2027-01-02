package it.merenvale.gioco

import android.content.res.Configuration
import android.graphics.Color
import android.os.Bundle
import android.system.Os
import android.view.View
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  private var voce: Voce? = null

  override fun onCreate(savedInstanceState: Bundle?) {
    // solo nelle prove (avventura-rust/app/prove/android.mjs): le stesse variabili che su Windows si danno al programma
    if (BuildConfig.DEBUG) for (n in listOf("MERENVALE_APP_GITHUB", "MERENVALE_APP_CONTENUTI")) intent.getStringExtra(n)?.let { Os.setenv(n, it, true) }
    Risorse.copia(this) // prima di super, che avvia la parte in Rust
    enableEdgeToEdge(SystemBarStyle.dark(Color.TRANSPARENT), SystemBarStyle.dark(Color.TRANSPARENT))
    super.onCreate(savedInstanceState)
    // la pagina sta fra le barre, lontana dalla tacca e sopra la tastiera
    val tutto = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(tutto) { v, i ->
      val m = i.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
      v.setPadding(m.left, m.top, m.right, m.bottom)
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

  /** «Indietro» lo decide la pagina (avventura/telefono.js). Se non ha niente da chiudere il gioco va dietro alle altre app, senza uscire. */
  override fun onWebViewCreate(webView: WebView) {
    voce = Voce(webView).also { webView.addJavascriptInterface(it, "VoceTelefono") }
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() = webView.evaluateJavascript("globalThis.tastoIndietro?.() === true") { if (it != "true") moveTaskToBack(true) }
    })
  }
}
