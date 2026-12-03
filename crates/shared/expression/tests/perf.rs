//! Expressions on 10⁵ and 10⁶ objects (docs/perf/README.md, docs/adr/0100):
//! the table the browser sends (`rows`), evaluated into a column, every
//! value read back, as a processing run or a layer's style asks; the column
//! engine against the tree evaluator it replaced (`reference`, the same
//! build), each on the same table. p50 and p95 of repeated runs after a
//! warm-up. Runs only on purpose:
//!   cargo test --release -p kentos-expression --test perf -- --ignored --nocapture
//! EXPRESSION_N sets the numbers of objects (comma separated), EXPRESSION_RUNS
//! the runs; with EXPRESSION_PERF_OUT (a directory) and EXPRESSION_PERF_LABEL
//! the table is also written to `<out>/expression-native-<label>-<date>.md`.

mod reference;

use kentos_geometry_core::coords::Coords;
use std::fmt::Write as _;
use std::process::Command;
use std::time::Instant;

use kentos_expression::exec::Slot;
use kentos_expression::geometry::Shapes;
use kentos_expression::rows::{
    As, Column, EMPTY, Layout, MEASURE_STRIDE, RowsInput, Table, evaluate_rows,
};
use kentos_expression::{
    Builtin, FieldDef, FieldSource, FieldType, Geometry, Objects as Host, Schema, Value, compile,
    compile_with,
};
use kentos_geometry_core::entity::Shape;
use kentos_geometry_core::store::draw::measure_record;
use kentos_geometry_core::vec2::Vec2;

/// A condition, a numbering, an area as text, a rounded number, a geometry condition, arithmetic on an attribute.
const CASES: [(&str, As); 6] = [
    ("Nitelik = 'Arsa' ve $alan > 500", As::Bool),
    ("'P' || doldur($sıra, 5)", As::Text),
    ("metin($alan, 2) || ' m²'", As::Text),
    ("yuvarla($alan, 2)", As::Number),
    ("$alan / 10000 > 0.05 ve $uzunluk < 400", As::Bool),
    ("Parsel * 2 + 1", As::Number),
];

/// The objects as the web's benchmark makes them:
/// Parsel 1…n, Nitelik Tarla for every third and Arsa otherwise, an area of 0…1000 m².
struct Objects {
    n: usize,
    parsel: Vec<String>,
    nitelik: Vec<&'static str>,
    measures: Vec<f64>,
}

fn objects(n: usize) -> Objects {
    let mut measures = vec![0.0; n * MEASURE_STRIDE];
    for i in 0..n {
        measures[i * MEASURE_STRIDE] = 7.0;
        measures[i * MEASURE_STRIDE + 2] = (i as f64 * 2.22) % 1000.0;
    }
    Objects {
        n,
        parsel: (1..=n).map(|i| i.to_string()).collect(),
        nitelik: (0..n)
            .map(|i| if i % 3 == 0 { "Tarla" } else { "Arsa" })
            .collect(),
        measures,
    }
}

/// The table for an expression's fields (text slots in its order), as the browser builds it.
fn table(o: &Objects, fields: &[String]) -> (String, Vec<i32>) {
    let mut texts = String::new();
    let mut lens = Vec::with_capacity(o.n * fields.len());
    for i in 0..o.n {
        for f in fields {
            let v = match f.as_str() {
                "Parsel" => o.parsel[i].as_str(),
                "Nitelik" => o.nitelik[i],
                _ => {
                    lens.push(-1);
                    continue;
                }
            };
            texts.push_str(v);
            lens.push(v.encode_utf16().count() as i32);
        }
    }
    (texts, lens)
}

/// p50 and p95 in milliseconds.
fn quantiles(ms: &mut [f64]) -> (f64, f64) {
    ms.sort_by(f64::total_cmp);
    let q = |p: f64| ms[((p * ms.len() as f64) as usize).min(ms.len() - 1)];
    (q(0.5), q(0.95))
}

fn env_list(name: &str, default: &[usize]) -> Vec<usize> {
    std::env::var(name)
        .ok()
        .map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect())
        .unwrap_or_else(|| default.to_vec())
}

/// A command's first line of output, or "?".
fn output(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.lines().next().map(str::to_string))
        .unwrap_or_else(|| "?".into())
}

