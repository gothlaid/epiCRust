//! Epic's sign-in page in a window of its own, so that the one-time code is
//! picked up without copying it by hand.
//!
//! The page has no access to Tauri commands: the capability file lists only
//! the main window.

use std::sync::mpsc;

use tauri::{
    webview::PageLoadEvent, AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

use crate::{
    api::LOGIN_URL,
    error::Result,
    language::tr,
    window::{allow_popup, is_web_page},
};

const LABEL: &str = "epic-login";

/// The last page shows the code as JSON. The script passes it on through the
/// address Epic itself uses for its launcher, which [`code_from`] recognises.
/// The browser may format JSON for display, so the fallback asks for it again.
const PASS_CODE_ON: &str = r#"(async () => {
  const pass = (page) => {
    if (!page.authorizationCode) return false;
    location.replace("https://localhost/launcher/authorized?code=" + page.authorizationCode);
    return true;
  };
  try {
    if (pass(JSON.parse(document.body.innerText))) return;
  } catch {}
  pass(await (await fetch(location.href)).json());
})().catch(() => {});"#;

/// Waits until the user signs in. Returns `None` if they close the window.
/// Must not be called on the main thread, which has to draw the window.
pub fn request_code(app: &AppHandle) -> Result<Option<String>> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.set_focus()?;
        return Ok(None);
    }

    let (sender, receiver) = mpsc::channel();
    let on_code = sender.clone();
    let url = LOGIN_URL.parse().expect("the sign-in address is valid");
    let mut builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::External(url))
        .title(tr!("Вход в Epic Games", "Sign in to Epic Games"))
        .inner_size(520.0, 760.0)
        .center()
        // Leaves no cookies behind, so signing out really signs out and
        // another account can be used next time.
        .incognito(true)
        .on_navigation(move |url| match code_from(url) {
            Some(code) => {
                let _ = on_code.send(Some(code));
                false
            }
            None => is_web_page(url),
        })
        .on_download(|_, _| false)
        // Signing in through Google, Steam and others opens a pop-up.
        .on_new_window(|url, _| allow_popup(&url))
        .on_page_load(|window, payload| {
            if payload.event() == PageLoadEvent::Finished && shows_code(payload.url()) {
                let _ = window.eval(PASS_CODE_ON);
            }
        });
    if let Some(main) = app.get_webview_window("main") {
        builder = builder.parent(&main)?;
    }
    let window = builder.build()?;
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            let _ = sender.send(None);
        }
    });

    let code = receiver.recv().ok().flatten();
    if code.is_some() {
        window.destroy()?;
    }
    Ok(code)
}

fn shows_code(url: &Url) -> bool {
    url.host_str() == Some("www.epicgames.com") && url.path() == "/id/api/redirect"
}

fn code_from(url: &Url) -> Option<String> {
    if url.host_str() != Some("localhost") || url.path() != "/launcher/authorized" {
        return None;
    }
    url.query_pairs()
        .find(|(name, _)| name == "code")
        .map(|(_, code)| code.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_only_the_launcher_address() {
        let code = |url: &str| code_from(&url.parse().unwrap());
        assert_eq!(
            code("https://localhost/launcher/authorized?code=abc").as_deref(),
            Some("abc")
        );
        assert_eq!(code("https://localhost/launcher/authorized"), None);
        assert_eq!(
            code("https://example.com/launcher/authorized?code=abc"),
            None
        );
        assert!(shows_code(
            &"https://www.epicgames.com/id/api/redirect?clientId=x"
                .parse()
                .unwrap()
        ));
        assert!(!shows_code(&LOGIN_URL.parse().unwrap()));
    }
}
