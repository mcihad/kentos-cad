"""The project as the audit sees it: the things measured in the drawing, each with a short name, its values and its
shape on the plan. The rules and the language model both read this and nothing else."""

from __future__ import annotations

from dataclasses import dataclass, field

from .geometry import Box, Point

#: What a value is when the drawing shows more than the rule asks about: a door's drawn opening is wider than its net
#: width, a lift's shaft is wider than its cabin. Such a value can prove a breach, never that the rule is kept.
AT_MOST = "en çok"
#: And the other way round: the building may have more of it than the drawing shows. Such a value can prove that a rule
#: is kept, never that it is broken.
AT_LEAST = "en az"


@dataclass
class Value:
    amount: float
    bound: str = ""
    note: str = ""
    #: What it surely is at least, where the drawing shows more than the rule asks about.
    least: float | None = None


@dataclass
class Shape:
    """What is painted on the picture: an ``area``'s ring, a measured ``line``'s two ends, the ``edge`` it is measured
    from, a ``path`` that is walked, or a ``spot``; what is ``around`` it is not painted, the picture only takes it in."""

    kind: str
    points: list[Point]
    #: The measures it shows, where a thing has more than one; empty: it shows them all.
    of: tuple[str, ...] = ()


@dataclass
class Item:
    id: str
    kind: str
    label: str
    #: What a rule asks for by name: a room's kind, a garden's side, where a door is.
    role: str = ""
    #: The garden a projection stands over, besides its role: “ön”, “yan”, “arka”.
    side: str = ""
    storey: str = ""
    unit: str = ""
    #: What tells the home a room belongs to from every other one, on whichever storey the room is; a shop is none.
    home: str = ""
    part: int = -1
    values: dict[str, Value] = field(default_factory=dict)
    shapes: list[Shape] = field(default_factory=list)
    uids: list[str] = field(default_factory=list)
    #: What is written of it: a room's number.
    words: dict[str, str] = field(default_factory=dict)

    @property
    def place(self) -> str:
        """Where it is, in words: its storey and its flat."""
        return ", ".join(p for p in (self.storey, self.unit) if p)


@dataclass
class Part:
    """One drawing of the sheet: the site plan, a floor plan, a section."""

    kind: str
    title: str
    box: Box
    storeys: list[str] = field(default_factory=list)

    @property
    def storey(self) -> str:
        """The storeys a plan stands for, as they are told of what is on it: “1. kat – 5. kat”."""
        return f"{self.storeys[0]} – {self.storeys[-1]}" if len(self.storeys) > 1 else "".join(self.storeys)


@dataclass(frozen=True)
class Drawn:
    """One object of a layer: which drawing of the sheet it lies in, where, what it is and how its line is drawn."""

    part: int
    box: Box
    kind: str
    uid: str
    line: str


@dataclass
class Layer:
    """A layer as the file has it: its name, what stands on it, how its lines are drawn."""

    name: str
    count: int = 0
    hatches: int = 0
    #: How many of each kind of object: “line” 40, “insert” 6.
    kinds: dict[str, int] = field(default_factory=dict)
    line: str = "continuous"
    color: str = ""
    things: list[Drawn] = field(default_factory=list)
    #: The name it should have, where one was worked out.
    better: str = ""


@dataclass
class File:
    """What the digital project rules read of the file itself, before anything is recognised in it."""

    name: str = ""
    layers: list[Layer] = field(default_factory=list)
    #: The blocks inserted: name, how many times, on which layers.
    blocks: list[tuple[str, int, list[str]]] = field(default_factory=list)
    #: The faces the dimensions write in, each with how many of them.
    fonts: list[tuple[str, int]] = field(default_factory=list)
    #: The hatch patterns with the scales each is used at, and how often.
    patterns: dict[str, dict[float, int]] = field(default_factory=dict)
    #: The layers KentOS's own grids stand on.
    axes: list[str] = field(default_factory=list)