/// The machine, as docs/perf's other files name it.
fn machine() -> String {
    let cpu = std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("model name"))
                .and_then(|l| l.split(':').nth(1))
                .map(|m| m.trim().to_string())
        })
        .unwrap_or_else(|| "?".into());
    let threads = std::thread::available_parallelism().map_or(0, |n| n.get());
    let os = std::fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("PRETTY_NAME="))
                .map(|l| l["PRETTY_NAME=".len()..].trim_matches('"').to_string())
        })
        .unwrap_or_else(|| "?".into());
    format!(
        "{cpu}, {threads} iş parçacığı; {os} ({}); {}, `--release`",
        output("uname", &["-r"]),
        output("rustc", &["-V"])
    )
}

#[test]
#[ignore = "a measurement: cargo test --release -p kentos-expression --test perf -- --ignored --nocapture"]
fn measures_expressions_on_many_objects() {
    let runs = env_list("EXPRESSION_RUNS", &[20])[0];
    let warm = 3;
    let sizes = env_list("EXPRESSION_N", &[100_000, 1_000_000]);
    // rows[case][size] = ((old p50, old p95), (new p50, new p95))
    let mut rows = vec![Vec::new(); CASES.len()];
    for &n in &sizes {
        let o = objects(n);
        println!("\n{n} nesne, bütün değerler okunarak (tablo dahil değil)");
        for (k, (source, want)) in CASES.into_iter().enumerate() {
            let e = compile(source).unwrap_or_else(|e| panic!("{source}: {}", e.text()));
            let old =
                reference::compile(source).unwrap_or_else(|e| panic!("{source}: {}", e.text()));
            let (texts, lens) = table(&o, &e.fields);
            let input = || RowsInput {
                n,
                texts: &texts,
                text_lens: &lens,
                numbers: &[],
                measures: if e.needs.measured { &o.measures } else { &[] },
                scale: f64::NAN,
            };
            // The old path: its table, the tree walked per object.
            let old_rows =
                || reference::evaluate_rows(&old, &input(), want).unwrap_or_else(|m| panic!("{m}"));
            let new_rows = || evaluate_rows(&e, &input(), want).unwrap_or_else(|m| panic!("{m}"));
            let bits = |c: &Column| {
                (
                    c.kinds.clone(),
                    c.numbers.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    c.texts.clone(),
                    c.text_lens.clone(),
                )
            };
            assert!(
                bits(&old_rows()) == bits(&new_rows()),
                "{source}: the engines disagree"
            );
            let once = |run_once: &dyn Fn() -> Column| {
                let t = Instant::now();
                let c = run_once();
                let filled = c.kinds.iter().filter(|&&k| k != EMPTY).count();
                let elapsed = t.elapsed().as_secs_f64() * 1000.0;
                assert_eq!(filled, n, "{source}");
                elapsed
            };
            // Old and new take turns, so the machine's other work falls on both alike.
            let (mut old_ms, mut new_ms) = (Vec::with_capacity(runs), Vec::with_capacity(runs));
            for run in 0..warm + runs {
                let (x, y) = (once(&old_rows), once(&new_rows));
                if run >= warm {
                    old_ms.push(x);
                    new_ms.push(y);
                }
            }
            let (a, b) = (quantiles(&mut old_ms), quantiles(&mut new_ms));
            println!(
                "{source:<40} eski p50 {:7.2} ms, yeni p50 {:7.2} ms (p95 {:.2} / {:.2}), {:.1}×",
                a.0,
                b.0,
                a.1,
                b.1,
                a.0 / b.0
            );
            rows[k].push((a, b));
        }
    }
    // One object at a time (`Expr::evaluate` through a scope, as the style
    // engine draws a symbol): the first size, each object's value read.
    let n = sizes[0];
    let o = objects(n);
    println!("\n{n} nesne, tek tek (Expr::evaluate)");
    let mut single = Vec::new();
    for (source, _) in CASES {
        let e = compile(source).unwrap_or_else(|e| panic!("{source}: {}", e.text()));
        let old = reference::compile(source).unwrap_or_else(|e| panic!("{source}: {}", e.text()));
        let (texts, lens) = table(&o, &e.fields);
        let input = || RowsInput {
            n,
            texts: &texts,
            text_lens: &lens,
            numbers: &[],
            measures: if e.needs.measured { &o.measures } else { &[] },
            scale: f64::NAN,
        };
        let new_table = Table::new(input(), Layout::new(e.fields.len(), e.needs))
            .unwrap_or_else(|m| panic!("{m}"));
        let old_table = reference::OldTable::new(
            input(),
            reference::OldLayout::new(old.fields.len(), old.needs),
        )
        .unwrap_or_else(|m| panic!("{m}"));
        let once = |each: &dyn Fn(usize) -> bool| {
            let t = Instant::now();
            let filled = (0..n).filter(|&i| each(i)).count();
            let elapsed = t.elapsed().as_secs_f64() * 1000.0;
            assert_eq!(filled, n, "{source}");
            elapsed
        };
        let (mut old_ms, mut new_ms) = (Vec::with_capacity(runs), Vec::with_capacity(runs));
        for run in 0..warm + runs {
            let x = once(&|i| old.evaluate(&old_table.row(i, None)) != Value::Null);
            let y = once(&|i| e.evaluate(&new_table.row(i, None)) != Value::Null);
            if run >= warm {
                old_ms.push(x);
                new_ms.push(y);
            }
        }
        let (a, b) = (quantiles(&mut old_ms), quantiles(&mut new_ms));
        println!(
            "{source:<40} eski p50 {:7.2} ms, yeni p50 {:7.2} ms, {:.1}×",
            a.0,
            b.0,
            a.0 / b.0
        );
        single.push((a, b));
    }
    let typed = typed_and_shapes(&sizes, runs, warm);
    let Ok(out) = std::env::var("EXPRESSION_PERF_OUT") else {
        return;
    };
    let label = std::env::var("EXPRESSION_PERF_LABEL").unwrap_or_else(|_| "olcum".into());
    let date = output("date", &["+%Y-%m-%d"]);
    let commit = output("git", &["rev-parse", "--short", "HEAD"]);
    let mut md = format!(
        "# İfade motoru, native: {label} ({date}, {commit})\n\n{}. {runs} koşu ({warm} ısınma), p50 / p95 ms.\n\n\
         Test `crates/shared/expression/tests/perf.rs`: web'in ölçümündeki nesneler (Parsel 1…n, her üçüncüsü Tarla ötekiler Arsa, 0…1000 m² alan) \
         tarayıcının gönderdiği tabloda (`rows`); ifade bir sütuna değerlendirilir, bütün değerler okunur. Tablonun kurulması dahil değildir. \
         “Eski” aynı yapıdaki ağaç değerlendiricisidir (`tests/reference`, 23cc8f7'nin kodu), “yeni” sütun motoru; ikisi aynı tabloda aynı sütunu verir.\n\n| İfade | Biçim |",
        machine()
    );
    for n in &sizes {
        let _ = write!(md, " {n} nesne: eski / yeni (p50) | kat |");
    }
    md.push_str("\n|---|---|");
    for _ in &sizes {
        md.push_str("---|---|");
    }
    md.push('\n');
    for (k, (source, want)) in CASES.iter().enumerate() {
        let _ = write!(md, "| `{}` | {want:?} |", source.replace('|', "\\|"));
        for ((a50, _), (b50, _)) in &rows[k] {
            let _ = write!(md, " {a50:.2} / {b50:.2} | {:.1}× |", a50 / b50);
        }
        md.push('\n');
    }
    let _ = write!(
        md,
        "\nTek tek (`Expr::evaluate`, bir kapsamdan; stil motorunun bir sembolü çizerken yaptığı gibi), {} nesne, p50 ms:\n\n| İfade | Eski | Yeni | Kat |\n|---|---|---|---|\n",
        sizes[0]
    );
    for ((source, _), ((a50, _), (b50, _))) in CASES.iter().zip(&single) {
        let _ = writeln!(
            md,
            "| `{}` | {a50:.2} | {b50:.2} | {:.1}× |",
            source.replace('|', "\\|"),
            a50 / b50
        );
    }
    md.push_str(
        "\nTipli alan ve şekillerden geometri (ADR 0100 §3; yeni motor, p50 ms). `Kat` bir kez sayı sütunu (kullanıcı alanı), bir kez metin \
         özniteliği; `$alan` bir kez şekillerden (`geometry::Shapes`, hesap dahil), bir kez deponun ölçü kaydıyla (kaydın hesabı dahil). \
         Nesneler 10 × 10 … 13 × 13 m kareler.\n\n| İfade | Yol |",
    );
    for n in &sizes {
        let _ = write!(md, " {n} nesne |");
    }
    md.push_str("\n|---|---|");
    for _ in &sizes {
        md.push_str("---|");
    }
    md.push('\n');
    for (label, path, times) in &typed {
        let _ = write!(md, "| `{}` | {path} |", label.replace('|', "\\|"));
        for t in times {
            let _ = write!(md, " {t:.2} |");
        }
        md.push('\n');
    }
    md.push_str("\np95 (eski / yeni):\n\n");
    for (k, (source, _)) in CASES.iter().enumerate() {
        let _ = write!(md, "- `{}`:", source.replace('|', "\\|"));
        for (n, ((_, a95), (_, b95))) in sizes.iter().zip(&rows[k]) {
            let _ = write!(md, " {n} nesnede {a95:.2} / {b95:.2} ms;");
        }
        md.push('\n');
    }
    let path = format!("{out}/expression-native-{label}-{date}.md");
    std::fs::write(&path, md).unwrap_or_else(|e| panic!("{path}: {e}"));
    println!("\n{path} yazıldı.");
}

