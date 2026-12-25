//! A formula's grammar and its evaluation: precedence climbing over or, and, comparisons, `+ - ||`, `* / %`; unary
//! not and minus; the power.

use std::cmp::Ordering;

use crate::functions::{self, Function};
use crate::text::fold_turkish;
use crate::token::{Tok, Token};
use crate::{FormulaError, Name, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BinOp {
    Or,
    And,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Add,
    Sub,
    Join,
    Mul,
    Div,
    Rem,
    Pow,
}

#[derive(Clone, Debug)]
pub(crate) enum Node {
    Lit(Value),
    /// By its place in the formula's fields.
    Field(usize),
    /// By its place in the formula's variables.
    Variable(usize),
    Call(&'static Function, Vec<Node>),
    Not(Box<Node>),
    Neg(Box<Node>),
    Bin(BinOp, Box<Node>, Box<Node>),
}

/// The most levels a formula nests: reading the tree calls itself, and a deeper one would overflow a thread's stack.
pub const MAX_DEPTH: usize = 64;

/// The most operations a formula joins (a chain of them is a tree as deep as it is long).
pub const MAX_OPERATIONS: usize = 1_000;

const LEVELS: [&[(&str, BinOp)]; 5] = [
    &[("or", BinOp::Or)],
    &[("and", BinOp::And)],
    &[
        ("=", BinOp::Eq),
        ("==", BinOp::Eq),
        ("!=", BinOp::Ne),
        ("<>", BinOp::Ne),
        ("<", BinOp::Lt),
        ("<=", BinOp::Le),
        (">", BinOp::Gt),
        (">=", BinOp::Ge),
    ],
    &[("+", BinOp::Add), ("-", BinOp::Sub), ("||", BinOp::Join)],
    &[("*", BinOp::Mul), ("/", BinOp::Div), ("%", BinOp::Rem)],
];

pub(crate) struct Parser {
    toks: Vec<Token>,
    i: usize,
    pub fields: Vec<String>,
    pub variables: Vec<String>,
    depth: usize,
    operations: usize,
}

/// The place of `name` in `names`, added when it is not there.
fn placed(names: &mut Vec<String>, name: &str) -> usize {
    names.iter().position(|n| n == name).unwrap_or_else(|| {
        names.push(name.to_owned());
        names.len() - 1
    })
}

impl Parser {
    pub fn new(toks: Vec<Token>) -> Parser {
        Parser {
            toks,
            i: 0,
            fields: Vec::new(),
            variables: Vec::new(),
            depth: 0,
            operations: 0,
        }
    }

    pub fn parse(&mut self) -> Result<Node, FormulaError> {
        if self.peek().t == Tok::End {
            return Err(FormulaError::new("Formül boş.", 1));
        }
        let node = self.binary(0)?;
        let rest = self.peek();
        if rest.t != Tok::End {
            return Err(FormulaError::new(
                format!(
                    "Beklenmeyen {}; iki değer arasında işleç eksik olabilir.",
                    rest.describe()
                ),
                rest.at,
            ));
        }
        Ok(node)
    }

    fn peek(&self) -> &Token {
        // The list always ends with End, which is never passed.
        &self.toks[self.i.min(self.toks.len() - 1)]
    }

    fn next(&mut self) -> Token {
        let t = self.peek().clone();
        self.i += 1;
        t
    }

    fn takes(&mut self, op: &str) -> bool {
        let found = matches!(self.peek().t, Tok::Op(o) if o == op);
        if found {
            self.i += 1;
        }
        found
    }

    /// The word at the cursor, folded.
    fn word(&self) -> Option<String> {
        match &self.peek().t {
            Tok::Word(w) => Some(fold_turkish(w)),
            _ => None,
        }
    }

    fn operator(&self) -> Option<&'static str> {
        if let Tok::Op(o) = self.peek().t {
            return Some(o);
        }
        match self.word()?.as_str() {
            "VE" | "AND" => Some("and"),
            "VEYA" | "OR" => Some("or"),
            _ => None,
        }
    }

    fn binary(&mut self, level: usize) -> Result<Node, FormulaError> {
        if level == LEVELS.len() {
            return self.unary();
        }
        let mut a = self.binary(level + 1)?;
        while let Some((_, op)) = self
            .operator()
            .and_then(|o| LEVELS[level].iter().find(|(s, _)| *s == o))
        {
            let at = self.next().at;
            self.operations += 1;
            if self.operations > MAX_OPERATIONS {
                return Err(FormulaError::new("Formül çok uzun.", at));
            }
            a = Node::Bin(*op, Box::new(a), Box::new(self.binary(level + 1)?));
        }
        Ok(a)
    }

    fn unary(&mut self) -> Result<Node, FormulaError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(FormulaError::new(
                "Formül çok derin iç içe.",
                self.peek().at,
            ));
        }
        let node = if matches!(self.word().as_deref(), Some("DEGIL" | "NOT")) {
            self.next();
            Node::Not(Box::new(self.unary()?))
        } else if self.takes("-") {
            Node::Neg(Box::new(self.unary()?))
        } else if self.takes("+") {
            self.unary()?
        } else {
            let base = self.value()?;
            if self.takes("^") {
                Node::Bin(BinOp::Pow, Box::new(base), Box::new(self.unary()?))
            } else {
                base
            }
        };
        self.depth -= 1;
        Ok(node)
    }

    fn closed(&mut self) -> Result<(), FormulaError> {
        if self.takes(")") {
            return Ok(());
        }
        let t = self.peek();
        Err(FormulaError::new(
            format!("“)” bekleniyordu, {} geldi.", t.describe()),
            t.at,
        ))
    }

    fn value(&mut self) -> Result<Node, FormulaError> {
        let token = self.next();
        Ok(match token.t {
            Tok::Num(x) => Node::Lit(Value::Num(x)),
            Tok::Str(s) => Node::Lit(Value::Text(s)),
            Tok::Field(name) => Node::Field(placed(&mut self.fields, &name)),
            Tok::At(name) => Node::Variable(placed(&mut self.variables, &name)),
            Tok::Op("(") => {
                let inside = self.binary(0)?;
                self.closed()?;
                inside
            }
            Tok::Word(name) => {
                if self.takes("(") {
                    return self.call(&name, token.at);
                }
                match fold_turkish(&name).as_str() {
                    "DOGRU" | "TRUE" => Node::Lit(Value::Bool(true)),
                    "YANLIS" | "FALSE" => Node::Lit(Value::Bool(false)),
                    "BOS" | "NULL" => Node::Lit(Value::Null),
                    _ => Node::Field(placed(&mut self.fields, &name)),
                }
            }
            _ => {
                return Err(FormulaError::new(
                    format!("Değer bekleniyordu, {} geldi.", token.describe()),
                    token.at,
                ));
            }
        })
    }

    fn call(&mut self, name: &str, at: usize) -> Result<Node, FormulaError> {
        let Some(function) = functions::find(name) else {
            return Err(FormulaError::new(
                format!(
                    "“{name}” diye bir işlev yok; işlevler: {}.",
                    functions::names()
                ),
                at,
            ));
        };
        let mut arguments = Vec::new();
        if !self.takes(")") {
            loop {
                arguments.push(self.binary(0)?);
                if !self.takes(",") {
                    break;
                }
            }
            self.closed()?;
        }
        let (least, most) = function.arity;
        if arguments.len() < least || arguments.len() > most {
            return Err(FormulaError::new(
                format!(
                    "{} böyle yazılır: {}.",
                    function.names[0], function.signature
                ),
                at,
            ));
        }
        Ok(Node::Call(function, arguments))
    }
}

