# Figure e sagome trasparenti: progetto/originali/figure/<nome>.png -> avventura/img/<nome>.avif e avventura/img/sagome/<nome>.avif
#   python sagome.py fai nome ...       ritaglia (senza nomi: tutte quelle che mancano o sono più vecchie dell'originale)
#   python sagome.py vedi nome ...      controllo a grandezza vera su fondo scuro e su piazza.jpg, in progetto/lavori/sagome-prove
#   python sagome.py vuoti nome         numera i vuoti chiusi trovati (rosso = tolto, blu = tenuto)
#   python sagome.py foglio             progetto/lavori/sagome.png
#   ATTENZIONE: alba*, contadina*, scheletro, armatura-animata, bandito, murena, tea e balestriere hanno il ritaglio curato a mano (progetto/originali/sagome): rifarli con «fai» buca i vestiti.
import glob, os, sys
import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage as nd

cv2.setNumThreads(1)
BASE = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
IMG, LAV = os.path.join(BASE, 'avventura', 'img'), os.path.join(BASE, 'progetto', 'lavori')
FIG, SAG, PROVE = os.path.join(BASE, 'progetto', 'originali', 'figure'), os.path.join(IMG, 'sagome'), os.path.join(LAV, 'sagome-prove')
PRIMA = ['tessa', 'tea', 'bastiano', 'sera', 'fenwald', 'pizzik', 'hilde', 'renzo']
# Zone segnate a mano: riquadri (x1, y1, x2, y2) o poligoni [(x, y), ...]. Una macchia conta se sta per metà nella zona.
# pieno: mai bucare; vuoti: fessure piccole o sfumate da togliere; rete: maglie, si toglie ogni punto simile al fondo;
# ombra: si toglie anche l'ombra a terra, fermandosi al contorno nero.
RITOCCHI = {
 'tessa': {'pieno': [(300, 90, 470, 420), (440, 330, 600, 525)], 'vuoti': [(505, 535, 560, 610)],
           'rete': [(505, 572, 524, 608), [(606, 435), (725, 560), (725, 768), (562, 768), (512, 660), (575, 682), (606, 670), (642, 635), (642, 575), (618, 480)], (482, 180, 512, 255), (447, 236, 490, 258), (285, 160, 305, 215)]},
 'tea': {'pieno': [(300, 30, 470, 260), [(285, 380), (455, 380), (484, 540), (484, 768), (232, 768), (288, 590), (275, 540), (262, 440)]],
         'vuoti': [(580, 605, 608, 672), (222, 630, 240, 768), (478, 480, 532, 600), (268, 530, 290, 605)]},
 'elio': {'pieno': [(290, 90, 400, 200)], 'rete': [[(450, 140), (600, 140), (600, 285), (450, 285)]]},
 'nuto': {'pieno': [(370, 470, 515, 705)]},
 'bastiano': {'pieno': [(0, 0, 768, 768)]},
 'sera': {'pieno': [[(280, 180), (460, 180), (456, 400), (466, 420), (505, 570), (265, 570), (300, 420), (305, 300)], (240, 800, 540, 1010)],
          'vuoti': [(458, 300, 482, 400), (468, 385, 512, 515), (505, 540, 530, 575), (330, 90, 350, 180)],
          'rete': [[(285, 428), (294, 432), (288, 455), (284, 474), (272, 498), (268, 513), (261, 513), (263, 500), (274, 470)]]},
 'figlia': {'rete': [(285, 8, 492, 66), (285, 60, 341, 192), (415, 60, 492, 192), (250, 490, 266, 542), (374, 572, 392, 602), (345, 160, 353, 170)]},
 'esattore': {'rete': [(286, 408, 301, 436), (318, 46, 330, 60)]},
 'hilde': {'rete': [(470, 178, 484, 208), (555, 655, 568, 678)], 'vuoti': [(555, 605, 585, 665)]},
 'cordaio': {'pieno': [(320, 40, 450, 240)], 'rete': [(478, 372, 493, 420), (276, 385, 290, 420), (276, 570, 286, 595), (353, 42, 376, 56), (412, 53, 431, 72), (430, 68, 445, 88), (322, 58, 337, 73)]},
 'fornaia': {'pieno': [(0, 0, 768, 850)]},
 'mercante': {'pieno': [(300, 40, 445, 230), (470, 545, 545, 650)], 'vuoti': [(485, 445, 512, 500)], 'rete': [(282, 390, 296, 412), (488, 410, 505, 452), (382, 670, 394, 692), (452, 122, 466, 138)]},
 'garzone': {'pieno': [(300, 30, 440, 200)], 'rete': [(304, 398, 318, 416), (382, 636, 396, 652)]},
 'coccodrillo': {'pieno': [(40, 240, 340, 350)], 'rete': [(300, 500, 392, 534), (546, 484, 562, 500)]},
 'kaelos': {'pieno': [(300, 104, 470, 240)], 'rete': [(326, 84, 344, 102), (428, 84, 448, 102), (240, 870, 254, 890)]},
 'renzo': {'rete': [(380, 588, 396, 625)]},
 'buttafuori': {'vuoti': [(525, 530, 600, 800), (375, 880, 410, 1024)], 'rete': [(386, 900, 400, 925), (530, 640, 546, 658), (560, 803, 568, 822)]},
 'gatto': {'pieno': [(0, 0, 768, 1024)]},
 'cane': {'pieno': [(0, 0, 768, 1024)], 'vuoti': [(285, 685, 365, 800)]},
 'pellegrino': {'pieno': [(400, 820, 480, 920), (300, 820, 380, 920), (300, 130, 450, 300)]},
 'bottonaia': {'pieno': [(250, 60, 520, 1000), (170, 660, 300, 960)], 'rete': [(268, 80, 295, 180)]},
 'mulo': {'rete': [(535, 580, 640, 720)]},
 'pescatore': {'pieno': [(270, 90, 500, 380), (160, 270, 640, 640)], 'rete': [(343, 738, 366, 778)], 'vuoti': [(375, 740, 425, 800)]},
 'mina': {'pieno': [(290, 40, 500, 680)], 'rete': [(476, 170, 498, 232), (464, 198, 480, 226), [(488, 528), (495, 542), (500, 556), (494, 590), (489, 590)]], 'vuoti': [(348, 228, 378, 264), (418, 222, 436, 260), (456, 405, 476, 480)]},
 'giusto': {'pieno': [(0, 100, 768, 1000)], 'vuoti': [(664, 500, 692, 610)]},
 'bambina': {'pieno': [(290, 110, 460, 270)]},
 'lupo': {'pieno': [(300, 180, 450, 350)]},
 'annegato': {'rete': [(278, 125, 298, 215), (480, 115, 502, 245)]},
 'fenwald': {'pieno': [(300, 60, 470, 560)], 'vuoti': [(195, 600, 260, 960)], 'ombra': [(180, 925, 600, 1000)]},
 'pizzik': {'pieno': [(330, 80, 440, 230)], 'rete': [(215, 590, 280, 655), (500, 590, 555, 655), (275, 400, 312, 470), (460, 400, 495, 470), (370, 600, 390, 640)], 'ombra': [(200, 940, 570, 1010)]},
}


