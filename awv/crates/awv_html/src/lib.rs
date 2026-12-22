//! Forgiving HTML parser and serializer. This is a documented subset of the
//! WHATWG parsing algorithm, not a conforming implementation.

mod entities;
mod parser;
mod serializer;
mod tokenizer;

pub use parser::{parse, parse_with_limits};
pub use serializer::serialize;
pub use tokenizer::{Token, Tokenizer};

pub(crate) fn is_void(name: &str) -> bool {
    matches!(
        name,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta"
            | "source" | "track" | "wbr"
    )
}

/// Elements whose content is neither markup nor entity-decoded.
pub(crate) fn is_raw_text(name: &str) -> bool {
    matches!(
        name,
        "script" | "style" | "xmp" | "iframe" | "noembed" | "noframes"
    )
}
