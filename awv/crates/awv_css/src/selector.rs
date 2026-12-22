use crate::tokenizer::Token;
use awv_dom::{Document, NodeId};

/// (ids, classes and attributes, types)
pub type Specificity = (u32, u32, u32);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Combinator {
    Descendant,
    Child,
    Adjacent,
    Sibling,
}

#[derive(Debug, Clone, PartialEq)]
enum Simple {
    Universal,
    Type(String),
    Id(String),
    Class(String),
    Attribute(String, Option<String>),
}

/// A complex selector. Pseudo-classes and pseudo-elements are not supported.
#[derive(Debug, Clone, PartialEq)]
pub struct Selector {
    /// Left to right; each combinator joins the compound to the one before it.
    parts: Vec<(Combinator, Vec<Simple>)>,
}

impl Selector {
    /// Parses a comma separated list. Any invalid member rejects the whole list.
    pub(crate) fn parse_list(tokens: &[Token]) -> Option<Vec<Selector>> {
        tokens.split(|t| *t == Token::Comma).map(Self::parse).collect()
    }

    fn parse(tokens: &[Token]) -> Option<Selector> {
        let mut parts = Vec::new();
        let mut compound = Vec::new();
        let mut combinator = Combinator::Descendant;
        let mut pending: Option<Combinator> = None;
        let mut i = 0;
        while i < tokens.len() {
            let explicit = match &tokens[i] {
                Token::Whitespace => Some(Combinator::Descendant),
                Token::Delim('>') => Some(Combinator::Child),
                Token::Delim('+') => Some(Combinator::Adjacent),
                Token::Delim('~') => Some(Combinator::Sibling),
                _ => None,
            };
            if let Some(c) = explicit {
                if c != Combinator::Descendant {
                    if pending.is_some_and(|p| p != Combinator::Descendant) {
                        return None;
                    }
                    pending = Some(c);
                } else if pending.is_none() {
                    pending = Some(c);
                }
                i += 1;
                continue;
            }
            if let Some(c) = pending.take() {
                if !compound.is_empty() {
                    parts.push((combinator, std::mem::take(&mut compound)));
                    combinator = c;
                } else if c != Combinator::Descendant {
                    return None;
                }
            }
            let simple = match &tokens[i] {
                Token::Delim('*') if compound.is_empty() => Simple::Universal,
                Token::Ident(n) if compound.is_empty() => Simple::Type(n.to_ascii_lowercase()),
                Token::Hash(n) if !n.is_empty() => Simple::Id(n.clone()),
                Token::Delim('.') => {
                    i += 1;
                    match tokens.get(i) {
                        Some(Token::Ident(n)) => Simple::Class(n.clone()),
                        _ => return None,
                    }
                }
                Token::Open('[') => {
                    let len = tokens[i..].iter().position(|t| *t == Token::Close(']'))?;
                    let inner: Vec<&Token> = tokens[i + 1..i + len]
                        .iter()
                        .filter(|t| **t != Token::Whitespace)
                        .collect();
                    i += len;
                    match inner.as_slice() {
                        [Token::Ident(n)] => Simple::Attribute(n.to_ascii_lowercase(), None),
                        [Token::Ident(n), Token::Delim('='), Token::Ident(v) | Token::Str(v)] => {
                            Simple::Attribute(n.to_ascii_lowercase(), Some(v.clone()))
                        }
                        _ => return None,
                    }
                }
                _ => return None,
            };
            compound.push(simple);
            i += 1;
        }
        if compound.is_empty() || pending.is_some_and(|p| p != Combinator::Descendant) {
            return None;
        }
        parts.push((combinator, compound));
        (parts.len() <= 32).then_some(Selector { parts })
    }

    pub fn specificity(&self) -> Specificity {
        let mut s = (0, 0, 0);
        for simple in self.parts.iter().flat_map(|(_, c)| c) {
            match simple {
                Simple::Id(_) => s.0 += 1,
                Simple::Class(_) | Simple::Attribute(..) => s.1 += 1,
                Simple::Type(_) => s.2 += 1,
                Simple::Universal => {}
            }
        }
        s
    }

    /// Matches right to left, keeping a candidate set so there is no
    /// exponential backtracking.
    pub fn matches(&self, doc: &Document, element: NodeId) -> bool {
        let Some(((_, last), _)) = self.parts.split_last() else {
            return false;
        };
        if !compound_matches(doc, element, last) {
            return false;
        }
        let mut candidates = vec![element];
        for i in (1..self.parts.len()).rev() {
            let combinator = self.parts[i].0;
            let wanted = &self.parts[i - 1].1;
            let mut next = Vec::new();
            for &node in &candidates {
                for other in related(doc, node, combinator) {
                    if !next.contains(&other) && compound_matches(doc, other, wanted) {
                        next.push(other);
                    }
                }
            }
            if next.is_empty() {
                return false;
            }
            candidates = next;
        }
        true
    }
}

fn related(doc: &Document, node: NodeId, combinator: Combinator) -> Vec<NodeId> {
    let Some(parent) = doc.parent(node) else {
        return Vec::new();
    };
    match combinator {
        Combinator::Child => vec![parent],
        Combinator::Descendant => std::iter::successors(Some(parent), |&p| doc.parent(p)).collect(),
        Combinator::Adjacent | Combinator::Sibling => {
            let before = doc
                .children(parent)
                .iter()
                .copied()
                .take_while(|&c| c != node)
                .filter(|&c| doc.tag_name(c).is_some());
            let mut all: Vec<NodeId> = before.collect();
            if combinator == Combinator::Adjacent {
                all = all.pop().into_iter().collect();
            }
            all
        }
    }
}

fn compound_matches(doc: &Document, node: NodeId, compound: &[Simple]) -> bool {
    let Some(tag) = doc.tag_name(node) else {
        return false;
    };
    compound.iter().all(|simple| match simple {
        Simple::Universal => true,
        Simple::Type(t) => tag == t,
        Simple::Id(id) => doc.attribute(node, "id") == Some(id.as_str()),
        Simple::Class(class) => doc
            .attribute(node, "class")
            .is_some_and(|v| v.split_ascii_whitespace().any(|c| c == class)),
        Simple::Attribute(name, value) => doc
            .attribute(node, name)
            .is_some_and(|v| value.as_ref().map_or(true, |w| w == v)),
    })
}
