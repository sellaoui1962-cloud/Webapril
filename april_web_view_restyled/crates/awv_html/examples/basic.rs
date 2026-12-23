use awv_dom::{Document, NodeData, NodeId};

const PAGE: &str = "<!DOCTYPE html>
<html>
<head>
<title>April Web View</title>
</head>
<body>
<h1>Hello April</h1>
<p>Independent Rust Web Engine</p>
</body>
</html>";

fn print_tree(doc: &Document, root: NodeId) {
    let mut stack = vec![(root, 0)];
    while let Some((id, depth)) = stack.pop() {
        let label = match doc.node(id).map(|n| n.data()) {
            Some(NodeData::Document) => "#document".to_string(),
            Some(NodeData::Doctype(n)) => format!("<!DOCTYPE {n}>"),
            Some(NodeData::Element { name, .. }) => format!("<{name}>"),
            Some(NodeData::Text(t)) => format!("#text {t:?}"),
            Some(NodeData::Comment(c)) => format!("#comment {c:?}"),
            None => continue,
        };
        println!("{}{label}", "  ".repeat(depth));
        stack.extend(doc.children(id).iter().rev().map(|&c| (c, depth + 1)));
    }
}

fn main() -> Result<(), awv_core::AwvError> {
    let doc = awv_html::parse(PAGE)?;
    print_tree(&doc, doc.root());
    println!("\n{}", awv_html::serialize(&doc));
    Ok(())
}
