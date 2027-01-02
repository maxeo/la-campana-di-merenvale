package it.merenvale.gioco

import android.content.Context
import java.io.File

/** Le risorse del programma stanno chiuse nell'APK, ma la parte in Rust legge file veri: si copiano fuori una volta per ogni versione installata. */
object Risorse {
  fun copia(c: Context) {
    val pronte = File(c.dataDir, "programma")
    val questa = c.packageManager.getPackageInfo(c.packageName, 0).lastUpdateTime.toString()
    if (File(pronte, "versione").run { exists() && readText() == questa }) return
    // il pacco dell'aggiornamento appena installato non serve più
    File(c.filesDir, "aggiornamento").deleteRecursively()
    // accanto, e al suo posto solo intere: se ci si ferma a metà si ricomincia
    val nuove = File(c.dataDir, "programma.nuovo")
    nuove.deleteRecursively()
    cartella(c, "avventura", File(nuove, "avventura"))
    File(nuove, "versione").writeText(questa)
    pronte.deleteRecursively()
    check(nuove.renameTo(pronte)) { "Non riesco a preparare i file del gioco." }
  }

  private fun cartella(c: Context, da: String, a: File) {
    a.mkdirs()
    for (n in c.assets.list(da).orEmpty()) {
      val f = File(a, n)
      // di un file l'elenco è vuoto
      if (c.assets.list("$da/$n").isNullOrEmpty()) c.assets.open("$da/$n").use { x -> f.outputStream().use { x.copyTo(it) } } else cartella(c, "$da/$n", f)
    }
  }
}