/// A layer with a typed number field and squares (docs/adr/0100 §3).
struct Squares<'d> {
    kat: &'d [f64],
    kat_text: &'d [String],
    shapes: Shapes<'d, Box<dyn Fn(usize) -> Option<&'d Shape> + 'd>>,
}

impl<'d> Host<'d> for Squares<'d> {
    fn len(&self) -> usize {
        self.kat.len()
    }

    fn field(&self, _name: &str, ty: FieldType, start: usize, mut slot: Slot<'_, 'd>) {
        let (kat, text) = (self.kat, self.kat_text);
        match ty {
            FieldType::Number => slot.numbers(|i| (true, kat[start + i])),
            _ => {
                for i in 0..slot.len() {
                    slot.text(i, Some(text[start + i].as_str()));
                }
            }
        }
    }

    fn geometry(&self, what: Geometry, start: usize, slot: Slot<'_, 'd>) {
        self.shapes.fill(what, start, slot);
    }

    fn builtin(&self, _what: Builtin, _start: usize, mut slot: Slot<'_, 'd>) {
        for i in 0..slot.len() {
            slot.number(i, None);
        }
    }
}

/// Typed number field against text, geometry from shapes against the
/// measures record: (expression, path, p50 per size).
fn typed_and_shapes(sizes: &[usize], runs: usize, warm: usize) -> Vec<(String, String, Vec<f64>)> {
    let mut rows: Vec<(String, String, Vec<f64>)> = Vec::new();
    fn add(rows: &mut Vec<(String, String, Vec<f64>)>, label: &str, path: &str, t: f64) {
        match rows.iter_mut().find(|r| r.0 == label && r.1 == path) {
            Some(r) => r.2.push(t),
            None => rows.push((label.into(), path.into(), vec![t])),
        }
    }
    let schema = Schema {
        variables: Vec::new(),
        fields: vec![FieldDef {
            name: "Kat".into(),
            ty: FieldType::Number,
            source: FieldSource::User,
            description: String::new(),
        }],
        world: false,
        relations: false,
        ..Default::default()
    };
    for &n in sizes {
        let kat: Vec<f64> = (0..n).map(|i| (i % 12) as f64).collect();
        let kat_text: Vec<String> = kat.iter().map(|k| k.to_string()).collect();
        let shapes: Vec<Shape> = (0..n)
            .map(|i| {
                let (x, y, s) = (
                    487000.0 + (i % 1000) as f64 * 20.0,
                    4420000.0 + (i / 1000) as f64 * 20.0,
                    10.0 + (i % 4) as f64,
                );
                Shape::Polygon {
                    pts: Coords::plane(vec![
                        Vec2::new(x, y),
                        Vec2::new(x + s, y),
                        Vec2::new(x + s, y + s),
                        Vec2::new(x, y + s),
                    ]),
                    bulges: None,
                    holes: None,
                    parts: None,
                }
            })
            .collect();
        let sq = &shapes;
        let layer = || Squares {
            kat: &kat,
            kat_text: &kat_text,
            shapes: Shapes::new(Box::new(move |i| sq.get(i))),
        };
        let time = |f: &dyn Fn() -> usize| {
            let mut ms = Vec::with_capacity(runs);
            for run in 0..warm + runs {
                let t = Instant::now();
                let filled = f();
                let elapsed = t.elapsed().as_secs_f64() * 1000.0;
                assert_eq!(filled, n);
                if run >= warm {
                    ms.push(elapsed);
                }
            }
            quantiles(&mut ms).0
        };
        let filled = |c: &Column| c.kinds.iter().filter(|&&k| k != EMPTY).count();
        let typed = compile_with("Kat * 2 + 1", &schema).unwrap_or_else(|e| panic!("{}", e.text()));
        let text = compile("Kat * 2 + 1").unwrap_or_else(|e| panic!("{}", e.text()));
        let l = layer();
        add(
            &mut rows,
            "Kat * 2 + 1",
            "sayı alanı",
            time(&|| filled(&typed.evaluate_objects(&l, As::Number))),
        );
        add(
            &mut rows,
            "Kat * 2 + 1",
            "metin özniteliği",
            time(&|| filled(&text.evaluate_objects(&l, As::Number))),
        );
        for src in ["$alan > 500", "yuvarla($alan, 2)"] {
            let e = compile(src).unwrap_or_else(|e| panic!("{}", e.text()));
            add(
                &mut rows,
                src,
                "şekillerden",
                time(&|| filled(&e.evaluate_objects(&layer(), As::Value))),
            );
            // The web's path: the store's measures record, then the table.
            add(
                &mut rows,
                src,
                "ölçü kaydıyla",
                time(&|| {
                    let mut measures = Vec::with_capacity(n * MEASURE_STRIDE);
                    for s in &shapes {
                        measure_record(Some(s), &mut measures);
                    }
                    let input = RowsInput {
                        n,
                        texts: "",
                        text_lens: &[],
                        numbers: &[],
                        measures: &measures,
                        scale: f64::NAN,
                    };
                    filled(&evaluate_rows(&e, &input, As::Value).unwrap_or_else(|m| panic!("{m}")))
                }),
            );
        }
        for src in ["$merkez_y", "$genişlik * $yükseklik"] {
            let e = compile(src).unwrap_or_else(|e| panic!("{}", e.text()));
            add(
                &mut rows,
                src,
                "şekillerden",
                time(&|| filled(&e.evaluate_objects(&layer(), As::Value))),
            );
        }
        println!("\n{n} nesne, tipli alan ve şekillerden geometri (yeni motor)");
        for (label, path, t) in &rows {
            println!(
                "{label:<32} {path:<18} p50 {:7.2} ms",
                t.last().copied().unwrap_or(f64::NAN)
            );
        }
    }
    rows
}

