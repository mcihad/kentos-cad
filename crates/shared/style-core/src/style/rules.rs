//! What a layer's renderer must be to be written: the command `cad.layers.renderer` refuses any other, saying why. The
//! drawing reads what older files hold leniently (`Symbols::read_renderer`).

use kentos_geometry_core::api::json::Json;

/// Why `renderer` is not one a layer draws with; None when it is. A layer draws every object with one set of symbols:
/// `{ "type": "single", "symbols": { "marker"?, "line"?, "fill"? } }`.
pub fn renderer_problem_text(renderer: &str) -> Option<String> {
    match Json::parse(renderer) {
        Ok(v) => problem(&v),
        Err(e) => Some(format!("Katmanın çizimi okunamadı: {e}")),
    }
}

fn problem(v: &Json) -> Option<String> {
    match v.get("type") {
        Json::Str(t) if t == "single" => {}
        Json::Str(t) => {
            return Some(format!(
                "“{t}” türünde katman çizimi yok: katmanın bütün nesneleri tek sembolle çizilir (“single”)."
            ));
        }
        _ => return Some("Katman çiziminin türü (“type”) yazılmamış: “single” yazın.".into()),
    }
    let Json::Obj(symbols) = v.get("symbols") else {
        return Some(
            "“symbols” bir nesne değil: “marker”, “line” ve “fill” sembollerini verin.".into(),
        );
    };
    symbols.iter().find_map(|(key, symbol)| {
        if !matches!(key.as_str(), "marker" | "line" | "fill") {
            Some(format!(
                "“symbols.{key}” yok: “marker”, “line” ya da “fill” yazın."
            ))
        } else if !matches!(symbol, Json::Obj(_) | Json::Null) {
            Some(format!("“symbols.{key}” bir sembol değil."))
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::renderer_problem_text;

    #[test]
    fn only_one_set_of_symbols_is_written() {
        let ok = r#"{"type":"single","symbols":{"line":{"ref":"a"},"fill":null}}"#;
        assert_eq!(renderer_problem_text(ok), None);
        for bad in [
            "{",
            "{}",
            r#"{"type":"categorized","expr":"Tür","categories":[]}"#,
            r#"{"type":"single"}"#,
            r#"{"type":"single","symbols":{"line":"a"}}"#,
            r#"{"type":"single","symbols":{"lines":{"ref":"a"}}}"#,
        ] {
            assert!(renderer_problem_text(bad).is_some(), "{bad}");
        }
    }
}
