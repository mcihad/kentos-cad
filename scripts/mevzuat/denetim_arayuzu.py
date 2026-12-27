"""The audit extension's face, written from the stages it audits: its manifest with the ribbon's tab, its panels, and
the module that holds one command for each button. denetim_eklentisi.py writes and checks the files."""

from __future__ import annotations

import importlib.util
import json
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
FOLDER = ROOT / "paket" / "eklentiler" / "mevzuat-denetimi"
sys.path.insert(0, str(FOLDER / "src"))

from mevzuat_denetimi import __version__, forms  # noqa: E402
from mevzuat_denetimi.documents import KINDS  # noqa: E402
from mevzuat_denetimi.project import MEASURES  # noqa: E402
from mevzuat_denetimi.stages import STAGES, TOPICS, WHOLE, scope  # noqa: E402
from mevzuat_denetimi.vocabulary import fold, opening  # noqa: E402


def _builders() -> Any:
    """The panel builders of the SDK, read as a file: they need nothing of KentOS."""
    spec = importlib.util.spec_from_file_location("kentos_ui_panel", ROOT / "python" / "kentos" / "ui_panel.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


ui = _builders()

#: A stage's or a subject's button: its icon and its short name on the ribbon.
BUTTONS = {
    "tam": ("audit", "Tam denetim"),
    "imar": ("site-parcel", "İmar denetimi"),
    "kutle": ("level-up", "Yükseklik ve çıkma"),
    "ortak": ("door-double", "Ortak alanlar"),
    "daire": ("room", "Bağımsız bölümler"),
    "yangin": ("escape-routes", "Yangın ve kaçış"),
    "erisim": ("ramp", "Erişilebilirlik"),
    "otopark": ("parking-table", "Otopark ve sığınak"),
    "dijital": ("digital-rules", "Dijital proje (BIM)"),
    "konu:bahçe": ("parcel", "Yaklaşma mesafeleri"),
    "konu:imar": ("zoning-table", "TAKS, KAKS, kat adedi"),
    "konu:kat yüksekliği": ("room-elevation", "Kat yükseklikleri"),
    "konu:çıkma": ("slab-railing", "Çıkmalar"),
    "konu:çatı": ("roof", "Çatı ve saçak"),
    "konu:kaçış": ("assets/yangin-merdiveni.svg", "Yangın merdiveni"),
    "konu:yangın": ("wall-partition", "Yangın bölmeleri"),
    "konu:sığınak": ("shelter-table", "Sığınak"),
    "konu:otopark": ("parking-table", "Otopark"),
    "konu:giriş": ("door", "Bina girişi"),
    "konu:merdiven": ("stair", "Merdivenler"),
    "konu:asansör": ("assets/asansor.svg", "Asansör"),
    "konu:ışıklık": ("wall-flue", "Işıklık ve baca"),
    "konu:mahal": ("room-modules", "Mahal ölçüleri"),
    "konu:kapı": ("opening-side-auto", "Kapı ve pencere"),
    "konu:katman": ("layers", "Katman adları"),
    "konu:pafta": ("tags-check", "Mahal no ve yazılar"),
    "konu:dosya": ("document", "Dosya adı"),
}
#: The ribbon's tab: the buttons of each group, the large ones first.
LARGE = ("tam", "imar", "konu:kaçış")
GROUPS = (
    ("Denetim", LARGE),
    ("Aşamalar", ("kutle", "ortak", "daire", "yangin", "erisim", "otopark", "dijital")),
    ("Tek konu", ("konu:bahçe", "konu:imar", "konu:kat yüksekliği", "konu:çıkma", "konu:merdiven", "konu:asansör", "konu:mahal", "konu:kapı", "konu:katman", "konu:çatı", "konu:giriş", "konu:ışıklık", "konu:yangın", "konu:otopark", "konu:sığınak", "konu:pafta", "konu:dosya")),
)
#: The commands the panels and the ribbon's last groups run: id, name, the function in commands.py (another module's
#: with its name before it), and what those on the ribbon do.
COMMANDS = (
    ("panel-ac", "Denetim paneli", "open_audit_panel", "Çizimin son denetimini bulgularıyla, resimleriyle ve proje bilgileriyle gösteren paneli açar; yeniden denetlemez."),
    ("cizime-uy", "Öne gelen çizimi göster", "follow_drawing", ""),
    ("denetle", "Denetle", "run_audit", ""),
    ("bilgileri-kaydet", "Proje bilgilerini kaydet", "save_facts", ""),
    ("ayar-kaydet", "Denetim yöntemini kaydet", "save_method", ""),
    ("ajani-dene", "Yapay zekâ ajanını dene", "try_agent", ""),
    ("sonuc-ac", "Denetimi göster", "open_result", ""),
    ("bulgu-suz", "Bulguları süz", "filter_findings", ""),
    ("bulgu-ac", "Bulguyu göster", "open_finding", ""),
    ("yer-ac", "Yerin resmini göster", "open_place", ""),
    ("karar-ver", "Bulguya karar ver", "decide", ""),
    ("rapor-ac", "Rapor al", "open_report_page", "Çizimin son denetiminin (kapsam verilirse onun) raporunu hazırlar: panelin Rapor sayfasını bilgileri dolu olarak açar, PDF oradan yazılır."),
    ("rapor-yaz", "PDF raporu yaz", "write_report", "Çizimin son denetiminin (kapsam verilirse onun) raporunu, işaretli resimleri ve maddeleriyle PDF dosyasına yazar; her denetimin raporu ayrıdır."),
    ("belgeler-ac", "Denetim belgeleri", "open_documents", "Denetimde kullanılan yönetmelikleri gösterir; kurumun yönetmeliği, plan notu ve kendi kuralları buradan eklenir."),
    ("belge-sec", "Belgeyi göster", "open_document", ""),
    ("belge-kullan", "Belgeyi kullan ya da kapat", "switch_document", ""),
    ("belge-ekle", "Belge ekle", "add_document", ""),
    ("belge-kurallari", "Belgenin kurallarını göster", "open_its_rules", ""),
    ("belge-sil", "Belgeyi sil", "remove_document", ""),
    ("oneri-ac", "Önerilen kuralları göster", "proposals:open_page", ""),
    ("oneri-sec", "Önerilen kuralı göster", "proposals:open_line", ""),
    ("oneri-cikar", "Belgeden kural çıkar", "proposals:make", ""),
    ("oneri-onayla", "Kuralı onayla", "proposals:approve", ""),
    ("oneri-duzelt", "Kuralı düzelt", "proposals:correct", ""),
    ("oneri-diger", "Hükümle ne yapılsın?", "proposals:else_with", ""),
    ("kural-olcusu", "Kuralın ölçüsünü seç", "choose_measure", ""),
    ("kural-ekle", "Kural ekle", "add_own_rule", ""),
    ("kural-sil", "Kuralı sil", "remove_own_rule", ""),
    ("kurum-ac", "Kurum ayarları", "open_institution", "Kurumun adı, birimi ve amblemi, denetimin sırası ve kurum paketi."),
    ("kurum-kaydet", "Kurum ayarlarını kaydet", "save_office", ""),
    ("paket-yaz", "Kurum paketini yaz", "write_setup", ""),
    ("paket-al", "Kurum paketini al", "read_setup", ""),
    ("ogrenilen-sil", "Öğrenilenleri sil", "forget_learned", ""),
)


def command_of(id: str) -> str:
    """The command a scope's button runs: “konu:kat yüksekliği” → “denetle-konu-kat-yuksekligi”."""
    return "denetle-" + "-".join("".join(c if c.isalnum() else " " for c in fold(id)).split())


def title_of(id: str) -> str:
    return "Tam denetim" if id == WHOLE.id else f"{scope(id).title} denetimi"


#: What an agent may give an audit: the project's facts the drawing may not write.
FACTS = [*forms.CHOSEN, *forms.TYPED]


#: The commands besides the audits that go by what is written in the panel, and which of it an agent may give them.
GIVEN = {
    "panel-ac": {"panel": "denetim", "inputs": FACTS},
    "rapor-ac": {"panel": "denetim", "inputs": ["kapsam", *forms.REPORT, "denetleyen"]},
    "rapor-yaz": {"panel": "denetim", "inputs": ["kapsam", *forms.REPORT, "denetleyen"]},
}


def about(id: str) -> str:
    """What an audit looks at: its button's tip, and what an agent chooses it by."""
    if id == WHOLE.id:
        return "Projeyi imar durumundan dijital projeye bütün aşamalarda mevzuata göre denetler; aykırı yerleri maddesi, ölçüsü ve plandaki resmiyle gösterir."
    looks = next(s.about for s in STAGES if s.id == id) if id in {s.id for s in STAGES} else next(t.about for t in TOPICS if f"konu:{t.id}" == id)
    return f"{looks}: mevzuata göre denetler, aykırı yerleri maddesi ve ölçüsüyle gösterir."


# ---------------------------------------------------------------- the panels
def _choice(options: dict[str, str]) -> list[Any]:
    return [ui.choice(v, label) for v, label in options.items()]


def audit_panel() -> dict[str, Any]:
    one, two, three = "Denetim", "Sonuçlar", "Rapor"
    audited = f"denetim_secimi != '{forms.NONE}'"
    body = [
        ui.select("kapsam", "Ne denetlensin", [ui.choice(v, label) for v, label in forms.subjects()], value=WHOLE.id, tab=one),
        ui.text("Projeyi seçtiğiniz konuda mevzuata göre denetler; bulguları planın resminde işaretler, çizime dokunmaz.", id="belge_sozu", tab=one),
        ui.button("denetle", "Denetle", "denetle", primary=True, tab=one),
        # Never shown: which drawing the panel was filled for, so that no other one is given its facts.
        ui.text_field("cizim", "Çizim", visible_when="cizim = '-'", tab=one),
        ui.section("Proje bilgileri", id="bilgiler", collapsed=True, tab=one),
        ui.text("Çizimde yazanlar denetlenirken okunur. Buraya yazdığınız, çizimde yazandan önce gelir.", id="okunan", tab=one),
    ]
    for id, (name, choices) in forms.CHOSEN.items():
        body.append(ui.select(id, name, [ui.choice(forms.NONE, "Çizimde yazan"), *(ui.choice(c, c) for c in choices)], value=forms.NONE, tab=one))
    numbers = list(forms.TYPED.items())
    for n, (id, (name, unit)) in enumerate(numbers):
        body.append(ui.number_field(id, name, min=0, unit=unit or None, tab=one, row=f"olcu{n // 2}"))
    body += [
        ui.button("bilgi_kaydet", "Bilgileri kaydet", "bilgileri-kaydet", tab=one),
        ui.section("Yöntem", id="yontem_bolumu", collapsed=True, tab=one),
        ui.select("yontem", "Denetleyen", _choice(forms.WAYS), value="once-kural", on_change="ayar-kaydet", tab=one),
        ui.checkbox("derin", "Hazır kuralı olmayan hükümleri de yapay zekâya sor", on_change="ayar-kaydet", visible_when="yontem != 'kural'", tab=one),
        ui.text("Yapay zekâ, KentOS'un Yapay zekâ ayarlarında seçtiğiniz ajandır. Ajan yoksa hazır kurallar yine çalışır.", visible_when="yontem != 'kural'", tab=one),
        ui.button("dene", "Ajanı dene", "ajani-dene", visible_when="yontem != 'kural'", tab=one),
        ui.select("denetim_secimi", "Denetim", [ui.choice(forms.NONE, "Henüz denetim yapılmadı")], value=forms.NONE, on_change="sonuc-ac", tab=two),
        ui.select("goster", "Göster", [ui.choice(v, label) for v, (label, _) in forms.SHOWN.items()], value="sorun", on_change="bulgu-suz", visible_when=audited, tab=two),
        ui.text("Denetlenince bulgular burada listelenir.", id="sonuc_sozu", tab=two),
        ui.button("karar", "Karar ver…", "karar-ver", visible_when=audited, tab=two, row="is"),
        ui.button("rapora", "Rapor al…", "rapor-ac", visible_when=audited, tab=two, row="is"),
        ui.tree("bulgular", ["Aşama"], label="Bulgular", on_select="bulgu-ac", visible_when=audited, tab=two),
        ui.image("resim", label="Plandaki yeri", height=300, alt="Seçilen bulgunun yeri planın resminde kırmızıyla işaretlenir.", visible_when=audited, tab=two),
        ui.card("hukum", title="hüküm", tag="durum", label="Hüküm", visible_when=audited, tab=two),
        ui.table("yerler", label="Yerler", on_select="yer-ac", visible_when=audited, tab=two),
        ui.text("Rapor, Sonuçlar'da seçili denetimindir.", id="rapor_sozu", tab=three),
        ui.text("Denetlenince sonucu burada özetlenir.", id="rapor_ozeti", tab=three),
        ui.text_field("proje", "Proje", tab=three),
        ui.text_field("yer", "Yer", placeholder="İl, ilçe, mahalle", tab=three, row="yeri"),
        ui.text_field("parsel", "Ada / parsel", tab=three, row="yeri"),
        ui.text_field("muellif", "Proje müellifi", tab=three, row="kisiler"),
        ui.text_field("denetleyen", "Denetleyen", tab=three, row="kisiler"),
        ui.text_field("aciklama", "Not", tab=three),
        ui.file_picker("dosya", "PDF dosyası", filters=[ui.file_filter("PDF", "pdf")], save=True, default_name="mevzuat-denetimi.pdf", tab=three),
        ui.checkbox("yazinca_ac", "Yazınca aç", value=True, tab=three),
        ui.button("rapor", "PDF raporu yaz", "rapor-yaz", primary=True, tab=three),
    ]
    return ui.panel("Mevzuat denetimi", body, on_document="cizime-uy")


def documents_panel() -> dict[str, Any]:
    one, two, offers, three = "Belgeler", "Belge ekle", "Öneriler", "Kendi kuralım"
    first, new = "cekme_mesafesi", f"yerine = '{forms.NONE}'"
    return ui.panel(
        "Denetim belgeleri",
        [
            ui.text("Denetim, kullanılan belgelerin hükümlerine göre yapılır. Aynı konuda önce plan ve plan notu, sonra belediyenin yönetmeliği, sonra genel yönetmelik geçer.", tab=one),
            ui.button("kullan", "Kullan / kapat", "belge-kullan", tab=one, row="is"),
            ui.button("kurallari", "Kuralları…", "belge-kurallari", tab=one, row="is"),
            ui.button("sil", "Sil…", "belge-sil", tab=one, row="is"),
            ui.table("belgeler", label="Belgeler", on_select="belge-sec", tab=one),
            ui.card("belge", label="Seçili belge", title="ad", tag="kullanım", tab=one),
            ui.text("Kurumunuzun yönetmeliğini, plan notunu ya da meclis kararını ekleyin: hükümlerine ayrılır ve sonraki denetimlerde kullanılır. Taranmış (resim) PDF okunmaz.", tab=two),
            ui.select("yerine", "Ne ekleniyor?", [ui.choice(forms.NONE, "Yeni belge")], value=forms.NONE, tab=two),
            ui.text("Belgenin yeni metni eskisinin yerine geçer: değişmeyen hükümlerin onaylı kuralları durur, yalnız yeni ve değişen hükümler yeniden okunur.", visible_when=f"yerine != '{forms.NONE}'", tab=two),
            ui.file_picker("dosya", "Dosya", filters=[ui.file_filter("Belge", "pdf", "docx", "txt")], tab=two),
            ui.text_field("ad", "Adı", placeholder="Merkez İmar Planı Notları", visible_when=new, tab=two),
            ui.text_field("kisa", "Kısa adı", placeholder="Raporda görünen ad: Plan notu", visible_when=new, tab=two),
            ui.select("belge_turu", "Türü", _choice(KINDS), value="yerel", visible_when=new, tab=two),
            ui.date_field("tarih", "Tarihi", tab=two),
            ui.checkbox("siniflandir", "Yapay zekâ okusun: hükümleri konularına ayırır, ölçülü olanlardan kural önerir (bir kez)", value=True, tab=two),
            ui.button("ekle", "Belgeyi ekle", "belge-ekle", primary=True, tab=two),
            ui.select("oneri_belgesi", "Belge", [ui.choice(forms.NONE, "Belge yok")], value=forms.NONE, on_change="oneri-ac", tab=offers),
            ui.text("Yapay zekâ belgenizin ölçülü hükümlerinden kural çıkarır; onayladığınız kural her denetimde aynı uygulanır.", id="oneri_sozu", tab=offers),
            ui.button("cikar", "Kuralları çıkar", "oneri-cikar", tab=offers),
            ui.select("oneri_goster", "Göster", [ui.choice(k, title) for k, (title, _) in forms.PROPOSALS_SHOWN.items()], value=next(iter(forms.PROPOSALS_SHOWN)), on_change="oneri-ac", tab=offers),
            ui.button("onayla", "Onayla", "oneri-onayla", primary=True, tab=offers, row="oneri"),
            ui.button("duzelt", "Düzelt…", "oneri-duzelt", tab=offers, row="oneri"),
            ui.button("diger", "Diğer…", "oneri-diger", tab=offers, row="oneri"),
            ui.card("oneri", label="Seçili kural", title="ad", tag="durum", tab=offers),
            ui.table("oneriler", label="Kurallar", on_select="oneri-sec", tab=offers),
            ui.text("Ölçüsü belli bir kural, belge ve yapay zekâ gerektirmeden denetlenir.", tab=three),
            ui.text_field("kural_adi", "Kuralın adı", placeholder="Ortak merdiven kolu genişliği", tab=three),
            ui.select("konu", "Konusu", [ui.choice(t.id, t.title) for t in TOPICS], value="bahçe", tab=three),
            ui.select("olcu", "Ölçüsü", [ui.choice(m.name, m.title) for m in MEASURES.values()], value=first, on_change="kural-olcusu", tab=three),
            ui.text(f"{opening(MEASURES[first].about)} (m).", id="olcu_sozu", tab=three),
            ui.select("tur", "Neyin", [ui.choice(forms.NONE, "Hepsi")], value=forms.NONE, tab=three),
            ui.select("kosul", "Koşul", _choice(forms.LIMITS), value="en az", tab=three),
            ui.text_field("sinir", "Sınır", placeholder="3,50 ya da 3,00 + 0,50 × (kat adedi − 4)", tab=three),
            ui.text_field("ust_sinir", "Üst sınır", visible_when="kosul = 'arasında'", tab=three),
            ui.select("ne_zaman", "Nerede geçerli", _choice(forms.WHERE), value=forms.NONE, tab=three),
            ui.text_field("ek_kosul", "Başka koşul (varsa)", placeholder="kat adedi > 4, parsel alanı 250-600", tab=three),
            ui.text_field("dayanak", "Dayanağı", placeholder="Belediye Meclisi 5.3.2026/42", tab=three),
            ui.button("kural_ekle", "Kuralı ekle", "kural-ekle", primary=True, tab=three, row="kural"),
            ui.button("kural_sil", "Seçileni sil", "kural-sil", tab=three, row="kural"),
            ui.table("kurallar", label="Kurumun kuralları", tab=three),
        ],
    )


def institution_panel() -> dict[str, Any]:
    one, two = "Kurum", "Paket"
    return ui.panel(
        "Kurum ayarları",
        [
            ui.text("Raporların başında görünür.", tab=one),
            ui.text_field("kurum_adi", "Kurumun adı", placeholder="Örnek Belediyesi", tab=one),
            ui.text_field("birim", "Birimi", placeholder="İmar ve Şehircilik Müdürlüğü", tab=one),
            ui.file_picker("amblem_dosyasi", "Amblemi", filters=[ui.file_filter("Resim", "png", "jpg", "jpeg")], tab=one),
            ui.checkbox("kapi", "Tam denetimde imar aykırıysa sonraki aşamalara geçme", tab=one),
            ui.button("kaydet", "Kaydet", "kurum-kaydet", primary=True, tab=one),
            ui.divider(tab=one),
            ui.text("Yapay zekânın yorumladığı hükümler burada saklanır; benzer projede yeniden sorulmaz.", id="ogrenilen_sozu", tab=one),
            ui.button("unut", "Öğrenilenleri sil…", "ogrenilen-sil", tab=one),
            ui.image("amblem", label="Amblem", height=100, alt="Amblem seçilmedi.", tab=one),
            ui.text("Belgeleriniz, kurallarınız, kurum bilgileri ve öğrenilenler tek dosyada kurumun öbür bilgisayarlarına taşınır. Denetlenen projeler pakete girmez.", tab=two),
            ui.file_picker("paket_yeri", "Yazılacak paket", filters=[ui.file_filter("Kurum paketi", "zip")], save=True, default_name="kurum-paketi.zip", tab=two),
            ui.button("yaz", "Paketi yaz", "paket-yaz", tab=two),
            ui.divider(tab=two),
            ui.file_picker("paket_dosyasi", "Alınacak paket", filters=[ui.file_filter("Kurum paketi", "zip")], tab=two),
            ui.button("al", "Paketi al…", "paket-al", tab=two),
        ],
    )


# ---------------------------------------------------------------- the manifest and the buttons' module
def scopes() -> list[str]:
    return [id for id, _ in forms.subjects()]


def buttons_module() -> str:
    lines = [
        '"""One command for each thing that is audited on its own: a button of the ribbon. Written by',
        'scripts/mevzuat/denetim_eklentisi.py from stages.py; never edited by hand."""',
        "",
        "from __future__ import annotations",
        "",
        "from kentos import ext",
        "",
        "from .commands import pressed",
    ]
    for id in scopes():
        command = command_of(id)
        lines += ["", "", f'@ext.command("{command}")', f"def {command.replace('-', '_')}(ctx: ext.CommandContext) -> ext.CommandResult:", f'    return pressed(ctx, "{id}")']
    return "\n".join(lines) + "\n"


def _items(ids: tuple[str, ...]) -> list[dict[str, Any]]:
    out = []
    for id in ids:
        icon, label = BUTTONS[id]
        out.append({"command": command_of(id), "size": "large" if id in LARGE else "small", "icon": icon, "label": label})
    return out


def ribbon() -> dict[str, Any]:
    panels = [{"label": label, "items": _items(ids)} for label, ids in GROUPS]
    panels[0]["items"].append({"command": "panel-ac", "size": "large", "icon": "panel-right", "label": "Denetim paneli"})
    panels.append({"label": "Rapor", "items": [{"command": "rapor-ac", "size": "large", "icon": "export-pdf", "label": "Rapor al"}]})
    panels.append(
        {
            "label": "Kurum",
            "items": [
                {"command": "belgeler-ac", "size": "large", "icon": "regulation", "label": "Belgeler"},
                {"command": "kurum-ac", "size": "large", "icon": "settings", "label": "Kurum ayarları"},
            ],
        }
    )
    return {"id": "mevzuat", "label": "Mevzuat", "module": "mimari", "panels": panels}


def manifest() -> dict[str, Any]:
    package = "mevzuat_denetimi"
    commands: list[dict[str, Any]] = [
        {"id": command_of(id), "title": title_of(id), "description": about(id), "panel": "denetim", "inputs": FACTS, "handler": f"{package}.buttons:{command_of(id).replace('-', '_')}"}
        for id in scopes()
    ]
    commands += [{"id": id, "title": title, **({"description": says} if says else {}), **GIVEN.get(id, {}), "handler": f"{package}.{name if ':' in name else f'commands:{name}'}"} for id, title, name, says in COMMANDS]
    missing = set(BUTTONS) ^ set(scopes())
    if missing:
        raise SystemExit(f"BUTTONS ile stages.py ayrı: {sorted(missing)}")
    return {
        "format": "kentos.extension",
        "schemaVersion": 1,
        "id": "tr.kentos.mevzuat-denetimi",
        "version": __version__,
        "name": "Mevzuat Denetimi",
        "icon": "assets/mevzuat.svg",
        "summary": "Mimari projeyi imar ve yapı mevzuatına göre aşama aşama denetler, aykırı yerleri planın resminde işaretler, PDF raporu yazar.",
        "description": "Projeyi imar durumundan başlayarak aşama aşama denetler: yaklaşma mesafeleri, yükseklik ve çıkmalar, ortak alanlar, bağımsız bölümler, yangın ve kaçış, erişilebilirlik, otopark ve sığınak, dijital proje (BIM) kuralları. Her konu şeritten ayrı denetlenir ve ayrı raporlanır. Kurum kendi yönetmeliğini, plan notunu ve kurallarını ekler; belgelerdeki hükümleri KentOS'ta seçili yapay zekâ ajanı yorumlar, ölçen ve karar veren koddur. Çizime dokunmaz: aykırı yerler planın resminde kırmızıyla gösterilir. Rapor bir ön denetimdir, idarenin kararının yerine geçmez.",
        "authors": ["KentOS"],
        "publisherId": "kentos",
        "license": "MIT",
        "licenseFile": "LICENSE",
        "changelogFile": "CHANGELOG.md",
        "keywords": ["mevzuat", "imar", "denetim", "yönetmelik", "yangın", "BIM", "rapor"],
        "kind": "vertical",
        "modules": ["mimari"],
        "runtimes": ["desktop"],
        "compatibility": {"sdkProtocol": {"min": 1, "max": 1}, "kentos": {"min": "0.1.0"}, "operatingSystems": ["windows", "macos", "linux"]},
        "python": {"projectFile": "pyproject.toml", "lockFile": "uv.lock"},
        "entrypoints": {
            "commands": commands,
            "panels": [
                {"id": "denetim", "title": "Mevzuat denetimi", "side": "right", "size": 440, "definition": "ui/denetim.panel.json"},
                {"id": "belgeler", "title": "Denetim belgeleri", "side": "right", "size": 400, "definition": "ui/belgeler.panel.json"},
                {"id": "kurum", "title": "Kurum ayarları", "side": "right", "size": 400, "definition": "ui/kurum.panel.json"},
            ],
        },
        "contributions": {"ribbonTabs": [ribbon()]},
        "requestedCapabilities": [
            {"id": "document.read", "scope": "current-project", "reason": "Çizimi okumak, bir kopyasında ölçmek ve resmini almak için. Çizim değiştirilmez."},
            {"id": "ai.agent", "scope": "plugin-owned", "reason": "Belgelerdeki hükümleri KentOS'ta seçtiğiniz yapay zekâ ajanına yorumlatmak için. Ajan yoksa hazır kurallar çalışır."},
            {"id": "ui.panel", "scope": "plugin-owned", "reason": "Denetim, belgeler ve kurum panelleri için."},
            {"id": "ui.ribbonTab", "scope": "plugin-owned", "reason": "Şeritteki Mevzuat sekmesi için."},
            {"id": "files.userSelected", "scope": "user-selected", "reason": "Eklediğiniz yönetmelik, plan notu ve amblemi okumak için."},
            {"id": "files.userSelectedWrite", "scope": "user-selected", "reason": "PDF raporunu ve kurum paketini seçtiğiniz yere yazmak için."},
        ],
    }


def written(value: dict[str, Any]) -> str:
    return json.dumps(value, ensure_ascii=False, indent=2) + "\n"


def files() -> dict[Path, str]:
    return {
        FOLDER / "manifest.json": written(manifest()),
        FOLDER / "ui" / "denetim.panel.json": written(audit_panel()),
        FOLDER / "ui" / "belgeler.panel.json": written(documents_panel()),
        FOLDER / "ui" / "kurum.panel.json": written(institution_panel()),
        FOLDER / "src" / "mevzuat_denetimi" / "buttons.py": buttons_module(),
    }
