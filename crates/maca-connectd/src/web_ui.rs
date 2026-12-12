pub const PWA_MANIFEST: &str = r##"{
  "name": "Maca Connect",
  "short_name": "Maca Connect",
  "start_url": "/",
  "display": "standalone",
  "background_color": "#05070f",
  "theme_color": "#05070f",
  "icons": [
    {
      "src": "/icon.svg",
      "sizes": "any",
      "type": "image/svg+xml",
      "purpose": "any maskable"
    }
  ]
}"##;

pub const APP_ICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#7dcfff"/>
      <stop offset="52%" stop-color="#7aa2f7"/>
      <stop offset="100%" stop-color="#bb9af7"/>
    </linearGradient>
  </defs>
  <rect width="128" height="128" rx="30" fill="#05070f"/>
  <rect x="6" y="6" width="116" height="116" rx="25" fill="none" stroke="url(#g)" stroke-width="4" opacity="0.6"/>
  <path d="M28 92V36h14l22 30 22-30h14v56H86V58L64 87 42 58v34H28z" fill="url(#g)"/>
</svg>"##;

pub const MOBILE_HTML: &str = include_str!("../assets/index.html");
pub const APP_CSS: &str = include_str!("../assets/style.css");
pub const APP_JS: &str = include_str!("../assets/app.js");