def zona(q, forma):
    z = np.zeros(forma, np.uint8)
    if isinstance(q, tuple):
        z[q[1]:q[3], q[0]:q[2]] = 1
    else:
        cv2.fillPoly(z, [np.array(q, np.int32)], 1)
    return z > 0


def dentro(q, n, tot):
    return nd.mean(zona(q, n.shape), n, range(tot + 1)) > .5


def ritocchi(nome):
    """Le espressioni ereditano i ritocchi della figura base, se non ne hanno di propri."""
    return RITOCCHI.get(nome) or RITOCCHI.get(nome.rsplit('-', 1)[0]) or {}


def fondo(a):
    """Il fondo non è perfettamente unito: si parte dal colore ai bordi e si adatta una superficie dolce a tutto il fondo esterno."""
    b = np.concatenate([a[:6].reshape(-1, 3), a[:200, :6].reshape(-1, 3), a[:200, -6:].reshape(-1, 3)])
    F = np.median(b, 0)
    n, _ = nd.label(np.abs(a - F).max(2) <= 14)
    f = np.isin(n, np.setdiff1d(np.concatenate([n[0], n[:, 0], n[:, -1]]), [0]))
    y, x = np.nonzero(nd.binary_erosion(f, iterations=3))
    y, x = y[::37], x[::37]
    base = lambda y, x: np.stack([np.ones_like(x, float), x / 768, y / 768, (x / 768) ** 2, (y / 768) ** 2, x * y / 768 ** 2], -1)
    c = np.linalg.lstsq(base(y, x), a[y, x], rcond=None)[0]
    Y, X = np.mgrid[:a.shape[0], :a.shape[1]]
    return (base(Y, X) @ c).astype(np.float32)


