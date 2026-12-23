# API
- `awv_html::parse(&str) -> Result<Document, AwvError>` (also `parse_with_limits`)
- `awv_html::serialize(&Document) -> String`
- `awv_html::Tokenizer`: iterator of `Token`
- `awv_dom::Document`: create_*, append_child, insert_before, detach, set/remove/get attribute,
  elements_by_tag_name, text_content