@dataclass(frozen=True)
class Measure:
    name: str
    title: str
    unit: str
    kind: str
    about: str
    #: The kinds a rule may name of it (“yan” of a garden's), where it tells them apart; a room's are ``ROOMS``.
    roles: tuple[str, ...] = ()


_SIDES = ("ön", "yan", "arka")
_STOREYS = ("bodrum kat", "zemin kat", "asma kat", "normal kat")
_EXITS = ("bodrum kat", "zemin kat", "normal kat")
_STAIRS = ("ortak merdiven", "iç merdiven", "yangın merdiveni")
_PROJECTIONS = ("açık", "kapalı", "ön", "yan", "arka", "açık ön", "kapalı ön", "açık yan", "kapalı yan", "açık arka", "kapalı arka")
_PLACES = ("otopark yeri", "engelli yeri", "elektrikli araç yeri")
_RAMPS = ("otopark rampası", "giriş rampası")

MEASURES: dict[str, Measure] = {
    m.name: m
    for m in (
        Measure("cekme_mesafesi", "Bahçe (çekme) mesafesi", "m", "bahçe", "yapı ile parsel sınırı arasındaki en kısa uzaklık; yola bakan her kenar ön bahçedir", _SIDES),
        Measure("mahal_alani", "Mahal net alanı", "m²", "mahal", "mahallin duvarlar arası net alanı"),
        Measure("mahal_dar_kenar", "Mahal dar kenarı", "m", "mahal", "mahallin net dar kenarı; hol ve koridorda genişliği"),
        Measure("mahal_penceresi", "Mahallin pencere genişliği", "m", "mahal", "dış cepheye bakan pencerelerin toplam genişliği; yoksa 0"),
        Measure("mahal_uzunlugu", "Mahallin uzunluğu", "m", "mahal", "yalnız pasajda: net alanının dar kenarına bölümü"),
        Measure("mahal_ic_yuksekligi", "Mahallin iç yüksekliği", "m", "mahal", "mahallin bulunduğu katın kesitten okunan iç yüksekliği"),
        Measure("mahal_cikis_sayisi", "Mahallin çıkış sayısı", "adet", "mahal", "mahalden başka bir mekâna ya da dışarı çıkan kapıların sayısı; tuvalet, banyo ve depo kapıları sayılmaz"),
        Measure("kapi_genisligi", "Kapı genişliği", "m", "kapı", "çizilen kapı açıklığı", ("bina girişi", "daire girişi", "iç kapı", "tuvalet kapısı", "balkon kapısı", "ortak alan kapısı", "otopark kapısı")),
        Measure("kat_yuksekligi", "Kat yüksekliği", "m", "kat", "döşeme üst kotundan döşeme üst kotuna", _STOREYS),
        Measure("ic_yukseklik", "İç yükseklik", "m", "kat", "döşeme üstünden üst döşemenin altına", _STOREYS),
        Measure("merdiven_kol_genisligi", "Merdiven kolu genişliği", "m", "merdiven", "bir kolun genişliği", _STAIRS),
        Measure("sahanlik_genisligi", "Sahanlık genişliği", "m", "merdiven", "merdiven yuvasında kolların bitimindeki sahanlığın (ara sahanlık) derinliği", _STAIRS),
        Measure("kat_sahanligi_genisligi", "Kat sahanlığı genişliği", "m", "merdiven", "kata varılan yerde, kolun ucundan karşı duvara derinlik", _STAIRS),
        Measure("basamak_genisligi", "Basamak genişliği (b)", "m", "merdiven", "basılan yüzeyin derinliği", _STAIRS),
        Measure("basamak_yuksekligi", "Basamak yüksekliği (a)", "m", "merdiven", "rıht yüksekliği", _STAIRS),
        Measure("basamak_formulu", "2a+b", "cm", "merdiven", "iki basamak yüksekliği ile bir basamak genişliğinin toplamı", _STAIRS),
        Measure("kol_basamak_sayisi", "Koldaki basamak sayısı", "adet", "merdiven", "iki sahanlık arasındaki basamakların sayısı", _STAIRS),
        Measure("basamak_farki", "Basamak genişliklerinin farkı", "cm", "merdiven", "merdivenin en geniş ve en dar basamağının farkı; yarım santimetreye kadar fark sayılmaz", _STAIRS),
        Measure("merdiven_cikis_uzakligi", "Merdivenden bina kapısına uzaklık", "m", "merdiven", "zemin katta merdivenin indiği yerden bina kapısına yürünen yol", _STAIRS),
        Measure("merdivene_acilan_asansor", "Merdivene açılan asansör", "adet", "merdiven", "kapısı doğrudan merdiven yuvasına açılan asansörlerin sayısı", _STAIRS),
        Measure("daire_brut_alani", "Daire brüt alanı", "m²", "daire", "dış duvarların dışından, komşu ve ortak duvarların ortasından; balkonlar dışında"),
        Measure("daire_net_alani", "Daire net alanı", "m²", "daire", "dairenin mahallerinin duvarlar arası alanı; balkonlar dışında"),
        Measure("oda_sayisi", "Dairedeki oda sayısı", "adet", "daire", "oturma odası, yatak odaları ve öteki odaların sayısı; mutfak, banyo ve hol sayılmaz"),
        Measure("yatak_odasi_sayisi", "Dairedeki yatak odası sayısı", "adet", "daire", "oturma odası sayılmadan yatak odalarının ve öteki odaların sayısı"),
        Measure("dukkan_brut_alani", "Dükkân brüt alanı", "m²", "dükkân", "dükkânın ve ona açılan mahallerinin brüt alanı"),
        Measure("dukkan_tuvalet_sayisi", "Dükkândaki tuvalet sayısı", "adet", "dükkân", "dükkânın içindeki tuvaletlerin sayısı"),
        Measure("kapiya_uzaklik", "Daire içinde kaçış uzaklığı", "m", "daire", "dairenin en uzak köşesinden dairenin kapısına yürünen yol"),
        Measure("cikisa_uzaklik", "Kapıdan kat çıkışına uzaklık", "m", "daire", "dairenin kapısından merdivene ya da bina dışına yürünen yol", ("konut", "dükkân")),
        Measure("cikisa_tek_yon", "Kapıdan tek yönde kaçış uzaklığı", "m", "daire", "bu yolun başka bir çıkışa sapılamayan bölümü", ("konut", "dükkân")),
        Measure("ulasilan_merdiven_sayisi", "Ulaşılan merdiven sayısı", "adet", "daire", "üst katta dairenin kapısından ulaşılan ortak merdivenlerin sayısı", ("konut", "dükkân")),
        Measure("kullanici_sayisi", "Kullanıcı sayısı", "adet", "dükkân", "net alanın kişi başına düşen alana bölümü"),
        Measure("dis_kapi_sayisi", "Dışarı açılan kapı sayısı", "adet", "dükkân", "dükkânın bina dışına açılan kapılarının sayısı"),
        Measure("dis_kapiya_uzaklik", "Dükkânda kaçış uzaklığı", "m", "dükkân", "dükkânın en uzak köşesinden dışarı açılan kapıya yürünen yol"),
        Measure("merdiven_sayisi", "Kattaki ortak merdiven sayısı", "adet", "kat çıkışı", "kattan inilen ortak merdivenlerin sayısı", _EXITS),
        Measure("kapali_merdiven_sayisi", "Kapalı merdiven yuvası sayısı", "adet", "kat çıkışı", "duvar ve kapıyla çevrili merdiven yuvalarının sayısı", _EXITS),
        Measure("guvenlik_holu_sayisi", "Yangın güvenlik holü sayısı", "adet", "kat çıkışı", "kattaki yangın güvenlik hollerinin sayısı", _EXITS),
        Measure("disari_acilan_merdiven_sayisi", "Doğrudan dışarı açılan merdiven sayısı", "adet", "kat çıkışı", "zemin katta kapısı bina dışına açılan merdivenlerin sayısı", _EXITS),
        Measure("kacis_yonu_boyu", "Kaçış yönündeki boy", "m", "mahal", "yangın güvenlik holünün merdiven kapısına dik ölçüsü"),
        Measure("asansor_dar_kenar", "Asansör dar kenarı", "m", "asansör", "çizilen kabinin, çizilmediyse kuyunun dar kenarı"),
        Measure("asansor_alani", "Asansör alanı", "m²", "asansör", "çizilen kabinin, çizilmediyse kuyunun alanı"),
        Measure("asansor_uzun_kenar", "Asansör uzun kenarı", "m", "asansör", "çizilen kabinin, çizilmediyse kuyunun uzun kenarı"),
        Measure("asansor_kapisi", "Asansör kapısı genişliği", "m", "asansör", "asansörün duvarında çizilen kapı ya da açıklık"),
        Measure("asansor_kapi_kanadi", "Dışa açılan asansör kapısı", "adet", "asansör", "asansörün kapısı kanatlı çizilmişse 1, sürgülü ya da açıklık olarak çizilmişse 0"),
        Measure("asansor_onu_genisligi", "Asansör önündeki sahanlık", "m", "asansör", "asansörün kapısından karşı duvara ya da merdivenin ilk basamağına kadar açık kalan genişlik"),
        Measure("asansor_girise_uzaklik", "Asansörün bina girişine uzaklığı", "m", "asansör", "zemin katta asansörün kapısından bina kapısına yürünen yol"),
        Measure("asansor_yolunda_basamak", "Asansöre giden yoldaki basamak", "adet", "asansör", "zemin katta bina kapısından asansöre yürünen yolda çizilen basamakların sayısı"),
        Measure("isiklik_dar_kenar", "Işıklık dar kenarı", "m", "ışıklık", "ışıklığın net dar kenarı"),
        Measure("isiklik_alani", "Işıklık alanı", "m²", "ışıklık", "ışıklığın net alanı"),
        Measure("hava_bacasi_dar_kenar", "Hava bacası dar kenarı", "m", "hava bacası", "hava bacasının net dar kenarı"),
        Measure("hava_bacasi_alani", "Hava bacası alanı", "m²", "hava bacası", "hava bacasının net alanı"),
        Measure("cikma_derinligi", "Çıkma derinliği", "m", "çıkma", "çıkmanın bina cephesinden taştığı uzaklık", _PROJECTIONS),
        Measure("cikma_cephe_mesafesi", "Çıkmanın çıktığı cephenin parsel sınırına uzaklığı", "m", "çıkma", "yapının yaklaşma sınırından ne kadar içeride durduğunu gösterir", _PROJECTIONS),
        Measure("cikma_sinir_mesafesi", "Çıkmanın parsel sınırına uzaklığı", "m", "çıkma", "çıkmanın üstünde durduğu bahçenin parsel sınırına en yakın yeri", _PROJECTIONS),
        Measure("cikma_alti_yuksekligi", "Çıkma altı yüksekliği", "m", "çıkma", "zemin katın üstündeki çıkmanın altından tabii zemine düşey uzaklık", _PROJECTIONS),
        Measure("sacak_genisligi", "Saçak genişliği", "m", "saçak", "çatının bina cephesinden, son katta çıkma varsa çıkmadan taştığı uzaklık; kesitten", ("cepheden", "çıkmadan")),
        Measure("kulube_alani", "Kontrol kulübesinin alanı", "m²", "kulübe", "vaziyet planındaki kontrol ya da güvenlik kulübesinin alanı"),
        Measure("kulube_yapiya_uzaklik", "Kontrol kulübesinin yapıya uzaklığı", "m", "kulübe", "kulübe ile esas yapı arasındaki en kısa uzaklık"),
        Measure("otopark_genisligi", "Otopark yeri genişliği", "m", "otopark", "bir otopark yerinin dar kenarı", _PLACES),
        Measure("otopark_uzunlugu", "Otopark yeri uzunluğu", "m", "otopark", "bir otopark yerinin uzun kenarı", _PLACES),
        Measure("otopark_yolu_genisligi", "Otopark yerinin önündeki yol", "m", "otopark", "yan yana dizilen yerlerin önünde yapıya, parsel sınırına ya da karşıdaki yere kadar açık kalan genişlik"),
        Measure("otopark_yapiya_uzaklik", "Otopark yerinin yapıya uzaklığı", "m", "otopark", "açık otopark yerinin yapının cephesine en yakın yeri", _SIDES),
        Measure("otopark_yaninda_kalan", "Otopark yerinin yanında kalan bahçe", "m", "otopark", "yan bahçedeki otopark yerinden başka kalan bahçe genişliği"),
        Measure("transfer_genisligi", "Engelli yerlerinin arasındaki transfer alanı", "m", "otopark", "yan yana iki engelli otopark yerinin arasında boş bırakılan genişlik", ("engelli yeri",)),
        Measure("rampa_egimi", "Rampa eğimi", "%", "rampa", "rampada yazan eğim, yüzde", _RAMPS),
        Measure("rampa_genisligi", "Rampa genişliği", "m", "rampa", "çizilen rampanın dar kenarı", _RAMPS),
        Measure("rampa_uzunlugu", "Rampa uzunluğu", "m", "rampa", "düz çizilen rampanın uzun kenarı", _RAMPS),
        Measure("rampa_yuksekligi", "Rampanın aştığı yükseklik", "cm", "rampa", "rampanın uzunluğu ile yazılan eğiminin çarpımı; 9 m'den uzun rampada içindeki sahanlıklar bilinmediğinden hesaplanmaz", _RAMPS),
        Measure("kat_adedi", "Kat adedi", "adet", "proje", "bodrum dışındaki katların sayısı"),
        Measure("toplam_kat", "Bodrumlar dâhil kat adedi", "adet", "proje", "bodrum katlar dâhil bütün katların sayısı"),
        Measure("bahce_kat_adedi", "Bahçe hesabındaki kat adedi", "adet", "proje", "bodrum dışındaki katların toplam yüksekliği ÷ 3; 2,50 m'yi aşan artık bir kat sayılır"),
        Measure("bina_yuksekligi", "Bina yüksekliği", "m", "proje", "tabii zeminden son katın tavan döşemesinin üstüne"),
        Measure("yapi_yuksekligi", "Yapı yüksekliği", "m", "proje", "bodrum ve asma katlar dâhil bütün katların toplam yüksekliği"),
        Measure("su_basman_yuksekligi", "Su basman yüksekliği", "m", "proje", "zemin kat döşemesinin üstünün tabii zeminden, kesitte zemin kotu yoksa ±0.00 kotundan yüksekliği"),
        Measure("mahya_yuksekligi", "Mahya yüksekliği", "m", "proje", "çatının son kat döşemesi üstünden yüksekliği"),
        Measure("cati_egimi", "Çatı eğimi", "%", "proje", "çatı yüzeyinin eğimi, yüzde; kesitte yazılan, yazmıyorsa çizilen"),
        Measure("parsel_alani", "Parsel alanı", "m²", "proje", "çizilen parselin alanı"),
        Measure("parsel_cephesi", "Parsel cephesi", "m", "proje", "parselin genişliği: yola bakan ön kenarının uzunluğu; köşe başında dar kenar"),
        Measure("parsel_derinligi", "Parsel derinliği", "m", "proje", "arka köşelerden ön cephe hattına inen diklerin ortalaması"),
        Measure("yan_bahce_sayisi", "Yan bahçe sayısı", "adet", "proje", "parselin komşuya bakan yan kenarlarından yapının bitişmediklerinin sayısı"),
        Measure("yol_sayisi", "Parselin baktığı yol sayısı", "adet", "proje", "parselin yola bakan kenarlarının sayısı; köşe başında ve iki yol arasında 2"),
        Measure("yan_yol_sayisi", "Yola bakan yan kenar sayısı", "adet", "proje", "parselin ön cephesinden başka yola bakan yan kenarlarının sayısı; köşe başında 1"),
        Measure("insaat_alani", "Toplam inşaat alanı", "m²", "proje", "bütün katların alanı; çizimde yazılıysa yazılan"),
        Measure("taban_alani", "Taban alanı", "m²", "proje", "vaziyet planındaki yapı oturumunun alanı"),
        Measure("taks", "TAKS", "", "proje", "taban alanının parsel alanına oranı"),
        Measure("emsal", "KAKS (emsal)", "", "proje", "katlar alanının parsel alanına oranı; emsal dışı alanlar düşülmeden"),
        Measure("bagimsiz_bolum_sayisi", "Bağımsız bölüm sayısı", "adet", "proje", "projedeki dairelerin ve dükkânların sayısı; kapıcı dairesi sayılmaz"),
        Measure("konut_sayisi", "Konut sayısı", "adet", "proje", "projedeki dairelerin sayısı; dükkânlar ve kapıcı dairesi sayılmaz"),
        Measure("kapici_dairesi_sayisi", "Kapıcı dairesi sayısı", "adet", "proje", "içinde “KAPICI DAİRESİ” yazan dairelerin sayısı"),
        Measure("bekci_odasi_sayisi", "Bekçi odası sayısı", "adet", "proje", "adı bekçi ya da güvenlik odası olan mahallerin sayısı"),
        Measure("kulube_sayisi", "Kontrol kulübesi sayısı", "adet", "proje", "vaziyet planında adı yazılı kontrol, güvenlik ya da bekçi kulübelerinin sayısı"),
        Measure("ust_kat_konut_sayisi", "Zemin kat üstündeki konut sayısı", "adet", "proje", "zemin katın üstündeki katlarda bulunan dairelerin sayısı"),
        Measure("otopark_sayisi", "Otopark yeri sayısı", "adet", "proje", "çizilen otopark yerlerinin sayısı"),
        Measure("gereken_otopark", "Gereken otopark yeri", "adet", "proje", "dairelerin ve dükkânların brüt alanına göre Otopark Yönetmeliği Ek-1'in istediği en az sayı"),
        Measure("gereken_otopark_ust", "Gereken otopark yeri, üst sınır", "adet", "proje", "brüt alanı bir satırın sınırına yarım metrekareden yakın olan daireler üst satırdan, her kullanım kendi içinde yuvarlanarak sayılınca istenen sayı"),
        Measure("on_bahce_otopark", "Ön bahçedeki otopark yeri", "adet", "proje", "ön bahçede çizilen otopark yerlerinin sayısı"),
        Measure("arka_bahce_otopark", "Arka bahçedeki otopark yeri", "adet", "proje", "arka bahçede çizilen otopark yerlerinin sayısı"),
        Measure("engelli_otopark", "Engelli otopark yeri", "adet", "proje", "engellilere ayrılan otopark yerlerinin sayısı"),
        Measure("sarjli_otopark", "Elektrikli araç yeri", "adet", "proje", "şarj ünitesi olan otopark yerlerinin sayısı"),
        Measure("kapali_otopark_alani", "Kapalı otopark alanı", "m²", "proje", "otopark ve garaj mahallerinin net alanı"),
        Measure("kapali_otopark_sayisi", "Kapalı otopark yeri", "adet", "proje", "yapının içinde çizilen otopark yerlerinin sayısı"),
        Measure("siginak_kisi_sayisi", "Sığınak kişi sayısı", "adet", "proje", "dairelerin yatak odası sayısına, öteki bölümlerin alanına göre Sığınak Yönetmeliği 8/a'nın saydığı en az kişi"),
        Measure("gereken_siginak_alani", "Gereken sığınak alanı", "m²", "proje", "kişi başına net 1 m²; sığınak aranmayan yapıda 0"),
        Measure("gereken_siginak_ust", "Gereken sığınak alanı, üst sınır", "m²", "proje", "kişi sayısında oturma odası da oda sayılınca istenen alan"),
        Measure("siginak_alani", "Sığınak net alanı", "m²", "proje", "sığınak mahallerinin net alanı; projede sığınak yoksa 0"),
        Measure("siginak_tuvalet_sayisi", "Sığınaktaki tuvalet sayısı", "adet", "proje", "sığınağa açılan tuvaletlerin sayısı"),
        Measure("siginak_mutfak_alani", "Sığınaktaki mutfak nişi", "m²", "proje", "sığınağa açılan mutfak nişinin alanı; yoksa 0"),
        Measure("engelli_erisimi", "Girişe engelli erişimi", "adet", "proje", "bina girişine götüren giriş rampalarının, engelli asansörlerinin ve platformların sayısı"),
        Measure("asansor_sayisi", "Asansör sayısı", "adet", "proje", "bir kattaki asansörlerin sayısı"),
        Measure("asansorsuz_kat_sayisi", "Asansörün durmadığı kat sayısı", "adet", "proje", "planında asansör çizilmeyen katların sayısı; bağımsız bölümü olmayan bodrum katlar sayılmaz"),
        Measure("asansorsuz_bodrum_sayisi", "Asansörün inmediği bodrum sayısı", "adet", "proje", "bağımsız bölümü olmayıp ortak alanı, deposu, sığınağı ya da otoparkı olan bodrum katlardan planında asansör çizilmeyenlerin sayısı"),
        Measure("engelli_tuvaleti_sayisi", "Engelli tuvaleti sayısı", "adet", "proje", "adında engelli ya da erişilebilir yazan tuvaletlerin sayısı"),
    )
}