def analizza(nome):
    a = np.asarray(Image.open(os.path.join(FIG, nome + '.png')).convert('RGB')).astype(np.float32)
    r, F = ritocchi(nome), fondo(a)
    d = np.abs(a - F).max(2)
    vicino = d <= 14
    n, tot = nd.label(vicino)
    bordo = set(np.unique(np.concatenate([n[0], n[:, 0], n[:, -1]]))) - {0}
    area = nd.sum_labels(np.ones_like(d), n, range(tot + 1))
    # scarto medio dal fondo, canale per canale: dentro un vuoto vero è quasi zero, sulla stoffa chiara no
    scarto = np.max([np.abs(nd.mean(a[..., c] - F[..., c], n, range(tot + 1))) for c in range(3)], 0)
    togli = np.zeros(tot + 1, bool)
    elenco = []
    for i in range(1, tot + 1):
        if i in bordo:
            togli[i] = area[i] > 30
        elif area[i] >= 10:
            togli[i] = scarto[i] <= 4.5 and area[i] >= 40
            elenco.append(i)
    vietato = np.zeros(tot + 1, bool)
    for q in r.get('pieno', ()):
        vietato |= dentro(q, n, tot)
    vietato[list(bordo)] = False
    togli &= ~vietato
    vuoto = togli[n]
    largo = d <= 24
    n2, tot2 = nd.label(largo)
    for q in r.get('vuoti', ()):
        vuoto |= (dentro(q, n2, tot2) & (nd.sum_labels(largo, n2, range(tot2 + 1)) >= 25))[n2] & largo
    for q in r.get('rete', ()):
        vuoto |= zona(q, d.shape) & (d <= 48)
    for q in r.get('ombra', ()):
        z = zona(q, d.shape)
        chiaro = nd.maximum_filter(a.mean(2), 3) > 95
        giro = nd.binary_propagation(vuoto & z, mask=(chiaro | vuoto) & z)
        vuoto |= nd.binary_closing(giro, iterations=2) & z & (a.mean(2) > 30) | giro
    return a, F, vuoto, n, togli, elenco, area, scarto


