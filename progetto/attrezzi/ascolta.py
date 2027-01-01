# Riascolta i file audio e scrive che cosa sente: lo usa voci.mjs per trovare parole ripetute, inventate o mancanti.
# Tiene il modello caricato: legge da stdin un percorso per riga e risponde con una riga JSON {testo, parole: [[parola, da, a]…], s} oppure {errore}.
# Modello: lo stesso di Handy (cohere-transcribe-2.0-nano), solo letto. Motore: transcribe.cpp, in progetto/lavori/voci/ascolto.
# Usa la scheda video (circa 500 MB) se c’è posto, altrimenti il processore: più lento, soprattutto a PC carico.
import ctypes, glob, json, os, subprocess, sys

QUI = os.path.dirname(os.path.abspath(__file__)); ASCOLTO = os.path.join(os.environ.get('MERENVALE_VERO') or os.path.join(QUI, '..', '..'), 'progetto', 'lavori', 'voci', 'ascolto')
ctypes.windll.kernel32.SetPriorityClass(ctypes.c_void_p(-1), 0x40)  # priorità bassa
sys.path.insert(0, os.path.join(ASCOLTO, 'python')); sys.stdout.reconfigure(encoding='utf-8'); sys.stdin.reconfigure(encoding='utf-8')
os.environ['TRANSCRIBE_LIBRARY'] = os.path.abspath(glob.glob(os.path.join(ASCOLTO, 'motore', '*', 'transcribe.dll'))[0])
import numpy as np  # noqa: E402
import transcribe_cpp  # noqa: E402

MODELLO = glob.glob(os.path.expanduser('~/.cache/huggingface/hub/models--handy-computer--cohere-transcribe-2.0-nano-gguf/snapshots/*/*Q8_0.gguf'))[0]


def suono(f):
    p = subprocess.run(['ffmpeg', '-v', 'error', '-threads', '1', '-i', f, '-f', 'f32le', '-ac', '1', '-ar', '16000', '-'], capture_output=True, creationflags=0x08000000)
    if p.returncode: raise RuntimeError(p.stderr.decode('utf-8', 'replace')[:200])
    return np.frombuffer(p.stdout, np.float32)


def libera():
    try: return int(subprocess.run(['nvidia-smi', '--query-gpu=memory.free', '--format=csv,noheader,nounits'], capture_output=True, text=True, timeout=10, creationflags=0x08000000).stdout.split()[0])
    except Exception: return 0


def carica():
    if libera() > 900:
        try: return transcribe_cpp.Model(MODELLO, backend='vulkan')
        except Exception: pass
    return transcribe_cpp.Model(MODELLO, backend='cpu')


with carica() as m, m.session(n_threads=2 if 'vulkan' in m.backend.lower() else 4) as s:
    print(json.dumps({'pronto': m.backend}), flush=True)
    for riga in sys.stdin:
        if not riga.strip(): continue
        try:
            x = suono(riga.strip()); r = s.run(x, language='it', timestamps='word', transcript_style='verbatim')  # «clean» toglierebbe proprio le ripetizioni
            o = {'testo': r.text.strip(), 'parole': [[w.text.strip(), w.t0_ms, w.t1_ms] for w in r.words], 's': round(len(x) / 16000, 2)}
        except Exception as e: o = {'errore': f'{type(e).__name__}: {e}'}
        print(json.dumps(o, ensure_ascii=False), flush=True)
