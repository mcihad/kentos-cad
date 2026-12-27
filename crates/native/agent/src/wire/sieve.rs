//! What one's own server leaves in the text of an answer when it does not know its model's marks
//! (docs/adr/yapay-zeka-mcp.md, 9523 §3): the thinking a model writes between `<think>` and `</think>` before it
//! answers, and a tool call it wrote in words between `<tool_call>` and `</tool_call>`. The thinking goes where thinking
//! is shown; a call that names a tool offered is a call like any other; what is neither stays text, as it was written.

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};

use super::parse_input;
use crate::tools::{ToolNames, ToolSpec};

const THINK: [&str; 2] = ["<think>", "</think>"];
const CALL: [&str; 2] = ["<tool_call>", "</tool_call>"];

/// A piece of an answer's text, sorted.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Piece {
    Text(String),
    Thinking(String),
    /// A call written in words: the tool's name on the wire and its input.
    Call(String, Value),
}

/// Where the text is that came last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum At {
    /// Before the answer's first word: only here thinking begins.
    #[default]
    Start,
    Text,
    Thinking,
    /// The thinking is over; the blank lines before the answer are passed over.
    Thought,
    Call,
}

/// Sorts an answer's text as it comes.
#[derive(Debug, Default)]
pub(super) struct Sieve {
    offered: Offered,
    at: At,
    /// What came and is not told apart yet: a mark may have come half way.
    held: String,
}

impl Sieve {
    pub(super) fn new(offered: Offered) -> Sieve {
        Sieve {
            offered,
            ..Sieve::default()
        }
    }

    /// The next of the text; what can be told apart goes to `out`.
    pub(super) fn take(&mut self, piece: &str, out: &mut Vec<Piece>) {
        self.held.push_str(piece);
        while self.step(out) {}
    }

    /// The text is over: what was held goes out. A call whose last mark never came is read all the same.
    pub(super) fn end(&mut self, out: &mut Vec<Piece>) {
        let held = std::mem::take(&mut self.held);
        let at = std::mem::replace(&mut self.at, At::Text);
        if held.is_empty() {
            return;
        }
        out.push(match at {
            At::Start | At::Text | At::Thought => Piece::Text(held),
            At::Thinking => Piece::Thinking(held),
            At::Call => self.called(&held, ""),
        });
    }

    /// One mark further; false when the rest has to come first.
    fn step(&mut self, out: &mut Vec<Piece>) -> bool {
        match self.at {
            At::Start => {
                let begun = self.held.trim_start();
                if let Some(rest) = begun.strip_prefix(THINK[0]) {
                    self.held = rest.to_owned();
                    self.at = At::Thinking;
                    return true;
                }
                if THINK[0].starts_with(begun) {
                    return false;
                }
                self.at = At::Text;
                true
            }
            At::Text => self.until(CALL[0], Piece::Text, At::Call, out),
            At::Thinking => self.until(THINK[1], Piece::Thinking, At::Thought, out),
            At::Thought => {
                self.held = self.held.trim_start().to_owned();
                if self.held.is_empty() {
                    return false;
                }
                self.at = At::Text;
                true
            }
            At::Call => {
                let Some(end) = self.held.find(CALL[1]) else {
                    return false;
                };
                let said = self.held[..end].to_owned();
                self.held.drain(..end + CALL[1].len());
                self.at = At::Text;
                let call = self.called(&said, CALL[1]);
                out.push(call);
                true
            }
        }
    }

    /// Gives out what stands before `mark` and goes on after it as `next`; without the mark, all but what may be its
    /// beginning.
    fn until(
        &mut self,
        mark: &str,
        piece: fn(String) -> Piece,
        next: At,
        out: &mut Vec<Piece>,
    ) -> bool {
        let found = self.held.find(mark);
        let ready = found.unwrap_or_else(|| self.held.len() - begun(&self.held, mark));
        let text: String = self.held.drain(..ready).collect();
        if !text.is_empty() {
            out.push(piece(text));
        }
        if found.is_some() {
            self.held.drain(..mark.len());
            self.at = next;
        }
        found.is_some()
    }

    /// What stood between a call's marks: a call, or the text it was.
    fn called(&self, said: &str, end: &str) -> Piece {
        match self.offered.read(said) {
            Some((name, input)) => Piece::Call(name, input),
            None => Piece::Text(format!("{}{said}{end}", CALL[0])),
        }
    }
}

/// The length of the beginning of `mark` that `text` ends with (never all of it).
fn begun(text: &str, mark: &str) -> usize {
    (1..mark.len())
        .rev()
        .find(|&n| text.ends_with(&mark[..n]))
        .unwrap_or(0)
}

/// The tools a call written in words may name, by their name on the wire and the app's: the name on the wire and the
/// fields whose value is text.
#[derive(Clone, Debug, Default)]
pub(super) struct Offered(HashMap<String, (String, HashSet<String>)>);

