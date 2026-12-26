"""Mahal Listesi'nin işlevleri: yalnız @ext.* ile işaretli saf fonksiyonlar.

Kimlikler manifestteki yerel kimliklerdir; KentOS onları içe aktarmadan bilir.
"""

from kentos import cad, ext

#: The room statuses' words, as schema.json's oda_durumu list gives them.
DURUM = {"BOS": "Boş", "DOLU": "Dolu", "AYRILMIS": "Ayrılmış"}


@ext.command("init-schema")
def init_schema(ctx: ext.CommandContext) -> ext.CommandResult:
    """schema.json'daki kat, bağımsız bölüm, oda ve teslim katmanlarını tek adımda kurar."""
    return ctx.apply_declarative_schema("schema.json")


@ext.command("search")
def search(ctx: ext.CommandContext) -> ext.CommandResult:
    """Arama panelinin düğmesi: oda no ya da durumunda sorgu geçen odaları listeler. Panelin değerleri
    ctx.params'tadır (kimlikleriyle), satırlar panelin tablosunu doldurur; satırın uid'i tıklanınca odayı gösterir."""
    if ctx.doc is None:
        return ctx.message("Açık çizim yok.")
    try:
        layer = ctx.doc.layer("oda")
    except cad.UnknownObject:
        return ctx.message("Çizimde oda katmanı yok: önce “Mahal katmanlarını kur”.")
    query = str(ctx.params.get("query") or "").strip().casefold()
    rows = []
    for record in ctx.doc.entities(layer=layer.id):
        # The object's attributes are on its entity; the record holds its persistent id and state stamp.
        attrs = dict(record.entity.attrs or {})
        status = attrs.get("durum", "")
        words = DURUM.get(status, status)
        # Its code or its word: "bos" and "boş" both find an empty room.
        if query and query not in " ".join([*map(str, attrs.values()), words]).casefold():
            continue
        rows.append({"uid": record.uid, "Oda no": attrs.get("oda_no") or "—", "Kat no": attrs.get("kat_no") or "—",
                     "Durum": words or "—"})
    return ctx.report(rows, title="Oda sorgulama", message=f"{len(rows)} oda bulundu.")


@ext.drawing_tool("single-cabin")
def on_single_cabin_placed(ctx: ext.DrawingToolContext, shape) -> ext.CommandResult:
    """Yerleştirilen 1,10 × 2,20 m şablonu oda olarak yazar; durumu 'BOS' başlar."""
    return ctx.add_feature("oda", shape, {"durum": "BOS"})


@ext.audit("status-mismatch")
def audit_status_mismatch(facts: ext.AuditFacts) -> list[ext.AuditFinding]:
    findings = []
    handovers = facts.group_related("teslim_kaydi", foreign_key="oda_id")
    for room in facts.features("oda"):
        if room.attrs.get("durum") == "BOS" and handovers.get(room.id):
            findings.append(
                ext.AuditFinding(
                    severity="error",
                    feature_id=room.id,
                    message=f"Oda ({room.attrs.get('oda_no')}) için teslim kaydı var ama durumu 'BOŞ'.",
                    fix=ext.SemanticFix(
                        title="Durumu 'DOLU' yap",
                        command="cad.entities.set",
                        args={"uids": [room.id], "operation": "attributes", "attrs": {"durum": "DOLU"}},
                    ),
                )
            )
    return findings