/// Objects with named text fields (kept elsewhere: the engine borrows their
/// texts) and, when they are in a store, their shapes.
struct Named<'a> {
    name: &'static str,
    ids: Vec<f64>,
    fields: Vec<(&'static str, &'a [String])>,
    store: Option<&'a kentos_geometry_core::store::Store>,
}

impl<'s, 'a: 's> Host<'s> for Named<'a> {
    fn len(&self) -> usize {
        self.ids.len()
    }

    fn field(&self, name: &str, _ty: FieldType, start: usize, mut slot: Slot<'_, 's>) {
        let column: Option<&'a [String]> = self
            .fields
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| *v);
        for i in 0..slot.len() {
            slot.text(i, column.and_then(|v| v.get(start + i)).map(String::as_str));
        }
    }

    fn geometry(&self, what: Geometry, start: usize, slot: Slot<'_, 's>) {
        let store = self.store;
        Shapes::new(|i| store.and_then(|s| s.get(self.ids[i])).map(|it| &it.shape))
            .fill(what, start, slot);
    }

    fn builtin(&self, what: Builtin, start: usize, mut slot: Slot<'_, 's>) {
        for i in 0..slot.len() {
            match what {
                Builtin::Layer => slot.text(i, Some(self.name)),
                Builtin::Id => slot.number(i, Some(self.ids[start + i])),
                _ => slot.text(i, None),
            }
        }
    }
}

