package it.merenvale.gioco

import android.os.Bundle
import android.speech.tts.TextToSpeech
import android.speech.tts.UtteranceProgressListener
import android.webkit.JavascriptInterface
import android.webkit.WebView
import org.json.JSONArray
import org.json.JSONObject
import java.util.Locale

/** La voce del dispositivo. Nella WebView di Android le pagine non ce l'hanno: avventura/telefono.js le dà gli stessi comandi del browser, e qui c'è chi parla. */
class Voce(private val pagina: WebView) : UtteranceProgressListener() {
  @Volatile private var pronta = false
  private val tts: TextToSpeech = TextToSpeech(pagina.context.applicationContext) { pronta = it == TextToSpeech.SUCCESS; dice("voci", "") }

  init { tts.setOnUtteranceProgressListener(this) }

  private fun dice(che: String, id: String, da: Int = 0) { pagina.post { pagina.evaluateJavascript("globalThis.voceTelefono?.('$che', '$id', $da)", null) } }

  /** Le voci che parlano senza rete: il testo del gioco non esce dal telefono. */
  @JavascriptInterface
  fun voci(): String {
    val l = JSONArray()
    if (pronta) for (v in runCatching { tts.voices }.getOrNull().orEmpty()) {
      if (!v.isNetworkConnectionRequired && TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED !in v.features) l.put(JSONObject().put("name", v.name).put("lang", v.locale.toLanguageTag()))
    }
    return l.toString()
  }

  @JavascriptInterface
  fun parla(id: String, testo: String, voce: String, lingua: String, ritmo: Float, tono: Float, volume: Float) {
    val v = tts.voices?.find { it.name == voce }
    if (v != null) tts.voice = v else tts.language = Locale.forLanguageTag(lingua)
    tts.setSpeechRate(ritmo)
    tts.setPitch(tono)
    if (tts.speak(testo, TextToSpeech.QUEUE_ADD, Bundle().apply { putFloat(TextToSpeech.Engine.KEY_PARAM_VOLUME, volume) }, id) != TextToSpeech.SUCCESS) dice("error", id)
  }

  @JavascriptInterface
  fun taci() { tts.stop() }

  fun chiudi() = tts.shutdown()

  override fun onStart(id: String) = dice("start", id)
  override fun onRangeStart(id: String, da: Int, a: Int, quadro: Int) = dice("boundary", id, da)
  override fun onDone(id: String) = dice("end", id)
  @Deprecated("vecchio modo")
  override fun onError(id: String) = dice("error", id)
}
