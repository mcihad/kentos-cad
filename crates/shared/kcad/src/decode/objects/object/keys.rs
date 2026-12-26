//! An object's later keys read (object.rs's `object` sends them here).

use super::*;

/// [`super::object`]'s keys, second part.
pub(super) fn key_b(
    r: &mut Reader<'_>,
    key: &str,
    f: &mut Fields,
    kind: Kind,
    has: Features,
) -> Result<(), KcadError> {
    match key {
        "ctrl" => f.ctrl = Some(points(r)?),
        "knots" => f.knots = Some(floats(r)?),
        "weights" => f.weights = Some(floats(r)?),
        "fit" => f.fit = Some(points(r)?),
        // `kentos.xyz` (docs/adr/9407 decision 18): the fit points' Zs.
        "fitZs" => {
            f.fit_zs_at = r.position();
            f.fit_zs = Some(elevations(r)?);
        }
        "fitTolerance" => f.fit_tolerance = Some(r.float()?),
        "tangents" => {
            let at = r.position();
            let n = r.array()?;
            if n != 2 {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    &format!("teğetler 2 öğe olmalı (başlangıç, bitiş), {n} var"),
                ));
            }
            let mut pair = [None, None];
            for t in &mut pair {
                *t = if r.next_is_null() {
                    r.float_or_null()?;
                    None
                } else {
                    Some(point(r)?)
                };
            }
            r.leave();
            f.tangents = Some(pair);
        }
        "closed" => f.closed = Some(r.bool()?),
        "widths" => f.widths = Some(list(r, |r, _| width(r))?),
        "text" if kind == Kind::Leader => {
            let at = r.position();
            let note = text(r)?;
            if note.is_empty() {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    "kılavuzun notu boş; notsuz kılavuzun not alanı yazılmaz",
                ));
            }
            f.text = Some(note);
        }
        "text" => f.text = Some(text(r)?),
        // Schema 77 (docs/adr/0341 §1): an opening's wall, place along it, jambs and the rest.
        "host" if kind == Kind::Opening => f.opening_host = Some(text(r)?),
        "at" if kind == Kind::Opening => f.opening_at = Some(r.float()?),
        "place" if kind == Kind::Opening => f.opening_place = Some(points(r)?),
        "opening" => {
            let (v, _): (crate::opening::OpeningRest, usize) = json_part(r, "açıklığın alanları")?;
            f.opening = Some(v);
        }
        // Schema 75 (docs/adr/0339 §4): a wall's style, justification, ends, fill, components and information.
        "style" if kind == Kind::Wall => f.wall_style = Some(text(r)?),
        "justify" => {
            f.wall_justify = Some(named(
                r,
                &[
                    ("left", kentos_contracts::WallJustify::Left),
                    ("center", kentos_contracts::WallJustify::Center),
                    ("right", kentos_contracts::WallJustify::Right),
                ],
            )?)
        }
        "caps" => {
            let at = r.position();
            if named(
                r,
                &[
                    ("open", kentos_contracts::WallCaps::Open),
                    ("closed", kentos_contracts::WallCaps::Closed),
                ],
            )? != kentos_contracts::WallCaps::Open
            {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    "uçlar kapalıyken yazılmaz; alan yalnız open iken yazılır",
                ));
            }
            f.wall_caps = Some(kentos_contracts::WallCaps::Open);
        }
        "fill" => f.wall_fill = Some(text(r)?),
        "components" => {
            let (v, at): (Vec<kentos_contracts::WallComponent>, usize) =
                json_part(r, "duvarın bileşenleri")?;
            if v.is_empty() {
                return Err(r.fail_at(Code::BadValue, at, "boş bileşen listesi yazılmaz"));
            }
            if !has.wall_joins && v.iter().any(|c| c.priority.is_some()) {
                return Err(r.fail_at(
                    Code::UnknownField,
                    at,
                    "bileşenin önceliği şema 76'dan beri yazılır",
                ));
            }
            f.wall_components = v;
        }
        // Schema 76 (docs/adr/0340 §1): a wall's joins and cleanup.
        "joins" => {
            let (v, at): (kentos_contracts::WallJoins, usize) =
                json_part(r, "duvarın birleşimleri")?;
            if v.is_auto() {
                return Err(r.fail_at(Code::BadValue, at, "iki ucu da otomatik birleşim yazılmaz"));
            }
            f.wall_joins = Some(v);
        }
        "cleanup" => {
            let at = r.position();
            if r.bool()? {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    "temizlik açıkken yazılmaz; alan yalnız false iken yazılır",
                ));
            }
            f.wall_cleanup = Some(false);
        }
        // A curtain wall's grid (architecture data 3, docs/adr/8070 §7): the document's reader refuses it in a file
        // that does not name that version.
        "curtain" => {
            let (v, _): (kentos_contracts::CurtainGrid, usize) =
                json_part(r, "giydirme cephenin ızgarası")?;
            f.wall_curtain = Some(v);
        }
        // A wall's, and since schema 131 a block insert's level and phase (docs/adr/0733 §1).
        "arch" => {
            let what = if kind == Kind::Insert {
                "yerleştirmenin katı ve tadilat durumu"
            } else {
                "duvarın mimari bilgisi"
            };
            let (v, at): (kentos_contracts::ArchInfo, usize) = json_part(r, what)?;
            if v.is_empty() {
                return Err(r.fail_at(Code::BadValue, at, "boş mimari bilgi yazılmaz"));
            }
            f.wall_arch = Some(v);
        }
        "style" => {
            // Schema 9's kinds after the first five (docs/adr/0147).
            let styles = DIMENSION_STYLES.map(|s| (s.name(), s));
            // Schema 62's three after them (docs/adr/0322).
            let known = if has.dimension_marks {
                &styles[..]
            } else if has.dimensions {
                &styles[..10]
            } else {
                &styles[..5]
            };
            f.style = Some(named(r, known)?)
        }
        "pattern" => f.pattern = Some(pattern(r, has)?),
        "assoc" => f.assoc = Some(hatch_assoc(r, has.hatch_boundaries, has.hatch_gaps)?),
        "boundary" if kind == Kind::Hatch => {
            let (b, at): (Vec<kentos_contracts::HatchLoop>, usize) =
                json_part(r, "taramanın sınırı")?;
            if let Some(words) = kentos_contracts::boundary_problem(&b) {
                return Err(r.fail_at(Code::BadValue, at, &words));
            }
            f.hatch_boundary = Some(b);
        }
        "refs" => {
            f.refs = Some(dimension_refs(
                r,
                has.subref_extras,
                has.dimension_rules,
                has.dimension_marks,
                has.dimension_cross,
            )?)
        }
        // Schema 65 (docs/adr/0324 §1): a text's indents, tabs and columns, as their JSON; checked with its box.
        "layout" => {
            let (l, at): (kentos_contracts::ParagraphLayout, usize) =
                json_part(r, "yazının düzeni")?;
            if l.engine.is_some() && !has.text_engine {
                return Err(r.fail_at(
                    Code::UnknownField,
                    at,
                    "bu şemada yazı yerleşim motoru yok",
                ));
            }
            f.layout_at = at;
            f.paragraph.layout = Some(Box::new(l));
        }
        // Schema 67 (docs/adr/0326): a leader's arms, tip, blocks and style; checked together.
        "arms" if kind == Kind::Leader => {
            let (l, at): (Vec<kentos_contracts::LeaderArm>, usize) =
                json_part(r, "kılavuzun kolları")?;
            if l.is_empty() {
                return Err(r.fail_at(Code::BadValue, at, "boş kol listesi yazılmaz"));
            }
            f.leader_at = at;
            f.leader_arms = l;
        }
        "tip" if kind == Kind::Leader => {
            let (t, at): (kentos_contracts::SubRef, usize) = json_part(r, "kılavuzun ucu")?;
            f.leader_at = at;
            f.leader_tip = Some(t);
        }
        "blocks" if kind == Kind::Leader => {
            let (b, at): (Vec<kentos_contracts::EntityId>, usize) =
                json_part(r, "kılavuzun blokları")?;
            if b.is_empty() {
                return Err(r.fail_at(Code::BadValue, at, "boş blok listesi yazılmaz"));
            }
            f.leader_at = at;
            f.leader_blocks = b;
        }
        "leaderStyle" if kind == Kind::Leader => f.leader_style = Some(text(r)?),
        // Schema 68 (docs/adr/0327): a table's styles, formulas, fields and sources, as their JSON; checked with
        // the table.
        "styles" if kind == Kind::Table => {
            let (v, at): (Vec<kentos_contracts::CellStyle>, usize) =
                json_part(r, "tablonun biçimleri")?;
            if v.is_empty() {
                return Err(r.fail_at(Code::BadValue, at, "boş biçim listesi yazılmaz"));
            }
            f.table_at.source = at;
            f.table_styles = v;
        }
        "formulas" if kind == Kind::Table => {
            let (v, at): (Vec<kentos_contracts::CellFormula>, usize) =
                json_part(r, "tablonun formülleri")?;
            if v.is_empty() {
                return Err(r.fail_at(Code::BadValue, at, "boş formül listesi yazılmaz"));
            }
            f.table_at.source = at;
            f.table_formulas = v;
        }
        "fields" if kind == Kind::Table => {
            let (v, at): (Vec<kentos_contracts::CellField>, usize) =
                json_part(r, "tablonun alanları")?;
            if v.is_empty() {
                return Err(r.fail_at(Code::BadValue, at, "boş alan listesi yazılmaz"));
            }
            f.table_at.source = at;
            f.table_fields = v;
        }
        "link" if kind == Kind::Table => {
            let (v, at): (Link, usize) = json_part(r, "tablonun bağlı dosyası")?;
            if v.path.is_none() && v.digest.is_none() && v.copy.is_none() && v.overrides.is_keep() {
                return Err(r.fail_at(Code::BadValue, at, "boş bağ yazılmaz"));
            }
            f.table_at.source = at;
            f.table_link = Some(v);
        }
        "schedule" if kind == Kind::Table => {
            let (v, at): (TableSource, usize) = json_part(r, "tablonun blok çizelgesi")?;
            // Schema 80 (docs/adr/0344 §3): a schedule of the drawing's objects too.
            let schedule = matches!(v, TableSource::Blocks { .. })
            || (has.tags && matches!(v, TableSource::Schedule { .. }))
            // Schema 182 (docs/adr/1030 §6): a data extraction table's recipe and what it was written from.
            || (has.extraction && matches!(v, TableSource::Extraction(_)))
            // Schema 222 (docs/adr/8030): Emsal ve TAKS tablosu.
            || (has.zoning && matches!(v, TableSource::Zoning {}))
            // Schema 227 (docs/adr/8036): Otopark and Sığınak hesabı.
            || (has.provision_tables && matches!(v, TableSource::Parking {} | TableSource::Shelter {}));
            // Schema 131 (docs/adr/0733): a schedule's fixtures, new fields, type filter, headings and subtotals.
            if !has.fixtures
                && matches!(&v, TableSource::Schedule { of, columns, filter, sort, .. }
                if kentos_contracts::schedule_extras(*of, columns, filter.as_ref(), sort))
            {
                return Err(r.fail_at(
                Code::UnknownField,
                at,
                "çizelgenin donatısı, yeni alanları, tür süzgeci, başlığı ve ara toplamı şema 131'den beri yazılır",
            ));
            }
            // Schema 222 (docs/adr/8030): Emsal ve TAKS tablosu.
            if !has.zoning && matches!(v, TableSource::Zoning {}) {
                return Err(r.fail_at(
                    Code::UnknownField,
                    at,
                    "emsal ve TAKS tablosunun kaynağı şema 222'den beri yazılır",
                ));
            }
            // Schema 227 (docs/adr/8036): Otopark and Sığınak hesabı.
            if !has.provision_tables
                && matches!(v, TableSource::Parking {} | TableSource::Shelter {})
            {
                return Err(r.fail_at(
                    Code::UnknownField,
                    at,
                    "otopark ve sığınak hesabı tablolarının kaynağı şema 227'den beri yazılır",
                ));
            }
            // Schema 182 (docs/adr/1030 §6): a data extraction table.
            if !has.extraction && matches!(v, TableSource::Extraction(_)) {
                return Err(r.fail_at(
                    Code::UnknownField,
                    at,
                    "veri çıkarımı tablosunun kaynağı şema 182'den beri yazılır",
                ));
            }
            // Schema 122 (docs/adr/0721 §4): a block schedule's further columns.
            if !has.schedule_columns
                && matches!(&v, TableSource::Blocks { columns, .. } if !columns.is_empty())
            {
                return Err(r.fail_at(
                    Code::UnknownField,
                    at,
                    "blok çizelgesinin sütunları (columns) şema 122'den önce yazılmaz",
                ));
            }
            if !schedule || f.source.is_some() {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    "çizelge yalnız blok ya da mimari çizelgedir ve kaynakla birlikte yazılmaz",
                ));
            }
            f.table_at.source = at;
            f.source = Some(v);
        }
        // Schema 66 (docs/adr/0325 §1): a text's fields, as their JSON; checked with its letters.
        "fields" => {
            let (l, at): (Vec<kentos_contracts::TextField>, usize) =
                json_part(r, "yazının alanları")?;
            f.fields_at = at;
            if l.is_empty() {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    "boş alan listesi yazılmaz; alanı olmayan yazıda alan yoktur",
                ));
            }
            f.paragraph.fields = l;
        }
        // Schema 64 (docs/adr/0323): the scales, as their JSON; the whole object's rule is checked once it is read.
        "annotative" => {
            let (a, _): (kentos_contracts::Annotative, usize) = json_part(r, "ölçekler")?;
            f.annotative = Some(Box::new(a));
        }
        // Schema 63 (docs/adr/0322 §5): the fields set apart from the style, by name, as their JSON.
        "overrides" => {
            let (o, at): (Vec<String>, usize) = json_part(r, "geçersiz kılınanlar")?;
            if o.is_empty() {
                return Err(r.fail_at(Code::BadValue, at, "boş geçersiz kılma listesi yazılmaz"));
            }
            let problem = if kind == Kind::Text {
                TextFace {
                    overrides: o.clone(),
                    font: Some(kentos_contracts::DrawingFont::Barlow),
                    ..TextFace::default()
                }
                .problem()
            } else {
                DimensionLook {
                    overrides: o.clone(),
                    ..DimensionLook::default()
                }
                .problem()
            };
            if let Some((_, words)) = problem {
                return Err(r.fail_at(Code::BadValue, at, &words));
            }
            f.face.overrides.clone_from(&o);
            f.look.overrides = o;
        }
        _ => return key_c(r, key, f, kind, has),
    }
    Ok(())
}