impl kentos_expression::world::LayerObjects for Named<'_> {
    fn source<'s>(
        &'s self,
        e: &'s kentos_expression::Expr,
    ) -> Box<dyn kentos_expression::exec::Source<'s> + 's> {
        Box::new(kentos_expression::host::objects_source(
            e,
            self as &dyn Host<'s>,
        ))
    }
}

/// A square of `side` metres with its lower left corner at (x, y), as the store reads one.
fn square(id: f64, layer: &str, x: f64, y: f64, side: f64) -> String {
    format!(
        r#"{{"id":{id},"layerId":"{layer}","kind":"polygon","pts":[{{"x":{x},"y":{y}}},{{"x":{},"y":{y}}},{{"x":{},"y":{}}},{{"x":{x},"y":{}}}]}}"#,
        x + side,
        x + side,
        y + side,
        y + side
    )
}

/// The language's additions (docs/adr/0214 §5) against the ADR's budgets:
/// date parts, a regular expression and arrays on 10⁵ objects; an aggregate
/// by group, a spatial relation over 500 protected areas, the nearest of
/// 2 000 stops and a value from another layer on 10⁴ parcels in a 100 × 100
/// grid of 20 m squares. Each value is read; p50 and p95 of repeated runs
/// after a warm-up, the world's tables made in each run.
#[test]
#[ignore = "a measurement: cargo test --release -p kentos-expression --test perf measures_the_additions -- --ignored --nocapture"]
fn measures_the_additions() {
    use kentos_expression::world::{World, WorldLayer};
    use kentos_geometry_core::store::Store;

    let runs = env_list("EXPRESSION_RUNS", &[20])[0];
    let warm = 3;
    let schema = Schema {
        world: true,
        relations: false,
        ..Schema::default()
    };
    let measure = |label: &str, budget: f64, run_once: &dyn Fn() -> usize, n: usize| {
        let mut ms = Vec::with_capacity(runs);
        for run in 0..warm + runs {
            let t = Instant::now();
            let filled = run_once();
            let elapsed = t.elapsed().as_secs_f64() * 1000.0;
            assert_eq!(filled, n, "{label}");
            if run >= warm {
                ms.push(elapsed);
            }
        }
        let (p50, p95) = quantiles(&mut ms);
        let verdict = if p50 <= budget {
            "bütçede"
        } else {
            "BÜTÇEYİ AŞIYOR"
        };
        println!("{label:<58} p50 {p50:7.2} ms (p95 {p95:7.2}), bütçe {budget:5.1} ms: {verdict}");
        p50
    };
    // 10⁵ objects: dates, names with a number, tags.
    let n = 100_000;
    let dates: Vec<String> = (0..n)
        .map(|i| format!("20{:02}-{:02}-{:02}", 10 + i % 17, 1 + i % 12, 1 + i % 28))
        .collect();
    let names: Vec<String> = (0..n).map(|i| format!("Parsel {i} B")).collect();
    let tags: Vec<String> = (0..n)
        .map(|i| ["imar", "ifraz,tevhit", "a,b,c,d"][i % 3].to_owned())
        .collect();
    let rows = Named {
        name: "Parsel",
        ids: (1..=n).map(|i| i as f64).collect(),
        fields: vec![("Tarih", &dates), ("Ad", &names), ("Etiketler", &tags)],
        store: None,
    };
    println!("\n{n} nesne, bütün değerler okunarak");
    let mut over = Vec::new();
    for (source, want, budget) in [
        ("yıl(Tarih)", As::Number, 15.0),
        (r"düzenli_parça(Ad, '(\d+)')", As::Text, 40.0),
        ("dizi_uzunluğu(metin_dizi(Etiketler))", As::Number, 40.0),
    ] {
        let e = compile_with(source, &schema).unwrap_or_else(|e| panic!("{source}: {}", e.text()));
        let p50 = measure(
            source,
            budget,
            &|| {
                let c = e.evaluate_objects_in(&rows, want, None);
                c.kinds.iter().filter(|&&k| k != EMPTY).count()
            },
            n,
        );
        if p50 > budget {
            over.push(source);
        }
    }
    // 10⁴ parcels in a grid, 500 protected areas, 2 000 stops, 100 districts.
    let side = 100usize;
    let parcels = side * side;
    let mut json = Vec::new();
    let mut parcel_ids = Vec::new();
    let (mut district, mut code) = (Vec::new(), Vec::new());
    for r in 0..side {
        for c in 0..side {
            let id = (r * side + c + 1) as f64;
            json.push(square(id, "parsel", c as f64 * 20.0, r as f64 * 20.0, 20.0));
            parcel_ids.push(id);
            let d = (r / 10) * 10 + c / 10;
            district.push(format!("M{d}"));
            code.push(format!("K{d}"));
        }
    }
    let mut sit_ids = Vec::new();
    for k in 0..500 {
        let id = 100_000.0 + k as f64;
        let (x, y) = ((k * 37 % 1960) as f64, (k * 53 % 1960) as f64);
        json.push(square(id, "sit", x, y, 35.0));
        sit_ids.push(id);
    }
    let mut stop_ids = Vec::new();
    for k in 0..2_000 {
        let id = 200_000.0 + k as f64;
        let (x, y) = ((k * 97 % 2000) as f64 + 0.5, (k * 61 % 2000) as f64 + 0.5);
        json.push(format!(
            r#"{{"id":{id},"layerId":"durak","kind":"point","p":{{"x":{x},"y":{y}}}}}"#
        ));
        stop_ids.push(id);
    }
    let mut district_ids = Vec::new();
    for k in 0..100 {
        let id = 300_000.0 + k as f64;
        json.push(square(
            id,
            "mahalle",
            (k % 10) as f64 * 200.0,
            (k / 10) as f64 * 200.0,
            200.0,
        ));
        district_ids.push(id);
    }
    let mut store = Store::new();
    store
        .put_json(&format!("[{}]", json.join(",")))
        .expect("the store reads the objects");
    let sit_names: Vec<String> = (0..500).map(|k| format!("Sit {k}")).collect();
    let stop_names: Vec<String> = (0..2_000).map(|k| format!("Durak {k}")).collect();
    let district_codes: Vec<String> = (0..100).map(|k| format!("K{k}")).collect();
    let district_names: Vec<String> = (0..100).map(|k| format!("Mahalle {k}")).collect();
    let parcels_layer = Named {
        name: "Parsel",
        ids: parcel_ids,
        fields: vec![("Mahalle", &district), ("MahalleKodu", &code)],
        store: Some(&store),
    };
    let sit = Named {
        name: "Sit alanı",
        ids: sit_ids,
        fields: vec![("Ad", &sit_names)],
        store: Some(&store),
    };
    let stops = Named {
        name: "Durak",
        ids: stop_ids,
        fields: vec![("Ad", &stop_names)],
        store: Some(&store),
    };
    let districts = Named {
        name: "Mahalle",
        ids: district_ids,
        fields: vec![("Kod", &district_codes), ("Ad", &district_names)],
        store: Some(&store),
    };
    let world = World {
        layers: [&parcels_layer, &sit, &stops, &districts]
            .into_iter()
            .map(|l| WorldLayer {
                name: l.name.to_owned(),
                ids: l.ids.clone(),
                objects: l,
            })
            .collect(),
        store: Some(&store),
    };
    println!("\n{parcels} parsel, dünyanın tabloları her koşuda kurularak");
    for (source, want, budget) in [
        ("$alan / topla($alan, Mahalle)", As::Number, 15.0),
        ("kesişir('Sit alanı')", As::Bool, 60.0),
        ("en_yakın('Durak', Ad)", As::Text, 80.0),
        (
            "katmandan('Mahalle', Ad, 'Kod', MahalleKodu)",
            As::Text,
            10.0,
        ),
    ] {
        let e = compile_with(source, &schema).unwrap_or_else(|e| panic!("{source}: {}", e.text()));
        let p50 = measure(
            source,
            budget,
            &|| {
                let c = e.evaluate_objects_in(&parcels_layer, want, Some(&world));
                c.kinds.iter().filter(|&&k| k != EMPTY).count()
            },
            parcels,
        );
        if p50 > budget {
            over.push(source);
        }
    }
    println!("\n{} · {}", machine(), output("rustc", &["--version"]));
    assert!(over.is_empty(), "bütçeyi aşanlar: {over:?}");
}

