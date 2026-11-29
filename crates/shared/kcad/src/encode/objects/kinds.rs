//! An object's fields of the later kinds, written (objects.rs's `object` sends them here; plan/bakim.md BK-40).

use super::*;

impl<'d> Encoder<'d> {
    /// [`Self::object`]'s kinds, second part.
    pub(super) fn object_b(
        &mut self,
        entity: &'d Entity,
        uid: Option<&'d EntityId>,
        f: &mut Vec<(&'static str, Val<'d>)>,
    ) -> Result<(), KcadError> {
        let kind = entity.kind();
        match entity {
            Entity::Dimension(e) => {
                // What a style needs, and what only a slope has (docs/adr/0147).
                let refuse = |this: &mut Self, code: Code, field: &'static str, words: &str| {
                    this.path.push(Seg::Name(kind));
                    this.path.push(Seg::Name(field));
                    Err(this.fail(code, words))
                };
                let slope = e.style == Some(DimensionStyle::Slope);
                let centred = matches!(
                    e.style,
                    Some(DimensionStyle::ArcLength | DimensionStyle::Jogged)
                );
                if centred && e.c.is_none() {
                    return refuse(self, Code::MissingField, "c", "zorunlu alan yok (c)");
                }
                if slope && (e.za.is_none() || e.zb.is_none()) {
                    let field = if e.za.is_none() { "za" } else { "zb" };
                    let words = format!("zorunlu alan yok ({field})");
                    return refuse(self, Code::MissingField, field, &words);
                }
                // A level's one elevation (docs/adr/0322).
                let level = e.style == Some(DimensionStyle::Elevation);
                if level && e.za.is_none() {
                    return refuse(self, Code::MissingField, "za", "zorunlu alan yok (za)");
                }
                if level && e.zb.is_some() {
                    let words = "kot ölçüsünün yalnız bir kotu (za) olur";
                    return refuse(self, Code::BadValue, "zb", words);
                }
                if !slope && !level && (e.za.is_some() || e.zb.is_some()) {
                    let field = if e.za.is_some() { "za" } else { "zb" };
                    let words = "kot (za, zb) yalnız eğim ve kot ölçüsünde yazılır";
                    return refuse(self, Code::BadValue, field, words);
                }
                if e.style == Some(DimensionStyle::Ordinate)
                    && let Some(a) = e.angle
                    && a != 0.0
                    && a != 90.0
                {
                    let words =
                        format!("koordinat ölçüsünün ekseni {a}; 0 (Y) ya da 90 (X) olmalı");
                    return refuse(self, Code::BadValue, "angle", &words);
                }
                f.push(("a", Val::Point(&e.a)));
                f.push(("b", Val::Point(&e.b)));
                f.push(("offset", Val::Float(e.offset)));
                f.push(("height", Val::Float(e.height)));
                if let Some(t) = &e.text {
                    f.push(("text", Val::Text(t)));
                }
                if let Some(s) = e.style {
                    f.push(("style", Val::Name(dimension_style(s))));
                }
                if let Some(a) = e.angle {
                    f.push(("angle", Val::Float(a)));
                }
                if let Some(c) = &e.c {
                    f.push(("c", Val::Point(c)));
                }
                if e.mask {
                    f.push(("mask", Val::Bool(true)));
                }
                if let Some(z) = e.za {
                    f.push(("za", Val::Float(z)));
                }
                if let Some(z) = e.zb {
                    f.push(("zb", Val::Float(z)));
                }
                // What its points follow (docs/adr/0249 §4): only the drawing's dimensions (a block
                // definition's objects have no persistent ids to name); no references, no field.
                if let Some(refs) = &e.refs {
                    if uid.is_none() {
                        let words = "blok tanımının ölçüsü nesnelere bağlı olamaz";
                        return refuse(self, Code::BadValue, "refs", words);
                    }
                    if let Some(words) = refs.problem() {
                        return refuse(self, Code::BadValue, "refs", &words);
                    }
                    f.push(("refs", Val::Refs(refs)));
                }
                // Its look (docs/adr/0183 §3). A size that is not finite meets the float's own refusal.
                let look = &e.look;
                if let Some((field, words)) = look.problem() {
                    let finite = match field {
                        "arrowSize" => look.arrow_size.is_none_or(f64::is_finite),
                        "extOffset" => look.ext_offset.is_none_or(f64::is_finite),
                        "extBeyond" => look.ext_beyond.is_none_or(f64::is_finite),
                        "textGap" => look.text_gap.is_none_or(f64::is_finite),
                        "dimLineWeight" => look.dim_line_weight.is_none_or(f64::is_finite),
                        "extWeight" => look.ext_weight.is_none_or(f64::is_finite),
                        _ => true,
                    };
                    if finite {
                        return refuse(self, Code::BadValue, field, &words);
                    }
                }
                if let Some(id) = &look.dim_style {
                    f.push(("dimStyle", Val::Text(id)));
                }
                // Its options, moved value and breaks (docs/adr/0321), as their JSON.
                let json = |v: serde_json::Result<serde_json::Value>| v.unwrap_or_default();
                if let Some(o) = &look.options {
                    f.push(("options", Val::Json(json(serde_json::to_value(o)))));
                }
                if !look.overrides.is_empty() {
                    f.push(("overrides", Val::Json(serde_json::json!(look.overrides))));
                }
                if let Some(s) = &e.text_shift {
                    if let Some(words) = s.problem() {
                        return refuse(self, Code::BadValue, "textShift", &words);
                    }
                    f.push(("textShift", Val::Json(json(serde_json::to_value(s)))));
                }
                // A Kot's level (docs/adr/0721 §2), as its JSON: an elevation mark's only.
                if let Some(l) = &e.level {
                    if let Some(words) = l.problem() {
                        return refuse(self, Code::BadValue, "level", &words);
                    }
                    if e.style != Some(DimensionStyle::Elevation) {
                        return refuse(
                            self,
                            Code::BadValue,
                            "level",
                            "katı yalnız kot ölçüsü anar",
                        );
                    }
                    f.push(("level", Val::Json(json(serde_json::to_value(l)))));
                }
                if !e.breaks.is_empty() {
                    if let Some(words) = kentos_contracts::breaks_problem(&e.breaks) {
                        return refuse(self, Code::BadValue, "breaks", &words);
                    }
                    f.push(("breaks", Val::Json(json(serde_json::to_value(&e.breaks)))));
                }
                if let Some(a) = look.arrow {
                    f.push(("arrow", Val::Name(a.name())));
                }
                for (key, v) in [
                    ("arrowSize", look.arrow_size),
                    ("extOffset", look.ext_offset),
                    ("extBeyond", look.ext_beyond),
                    ("textGap", look.text_gap),
                ] {
                    if let Some(x) = v {
                        f.push((key, Val::Float(x)));
                    }
                }
                if look.text_place.is_some() {
                    f.push(("textPlace", Val::Name("centre")));
                }
                if let Some(d) = look.decimals {
                    f.push(("decimals", Val::Uint(u64::from(d))));
                }
                if let Some(u) = look.unit {
                    f.push(("unit", Val::Name(u.mark())));
                }
                if let Some(t) = &look.prefix {
                    f.push(("prefix", Val::Text(t)));
                }
                if let Some(t) = &look.suffix {
                    f.push(("suffix", Val::Text(t)));
                }
                if let Some(font) = look.font {
                    f.push(("font", Val::Name(font.id())));
                }
                // Its lines (docs/adr/0205 §6).
                for (key, c) in [
                    ("dimLineColor", &look.dim_line_color),
                    ("extColor", &look.ext_color),
                    ("textColor", &look.text_color),
                ] {
                    if let Some(c) = c {
                        f.push((key, Val::Text(c)));
                    }
                }
                for (key, w) in [
                    ("dimLineWeight", look.dim_line_weight),
                    ("extWeight", look.ext_weight),
                ] {
                    if let Some(w) = w {
                        f.push((key, Val::Float(w)));
                    }
                }
                for (key, t) in [
                    ("dimLineType", look.dim_line_type),
                    ("extLineType", look.ext_line_type),
                ] {
                    if let Some(t) = t {
                        f.push((key, Val::Name(super::super::names::line_type(t))));
                    }
                }
            }
            Entity::Hatch(e) => {
                let refuse = |this: &mut Self, field: &'static str, words: &str| {
                    this.path.push(Seg::Name(kind));
                    this.path.push(Seg::Name(field));
                    Err(this.fail(Code::BadValue, words))
                };
                f.push(("ring", Val::Points(&e.ring)));
                if let Some(h) = &e.holes {
                    f.push(("holes", Val::Loops(h)));
                }
                // A pattern's or a gradient's fields within their bounds (docs/adr/0186 §1); the
                // user-defined kinds as they always were.
                if e.pattern.has_definition()
                    && let Some((_, words)) = e.pattern.problem()
                {
                    return refuse(self, "pattern", &words);
                }
                f.push(("pattern", Val::Pattern(&e.pattern)));
                // Its exact boundary (docs/adr/0328 §1), as its JSON, within the contract's form.
                if let Some(b) = &e.boundary {
                    if let Some(words) = kentos_contracts::boundary_problem(b) {
                        return refuse(self, "boundary", &words);
                    }
                    f.push((
                        "boundary",
                        Val::Json(serde_json::to_value(b).unwrap_or_default()),
                    ));
                }
                // What its region follows (§6): only the drawing's hatches (a block
                // definition's objects have no persistent ids to name).
                if let Some(a) = &e.assoc {
                    if uid.is_none() {
                        return refuse(
                            self,
                            "assoc",
                            "blok tanımının taraması nesnelere bağlı olamaz",
                        );
                    }
                    if let Some((_, words)) = a.problem() {
                        return refuse(self, "assoc", &words);
                    }
                    f.push(("assoc", Val::Assoc(a)));
                }
            }
            // The scale was checked with the block rules (`body`).
            Entity::Insert(e) => {
                f.push(("block", Val::Block(&e.block)));
                f.push(("p", Val::Point(&e.p)));
                f.push(("scale", Val::Float(e.scale)));
                // Its own y factor (docs/adr/0315 §3), only when it is not the x one: one way to write an insert,
                // as the reader takes it.
                if let Some(y) = e.y_scale {
                    if y == e.scale || !kentos_contracts::blocks::scale_ok(y) {
                        self.path.push(Seg::Name(kind));
                        self.path.push(Seg::Name("yScale"));
                        return Err(self.fail(
                            Code::BadValue,
                            "y ölçeği pozitif olmalı ve x ölçeğine eşitse yazılmaz",
                        ));
                    }
                    f.push(("yScale", Val::Float(y)));
                }
                f.push(("rotation", Val::Float(e.rotation)));
                // Its moved attributes (docs/adr/0317 §1): no map when none.
                if !e.attribute_places.is_empty() {
                    f.push(("attributePlaces", Val::Places(&e.attribute_places)));
                }
                // Its parameter values (docs/adr/0318 §3): no map when none.
                if !e.parameters.is_empty() {
                    f.push(("parameters", Val::Params(&e.parameters)));
                }
                if e.mirror {
                    f.push(("mirror", Val::Bool(true)));
                }
                // Its clipping (docs/adr/0351 §1), checked as the reader checks it.
                if let Some(c) = &e.clipping {
                    if let Some(why) = c.problem() {
                        self.path.push(Seg::Name(kind));
                        self.path.push(Seg::Name("clipping"));
                        return Err(self.fail(Code::BadValue, &why));
                    }
                    f.push((
                        "clipping",
                        Val::Json(serde_json::to_value(c).unwrap_or_default()),
                    ));
                }
                // Its level and phase (docs/adr/0733 §1): no field when none.
                if !e.arch.is_empty() {
                    f.push((
                        "arch",
                        Val::Json(serde_json::to_value(&e.arch).unwrap_or_default()),
                    ));
                }
            }
            Entity::Table(e) => {
                let refuse = |this: &mut Self, field: &'static str, words: &str| {
                    this.path.push(Seg::Name(kind));
                    this.path.push(Seg::Name(field));
                    Err(this.fail(Code::BadValue, words))
                };
                // Only the drawing's: a block definition holds no table (docs/adr/0184 §1).
                if uid.is_none() {
                    return refuse(self, "rows", "blok tanımında tablo olamaz");
                }
                // A size that is not finite meets the float's own refusal (`non_finite`), with its place.
                if let Some((field, words)) = e.problem() {
                    let finite = match field {
                        "height" => e.height.is_finite(),
                        "rows" => e.rows.iter().all(|x| x.is_finite()),
                        "columns" => e.columns.iter().all(|x| x.is_finite()),
                        "frame" => e.frame.is_none_or(f64::is_finite),
                        _ => true,
                    };
                    if finite {
                        return refuse(self, field, &words);
                    }
                }
                if let Some((field, words)) = e.face.problem()
                    && (field != "oblique" || e.face.oblique.is_none_or(f64::is_finite))
                {
                    return refuse(self, field, &words);
                }
                f.push(("p", Val::Point(&e.p)));
                f.push(("rotation", Val::Float(e.rotation)));
                f.push(("height", Val::Float(e.height)));
                f.push(("rows", Val::Floats(&e.rows)));
                f.push(("columns", Val::Floats(&e.columns)));
                f.push(("cells", Val::Cells(&e.cells)));
                if !e.merges.is_empty() {
                    f.push(("merges", Val::Merges(&e.merges)));
                }
                if let Some(a) = &e.aligns {
                    f.push(("aligns", Val::Aligns(a)));
                }
                if e.header {
                    f.push(("header", Val::Bool(true)));
                }
                if let Some(g) = e.grid {
                    f.push(("grid", Val::Name(g.name())));
                }
                if let Some(w) = e.frame {
                    f.push(("frame", Val::Float(w)));
                }
                let face = &e.face;
                if let Some(id) = &face.text_style {
                    f.push(("textStyle", Val::Text(id)));
                }
                if let Some(font) = face.font {
                    f.push(("font", Val::Name(font.id())));
                }
                if face.bold {
                    f.push(("bold", Val::Bool(true)));
                }
                if face.italic {
                    f.push(("italic", Val::Bool(true)));
                }
                if let Some(o) = face.oblique {
                    f.push(("oblique", Val::Float(o)));
                }
                if let Some(source) = &e.source {
                    if source.objects().iter().any(EntityId::is_nil) {
                        return refuse(
                            self,
                            "source",
                            "tablonun kaynağındaki nesnenin kimliği boş olamaz",
                        );
                    }
                    match source {
                        // Schema 68 (docs/adr/0327 §4): a block schedule's source, as its JSON; schema 80's
                        // schedule of the drawing's objects too (docs/adr/0344 §3).
                        // Schema 182 (docs/adr/1030 §6): a data extraction table's recipe and what it was written from.
                        // Schema 222 (docs/adr/8030): Emsal ve TAKS tablosu.
                        TableSource::Blocks { .. }
                        | TableSource::Schedule { .. }
                        | TableSource::Extraction(_)
                        | TableSource::Zoning {}
                        | TableSource::Parking {}
                        | TableSource::Shelter {} => {
                            f.push((
                                "schedule",
                                Val::Json(serde_json::to_value(source).unwrap_or_default()),
                            ));
                        }
                        TableSource::File {
                            path,
                            digest,
                            copy,
                            overrides,
                            key_column,
                            ..
                        } => {
                            f.push(("source", Val::Source(source)));
                            // Schema 68 (docs/adr/0327 §5): a linked file's path, digest, copy and rule, as their JSON.
                            if path.is_some()
                                || digest.is_some()
                                || copy.is_some()
                                || !overrides.is_keep()
                                || key_column.is_some()
                            {
                                let mut link = serde_json::Map::new();
                                if let Some(p) = path {
                                    link.insert("path".into(), serde_json::json!(p));
                                }
                                if let Some(d) = digest {
                                    link.insert("digest".into(), serde_json::json!(d));
                                }
                                if let Some(c) = copy {
                                    link.insert("copy".into(), serde_json::json!(c));
                                }
                                if !overrides.is_keep() {
                                    link.insert("overrides".into(), serde_json::json!(overrides));
                                }
                                if let Some(key) = key_column {
                                    link.insert("keyColumn".into(), serde_json::json!(key));
                                }
                                f.push(("link", Val::Json(serde_json::Value::Object(link))));
                            }
                        }
                        _ => f.push(("source", Val::Source(source))),
                    }
                }
                // Schema 68 (docs/adr/0327 §1–§3): the cells' styles, formulas and fields, as their JSON.
                if !e.styles.is_empty() {
                    f.push((
                        "styles",
                        Val::Json(serde_json::to_value(&e.styles).unwrap_or_default()),
                    ));
                }
                if !e.formulas.is_empty() {
                    f.push((
                        "formulas",
                        Val::Json(serde_json::to_value(&e.formulas).unwrap_or_default()),
                    ));
                }
                if !e.fields.is_empty() {
                    f.push((
                        "fields",
                        Val::Json(serde_json::to_value(&e.fields).unwrap_or_default()),
                    ));
                }
                // Schema 182 (docs/adr/1030 §7): its parts, as their JSON.
                if let Some(b) = &e.breaks {
                    f.push((
                        "breaks",
                        Val::Json(serde_json::to_value(b).unwrap_or_default()),
                    ));
                }
                // Schema 185 (docs/adr/1126 §3): the table style it follows, by id.
                if let Some(id) = &e.table_style {
                    if id.is_empty() {
                        return refuse(self, "tableStyle", "tablonun tablo stili kimliği boş");
                    }
                    f.push(("tableStyle", Val::Text(id)));
                }
            }
            // The last part's.
            Entity::Image(_)
            | Entity::Raster(_)
            | Entity::Record(_)
            | Entity::PointCloud(_)
            | Entity::Leader(_) => self.object_c(entity, uid, f)?,
            // Written by object.
            Entity::Point(_)
            | Entity::Line(_)
            | Entity::Polyline(_)
            | Entity::Polygon(_)
            | Entity::Circle(_)
            | Entity::Arc(_)
            | Entity::Ellipse(_)
            | Entity::Spline(_)
            | Entity::Nurbs(_)
            | Entity::Xline(_)
            | Entity::Ray(_)
            | Entity::Wall(_)
            | Entity::Grid(_)
            | Entity::Column(_)
            | Entity::Stair(_)
            | Entity::Ramp(_)
            | Entity::Tag(_)
            | Entity::ViewMark(_)
            | Entity::Slab(_)
            | Entity::Beam(_)
            | Entity::Roof(_)
            | Entity::Railing(_)
            | Entity::Mass(_)
            | Entity::Space(_)
            | Entity::Opening(_)
            | Entity::Text(_) => {}
        }
        Ok(())
    }

    /// [`Self::object`]'s kinds, last part.
    fn object_c(
        &mut self,
        entity: &'d Entity,
        uid: Option<&'d EntityId>,
        f: &mut Vec<(&'static str, Val<'d>)>,
    ) -> Result<(), KcadError> {
        let kind = entity.kind();
        match entity {
            Entity::Image(e) => {
                let refuse = |this: &mut Self, field: &'static str, words: &str| {
                    this.path.push(Seg::Name(kind));
                    this.path.push(Seg::Name(field));
                    Err(this.fail(Code::BadValue, words))
                };
                // Only the drawing's: a block definition holds no picture (docs/adr/0192 §1).
                if uid.is_none() {
                    return refuse(self, "p", "blok tanımında resim olamaz");
                }
                let i = &e.image;
                // A number that is not finite meets the float's own refusal (`non_finite`), with its place.
                let finite = [i.p.x, i.p.y, i.width, i.height, i.rotation]
                    .iter()
                    .chain(i.opacity.iter())
                    .all(|v| v.is_finite())
                    && i.clip
                        .iter()
                        .flatten()
                        .all(|q| q.x.is_finite() && q.y.is_finite());
                if finite && let Some(words) = i.problem() {
                    let field = if i.clip.is_some() && words.contains("kırpma") {
                        "clip"
                    } else if words.contains("donukluğu") {
                        "opacity"
                    } else if words.contains("kaynağı") || words.contains("yolu") {
                        "asset"
                    } else {
                        "width"
                    };
                    return refuse(self, field, &words);
                }
                f.push(("p", Val::Point(&i.p)));
                f.push(("width", Val::Float(i.width)));
                f.push(("height", Val::Float(i.height)));
                f.push(("rotation", Val::Float(i.rotation)));
                if i.mirror {
                    f.push(("mirror", Val::Bool(true)));
                }
                if let Some(a) = &i.asset {
                    f.push(("asset", Val::Text(a)));
                }
                if let Some(file) = &i.file {
                    f.push(("file", Val::Text(file)));
                }
                if let Some(clip) = &i.clip {
                    f.push(("clip", Val::Points(clip)));
                }
                if let Some(o) = i.opacity {
                    f.push(("opacity", Val::Float(o)));
                }
            }
            Entity::Raster(e) => {
                let refuse = |this: &mut Self, field: &'static str, words: &str| {
                    this.path.push(Seg::Name(kind));
                    this.path.push(Seg::Name(field));
                    Err(this.fail(Code::BadValue, words))
                };
                // Only the drawing's: a block definition holds no raster (docs/adr/0204 §2).
                if uid.is_none() {
                    return refuse(self, "affine", "blok tanımında raster olamaz");
                }
                let r = &e.raster;
                let st = &r.style;
                // A number that is not finite meets the float's own refusal (`non_finite`), with its place.
                let finite = r
                    .affine
                    .iter()
                    .chain(&r.opacity)
                    .chain(&st.min)
                    .chain(&st.max)
                    .chain(&st.azimuth)
                    .chain(&st.altitude)
                    .chain(&st.z_factor)
                    .chain(&st.nodata)
                    .all(|v| v.is_finite());
                if finite && let Some(words) = r.problem() {
                    let field = if words.contains("oturtma kaydı") {
                        "georef"
                    } else if words.contains("Karo tablosu") {
                        "tiles"
                    } else if words.contains("dönüşüm") {
                        "affine"
                    } else if words.contains("donukluğu") {
                        "opacity"
                    } else if words.contains("HTTP") || words.contains("Adres") {
                        "url"
                    } else if words.contains("kaynağı") || words.contains("yolu") {
                        "asset"
                    } else if words.contains("genişliği") {
                        "width"
                    } else if words.contains("bandı") && !words.contains("gösterilemez") {
                        "bands"
                    } else {
                        "style"
                    };
                    return refuse(self, field, &words);
                }
                f.push(("affine", Val::Floats(&r.affine)));
                f.push(("width", Val::Uint(u64::from(r.width))));
                f.push(("height", Val::Uint(u64::from(r.height))));
                f.push(("bands", Val::Uint(u64::from(r.bands))));
                f.push(("sample", Val::Name(r.sample.name())));
                if let Some(a) = &r.asset {
                    f.push(("asset", Val::Text(a)));
                }
                if let Some(file) = &r.file {
                    f.push(("file", Val::Text(file)));
                }
                // Schema 31 (docs/adr/0207 §1).
                if let Some(url) = &r.url {
                    f.push(("url", Val::Text(url)));
                }
                f.push(("srid", Val::Uint(u64::from(r.srid))));
                f.push(("style", Val::RasterStyle(st)));
                if let Some(o) = r.opacity {
                    f.push(("opacity", Val::Float(o)));
                }
                // Schema 38 (docs/adr/0243 §6).
                if let Some(d) = &r.dataset {
                    f.push(("dataset", Val::Dataset(d)));
                }
                // Schema 88 (docs/adr/0518 §1): its georeference record, as its JSON.
                if let Some(g) = &r.georef {
                    f.push((
                        "georef",
                        Val::Json(serde_json::to_value(g).unwrap_or_default()),
                    ));
                }
                // Schema 103 (docs/adr/0627 §3): the GeoPackage tile table it shows, as its JSON.
                if let Some(t) = &r.tiles {
                    f.push((
                        "tiles",
                        Val::Json(serde_json::to_value(t).unwrap_or_default()),
                    ));
                }
            }
            // A record has no fields of its own; only the drawing's (docs/adr/0410 §2).
            Entity::Record(_) => {
                if uid.is_none() {
                    self.path.push(Seg::Name(kind));
                    return Err(
                        self.fail(Code::BadValue, "blok tanımında geometrisiz kayıt olamaz")
                    );
                }
            }
            Entity::PointCloud(e) => {
                let refuse = |this: &mut Self, field: &'static str, words: &str| {
                    this.path.push(Seg::Name(kind));
                    this.path.push(Seg::Name(field));
                    Err(this.fail(Code::BadValue, words))
                };
                // Only the drawing's: a block definition holds no cloud (docs/adr/0207 §3).
                if uid.is_none() {
                    return refuse(self, "sources", "blok tanımında nokta bulutu olamaz");
                }
                let c = &e.cloud;
                let st = &c.style;
                // A number that is not finite meets the float's own refusal (`non_finite`), with its place.
                let finite = c
                    .bounds
                    .iter()
                    .chain(c.sources.iter().flat_map(|s| s.bounds.iter()))
                    .chain(&c.opacity)
                    .chain(&st.min)
                    .chain(&st.max)
                    .chain(std::iter::once(&st.size))
                    .all(|v| v.is_finite());
                if finite && let Some(words) = c.problem() {
                    let field = if words.contains("donukluğu") {
                        "opacity"
                    } else if words.contains("nokta sayısı") {
                        "count"
                    } else if words.contains("bulutunun kapsamı") {
                        "bounds"
                    } else if words.contains("dosya")
                        || words.contains("Adres")
                        || words.contains("adresi")
                    {
                        "sources"
                    } else {
                        "style"
                    };
                    return refuse(self, field, &words);
                }
                f.push(("sources", Val::CloudSources(&c.sources)));
                f.push(("bounds", Val::Floats(&c.bounds)));
                f.push(("count", Val::Uint(c.count)));
                f.push(("srid", Val::Uint(u64::from(c.srid))));
                f.push(("style", Val::CloudStyle(st)));
                if let Some(o) = c.opacity {
                    f.push(("opacity", Val::Float(o)));
                }
            }
            Entity::Leader(e) => {
                let refuse = |this: &mut Self, field: &'static str, words: &str| {
                    this.path.push(Seg::Name(kind));
                    this.path.push(Seg::Name(field));
                    Err(this.fail(Code::BadValue, words))
                };
                if e.pts.len() < 2 {
                    let words = format!("kılavuzun {} köşesi var; en az iki olmalı", e.pts.len());
                    return refuse(self, "pts", &words);
                }
                // Not finite: the float's own refusal (`non_finite`), with its place.
                if e.height.is_finite() && e.height <= 0.0 {
                    let words = format!("kılavuzun yüksekliği {}; 0'dan büyük olmalı", e.height);
                    return refuse(self, "height", &words);
                }
                f.push(("pts", Val::Points(&e.pts)));
                f.push(("height", Val::Float(e.height)));
                f.push(("rotation", Val::Float(e.rotation)));
                if let Some(t) = &e.text {
                    if t.is_empty() {
                        return refuse(
                            self,
                            "text",
                            "kılavuzun notu boş; notsuz kılavuzun not alanı yazılmaz",
                        );
                    }
                    f.push(("text", Val::Text(t)));
                }
                if let Some(a) = e.arrow {
                    f.push(("arrow", Val::Name(a.name())));
                }
                // Its arrowhead's size (docs/adr/0205 §7); not finite meets the float's own refusal.
                if let Some(size) = e.arrow_size {
                    if size.is_finite() && !kentos_contracts::leader_arrow_holds(size) {
                        let words = format!(
                            "kılavuzun ok boyu {size}; notun yüksekliğinin {} ile {} katı olmalı",
                            kentos_contracts::MIN_LEADER_ARROW,
                            kentos_contracts::MAX_LEADER_ARROW
                        );
                        return refuse(self, "arrowSize", &words);
                    }
                    f.push(("arrowSize", Val::Float(size)));
                }
                if e.mask {
                    f.push(("mask", Val::Bool(true)));
                }
                // Schema 67 (docs/adr/0326): its arms, tip, content blocks and style, as their JSON.
                if let Some((field, words)) = kentos_contracts::leader_problem(e) {
                    return refuse(self, field, &words);
                }
                if !e.arms.is_empty() {
                    f.push((
                        "arms",
                        Val::Json(serde_json::to_value(&e.arms).unwrap_or_default()),
                    ));
                }
                if let Some(t) = &e.tip {
                    f.push((
                        "tip",
                        Val::Json(serde_json::to_value(t).unwrap_or_default()),
                    ));
                }
                if !e.blocks.is_empty() {
                    f.push((
                        "blocks",
                        Val::Json(serde_json::to_value(&e.blocks).unwrap_or_default()),
                    ));
                }
                if let Some(s) = &e.leader_style {
                    f.push(("leaderStyle", Val::Text(s)));
                }
            }
            // Written by object and object_b.
            Entity::Point(_)
            | Entity::Line(_)
            | Entity::Polyline(_)
            | Entity::Polygon(_)
            | Entity::Circle(_)
            | Entity::Arc(_)
            | Entity::Ellipse(_)
            | Entity::Spline(_)
            | Entity::Nurbs(_)
            | Entity::Xline(_)
            | Entity::Ray(_)
            | Entity::Wall(_)
            | Entity::Grid(_)
            | Entity::Column(_)
            | Entity::Stair(_)
            | Entity::Ramp(_)
            | Entity::Tag(_)
            | Entity::ViewMark(_)
            | Entity::Slab(_)
            | Entity::Beam(_)
            | Entity::Roof(_)
            | Entity::Railing(_)
            | Entity::Mass(_)
            | Entity::Space(_)
            | Entity::Opening(_)
            | Entity::Text(_)
            | Entity::Dimension(_)
            | Entity::Hatch(_)
            | Entity::Insert(_)
            | Entity::Table(_) => {}
        }
        Ok(())
    }
}
