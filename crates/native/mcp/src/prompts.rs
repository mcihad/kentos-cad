//! Ready requests (`prompts/list`, `prompts/get`, docs/adr/9520 §6): what a client shows its user as commands of its
//! own (a plan drawn, a drawing checked, a plan dimensioned). Each is a user's message that names the tools and their
//! order, so a model that never saw this server draws at once. They write nothing themselves.

use serde_json::{Value, json};

use crate::server::Fault;

struct Argument {
    name: &'static str,
    description: &'static str,
    required: bool,
}

struct Prompt {
    name: &'static str,
    title: &'static str,
    description: &'static str,
    arguments: &'static [Argument],
    /// The message, an argument's place written `{name}`.
    text: &'static str,
}

const PROMPTS: [Prompt; 3] = [
    Prompt {
        name: "plan-ciz",
        title: "Kat planı çiz",
        description: "Anlatılan planı duvar, kapı, pencere, mahal ve ölçüleriyle açık çizime çizer.",
        arguments: &[Argument {
            name: "istek",
            description: "Planın anlatımı: ölçüler, odalar, kapı ve pencereler (örneğin 10 × 8 m, 2+1 daire).",
            required: true,
        }],
        text: "Açık KentOS çizimine şu planı çiz: {istek}\n\n\
               1. drawing.summary ile çizimin durumuna bak; doluysa yeni planı çizilenlerin yanına yerleştir.\n\
               2. Bütün planı tek scene.draw çağrısıyla çiz: dış duvarlar kapalı bir wall, iç duvarlar, kapılar ve \
               pencereler (wall adıyla), her odaya bir space, dış ölçüler dimension. Katmanlar: Duvar, Kapı, Pencere, \
               Mahal, Ölçü.\n\
               3. scene.picture ile resmine bak; yanlış yerde kapı, kapanmayan mahal ya da üst üste binen yazı varsa \
               düzelt.\n\
               4. Ne çizdiğini kısaca söyle: mahaller ve alanları.",
    },
    Prompt {
        name: "cizimi-denetle",
        title: "Çizimi denetle",
        description: "Açık çizimi denetler ve bulguları önem sırasıyla söyler; bir şey değiştirmez.",
        arguments: &[],
        text: "Açık KentOS çizimini denetle. drawing.summary ve scene.picture ile çizimi tanı; \
               audit.list_providers'taki denetimlerden uygun olanları audit.run ile çalıştır. Bulguları önem \
               sırasıyla, yerleriyle ve nasıl düzeltileceğiyle yaz. Hiçbir şeyi değiştirme; düzeltmeleri öner.",
    },
    Prompt {
        name: "olculendir",
        title: "Planı ölçülendir",
        description: "Açık çizimdeki planın dış ve iç ölçülerini ekler.",
        arguments: &[],
        text: "Açık KentOS çizimindeki planı ölçülendir. scene.entities ile duvarların köşelerini oku. Dış ölçüleri \
               duvarların dışında iki sıra (parçalar ve toplam), iç ölçüleri mahallerin içinde dimension öğeleriyle \
               tek scene.draw çağrısında çiz; katman Ölçü. Sonra scene.picture ile bak ve çakışan ölçüleri düzelt.",
    },
];

/// `prompts/list`.
pub(crate) fn list() -> Value {
    let prompts: Vec<Value> = PROMPTS
        .iter()
        .map(|p| {
            let arguments: Vec<Value> = p
                .arguments
                .iter()
                .map(|a| json!({ "name": a.name, "description": a.description, "required": a.required }))
                .collect();
            json!({ "name": p.name, "title": p.title, "description": p.description, "arguments": arguments })
        })
        .collect();
    json!({ "prompts": prompts })
}

/// `prompts/get`: the message with the user's words in it.
pub(crate) fn get(params: &Value) -> Result<Value, Fault> {
    let name = params["name"].as_str().unwrap_or_default();
    let prompt = PROMPTS
        .iter()
        .find(|p| p.name == name)
        .ok_or_else(|| Fault::new(-32602, format!("Unknown prompt: {name}")))?;
    let mut text = prompt.text.to_owned();
    for a in prompt.arguments {
        let given = params["arguments"][a.name]
            .as_str()
            .unwrap_or_default()
            .trim();
        if given.is_empty() && a.required {
            return Err(Fault::new(
                -32602,
                format!("Invalid params: {} gerekli ({}).", a.name, a.description),
            ));
        }
        text = text.replace(&format!("{{{}}}", a.name), given);
    }
    Ok(json!({
        "description": prompt.description,
        "messages": [{ "role": "user", "content": { "type": "text", "text": text } }],
    }))
}