/// docs/adr/0600's functions on 10⁵ objects, every value read back: p50 and p95 of 10 runs after 3.
#[test]
#[ignore = "a measurement: cargo test --release -p kentos-expression --test perf measures_docs_adr_0600 -- --ignored --nocapture"]
fn measures_docs_adr_0600() {
    let n = env_list("EXPRESSION_N", &[100_000])[0];
    let o = objects(n);
    let cases: [(&str, As); 10] = [
        ("başlık(Nitelik || ' parseli')", As::Text),
        ("biçimle('%1 ada %2 parsel', 104, Parsel)", As::Text),
        ("ayraçla_birleştir('/', 104, Parsel)", As::Text),
        ("aksansız('Şişli ' || Nitelik)", As::Text),
        ("sınırla(0, $alan / 10, 50)", As::Number),
        ("ölçekle_doğrusal($alan, 0, 1000, 1, 10)", As::Number),
        ("derece_dakika_saniye($alan / 25, 'y', 2)", As::Text),
        ("rastgele(1, 100)", As::Number),
        ("levenshtein(Nitelik, 'Arsa')", As::Number),
        (
            "dizi_say(dizi(Nitelik, 'Arsa', 'Tarla'), 'Arsa')",
            As::Number,
        ),
    ];
    println!("\n{n} nesne, docs/adr/0600'ün işlevleri");
    for (source, want) in cases {
        let e = compile(source).unwrap_or_else(|e| panic!("{source}: {}", e.text()));
        let (texts, lens) = table(&o, &e.fields);
        let input = || RowsInput {
            n,
            texts: &texts,
            text_lens: &lens,
            numbers: &[],
            measures: if e.needs.measured { &o.measures } else { &[] },
            scale: f64::NAN,
        };
        let mut ms = Vec::new();
        for run in 0..13 {
            let t = Instant::now();
            let c = evaluate_rows(&e, &input(), want).unwrap_or_else(|m| panic!("{m}"));
            let elapsed = t.elapsed().as_secs_f64() * 1000.0;
            assert_eq!(c.kinds.len(), n, "{source}");
            if run >= 3 {
                ms.push(elapsed);
            }
        }
        let (p50, p95) = quantiles(&mut ms);
        println!("{source:<52} p50 {p50:7.2} ms, p95 {p95:7.2} ms");
    }
}