#: The note of a value nobody measured: it was read from the sheet's table or typed by the person.
TYPED = "yazılan değer"


@dataclass
class Project:
    parts: list[Part] = field(default_factory=list)
    items: list[Item] = field(default_factory=list)
    #: What the drawing writes or the person has typed: “TAKS” → “0.40”, “Kullanım” → “KONUT”.
    facts: dict[str, str] = field(default_factory=dict)
    #: What kind of parcel and building the drawing itself shows, by the names an “only when” may use: “kose”, “cikmali”.
    flags: dict[str, bool] = field(default_factory=dict)
    #: The storeys' floors as a section marks them, by the storey's key: the level, and the slab under it where one is
    #: drawn. ``ground`` is the natural ground's level, where one is marked.
    floors: dict[str, tuple[float, float | None]] = field(default_factory=dict)
    ground: float | None = None
    texts: list[tuple[str, Point, int]] = field(default_factory=list)
    #: What could not be read, and what the person can do about it.
    notes: list[str] = field(default_factory=list)
    #: The file itself; None when no rule of this audit asks about it.
    file: File | None = None

    def of(self, kind: str) -> list[Item]:
        return [i for i in self.items if i.kind == kind]

    def item(self, id: str) -> Item | None:
        return next((i for i in self.items if i.id == id), None)

    def sizes(self) -> dict[str, Value]:
        """The project's own values, whichever of its drawings each was read from."""
        return {name: value for item in self.of("proje") for name, value in item.values.items()}

    def having(self, measure: str) -> list[Item]:
        return [i for i in self.items if measure in i.values]

    def measures(self) -> list[Measure]:
        """The measures this drawing has at least one value of."""
        have = {name for i in self.items for name in i.values}
        return [m for m in MEASURES.values() if m.name in have]
