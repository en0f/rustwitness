use rust_embed::Embed;

#[derive(Embed)]
#[folder = "ui/"]
struct UiAssets;

pub fn get_asset(path: &str) -> Option<(&'static str, Vec<u8>)> {
    let file = UiAssets::get(path)?;
    let content_type = match path {
        p if p.ends_with(".html") => "text/html; charset=utf-8",
        p if p.ends_with(".css") => "text/css; charset=utf-8",
        p if p.ends_with(".js") => "application/javascript; charset=utf-8",
        p if p.ends_with(".png") => "image/png",
        p if p.ends_with(".svg") => "image/svg+xml",
        p if p.ends_with(".ico") => "image/x-icon",
        p if p.ends_with(".json") => "application/json",
        _ => "application/octet-stream",
    };
    Some((content_type, file.data.to_vec()))
}
