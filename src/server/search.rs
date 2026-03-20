#[derive(Debug, Default, PartialEq)]
pub struct SearchQuery {
    pub free_text: Option<String>,
    pub title: Option<String>,
    pub tech: Option<String>,
    pub header: Option<String>,
    pub body: Option<String>,
    pub status_code: Option<i32>,
}

impl SearchQuery {
    pub fn parse(input: &str) -> Self {
        let mut query = SearchQuery::default();
        let mut free_parts = Vec::new();

        for token in input.split_whitespace() {
            if let Some(value) = token.strip_prefix("title:") {
                query.title = Some(value.to_string());
            } else if let Some(value) = token.strip_prefix("tech:") {
                query.tech = Some(value.to_string());
            } else if let Some(value) = token.strip_prefix("header:") {
                query.header = Some(value.to_string());
            } else if let Some(value) = token.strip_prefix("body:") {
                query.body = Some(value.to_string());
            } else if let Some(value) = token.strip_prefix("p:") {
                query.status_code = value.parse().ok();
            } else {
                free_parts.push(token);
            }
        }

        if !free_parts.is_empty() {
            query.free_text = Some(free_parts.join(" "));
        }

        query
    }
}
