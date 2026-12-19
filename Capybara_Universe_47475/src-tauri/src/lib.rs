use tauri::{Manager, WebviewWindow};
use tauri_plugin_deep_link::DeepLinkExt;
use url::Url;
const SITE_ORIGIN: &str = "https://clicker.company47475.com";
const APP_SCHEME: &str = "capybara-universe";

fn match_destination(raw: &str) -> Option<Url> {
    let input = Url::parse(raw).ok()?;
    let match_id = if input.scheme() == APP_SCHEME && input.host_str() == Some("match") {
        input.path_segments()?.next()?.to_owned()
    } else if input.scheme() == "https"
        && input.host_str() == Some("clicker.company47475.com")
        && input.path().starts_with("/match/") {
        input.path_segments()?.nth(1)?.to_owned()
    } else { return None; };
    if match_id.is_empty() || match_id.len() > 96
        || !match_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return None;
    }
    let mut target = Url::parse(&format!("{SITE_ORIGIN}/match/{match_id}")).ok()?;
    target.query_pairs_mut().append_pair("capybara_app", "1").append_pair("open_in", "app");
    Some(target)
}
fn navigate_to_match(window: &WebviewWindow, raw: &str) {
    if let Some(target) = match_destination(raw) { let _ = window.navigate(target); }
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();
    #[cfg(desktop)]
    { builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
        if let Some(window) = app.get_webview_window("main") {
            for arg in argv.iter().skip(1) { navigate_to_match(&window, arg); }
            let _ = window.set_focus();
        }
    })); }
    builder = builder.plugin(tauri_plugin_deep_link::init());
    builder.setup(|app| {
        let handle = app.handle().clone();
        if let Some(urls) = app.deep_link().get_current()? {
            if let Some(window) = app.get_webview_window("main") {
                for url in urls { navigate_to_match(&window, url.as_str()); }
            }
        }
        app.deep_link().on_open_url(move |event| {
            if let Some(window) = handle.get_webview_window("main") {
                for url in event.urls() { navigate_to_match(&window, url.as_str()); }
                let _ = window.set_focus();
            }
        });
        Ok(())
    }).run(tauri::generate_context!()).expect("failed to run Capybara Universe - 47475");
}