def ritaglia(nome):
    a, F, vuoto, *_ = analizza(nome)
    # si tolgono i granelli rimasti staccati dalla figura
    n, tot = nd.label(~vuoto, np.ones((3, 3)))
    area = nd.sum_labels(np.ones(vuoto.shape), n, range(tot + 1))
    vuoto |= (area < max(60, .002 * area.max()))[n]
    dist = nd.distance_transform_edt(~vuoto)
    # vicino al vuoto il colore è una miscela di inchiostro e fondo: si ricava quanto è inchiostro e si toglie il fondo
    lum = a.sum(2) + np.where(vuoto, 1e4, 0)
    k = 5
    H, W = lum.shape
    p = np.pad(lum, k // 2, constant_values=1e5)
    fin = np.lib.stride_tricks.sliding_window_view(p, (k, k)).reshape(H, W, -1)
    ys, xs = np.nonzero((dist > 0) & (dist <= 2.3))
    j = fin[ys, xs].argmin(1)
    ink = a[np.clip(ys + j // k - k // 2, 0, H - 1), np.clip(xs + j % k - k // 2, 0, W - 1)]
    F = F[ys, xs]
    v = ink - F
    al = np.clip(((a[ys, xs] - F) * v).sum(1) / np.maximum((v * v).sum(1), 1), 0, 1)
    alfa = np.where(vuoto, 0, 1).astype(np.float32)
    alfa[ys, xs] = al
    col = a.copy()
    m = al < .98
    col[ys[m], xs[m]] = np.clip((a[ys[m], xs[m]] - F[m] * (1 - al[m, None])) / np.maximum(al[m, None], .15), 0, 255)
    col[vuoto] = 0
    os.makedirs(SAG, exist_ok=True)
    fuori = np.dstack([col, alfa * 255]).round().astype(np.uint8)
    avif = dict(quality=90, subsampling='4:4:4', speed=4)  # coi colori dimezzati si spengono gli occhi
    Image.fromarray(fuori, 'RGBA').save(os.path.join(SAG, nome + '.avif'), **avif)
    Image.open(os.path.join(FIG, nome + '.png')).convert('RGB').save(os.path.join(IMG, nome + '.avif'), **avif)


def vedi(nome):
    s = Image.open(os.path.join(SAG, nome + '.avif'))
    f = Image.new('RGB', (s.width * 2, s.height), (28, 24, 40))
    p = Image.open(os.path.join(IMG, 'piazza.jpg')).convert('RGB')
    q = max(s.width / p.width, s.height / p.height)
    p = p.resize((round(p.width * q), round(p.height * q)))
    f.paste(p.crop((0, 0, s.width, s.height)), (s.width, 0))
    f.paste(s, (0, 0), s)
    f.paste(s, (s.width, 0), s)
    f.save(os.path.join(PROVE, nome + '.png'))


def vuoti(nome):
    a, F, vuoto, n, togli, elenco, area, scarto = analizza(nome)
    im = a.copy() * .5
    im[vuoto] = (255, 60, 60)
    for i in elenco:
        if not togli[i]:
            im[n == i] = (60, 120, 255)
    im = Image.fromarray(im.astype(np.uint8))
    im.save(os.path.join(PROVE, nome + '-vuoti.png'))
    for i in sorted(elenco, key=lambda i: -area[i])[:40]:
        y, x = (int(q) for q in np.argwhere(n == i)[0])
        print(nome, 'TOLTO ' if togli[i] else 'tenuto', (x, y), int(area[i]), round(float(scarto[i]), 1))


def nomi():
    t = [os.path.basename(p)[:-4] for p in glob.glob(os.path.join(FIG, '*.png'))]
    return [p for p in PRIMA if p in t] + sorted(set(t) - set(PRIMA))


if __name__ == '__main__':
    os.makedirs(PROVE, exist_ok=True)
    cosa, arg = sys.argv[1], sys.argv[2:]
    if cosa == 'fai':
        fatto = lambda k: os.path.exists(q := os.path.join(SAG, k + '.avif')) and os.path.getmtime(q) >= os.path.getmtime(os.path.join(FIG, k + '.png'))
        for k in arg or [k for k in nomi() if not fatto(k)]:
            ritaglia(k)
            print('sagoma', k, flush=True)
    elif cosa == 'foglio':
        v = [k for k in nomi() if os.path.exists(os.path.join(SAG, k + '.avif'))]
        L, col = 260, 8
        f = Image.new('RGB', (col * (L + 10) + 10, -(-len(v) // col) * (L + 34) + 10), (28, 24, 40))
        d, c = ImageDraw.Draw(f), ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf', 16)
        for i, k in enumerate(v):
            s = Image.open(os.path.join(SAG, k + '.avif'))
            s.thumbnail((L, L))
            x, y = 10 + i % col * (L + 10), 10 + i // col * (L + 34)
            f.paste(s, (x + (L - s.width) // 2, y), s)
            d.text((x, y + L + 4), k, 'white', c)
        f.save(os.path.join(LAV, 'sagome.png'))
    else:
        for k in arg:
            {'vedi': vedi, 'vuoti': vuoti}[cosa](k)