pub(crate) fn evaluate(
    node: &Node,
    fields: &[String],
    variables: &[String],
    read: &dyn Fn(Name<'_>) -> Value,
) -> Value {
    let of = |n: &Node| evaluate(n, fields, variables, read);
    match node {
        Node::Lit(v) => v.clone(),
        Node::Field(i) => fields.get(*i).map_or(Value::Null, |n| read(Name::Field(n))),
        Node::Variable(i) => variables
            .get(*i)
            .map_or(Value::Null, |n| read(Name::Variable(n))),
        Node::Call(f, arguments) => (f.run)(&arguments.iter().map(of).collect::<Vec<Value>>()),
        Node::Not(a) => Value::Bool(!of(a).is_true()),
        Node::Neg(a) => of(a).to_number().map_or(Value::Null, |x| Value::Num(-x)),
        Node::Bin(BinOp::Or, a, b) => Value::Bool(of(a).is_true() || of(b).is_true()),
        Node::Bin(BinOp::And, a, b) => Value::Bool(of(a).is_true() && of(b).is_true()),
        Node::Bin(op, a, b) => binary(*op, &of(a), &of(b)),
    }
}

fn binary(op: BinOp, a: &Value, b: &Value) -> Value {
    let ordered = |fits: fn(Ordering) -> bool| Value::Bool(a.compare(b).is_some_and(fits));
    let joined = || Value::Text(a.to_text() + &b.to_text());
    match op {
        BinOp::Eq => return Value::Bool(a.equals(b)),
        BinOp::Ne => return Value::Bool(!a.equals(b)),
        BinOp::Lt => return ordered(Ordering::is_lt),
        BinOp::Le => return ordered(Ordering::is_le),
        BinOp::Gt => return ordered(Ordering::is_gt),
        BinOp::Ge => return ordered(Ordering::is_ge),
        BinOp::Join => return joined(),
        _ => {}
    }
    let (Some(x), Some(y)) = (a.to_number(), b.to_number()) else {
        // Two words are joined by `+` too.
        return if op == BinOp::Add && !a.is_empty() && !b.is_empty() {
            joined()
        } else {
            Value::Null
        };
    };
    Value::finite(match op {
        BinOp::Add => x + y,
        BinOp::Sub => x - y,
        BinOp::Mul => x * y,
        BinOp::Div => x / y,
        BinOp::Rem => x % y,
        _ => kentos_num::pow(x, y),
    })
}