impl Offered {
    pub(super) fn new(tools: &[ToolSpec], names: &ToolNames) -> Offered {
        let mut map = HashMap::new();
        for tool in tools {
            let wire = names.wire(&tool.name);
            let texts: HashSet<String> = tool.input_schema["properties"]
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(_, schema)| schema["type"] == "string")
                .map(|(field, _)| field.clone())
                .collect();
            map.insert(tool.name.clone(), (wire.clone(), texts.clone()));
            map.insert(wire.clone(), (wire, texts));
        }
        Offered(map)
    }

    /// The call in `said`: `{"name": …, "arguments": {…}}`, or `<function=…>` with a `<parameter=…>` for each field.
    fn read(&self, said: &str) -> Option<(String, Value)> {
        let said = said.trim();
        if let Some(rest) = said.strip_prefix("<function=") {
            return self.tagged(rest);
        }
        let call = serde_json::Deserializer::from_str(said)
            .into_iter::<Value>()
            .next()?
            .ok()?;
        let call = if call["function"].is_object() {
            &call["function"]
        } else {
            &call
        };
        let (wire, _) = self.0.get(call["name"].as_str()?)?;
        let given = ["arguments", "parameters", "input"]
            .iter()
            .find_map(|field| call.get(field));
        let input = match given {
            None | Some(Value::Null) => Value::Object(Map::new()),
            Some(Value::String(text)) => parse_input(text)?,
            Some(value) => value.clone(),
        };
        Some((wire.clone(), input))
    }

    fn tagged(&self, said: &str) -> Option<(String, Value)> {
        let (name, mut rest) = said.split_once('>')?;
        let (wire, texts) = self.0.get(name.trim())?;
        let mut input = Map::new();
        while let Some((_, field)) = rest.split_once("<parameter=") {
            let (name, value) = field.split_once('>')?;
            // A value whose own last mark was left out ends where the next field or the call's end begins.
            let end = ["</parameter>", "<parameter=", "</function>"]
                .iter()
                .filter_map(|mark| value.find(mark))
                .min()
                .unwrap_or(value.len());
            let name = name.trim();
            let text = value[..end].trim_matches('\n');
            let read = (!texts.contains(name))
                .then(|| serde_json::from_str(text.trim()).ok())
                .flatten();
            input.insert(
                name.to_owned(),
                read.unwrap_or_else(|| Value::String(text.to_owned())),
            );
            rest = &value[end..];
        }
        Some((wire.clone(), Value::Object(input)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sieve() -> Sieve {
        let tools = [
            ToolSpec::new(
                "extension.run",
                "Eklenti komutu",
                json!({"type": "object", "properties": {
                    "command": {"type": "string"}, "params": {"type": "object"}, "wait": {"type": "boolean"}
                }}),
            ),
            ToolSpec::new("scene.layers", "Katmanlar", json!({"type": "object"})),
        ];
        let names = ToolNames::new(tools.iter().map(|t| t.name.as_str()));
        Sieve::new(Offered::new(&tools, &names))
    }

    /// `text` sorted, coming `step` characters at a time; pieces of one kind that follow each other are joined.
    fn sorted(text: &str, step: usize) -> Vec<Piece> {
        let mut sieve = sieve();
        let mut out = Vec::new();
        let letters: Vec<char> = text.chars().collect();
        for piece in letters.chunks(step) {
            sieve.take(&piece.iter().collect::<String>(), &mut out);
        }
        sieve.end(&mut out);
        let mut joined: Vec<Piece> = Vec::new();
        for piece in out {
            match (joined.last_mut(), piece) {
                (Some(Piece::Text(have)), Piece::Text(more))
                | (Some(Piece::Thinking(have)), Piece::Thinking(more)) => have.push_str(&more),
                (_, piece) => joined.push(piece),
            }
        }
        joined
    }

    #[test]
    fn thinking_and_written_calls_are_told_from_the_answer_however_the_pieces_come() {
        let said = "<think>\nÖnce katmanlara bak.\n</think>\n\nBakıyorum.\n<tool_call>\n{\"name\": \"scene__layers\", \
                    \"arguments\": {}}\n</tool_call>\n<tool_call>\n{\"name\": \"extension.run\", \"arguments\": \
                    {\"command\": \"denetle-tam\"}}\n</tool_call>";
        let whole = sorted(said, said.len());
        assert_eq!(
            whole,
            [
                Piece::Thinking("\nÖnce katmanlara bak.\n".into()),
                Piece::Text("Bakıyorum.\n".into()),
                Piece::Call("scene__layers".into(), json!({})),
                Piece::Text("\n".into()),
                Piece::Call("extension__run".into(), json!({"command": "denetle-tam"})),
            ]
        );
        for step in [1, 2, 3, 7, 20] {
            assert_eq!(sorted(said, step), whole, "{step} characters at a time");
        }
    }

    #[test]
    fn a_call_in_tags_keeps_its_texts_and_reads_the_rest_as_json() {
        let said = "<tool_call>\n<function=extension__run>\n<parameter=command>\n101\n</parameter>\n<parameter=params>\n\
                    {\"yencok\": 12.5}\n</parameter>\n<parameter=wait>\ntrue\n</parameter>\n</function>\n</tool_call>";
        assert_eq!(
            sorted(said, 5),
            [Piece::Call(
                "extension__run".into(),
                json!({"command": "101", "params": {"yencok": 12.5}, "wait": true})
            )]
        );
    }

    #[test]
    fn a_call_cut_before_its_last_mark_is_read_and_what_is_no_call_stays_text() {
        assert_eq!(
            sorted("<tool_call>{\"name\": \"scene.layers\"}", 4),
            [Piece::Call("scene__layers".into(), json!({}))]
        );
        for text in [
            "<tool_call>{\"name\": \"yok.boyle\", \"arguments\": {}}</tool_call>",
            "<tool_call>katmanlar</tool_call> yazılır.",
            "Kot 3 < 4 ve <b>kalın</b> <",
            "Etiketin adı <think> olsun.",
            "  İki boşlukla başlar.",
        ] {
            assert_eq!(sorted(text, 3), [Piece::Text(text.into())]);
        }
    }
}