/// [`super::object`]'s keys, last part; a key not known is refused.
fn key_c(
    r: &mut Reader<'_>,
    key: &str,
    f: &mut Fields,
    kind: Kind,
    has: Features,
) -> Result<(), KcadError> {
    match key {
        // Schema 61 (docs/adr/0321): as their JSON, as the writer writes them.
        "options" => {
            let (o, at): (kentos_contracts::DimensionOptions, usize) = json_part(r, "seçenekler")?;
            if o.has_number_marks() && !has.dimension_numbers {
                return Err(r.fail_at(Code::UnknownField, at, crate::decode::NUMBER_MARKS));
            }
            if let Some(words) = o.problem() {
                return Err(r.fail_at(Code::BadValue, at, &words));
            }
            f.look.options = Some(Box::new(o));
        }
        "level" => {
            let (l, at): (kentos_contracts::DimensionLevel, usize) = json_part(r, "kotun katı")?;
            if let Some(words) = l.problem() {
                return Err(r.fail_at(Code::BadValue, at, &words));
            }
            f.dimension_level = Some((l, at));
        }
        "textShift" => {
            let (s, at): (kentos_contracts::TextShift, usize) = json_part(r, "değerin kayması")?;
            if let Some(words) = s.problem() {
                return Err(r.fail_at(Code::BadValue, at, &words));
            }
            f.text_shift = Some(s);
        }
        "breaks" => {
            let (b, at): (Vec<kentos_contracts::DimensionBreak>, usize) = json_part(r, "kırmalar")?;
            if b.is_empty() {
                return Err(r.fail_at(Code::BadValue, at, "boş kırma listesi yazılmaz"));
            }
            if let Some(words) = kentos_contracts::breaks_problem(&b) {
                return Err(r.fail_at(Code::BadValue, at, &words));
            }
            f.breaks = b;
        }
        "block" => {
            f.block_at = r.position();
            f.block = Some(BlockId(id16(r)?));
        }
        "scale" => {
            let at = r.position();
            let scale = r.float()?;
            if !kentos_contracts::blocks::scale_ok(scale) {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    &format!("blok ölçeği {scale}; pozitif olmalı"),
                ));
            }
            f.scale = Some(scale);
        }
        "yScale" => {
            let at = r.position();
            let y = r.float()?;
            if !kentos_contracts::blocks::scale_ok(y) {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    &format!("blok y ölçeği {y}; pozitif olmalı"),
                ));
            }
            f.y_scale = Some((y, at));
        }
        "attributePlaces" => {
            let at = r.position();
            let mut places = BTreeMap::new();
            map(r, |r, tag| {
                places.insert(tag.to_owned(), point(r)?);
                Ok(())
            })?;
            // One way to write an insert: no places is no map.
            if places.is_empty() {
                return Err(r.fail_at(Code::BadValue, at, "boş öznitelik yerleri yazılmaz"));
            }
            f.attribute_places = Some(places);
        }
        "parameters" => {
            let at = r.position();
            let mut values = BTreeMap::new();
            map(r, |r, name| {
                values.insert(name.to_owned(), param_value(r)?);
                Ok(())
            })?;
            if values.is_empty() {
                return Err(r.fail_at(Code::BadValue, at, "boş parametre değerleri yazılmaz"));
            }
            f.parameters = Some(values);
        }
        "mirror" => {
            let at = r.position();
            if !r.bool()? {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    "aynalama false yazılmaz; aynalı olmayan yerleştirmede alan yoktur",
                ));
            }
            f.mirror = Some(true);
        }
        "align" => f.align = Some(text_align(r)?),
        "boxWidth" => {
            let at = r.position();
            let w = r.float()?;
            if w <= 0.0 {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    &format!("çok satırlı yazının kutu genişliği {w}; sıfırdan büyük olmalı"),
                ));
            }
            f.paragraph.box_width = Some(w);
        }
        "lineSpacing" => {
            let at = r.position();
            let s = r.float()?;
            if !(MIN_LINE_SPACING..=MAX_LINE_SPACING).contains(&s) {
                return Err(r.fail_at(
                Code::BadValue,
                at,
                &format!(
                    "çok satırlı yazının satır aralığı {s}; {MIN_LINE_SPACING} ile {MAX_LINE_SPACING} arasında olmalı"
                ),
            ));
            }
            f.paragraph.line_spacing = Some(s);
        }
        "runs" => {
            f.runs_at = r.position();
            f.paragraph.runs = list(r, |r, _| text_run(r, has.paragraph_layout))?;
            // The writer leaves an empty list out: one spelling (§6.6).
            if f.paragraph.runs.is_empty() {
                return Err(r.fail_at(
                    Code::BadValue,
                    f.runs_at,
                    "biçim dilimi listesi boş; dilimsiz yazıda alan yazılmaz",
                ));
            }
        }
        "arrow" if kind == Kind::Dimension => {
            let names: Vec<(&str, DimensionArrow)> =
                DimensionArrow::ALL.iter().map(|a| (a.name(), *a)).collect();
            f.look.arrow = Some(super::super::super::named(r, &names)?)
        }
        "arrow" => f.arrow = Some(leader_arrow(r, has)?),
        "arrowSize" if kind == Kind::Leader => {
            let at = r.position();
            let x = r.float()?;
            if !leader_arrow_holds(x) {
                return Err(r.fail_at(
                Code::BadValue,
                at,
                &format!(
                    "kılavuzun ok boyu {x}; notun yüksekliğinin {MIN_LEADER_ARROW} ile {MAX_LEADER_ARROW} katı olmalı"
                ),
            ));
            }
            f.arrow_size = Some(x);
        }
        "dimLineColor" | "extColor" | "textColor" => {
            let at = r.position();
            let c = text(r)?;
            if !is_hex_colour(&c) {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    &format!("ölçünün {key} değeri “{c}”; #RRGGBB olmalı"),
                ));
            }
            let slot = match key {
                "dimLineColor" => &mut f.look.dim_line_color,
                "extColor" => &mut f.look.ext_color,
                _ => &mut f.look.text_color,
            };
            *slot = Some(c);
        }
        "dimLineWeight" | "extWeight" => {
            let at = r.position();
            let w = r.float()?;
            if !line_weight_holds(w) {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    &format!(
                        "ölçünün {key} değeri {w}; 0 ile {MAX_LINE_WEIGHT} mm arasında olmalı"
                    ),
                ));
            }
            if key == "dimLineWeight" {
                f.look.dim_line_weight = Some(w);
            } else {
                f.look.ext_weight = Some(w);
            }
        }
        "dimLineType" | "extLineType" => {
            let t = super::super::super::line_type_named(r)?;
            if key == "dimLineType" {
                f.look.dim_line_type = Some(t);
            } else {
                f.look.ext_line_type = Some(t);
            }
        }
        "textStyle" | "dimStyle" => {
            let at = r.position();
            let id = text(r)?;
            if id.is_empty() {
                return Err(r.fail_at(Code::BadValue, at, "stil kimliği boş"));
            }
            if matches!(kind, Kind::Text | Kind::Table) {
                f.face_at = at;
                f.face.text_style = Some(id);
            } else {
                f.look.dim_style = Some(id);
            }
        }
        "font" => {
            let faced = matches!(kind, Kind::Text | Kind::Table);
            if faced && f.face_at == 0 {
                f.face_at = r.position();
            }
            let font = Some(super::super::super::font(r)?);
            if faced {
                f.face.font = font;
            } else {
                f.look.font = font;
            }
        }
        "bold" | "italic" => {
            let at = r.position();
            if f.face_at == 0 {
                f.face_at = at;
            }
            if !r.bool()? {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    &format!("{key} false yazılmaz; alan yoksa yazı öyle değildir"),
                ));
            }
            if key == "bold" {
                f.face.bold = true;
            } else {
                f.face.italic = true;
            }
        }
        "oblique" => {
            let at = r.position();
            if f.face_at == 0 {
                f.face_at = at;
            }
            let o = r.float()?;
            if !oblique_holds(o) {
                return Err(r.fail_at(
                Code::BadValue,
                at,
                &format!(
                    "yazının eğikliği {o}; −{MAX_OBLIQUE} ile {MAX_OBLIQUE} arasında ve sıfırdan farklı olmalı"
                ),
            ));
            }
            f.face.oblique = Some(o);
        }
        "arrowSize" | "extOffset" | "extBeyond" | "textGap" => {
            let at = r.position();
            let x = r.float()?;
            let positive = key == "arrowSize";
            if !(x <= MAX_DIMENSION_RATIO && if positive { x > 0.0 } else { x >= 0.0 }) {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    &format!(
                        "ölçünün {key} değeri {x}; {} ve en çok {MAX_DIMENSION_RATIO} olmalı",
                        if positive {
                            "sıfırdan büyük"
                        } else {
                            "0 ya da büyük"
                        }
                    ),
                ));
            }
            let slot = match key {
                "arrowSize" => &mut f.look.arrow_size,
                "extOffset" => &mut f.look.ext_offset,
                "extBeyond" => &mut f.look.ext_beyond,
                _ => &mut f.look.text_gap,
            };
            *slot = Some(x);
        }
        "textPlace" => {
            f.look.text_place = Some(super::super::super::named(
                r,
                &[("centre", DimensionTextPlace::Centre)],
            )?)
        }
        "decimals" => f.look.decimals = Some(r.uint(u64::from(MAX_DIMENSION_DECIMALS))? as u32),
        "unit" => {
            f.look.unit = Some(super::super::super::named(
                r,
                &[
                    ("mm", DrawingUnit::Mm),
                    ("cm", DrawingUnit::Cm),
                    ("m", DrawingUnit::M),
                ],
            )?)
        }
        "prefix" | "suffix" => {
            let at = r.position();
            let s = text(r)?;
            let n = s.chars().count();
            if n == 0 || n > MAX_AFFIX || s.chars().any(char::is_control) {
                return Err(r.fail_at(
                Code::BadValue,
                at,
                &format!(
                    "ölçünün {key} değeri yazılamaz: boş olmamalı, en çok {MAX_AFFIX} harf, satır sonu ya da denetim karakteri yok"
                ),
            ));
            }
            if key == "prefix" {
                f.look.prefix = Some(s);
            } else {
                f.look.suffix = Some(s);
            }
        }
        "widthFactor" => f.width_factor = Some(width_factor(r)?),
        "labelOf" => {
            if f.label_scale.is_none() {
                f.link_at = r.position();
            }
            f.label_of = Some(EntityId(id16(r)?));
        }
        "labelScale" => {
            if f.label_of.is_none() {
                f.link_at = r.position();
            }
            let at = r.position();
            let n = r.float()?;
            if !label_scale_ok(n) {
                return Err(r.fail_at(
                    Code::BadValue,
                    at,
                    &format!("bağlı yazının ölçeği 1:{n}; sıfırdan büyük olmalı"),
                ));
            }
            f.label_scale = Some(n);
        }
        "mask" => {
            let at = r.position();
            if !r.bool()? {
                let words = if kind == Kind::Dimension {
                    "zemin false yazılmaz; zeminsiz ölçüde alan yoktur"
                } else {
                    "zemin false yazılmaz; zeminsiz yazıda alan yoktur"
                };
                return Err(r.fail_at(Code::BadValue, at, words));
            }
            f.mask = Some(true);
        }
        _ => return Err(unknown(r)),
    }
    Ok(())
}
