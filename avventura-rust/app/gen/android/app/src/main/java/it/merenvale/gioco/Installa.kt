package it.merenvale.gioco

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import androidx.core.content.FileProvider
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin
import java.io.File

@InvokeArg
class Nuova {
  lateinit var file: String
}

/** L'ultimo passo di un aggiornamento (src/telefono.rs). Android chiede conferma a chi gioca, e accetta solo un APK con la stessa chiave. */
@TauriPlugin
class Installa(private val activity: Activity) : Plugin(activity) {
  @Command
  fun installa(invoke: Invoke) {
    val u = FileProvider.getUriForFile(activity, "${activity.packageName}.fileprovider", File(invoke.parseArgs(Nuova::class.java).file))
    try {
      activity.startActivity(Intent(Intent.ACTION_VIEW).setDataAndType(u, "application/vnd.android.package-archive").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION))
      invoke.resolve()
    } catch (e: ActivityNotFoundException) {
      invoke.reject("Su questo dispositivo manca l’installatore.")
    }
  }
}
