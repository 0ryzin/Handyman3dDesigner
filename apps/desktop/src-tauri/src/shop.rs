//! The Shop window: the retailer's own website, opened inside the app.
//!
//! The user browses the retailer's real pages (their categories, pictures, prices). A small bar
//! added to each page offers "Add to My Catalogue" and "Use this page for a category". Pressing a
//! button hands the current page to the app by navigating to a special address that the window
//! intercepts and cancels; the retailer's pages never get access to the app itself. The app does
//! not visit, crawl or download anything on its own.

use crate::capture::Captured;
use tauri::{AppHandle, Emitter, Manager, Url, WebviewUrl, WebviewWindowBuilder};

const LABEL: &str = "shop";
const CAPTURE_HOST: &str = "capture.handyman3d.invalid";

/// The bar shown on retailer pages. It only reads the page when a button is pressed.
const SCRIPT: &str = r#"
(function () {
  if (window.__h3dBar) return;
  window.__h3dBar = true;
  function send(kind) {
    var ld = [];
    document.querySelectorAll('script[type="application/ld+json"]').forEach(function (s) {
      if (ld.length < 20 && s.textContent) ld.push(s.textContent.slice(0, 200000));
    });
    var meta = {};
    document.querySelectorAll('meta[property], meta[name]').forEach(function (m) {
      var k = m.getAttribute('property') || m.getAttribute('name');
      var v = m.getAttribute('content');
      if (k && v && /^(og:|product:)/.test(k) && !(k in meta)) meta[k] = v.slice(0, 2000);
    });
    var root = document.querySelector('main') || document.body;
    var text = kind === 'product' ? (root.innerText || '').slice(0, 15000) : '';
    var payload = { kind: kind, url: location.href, title: document.title, jsonLd: ld, meta: meta, text: text };
    location.href = 'https://capture.handyman3d.invalid/?d=' + encodeURIComponent(JSON.stringify(payload));
  }
  function button(label, primary, onClick) {
    var b = document.createElement('button');
    b.textContent = label;
    var s = b.style;
    s.font = '600 13px Segoe UI, system-ui, sans-serif';
    s.padding = '8px 12px';
    s.borderRadius = '8px';
    s.border = primary ? '0' : '1px solid #d4dae2';
    s.background = primary ? '#568F72' : '#ffffff';
    s.color = primary ? '#ffffff' : '#0F1A2B';
    s.cursor = 'pointer';
    b.addEventListener('click', function (e) { e.preventDefault(); e.stopPropagation(); onClick(); });
    return b;
  }
  function mount() {
    if (!document.body || document.getElementById('h3d-shop-bar')) return;
    var bar = document.createElement('div');
    bar.id = 'h3d-shop-bar';
    var s = bar.style;
    s.position = 'fixed'; s.right = '16px'; s.bottom = '16px'; s.zIndex = '2147483647';
    s.display = 'flex'; s.gap = '8px'; s.alignItems = 'center';
    s.background = '#090F1C'; s.color = '#E8EDF2'; s.padding = '8px 10px';
    s.borderRadius = '12px'; s.boxShadow = '0 8px 24px rgba(0,0,0,.35)';
    s.font = '12px Segoe UI, system-ui, sans-serif';
    var t = document.createElement('span');
    t.textContent = 'Handyman 3D Designer';
    t.style.opacity = '0.8'; t.style.marginRight = '4px';
    bar.appendChild(t);
    bar.appendChild(button('◀ Back', false, function () { history.back(); }));
    bar.appendChild(button('Use this page for a category…', false, function () { send('link'); }));
    bar.appendChild(button('Add this product to My Catalogue', true, function () { send('product'); }));
    document.body.appendChild(bar);
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', mount);
  else mount();
  setInterval(mount, 1500);
})();
"#;

/// Opens the Shop window at `url` (or moves the open one there).
pub fn open(app: &AppHandle, url: &str) -> Result<(), String> {
    let url = crate::util::check_https_url(url)?;
    if url.is_empty() {
        return Err("There's no web address for this yet.".into());
    }
    let parsed: Url = url.parse().map_err(|_| "That web address isn't valid.".to_string())?;
    if let Some(w) = app.get_webview_window(LABEL) {
        w.navigate(parsed).map_err(|e| e.to_string())?;
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return Ok(());
    }
    let handle = app.clone();
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::External(parsed))
        .title("Shop – Handyman 3D Designer")
        .inner_size(1240.0, 860.0)
        .min_inner_size(800.0, 600.0)
        .initialization_script(SCRIPT)
        .on_navigation(move |u| {
            if u.host_str() == Some(CAPTURE_HOST) {
                hand_over(&handle, u);
                return false;
            }
            matches!(u.scheme(), "https" | "http")
        })
        .build()
        .map_err(|e| format!("The Shop window could not be opened: {e}"))?;
    Ok(())
}

/// Passes the page the user chose to the main window and brings it forward.
fn hand_over(app: &AppHandle, u: &Url) {
    let Some(data) = u.query_pairs().find(|(k, _)| k == "d").map(|(_, v)| v.into_owned()) else {
        return;
    };
    let Ok(cap) = serde_json::from_str::<Captured>(&data) else {
        return;
    };
    let _ = app.emit_to("main", "shop-captured", cap);
    if let Some(m) = app.get_webview_window("main") {
        let _ = m.unminimize();
        let _ = m.set_focus();
    }
}
