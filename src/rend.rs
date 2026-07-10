#![warn(clippy::all, clippy::pedantic)]
use sha2::{Digest, Sha256};

// Hash the CSS bytes at compile time and reuse the digest when templating the head
// so the generated HTML gets a cache-busting query string whenever these files change.
// Browsers treat `?v=<hash>` as a new resource, which avoids manual version bumps.
static MAIN_CSS_HASH: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| format!("{:x}", Sha256::digest(include_bytes!("../css/main.css"))));
static HACK_CSS_HASH: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| format!("{:x}", Sha256::digest(include_bytes!("../web/hack.css"))));

pub struct Layout;
impl Layout {
    pub fn header() -> String {
        format!(
            r##"
        <!DOCTYPE html>
        <html lang="en-US">

        <head>
            <meta charset="utf-8">
            <meta name="viewport" content="width=device-width, initial-scale=1">
            <link rel="stylesheet" href="/css/main.css?v={main_hash}" type="text/css">
            <link rel="stylesheet" href="/web/hack.css?v={hack_hash}">
            <title>enk junkyard</title>
            <link rel="apple-touch-icon" sizes="180x180" href="/favicon/apple-touch-icon.png">
            <link rel="icon" type="image/png" sizes="32x32" href="/favicon/favicon-32x32.png">
            <link rel="icon" type="image/png" sizes="16x16" href="/favicon/favicon-16x16.png">
            <link rel="manifest" href="/favicon/site.webmanifest">
            <link rel="mask-icon" href="/favicon/safari-pinned-tab.svg" color="#5bbad5">
            <link rel="shortcut icon" href="/favicon/favicon.ico">
            <meta name="msapplication-TileColor" content="#da532c">
            <meta name="msapplication-config" content="/favicon/browserconfig.xml">
            <meta name="theme-color" content="#ffffff" media="(prefers-color-scheme: light)">
            <meta name="theme-color" content="#1a1a1a" media="(prefers-color-scheme: dark)">
            <nav role="navigation" class="navigation">
                <a href="/">
                    <img class="logo" src="/favicon/favicon-32x32.png" alt="-__-"/>
                </a>
                <span class="theme-indicator" aria-hidden="true">
                    <span class="theme-icon-light">✸</span>
                    <span class="theme-icon-dark">☽</span>
                </span>
                <ul>
                    <li><a href="/pub/junkyard.html">junkyard</a></li>
                    <li><a href="/cv.html">cv</a></li>
                </ul>
            </nav>
        </head>"##,
            main_hash = *MAIN_CSS_HASH,
            hack_hash = *HACK_CSS_HASH
        )
    }

    pub fn body(body: &str) -> String {
        format!(
            r#"
            <body>
                <div id="page-container">
                <div id="content-wrap">
                <br />
                    {body}
                </div>
            </body>"#,
        )
    }

    /// Renders the closing part of a page. The WASM module only serves
    /// browser-side decryption of locked entries, so its loader is emitted
    /// only when `needs_wasm` is true; regular pages ship no JavaScript.
    pub fn footer(needs_wasm: bool) -> String {
        let github_run_id = match std::env::var("GITHUB_RUN_NUMBER") {
            Ok(v) => v,
            Err(_) => "no GITHUB_RUN_NUMBER variable is found".into(),
        };

        let github_sha = match std::env::var("GITHUB_SHA") {
            Ok(v) => v,
            Err(_) => "no GITHUB_SHA variable is found".into(),
        };

        let wasm_loader = if needs_wasm {
            r#"
            <script type="module">
                import init from '/web/pkg/ronio.js';
                init();
            </script>"#
        } else {
            ""
        };

        format!(
            r#"
            <footer>
                <div class="footer">
                    <p>build {}: {}</p>
                    <p>updated: {}</p>
                </div>
            </footer>
            </div>{}
            </html>"#,
            github_run_id,
            github_sha,
            chrono::offset::Utc::now(),
            wasm_loader,
        )
    }
}