#[test]
#[ignore = "a measurement: cargo test --release -p kentos-expression --test perf measures_docs_adr_0601 -- --ignored --nocapture"]
fn measures_docs_adr_0601() {
    let n = env_list("EXPRESSION_N", &[100_000])[0];
    let o = objects(n);
    let cases: [(&str, As); 9] = [
        (
            "dizi_topla(dizi_her(dizi(1, 2, 3), @öğe * $alan))",
            As::Number,
        ),
        ("dizi_topla(dizi($alan, 2 * $alan, 3 * $alan))", As::Number),
        (
            "dizi_uzunluğu(dizi_süz(metin_dizi(Nitelik || ',Arsa,Tarla'), @öğe = 'Arsa'))",
            As::Number,
        ),
        (
            "dizi_metin(dizi_her(metin_dizi('a,b,c'), büyük(@öğe) || Parsel), '-')",
            As::Text,
        ),
        ("değişkenle('a', $alan / 10, @a * @a + @a)", As::Number),
        ("$alan / 10 * ($alan / 10) + $alan / 10", As::Number),
        ("dene(tamsayı(Parsel), -1)", As::Number),
        ("dizi_topla(dizi_her(seri(1, 20), @öğe * 2))", As::Number),
        ("dizi_her(dizi(1, 2), rastgele(1, 100))", As::Text),
    ];
    println!("\n{n} nesne, docs/adr/0601'in iç içe ifadeleri");
    for (source, want) in cases {
        let e = compile(source).unwrap_or_else(|e| panic!("{source}: {}", e.text()));
        let (texts, lens) = table(&o, &e.fields);
        let input = || RowsInput {
            n,
            texts: &texts,
            text_lens: &lens,
            numbers: &[],
            measures: if e.needs.measured { &o.measures } else { &[] },
            scale: f64::NAN,
        };
        let mut ms = Vec::new();
        for run in 0..13 {
            let t = Instant::now();
            let c = evaluate_rows(&e, &input(), want).unwrap_or_else(|m| panic!("{m}"));
            let elapsed = t.elapsed().as_secs_f64() * 1000.0;
            assert_eq!(c.kinds.len(), n, "{source}");
            if run >= 3 {
                ms.push(elapsed);
            }
        }
        let (p50, p95) = quantiles(&mut ms);
        println!("{source:<52} p50 {p50:7.2} ms, p95 {p95:7.2} ms");
    }
}
