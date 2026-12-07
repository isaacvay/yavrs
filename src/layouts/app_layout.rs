//! Application layout — Editorial Blueprint, dark only.

use yav::prelude::*;
use yav::icons::{render_icon, IconSize};
use crate::components::*;
use crate::components::{CommandPalette, CommandPaletteProps};
use crate::i18n::get_i18n_json;

#[derive(Clone, Default)]
pub struct AppLayoutProps {
    pub children: Vec<Node>,
}

fn escape_attr(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

fn seo_route_meta(path: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    // Returns: (breadcrumb_name, og_type, keywords, schema_type)
    match path {
        "/" => (
            "Overview",
            "website",
            "Yav.rs, Rust web framework, Rust SSR, Axum 0.8, RSX, zero hydration, Tailwind CSS, Rust full-stack",
            "SoftwareApplication",
        ),
        "/about" => (
            "Architecture",
            "article",
            "Yav.rs architecture, Rust zero-copy SSR, Axum 0.8, Radix router, Rust memory safety, web framework crates",
            "AboutPage",
        ),
        "/docs" => (
            "Documentation",
            "article",
            "Yav.rs docs, Rust SSR tutorial, RSX syntax, file routing, yav-cli, ORM Model, Rust web engineering manual",
            "TechArticle",
        ),
        "/book" => (
            "Interactive Book",
            "article",
            "Learn Yav.rs, Rust web tutorial, interactive RSX sandbox, step-by-step Rust web development course",
            "Course",
        ),
        "/benchmarks" => (
            "Benchmarks",
            "article",
            "Yav.rs benchmarks, Rust SSR throughput, 124500 req/s, TTFB latency comparison Next.js Axum Actix",
            "TechArticle",
        ),
        "/components" => (
            "Components",
            "website",
            "Yav UI components, 117 Rust UI primitives, accessible SSR components, vector icons, spring motion",
            "CollectionPage",
        ),
        "/showcase" => (
            "Showcase",
            "website",
            "Yav.rs production apps, Rust web case studies, high-throughput Rust web deployments",
            "CollectionPage",
        ),
        "/faq" => (
            "FAQ & Comparisons",
            "website",
            "Yav vs Next.js, Yav vs Leptos, Rust SSR vs WASM, Yav.rs FAQ, architecture trade-offs",
            "FAQPage",
        ),
        "/releases" => (
            "Releases",
            "article",
            "Yav.rs v0.2.5 changelog, release notes, Rust web framework updates",
            "WebPage",
        ),
        "/privacy" => (
            "Privacy & Security",
            "article",
            "Yav.rs privacy policy, zero tracking, CSRF HMAC, AES-256-GCM sessions, security specifications",
            "WebPage",
        ),
        _ => (
            "Not Found",
            "website",
            "Yav.rs",
            "WebPage",
        ),
    }
}

fn build_json_ld_graph(path: &str, title: &str, desc: &str, canonical: &str, crumb_name: &str, schema_kind: &str) -> String {
    let org_node = serde_json::json!({
        "@type": "Organization",
        "@id": "https://yav.rs/#org",
        "name": "Yav.rs",
        "url": "https://yav.rs/",
        "logo": {
            "@type": "ImageObject",
            "url": "https://yav.rs/public/favicon.svg"
        },
        "founder": {
            "@type": "Person",
            "name": "Isaac Yav"
        },
        "sameAs": ["https://github.com/isaacvay/yav.rs"]
    });

    let website_node = serde_json::json!({
        "@type": "WebSite",
        "@id": "https://yav.rs/#website",
        "url": "https://yav.rs/",
        "name": "Yav.rs",
        "description": "High-performance full-stack Rust web framework with compiled RSX templates, 117+ UI components, and standalone Tailwind CSS.",
        "publisher": { "@id": "https://yav.rs/#org" },
        "inLanguage": ["en", "fr", "es", "de"],
        "potentialAction": {
            "@type": "SearchAction",
            "target": {
                "@type": "EntryPoint",
                "urlTemplate": "https://yav.rs/docs?q={search_term_string}"
            },
            "query-input": "required name=search_term_string"
        }
    });

    let mut crumbs = vec![serde_json::json!({
        "@type": "ListItem",
        "position": 1,
        "name": "Home",
        "item": "https://yav.rs/"
    })];
    if path != "/" && path != "/404" {
        crumbs.push(serde_json::json!({
            "@type": "ListItem",
            "position": 2,
            "name": crumb_name,
            "item": canonical
        }));
    }
    let breadcrumb_node = serde_json::json!({
        "@type": "BreadcrumbList",
        "@id": format!("{canonical}#breadcrumb"),
        "itemListElement": crumbs
    });

    let software_node = serde_json::json!({
        "@type": "SoftwareApplication",
        "@id": "https://yav.rs/#software",
        "name": "Yav.rs",
        "softwareVersion": "0.2.5",
        "applicationCategory": "DeveloperApplication",
        "operatingSystem": "Linux, macOS, Windows",
        "programmingLanguage": "Rust",
        "license": "https://opensource.org/licenses/MIT",
        "url": "https://yav.rs/",
        "downloadUrl": "https://crates.io/crates/yav-cli",
        "author": { "@id": "https://yav.rs/#org" },
        "offers": {
            "@type": "Offer",
            "price": "0",
            "priceCurrency": "USD"
        },
        "description": desc
    });

    let page_node = match schema_kind {
        "SoftwareApplication" => software_node.clone(),
        "FAQPage" => serde_json::json!({
            "@type": "FAQPage",
            "@id": format!("{canonical}#webpage"),
            "url": canonical,
            "name": title,
            "description": desc,
            "isPartOf": { "@id": "https://yav.rs/#website" },
            "mainEntity": [
                {
                    "@type": "Question",
                    "name": "Why doesn't Yav compile down to WebAssembly (WASM) for the client?",
                    "acceptedAnswer": {
                        "@type": "Answer",
                        "text": "Compiling UI trees to client WASM produces 2 MB to 10 MB bundles. Yav renders pure HTML directly on the server with hyper 1.0 throughput, pairing server rendering with declarative yav:* micro-actions and WAAPI spring motion."
                    }
                },
                {
                    "@type": "Question",
                    "name": "How do I handle dynamic client interactivity without React or Vue?",
                    "acceptedAnswer": {
                        "@type": "Answer",
                        "text": "Yav supports declarative yav:* attributes and htmx partial HTML fragments natively inside RSX markup, delivering live toggles, filters, dialogs, and partial updates without heavy client runtimes."
                    }
                },
                {
                    "@type": "Question",
                    "name": "Is Node.js really not required for development or Tailwind CSS?",
                    "acceptedAnswer": {
                        "@type": "Answer",
                        "text": "No Node.js is required. The Yav CLI provisions and runs the standalone official Tailwind binary automatically on a background thread without any node_modules directory."
                    }
                },
                {
                    "@type": "Question",
                    "name": "How is Yav deployed to production?",
                    "acceptedAnswer": {
                        "@type": "Answer",
                        "text": "Build a single self-contained Rust native binary with cargo build --release, scaffold a distroless container under 30 MB with yav docker, or export static HTML with yav export."
                    }
                }
            ]
        }),
        "Course" => serde_json::json!({
            "@type": "Course",
            "@id": format!("{canonical}#course"),
            "name": title,
            "description": desc,
            "url": canonical,
            "provider": { "@id": "https://yav.rs/#org" },
            "educationalLevel": "Beginner to Full-Stack",
            "inLanguage": ["en", "fr", "es", "de"],
            "numberOfCredits": 12
        }),
        "TechArticle" => serde_json::json!({
            "@type": "TechArticle",
            "@id": format!("{canonical}#article"),
            "headline": title,
            "description": desc,
            "url": canonical,
            "author": { "@id": "https://yav.rs/#org" },
            "publisher": { "@id": "https://yav.rs/#org" },
            "isPartOf": { "@id": "https://yav.rs/#website" },
            "proficiencyLevel": "Beginner to Expert"
        }),
        other => serde_json::json!({
            "@type": other,
            "@id": format!("{canonical}#webpage"),
            "url": canonical,
            "name": title,
            "description": desc,
            "isPartOf": { "@id": "https://yav.rs/#website" },
            "breadcrumb": { "@id": format!("{canonical}#breadcrumb") }
        }),
    };

    let mut graph = vec![org_node, website_node, page_node];
    if path != "/" && path != "/404" {
        graph.push(breadcrumb_node);
    }

    let root = serde_json::json!({
        "@context": "https://schema.org",
        "@graph": graph
    });
    serde_json::to_string(&root)
        .unwrap_or_else(|_| "{}".to_string())
        .replace('<', "\\u003c")
}

/// Helper to construct a production-ready `HtmlPage` with Next.js-parity SEO:
/// OpenGraph, Twitter Cards, robots directives, canonical & hreflang, PWA manifest,
/// font preconnect hints, and route-specific Schema.org `@graph` JSON-LD.
pub fn website_page(
    title: impl Into<String>,
    description: impl Into<String>,
    path: impl AsRef<str>,
    body: impl Into<Node>,
) -> yav::server::HtmlPage {
    let title_str = title.into();
    let desc_str = description.into();
    let path_str = path.as_ref();
    let is_not_found = path_str == "/404";
    let canonical = format!("https://yav.rs{path_str}");

    let (crumb_name, og_type, keywords, schema_kind) = seo_route_meta(path_str);
    let title_esc = escape_attr(&title_str);
    let desc_esc = escape_attr(&desc_str);
    let canon_esc = escape_attr(&canonical);
    let robots_content = if is_not_found {
        "noindex, nofollow"
    } else {
        "index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1"
    };

    let mut page = yav::server::HtmlPage::new(body)
        .title(&title_str)
        .favicon("/public/favicon.svg");

    let canonical_links = if is_not_found {
        String::new()
    } else {
        format!(
            r##"<link rel="canonical" href="{canon_esc}" />
<link rel="alternate" hreflang="en" href="{canon_esc}" />
<link rel="alternate" hreflang="x-default" href="{canon_esc}" />"##
        )
    };

    let json_ld = if is_not_found {
        String::new()
    } else {
        let payload = build_json_ld_graph(path_str, &title_str, &desc_str, &canonical, crumb_name, schema_kind);
        format!(r##"<script type="application/ld+json">{payload}</script>"##)
    };

    let head_tags = format!(
        r##"<link rel="preconnect" href="https://fonts.googleapis.com" />
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
<meta name="description" content="{desc_esc}" />
<meta name="keywords" content="{keywords}" />
<meta name="author" content="Isaac Yav" />
<meta name="creator" content="Isaac Yav" />
<meta name="publisher" content="Yav.rs" />
<meta name="generator" content="Yav.rs v0.2.5" />
<meta name="robots" content="{robots_content}" />
<meta name="googlebot" content="{robots_content}" />
{canonical_links}
<link rel="manifest" href="/public/manifest.json" />
<link rel="icon" type="image/x-icon" href="/public/favicon.ico" />
<link rel="apple-touch-icon" href="/public/favicon.svg" />
<meta property="og:type" content="{og_type}" />
<meta property="og:url" content="{canon_esc}" />
<meta property="og:title" content="{title_esc}" />
<meta property="og:description" content="{desc_esc}" />
<meta property="og:site_name" content="Yav.rs" />
<meta property="og:locale" content="en_US" />
<meta property="og:locale:alternate" content="fr_FR" />
<meta property="og:locale:alternate" content="es_ES" />
<meta property="og:locale:alternate" content="de_DE" />
<meta property="og:image" content="https://yav.rs/public/og-banner.png" />
<meta property="og:image:width" content="1200" />
<meta property="og:image:height" content="630" />
<meta property="og:image:alt" content="{title_esc}" />
<meta name="twitter:card" content="summary_large_image" />
<meta name="twitter:url" content="{canon_esc}" />
<meta name="twitter:title" content="{title_esc}" />
<meta name="twitter:description" content="{desc_esc}" />
<meta name="twitter:image" content="https://yav.rs/public/og-banner.png" />
<meta name="twitter:image:alt" content="{title_esc}" />
<meta name="theme-color" content="#0b0b0d" />
<meta name="color-scheme" content="dark" />
{json_ld}"##
    );
    page.head_extra.push_str(&head_tags);
    page
}

#[component]
pub fn AppLayout(props: AppLayoutProps) -> Node {
    let enforce_dark = Node::raw(r#"<script>
document.documentElement.classList.add('dark');
window.copyText = function (btn, text) {
  var str = text;
  if (!str || typeof str !== 'string') {
    str = btn.getAttribute('data-copy');
  }
  if (!str) {
    var win = btn.closest ? btn.closest('.ide-window, .term-window, .plate') : null;
    if (win) {
      var c = win.querySelector('.code');
      if (c) str = c.innerText || c.textContent;
    }
  }
  if (!str && btn.parentElement) {
    var codeEl = btn.parentElement.querySelector('code');
    if (codeEl) str = codeEl.innerText || codeEl.textContent;
  }
  if (!str) str = '';

  function fallback(t) {
    var ta = document.createElement('textarea');
    ta.value = t;
    ta.style.position = 'fixed';
    ta.style.left = '-9999px';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    ta.focus();
    ta.select();
    try { document.execCommand('copy'); } catch (e) {}
    document.body.removeChild(ta);
  }

  try {
    if (navigator.clipboard && window.isSecureContext) {
      navigator.clipboard.writeText(str).catch(function () { fallback(str); });
    } else {
      fallback(str);
    }
  } catch (err) {
    fallback(str);
  }

  var el = btn.querySelector ? btn.querySelector('[data-copy-label]') : null;
  if (!el) el = btn;
  var svg = btn.querySelector ? btn.querySelector('svg') : null;
  var prev = el.getAttribute('data-prev-text');
  if (!prev) {
    prev = el.textContent;
    el.setAttribute('data-prev-text', prev);
  }

  el.textContent = (window.yavT ? window.yavT('common.copied', 'copied ✓') : 'copied ✓');
  el.classList.add('copied');
  btn.classList.add('is-copied');
  el.style.setProperty('color', '#22c55e', 'important');
  el.style.fontWeight = '600';
  btn.style.setProperty('border-color', 'rgba(34, 197, 94, 0.6)', 'important');
  if (svg) {
    svg.style.setProperty('color', '#22c55e', 'important');
    svg.style.setProperty('stroke', '#22c55e', 'important');
  }

  clearTimeout(btn._copyTimer);
  btn._copyTimer = setTimeout(function () { 
    var key = el.getAttribute('data-i18n');
    if (key && window.yavT) {
      el.textContent = window.yavT(key, prev);
    } else {
      el.textContent = prev;
    }
    el.removeAttribute('data-prev-text');
    el.classList.remove('copied');
    btn.classList.remove('is-copied');
    el.style.removeProperty('color');
    el.style.fontWeight = '';
    btn.style.removeProperty('border-color');
    if (svg) {
      svg.style.removeProperty('color');
      svg.style.removeProperty('stroke');
    }
  }, 1600);
};
</script>"#);
    let embedded_css = Node::raw(r#"<style>
/* Guaranteed popover positioning right below the 64px header */
@media (max-width: 1023px) {
  #header-search-container {
    display: contents !important;
  }
  #header-search-btn,
  #lang-switcher-container,
  #header-github-link,
  #header-cta {
    display: none !important;
  }
}
@media (min-width: 1024px) {
  #header-search-container, #lang-switcher-container {
    align-self: stretch !important;
    display: flex !important;
    align-items: center !important;
    position: relative !important;
  }
  #header-cta {
    display: inline-flex !important;
  }
}

#cmd-palette-popover, #lang-menu {
  display: none;
  position: absolute !important;
  top: 100% !important;
  margin-top: 8px !important;
  z-index: 9999 !important;
}

@media (max-width: 639px) {
  #cmd-palette-popover {
    position: fixed !important;
    top: 72px !important;
    left: 12px !important;
    right: 12px !important;
    width: auto !important;
    max-width: none !important;
  }
  #lang-menu {
    position: fixed !important;
    top: 72px !important;
    right: 12px !important;
    width: 220px !important;
    max-width: calc(100vw - 24px) !important;
  }
}

@media (min-width: 640px) {
  #cmd-palette-popover {
    position: absolute !important;
    top: 100% !important;
    right: 0 !important;
    margin-top: 8px !important;
    width: 520px !important;
  }
  #lang-menu {
    position: absolute !important;
    top: 100% !important;
    right: 0 !important;
    margin-top: 8px !important;
    width: 208px !important;
  }
}

body.mobile-nav-open {
  overflow: hidden !important;
}

body.mobile-nav-open #site-header {
  background-color: #0b0b0c !important;
  background: #0b0b0c !important;
  border-bottom-color: var(--rule) !important;
}

/* Mobile Navigation Drawer: Solid carbon background with high-grade blur */
#mobile-nav {
  background-color: #0b0b0c !important;
  background: #0b0b0c !important;
  backdrop-filter: blur(24px) saturate(140%) !important;
  -webkit-backdrop-filter: blur(24px) saturate(140%) !important;
  height: calc(100dvh - 64px) !important;
  max-height: calc(100dvh - 64px) !important;
  overflow-y: auto !important;
  overscroll-behavior: contain !important;
  -webkit-overflow-scrolling: touch !important;
  box-shadow: 0 30px 60px rgba(0, 0, 0, 0.95) !important;
}

/* Popover menus */
#cmd-palette-popover, #lang-menu {
  background-color: #111112 !important;
  background: #111112 !important;
  border: 1px solid var(--rule-2) !important;
  box-shadow: 0 24px 70px rgba(0, 0, 0, 0.95), 0 0 0 1px var(--rule) !important;
}

/* Guaranteed Vivid Emerald Green on copied state */
[data-copy-label] {
  transition: all 0.2s cubic-bezier(0.2, 0.8, 0.2, 1);
}
[data-copy-label].copied,
button:hover [data-copy-label].copied,
button [data-copy-label].copied,
button.is-copied [data-copy-label],
button.is-copied:hover [data-copy-label] {
  color: #22c55e !important;
  font-weight: 600 !important;
}
button.is-copied,
button.is-copied:hover {
  border-color: rgba(34, 197, 94, 0.6) !important;
  background-color: rgba(34, 197, 94, 0.08) !important;
  color: #22c55e !important;
}
button.is-copied svg,
button.is-copied:hover svg {
  color: #22c55e !important;
  stroke: #22c55e !important;
}
</style>"#);
    let i18n_payload = get_i18n_json();

    let ui_script = Node::raw(r##"<script>
(function () {
  var path = location.pathname.replace(/\/$/, '') || '/';
  document.querySelectorAll('[data-nav]').forEach(function (a) {
    if (a.getAttribute('href') === path) a.setAttribute('aria-current', 'page');
  });

  var header = document.getElementById('site-header');
  var bar = document.getElementById('scroll-progress');
  function onScroll() {
    var y = window.scrollY || 0;
    var max = document.documentElement.scrollHeight - window.innerHeight;
    if (header) {
      if (y > 8) {
        header.classList.add('is-scrolled');
      } else {
        header.classList.remove('is-scrolled');
      }
    }
    if (bar && max > 0) {
      bar.style.setProperty('--progress', Math.min(y / max, 1));
    }
  }
  window.addEventListener('scroll', onScroll, { passive: true });
  onScroll();

  // Scroll reveal observer
  if ('IntersectionObserver' in window) {
    var revObs = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) {
        if (e.isIntersecting) {
          e.target.classList.add('is-in');
        }
      });
    }, { threshold: 0.1 });
    document.querySelectorAll('.reveal').forEach(function (el) {
      revObs.observe(el);
    });
  } else {
    document.querySelectorAll('.reveal').forEach(function (el) {
      el.classList.add('is-in');
    });
  }

  // Mobile Nav & Dropdown Menu Controller
  window.openMobileNav = function () {
    var mNav = document.getElementById('mobile-nav');
    var mBtn = document.getElementById('mobile-menu-btn');
    var mOpenIcon = document.getElementById('menu-icon-open');
    var mCloseIcon = document.getElementById('menu-icon-close');
    if (!mNav) return;

    if (window.closeCmdPalette) window.closeCmdPalette();
    if (window.closeLangMenu) window.closeLangMenu();

    mNav.classList.remove('hidden');
    mNav.classList.add('is-open');
    mNav.style.display = 'block';
    document.body.classList.add('mobile-nav-open');
    if (mBtn) mBtn.setAttribute('aria-expanded', 'true');
    if (mOpenIcon) { mOpenIcon.classList.add('hidden'); mOpenIcon.classList.remove('inline-flex'); }
    if (mCloseIcon) { mCloseIcon.classList.remove('hidden'); mCloseIcon.classList.add('inline-flex'); }
    requestAnimationFrame(function () {
      mNav.classList.remove('opacity-0', '-translate-y-2');
      mNav.classList.add('opacity-100', 'translate-y-0');
    });
  };

  window.closeMobileNav = function () {
    var mNav = document.getElementById('mobile-nav');
    var mBtn = document.getElementById('mobile-menu-btn');
    var mOpenIcon = document.getElementById('menu-icon-open');
    var mCloseIcon = document.getElementById('menu-icon-close');
    if (!mNav) return;

    document.body.classList.remove('mobile-nav-open');
    mNav.classList.remove('is-open');
    mNav.classList.remove('opacity-100', 'translate-y-0');
    mNav.classList.add('opacity-0', '-translate-y-2');
    if (mBtn) mBtn.setAttribute('aria-expanded', 'false');
    if (mOpenIcon) { mOpenIcon.classList.remove('hidden'); mOpenIcon.classList.add('inline-flex'); }
    if (mCloseIcon) { mCloseIcon.classList.add('hidden'); mCloseIcon.classList.remove('inline-flex'); }
    setTimeout(function () {
      if (!mNav.classList.contains('is-open')) {
        mNav.classList.add('hidden');
        mNav.style.display = 'none';
      }
    }, 180);
  };

  window.toggleMobileNav = function (e) {
    if (e) {
      if (e.stopPropagation) e.stopPropagation();
      if (e.preventDefault) e.preventDefault();
    }
    var mNav = document.getElementById('mobile-nav');
    if (!mNav) return;
    var isOpen = mNav.classList.contains('is-open') && !mNav.classList.contains('hidden');
    if (isOpen) {
      window.closeMobileNav();
    } else {
      window.openMobileNav();
    }
  };

  // Command Palette Popover
  window.toggleCmdPalette = function (e) {
    if (e && e.stopPropagation) e.stopPropagation();
    var p = document.getElementById('cmd-palette-popover');
    if (!p) return;
    if (p.style.display === 'block' || p.classList.contains('is-open')) {
      window.closeCmdPalette();
    } else {
      window.openCmdPalette();
    }
  };

  window.openCmdPalette = function () {
    var p = document.getElementById('cmd-palette-popover');
    var btn = document.getElementById('header-search-btn');
    if (!p) return;
    window.closeLangMenu();
    p.classList.add('is-open');
    p.style.display = 'block';
    p.style.opacity = '1';
    p.style.visibility = 'visible';
    p.style.pointerEvents = 'auto';
    if (btn) btn.setAttribute('aria-expanded', 'true');
    var input = document.getElementById('cmd-palette-input');
    if (input) {
      setTimeout(function () { input.focus(); input.select(); }, 40);
    }
  };

  window.closeCmdPalette = function () {
    var p = document.getElementById('cmd-palette-popover');
    var btn = document.getElementById('header-search-btn');
    if (!p) return;
    p.classList.remove('is-open');
    p.style.display = 'none';
    p.style.opacity = '0';
    p.style.visibility = 'hidden';
    p.style.pointerEvents = 'none';
    if (btn) btn.setAttribute('aria-expanded', 'false');
  };

  // Language Menu Popover
  window.toggleLangMenu = function (e) {
    if (e && e.stopPropagation) e.stopPropagation();
    var m = document.getElementById('lang-menu');
    if (!m) return;
    if (m.style.display === 'block' || m.classList.contains('is-open')) {
      window.closeLangMenu();
    } else {
      window.openLangMenu();
    }
  };

  window.openLangMenu = function () {
    var m = document.getElementById('lang-menu');
    var btn = document.getElementById('lang-btn');
    if (!m) return;
    window.closeCmdPalette();
    m.classList.add('is-open');
    m.style.display = 'block';
    m.style.opacity = '1';
    m.style.visibility = 'visible';
    m.style.pointerEvents = 'auto';
    if (btn) btn.setAttribute('aria-expanded', 'true');
  };

  window.closeLangMenu = function () {
    var m = document.getElementById('lang-menu');
    var btn = document.getElementById('lang-btn');
    if (!m) return;
    m.classList.remove('is-open');
    m.style.display = 'none';
    m.style.opacity = '0';
    m.style.visibility = 'hidden';
    m.style.pointerEvents = 'none';
    if (btn) btn.setAttribute('aria-expanded', 'false');
  };

  // Close menus on click-outside
  document.addEventListener('click', function (e) {
    var sBtn = document.getElementById('header-search-btn');
    var sPop = document.getElementById('cmd-palette-popover');
    if (sPop && (sPop.style.display === 'block' || sPop.classList.contains('is-open'))) {
      var insideSearch = (sBtn && (sBtn === e.target || sBtn.contains(e.target))) || (sPop && sPop.contains(e.target));
      if (!insideSearch) {
        window.closeCmdPalette();
      }
    }

    var lBtn = document.getElementById('lang-btn');
    var lPop = document.getElementById('lang-menu');
    if (lPop && (lPop.style.display === 'block' || lPop.classList.contains('is-open'))) {
      var insideLang = (lBtn && (lBtn === e.target || lBtn.contains(e.target))) || (lPop && lPop.contains(e.target));
      if (!insideLang) {
        window.closeLangMenu();
      }
    }

    var curNav = document.getElementById('mobile-nav');
    var curBtn = document.getElementById('mobile-menu-btn');
    if (curNav && !curNav.classList.contains('hidden')) {
      var insideNavBtn = curBtn && (curBtn === e.target || curBtn.contains(e.target));
      var insideNav = curNav && curNav.contains(e.target);
      if (!insideNavBtn && !insideNav) {
        window.closeMobileNav();
      }
    }
  });

  // Close menus on Escape key & Ctrl+K shortcut
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape') {
      window.closeCmdPalette();
      window.closeLangMenu();
      window.closeMobileNav();
    }
    if ((e.metaKey || e.ctrlKey) && e.key && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      window.toggleCmdPalette();
    }
  });

  // Reset mobile menu on resize to desktop
  window.addEventListener('resize', function () {
    if (window.innerWidth >= 1024) {
      window.closeMobileNav();
    }
  });

  // Count-up numbers with IntersectionObserver
  function runCountUp(el) {
    if (el._counted) return;
    el._counted = true;
    var raw = el.dataset.count;
    var to = parseFloat(raw);
    if (isNaN(to)) return;
    var parts = raw.split('.');
    var dec = parts[1] ? parts[1].length : 0;
    var t0 = performance.now();
    var duration = 1400;
    function step(t) {
      var p = Math.min((t - t0) / duration, 1);
      var k = 1 - Math.pow(1 - p, 3);
      el.textContent = (to * k).toLocaleString('en-US', { minimumFractionDigits: dec, maximumFractionDigits: dec });
      if (p < 1) {
        requestAnimationFrame(step);
      } else {
        el.textContent = to.toLocaleString('en-US', { minimumFractionDigits: dec, maximumFractionDigits: dec });
      }
    }
    requestAnimationFrame(step);
  }

  if ('IntersectionObserver' in window) {
    var countObs = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) {
        if (e.isIntersecting) {
          runCountUp(e.target);
          countObs.unobserve(e.target);
        }
      });
    }, { threshold: 0.15 });
    document.querySelectorAll('[data-count]').forEach(function (el) {
      countObs.observe(el);
    });
  } else {
    document.querySelectorAll('[data-count]').forEach(runCountUp);
  }

  // Scroll-spy for .toc
  var toc = document.querySelector('.toc');
  if (toc) {
    var links = {};
    toc.querySelectorAll("a[href^='#']").forEach(function (a) {
      var href = a.getAttribute('href');
      if (href) links[href.slice(1)] = a;
    });
    if ('IntersectionObserver' in window) {
      var sio = new IntersectionObserver(function (es) {
        es.forEach(function (e) {
          if (e.isIntersecting) {
            Object.keys(links).forEach(function (k) {
              links[k].classList.toggle('is-active', k === e.target.id);
            });
          }
        });
      }, { rootMargin: '-20% 0px -60% 0px' });
      Object.keys(links).forEach(function (id) {
        var s = document.getElementById(id);
        if (s) sio.observe(s);
      });
    }
  }
})();
</script>"##);

    rsx! {
        <div class="page-frame min-h-screen flex flex-col font-sans antialiased">
            {enforce_dark}
            {embedded_css}
            <script id="yav-i18n-payload" type="application/json">
                {i18n_payload}
            </script>
            <div class="rails" aria-hidden="true"></div>

            <header id="site-header" class="site-header sticky top-0 z-50 w-full">
                <div class="wrap flex h-16 items-center justify-between gap-2 sm:gap-6">
                    <a href="/" class="flex items-center gap-2 sm:gap-2.5 shrink-0" aria-label="Yav home" data-i18n-aria-label="header.home_aria">
                        <img src="/public/favicon.svg" class="w-6 h-6 shrink-0" alt="" />
                        <span class="text-[15px] sm:text-[16px] font-semibold tracking-[-0.03em] text-paper">"yav"<span class="text-dim font-normal">".rs"</span></span>
                        <span class="hidden sm:inline-flex items-center px-1.5 py-0.5 text-[10px] font-mono font-medium text-oxide bg-oxide/10 border border-oxide/20 rounded">"v0.2.5"</span>
                    </a>

                    <nav class="hidden lg:flex items-center gap-0.5 xl:gap-2" aria-label="Primary" data-i18n-aria-label="header.nav_aria">
                        <a href="/" data-nav="" class="nav-link"><span class="idx">"01"</span><span data-i18n="nav.overview">"Overview"</span></a>
                        <a href="/about" data-nav="" class="nav-link"><span class="idx">"02"</span><span data-i18n="nav.architecture">"Architecture"</span></a>
                        <a href="/docs" data-nav="" class="nav-link"><span class="idx">"03"</span><span data-i18n="nav.docs">"Docs"</span></a>
                        <a href="/benchmarks" data-nav="" class="nav-link"><span class="idx">"04"</span><span data-i18n="nav.benchmarks">"Benchmarks"</span></a>
                        <a href="/components" data-nav="" class="nav-link"><span class="idx">"05"</span><span data-i18n="nav.components">"Components"</span></a>
                        <a href="/book" data-nav="" class="nav-link"><span class="idx">"06"</span><span data-i18n="nav.book">"Book"</span></a>
                    </nav>

                    <div class="self-stretch flex items-center gap-1.5 sm:gap-2">
                        <CommandPalette />
                        <LangSwitcher />
                        <a
                            id="header-github-link"
                            href="https://github.com/isaacvay/yav.rs"
                            target="_blank"
                            rel="noreferrer"
                            class="hidden lg:inline-flex items-center justify-center w-[34px] h-[34px] text-mute hover:text-paper transition-colors shrink-0"
                            title="GitHub"
                        >
                            {render_icon("minimal:github", IconSize::Sm, Some("w-4 h-4"), None)}
                        </a>
                        <a id="header-cta" href="/docs" class="btn btn-solid btn-sm hidden lg:inline-flex shrink-0"><span data-i18n="nav.get_started">"Get started"</span><span class="arr">"→"</span></a>
                        <button
                            id="mobile-menu-btn"
                            onclick="window.toggleMobileNav(event)"
                            class="lg:hidden inline-flex items-center justify-center w-[36px] h-[36px] text-paper border border-[rgba(236,233,227,0.14)] bg-ink-2 hover:border-oxide/50 hover:bg-ink-3 transition-colors cursor-pointer shrink-0"
                            aria-label="Toggle navigation menu"
                            data-i18n-aria-label="mobile.menu_toggle"
                            aria-expanded="false"
                        >
                            <span id="menu-icon-open" class="inline-flex items-center justify-center">{render_icon("menu", IconSize::Sm, Some("w-4 h-4"), None)}</span>
                            <span id="menu-icon-close" class="hidden items-center justify-center">{render_icon("x", IconSize::Sm, Some("w-4 h-4 text-oxide"), None)}</span>
                        </button>
                    </div>
                </div>
                <div id="scroll-progress" class="scroll-progress" aria-hidden="true"></div>
            </header>

            <nav
                id="mobile-nav"
                class="hidden lg:hidden fixed inset-x-0 top-16 bottom-0 z-40 bg-[#0b0b0c] border-t border-rule overflow-y-auto transition-all duration-200 opacity-0 -translate-y-2"
                aria-label="Mobile Navigation"
                data-i18n-aria-label="mobile.nav_aria"
            >
                    <div class="wrap py-6 pb-20 space-y-6 min-h-full">
                        // Mobile Search Trigger
                        <button
                            onclick="window.closeMobileNav(); window.openCmdPalette();"
                            class="w-full flex items-center justify-between h-11 px-3.5 bg-ink-2 border border-rule text-dim text-xs font-mono cursor-pointer hover:border-oxide/50 transition-colors"
                        >
                            <span class="flex items-center gap-2.5">
                                {render_icon("search", IconSize::Sm, Some("w-4 h-4 text-oxide"), None)}
                                <span class="text-mute" data-i18n="mobile.search">"Search documentation & symbols..."</span>
                            </span>
                            <kbd class="kbd text-[10px]">"Ctrl K"</kbd>
                        </button>

                        // Mobile Get Started CTA Button
                        <a
                            href="/docs"
                            onclick="window.closeMobileNav()"
                            class="btn btn-solid w-full justify-center h-12 text-[14.5px] font-semibold shadow-lg"
                        >
                            <span data-i18n="mobile.get_started">"Get started with Yav"</span>
                            <span class="arr">"→"</span>
                        </a>

                        // Group 1: Core Framework
                        <div class="space-y-2">
                            <div class="text-[10px] font-mono uppercase tracking-wider text-dim px-2" data-i18n="mobile.group.arch">
                                "01 · Framework Architecture"
                            </div>
                            <div class="grid gap-1.5">
                                <a href="/" onclick="window.closeMobileNav()" data-nav="" class="flex items-center justify-between px-3.5 py-3 rounded plate bg-ink-2 hover:border-oxide/50 text-[14px] text-paper transition-colors group">
                                    <span class="flex items-center gap-3">
                                        <span class="font-mono text-[11px] text-oxide">"01"</span>
                                        <span class="font-medium" data-i18n="nav.overview">"Overview"</span>
                                    </span>
                                    <span class="text-dim text-xs group-hover:text-oxide transition-colors">"→"</span>
                                </a>
                                <a href="/about" onclick="window.closeMobileNav()" data-nav="" class="flex items-center justify-between px-3.5 py-3 rounded plate bg-ink-2 hover:border-oxide/50 text-[14px] text-paper transition-colors group">
                                    <span class="flex items-center gap-3">
                                        <span class="font-mono text-[11px] text-oxide">"02"</span>
                                        <span class="font-medium" data-i18n="mobile.nav.architecture">"Architecture & Tokio Engine"</span>
                                    </span>
                                    <span class="text-dim text-xs group-hover:text-oxide transition-colors">"→"</span>
                                </a>
                                <a href="/docs" onclick="window.closeMobileNav()" data-nav="" class="flex items-center justify-between px-3.5 py-3 rounded plate bg-ink-2 hover:border-oxide/50 text-[14px] text-paper transition-colors group">
                                    <span class="flex items-center gap-3">
                                        <span class="font-mono text-[11px] text-oxide">"03"</span>
                                        <span class="font-medium" data-i18n="mobile.nav.docs">"Engineering Documentation"</span>
                                    </span>
                                    <span class="text-dim text-xs group-hover:text-oxide transition-colors">"→"</span>
                                </a>
                                <a href="/benchmarks" onclick="window.closeMobileNav()" data-nav="" class="flex items-center justify-between px-3.5 py-3 rounded plate bg-ink-2 hover:border-oxide/50 text-[14px] text-paper transition-colors group">
                                    <span class="flex items-center gap-3">
                                        <span class="font-mono text-[11px] text-oxide">"04"</span>
                                        <span class="font-medium" data-i18n="mobile.nav.benchmarks">"Verified Benchmarks (124k req/s)"</span>
                                    </span>
                                    <span class="text-dim text-xs group-hover:text-oxide transition-colors">"→"</span>
                                </a>
                                <a href="/components" onclick="window.closeMobileNav()" data-nav="" class="flex items-center justify-between px-3.5 py-3 rounded plate bg-ink-2 hover:border-oxide/50 text-[14px] text-paper transition-colors group">
                                    <span class="flex items-center gap-3">
                                        <span class="font-mono text-[11px] text-oxide">"05"</span>
                                        <span class="font-medium" data-i18n="mobile.nav.components">"UI Components & Icons"</span>
                                    </span>
                                    <span class="text-dim text-xs group-hover:text-oxide transition-colors">"→"</span>
                                </a>
                                <a href="/book" onclick="window.closeMobileNav()" data-nav="" class="flex items-center justify-between px-3.5 py-3 rounded plate bg-ink-2 hover:border-oxide/50 text-[14px] text-paper transition-colors group">
                                    <span class="flex items-center gap-3">
                                        <span class="font-mono text-[11px] text-oxide">"06"</span>
                                        <span class="font-medium" data-i18n="mobile.nav.book">"Interactive Book & Live Results"</span>
                                    </span>
                                    <span class="text-dim text-xs group-hover:text-oxide transition-colors">"→"</span>
                                </a>
                            </div>
                        </div>

                        // Group 2: Ecosystem & Resources
                        <div class="space-y-2">
                            <div class="text-[10px] font-mono uppercase tracking-wider text-dim px-2" data-i18n="mobile.group.eco">
                                "02 · Ecosystem & Resources"
                            </div>
                            <div class="grid grid-cols-2 gap-2 text-xs">
                                <a href="/showcase" onclick="window.closeMobileNav()" class="p-3 plate bg-ink-2 hover:border-oxide/50 block space-y-1 transition-colors group">
                                    <div class="flex items-center gap-2 text-paper font-semibold group-hover:text-oxide transition-colors">
                                        {render_icon("award", IconSize::Sm, Some("w-3.5 h-3.5 text-oxide"), None)}
                                        <span data-i18n="mobile.card.showcase.title">"Showcase"</span>
                                    </div>
                                    <p class="text-[11px] text-mute" data-i18n="mobile.card.showcase.desc">"Production systems"</p>
                                </a>
                                <a href="/faq" onclick="window.closeMobileNav()" class="p-3 plate bg-ink-2 hover:border-oxide/50 block space-y-1 transition-colors group">
                                    <div class="flex items-center gap-2 text-paper font-semibold group-hover:text-oxide transition-colors">
                                        {render_icon("help-circle", IconSize::Sm, Some("w-3.5 h-3.5 text-oxide"), None)}
                                        <span data-i18n="mobile.card.faq.title">"Why Yav?"</span>
                                    </div>
                                    <p class="text-[11px] text-mute" data-i18n="mobile.card.faq.desc">"Matrix & FAQs"</p>
                                </a>
                                <a href="/releases" onclick="window.closeMobileNav()" class="p-3 plate bg-ink-2 hover:border-oxide/50 block space-y-1 transition-colors group">
                                    <div class="flex items-center gap-2 text-paper font-semibold group-hover:text-ok transition-colors">
                                        {render_icon("git-branch", IconSize::Sm, Some("w-3.5 h-3.5 text-ok"), None)}
                                        <span data-i18n="mobile.card.releases.title">"Changelog"</span>
                                    </div>
                                    <p class="text-[11px] text-mute" data-i18n="mobile.card.releases.desc">"v0.2.5 stable"</p>
                                </a>
                                <a href="/privacy" onclick="window.closeMobileNav()" class="p-3 plate bg-ink-2 hover:border-oxide/50 block space-y-1 transition-colors group">
                                    <div class="flex items-center gap-2 text-paper font-semibold group-hover:text-paper transition-colors">
                                        {render_icon("shield-check", IconSize::Sm, Some("w-3.5 h-3.5 text-dim"), None)}
                                        <span data-i18n="mobile.card.privacy.title">"Security"</span>
                                    </div>
                                    <p class="text-[11px] text-mute" data-i18n="mobile.card.privacy.desc">"Zero tracking"</p>
                                </a>
                            </div>
                        </div>

                        // Group 3: Language Selector in Mobile Menu
                        <div class="space-y-2">
                            <div class="text-[10px] font-mono uppercase tracking-wider text-dim px-2 flex items-center justify-between">
                                <span class="flex items-center gap-1.5">
                                    {render_icon("globe", IconSize::Sm, Some("w-3.5 h-3.5 text-oxide"), None)}
                                    <span data-i18n="mobile.group.lang">"03 · Language / Locale"</span>
                                </span>
                                <span class="font-mono text-oxide font-bold text-[11px]" id="mobile-lang-current">"EN"</span>
                            </div>
                            <div class="grid grid-cols-2 sm:grid-cols-4 gap-2 text-xs font-mono">
                                <button
                                    onclick="setLanguage('en'); window.closeMobileNav();"
                                    class="py-2.5 px-3 plate bg-ink-2 border border-transparent hover:border-oxide/50 text-paper text-left transition-colors cursor-pointer flex items-center justify-between"
                                    data-locale="en"
                                >
                                    <span class="flex items-center gap-2">
                                        <span class="font-bold text-oxide">"US"</span>
                                        <span>"English"</span>
                                    </span>
                                    <span class="text-[10px] text-dim">"en"</span>
                                </button>
                                <button
                                    onclick="setLanguage('fr'); window.closeMobileNav();"
                                    class="py-2.5 px-3 plate bg-ink-2 border border-transparent hover:border-oxide/50 text-paper text-left transition-colors cursor-pointer flex items-center justify-between"
                                    data-locale="fr"
                                >
                                    <span class="flex items-center gap-2">
                                        <span class="font-bold text-oxide">"FR"</span>
                                        <span>"Français"</span>
                                    </span>
                                    <span class="text-[10px] text-dim">"fr"</span>
                                </button>
                                <button
                                    onclick="setLanguage('es'); window.closeMobileNav();"
                                    class="py-2.5 px-3 plate bg-ink-2 border border-transparent hover:border-oxide/50 text-paper text-left transition-colors cursor-pointer flex items-center justify-between"
                                    data-locale="es"
                                >
                                    <span class="flex items-center gap-2">
                                        <span class="font-bold text-oxide">"ES"</span>
                                        <span>"Español"</span>
                                    </span>
                                    <span class="text-[10px] text-dim">"es"</span>
                                </button>
                                <button
                                    onclick="setLanguage('de'); window.closeMobileNav();"
                                    class="py-2.5 px-3 plate bg-ink-2 border border-transparent hover:border-oxide/50 text-paper text-left transition-colors cursor-pointer flex items-center justify-between"
                                    data-locale="de"
                                >
                                    <span class="flex items-center gap-2">
                                        <span class="font-bold text-oxide">"DE"</span>
                                        <span>"Deutsch"</span>
                                    </span>
                                    <span class="text-[10px] text-dim">"de"</span>
                                </button>
                            </div>
                        </div>

                        // Group 4: CLI Install Block
                        <div class="p-3.5 plate bg-ink-2 flex items-center justify-between text-xs font-mono">
                            <div class="flex items-center gap-2 overflow-hidden truncate">
                                <span class="text-oxide font-bold shrink-0">"$"</span>
                                <span class="text-paper truncate">"cargo install yav-cli"</span>
                            </div>
                            <button
                                onclick="copyText(this, 'cargo install yav-cli')"
                                class="px-2.5 py-1 text-[11px] text-oxide hover:text-oxide-hi bg-sunk border border-rule hover:border-oxide/40 rounded cursor-pointer transition-colors shrink-0"
                            >
                                <span data-copy-label="" data-i18n="common.copy" class="text-oxide font-medium">"copy"</span>
                            </button>
                        </div>

                        // Group 5: Mobile Bottom Links
                        <div class="pt-3 border-t border-rule/50 flex items-center justify-between text-xs font-mono text-dim">
                            <a href="https://github.com/isaacvay/yav.rs" target="_blank" rel="noreferrer" class="flex items-center gap-1.5 hover:text-paper transition-colors">
                                {render_icon("minimal:github", IconSize::Sm, Some("w-3.5 h-3.5"), None)}
                                <span>"GitHub"</span>
                            </a>
                            <a href="https://crates.io/crates/yav" target="_blank" rel="noreferrer" class="hover:text-paper transition-colors">
                                "crates.io"
                            </a>
                            <span class="flex items-center gap-1.5 text-ok">
                                <span class="dot dot-ok"></span>
                                <span data-i18n="mobile.status">"Operational"</span>
                            </span>
                        </div>
                    </div>
                </nav>

            <main id="main-content" class="flex-grow w-full">
                {props.children}
            </main>

            <footer class="mt-12 border-t border-[rgba(236,233,227,0.08)] overflow-hidden">
                <div class="wrap">
                    <div class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-12 gap-8 py-8">
                        <div class="col-span-1 sm:col-span-2 md:col-span-5 space-y-6">
                            <p class="text-[20px] sm:text-[22px] leading-[1.3] tracking-[-0.025em] text-paper max-w-sm">
                                <span data-i18n="footer.tagline.lead">"A web framework for people who read the "</span><span class="serif text-[1.1em]" data-i18n="footer.tagline.accent">"assembly"</span><span data-i18n="footer.tagline.end">"."</span>
                            </p>
                            <button
                                id="footer-copy-install"
                                onclick="copyText(this, 'cargo install yav-cli')"
                                class="group inline-flex items-center gap-3 sm:gap-4 h-11 px-3.5 sm:px-4 max-w-full border border-[rgba(236,233,227,0.14)] hover:border-[rgba(236,233,227,0.24)] font-mono text-[12px] sm:text-[13px] text-paper transition-colors cursor-pointer overflow-hidden"
                            >
                                <span class="text-oxide">"$"</span>
                                <span class="truncate">"cargo install yav-cli"</span>
                                <span data-copy-label="" data-i18n="common.copy" class="text-oxide font-medium text-[11px] pl-2.5 sm:pl-3 border-l border-[rgba(236,233,227,0.14)] shrink-0">"copy"</span>
                            </button>
                        </div>
                        <div class="sm:col-span-1 md:col-span-2 md:col-start-7 space-y-4">
                            <div class="label" data-i18n="footer.col.framework">"Framework"</div>
                            <ul class="space-y-2.5 text-[14px]">
                                <li><a href="/" class="ulink" data-i18n="nav.overview">"Overview"</a></li>
                                <li><a href="/about" class="ulink" data-i18n="nav.architecture">"Architecture"</a></li>
                                <li><a href="/docs" class="ulink" data-i18n="nav.docs">"Docs"</a></li>
                                <li><a href="/benchmarks" class="ulink" data-i18n="nav.benchmarks">"Benchmarks"</a></li>
                                <li><a href="/components" class="ulink" data-i18n="nav.components">"Components"</a></li>
                                <li><a href="/book" class="ulink" data-i18n="nav.book">"Book"</a></li>
                                <li><a href="/showcase" class="ulink" data-i18n="footer.link.showcase">"Showcase"</a></li>
                                <li><a href="/faq" class="ulink" data-i18n="footer.link.faq">"Why Yav / FAQ"</a></li>
                                <li><a href="/releases" class="ulink" data-i18n="footer.link.releases">"Changelog"</a></li>
                            </ul>
                        </div>
                        <div class="sm:col-span-1 md:col-span-2 space-y-4">
                            <div class="label" data-i18n="footer.col.crates">"Crates"</div>
                            <ul class="space-y-2.5 font-mono text-[13px]">
                                <li><a href="https://crates.io/crates/yav" target="_blank" rel="noreferrer" class="ulink">"yav"</a></li>
                                <li><a href="https://crates.io/crates/yav-core" target="_blank" rel="noreferrer" class="ulink">"yav-core"</a></li>
                                <li><a href="https://crates.io/crates/yav-macros" target="_blank" rel="noreferrer" class="ulink">"yav-macros"</a></li>
                                <li><a href="https://crates.io/crates/yav-server" target="_blank" rel="noreferrer" class="ulink">"yav-server"</a></li>
                                <li><a href="https://crates.io/crates/yav-cli" target="_blank" rel="noreferrer" class="ulink">"yav-cli"</a></li>
                            </ul>
                        </div>
                        <div class="sm:col-span-1 md:col-span-2 space-y-4">
                            <div class="label" data-i18n="footer.col.elsewhere">"Elsewhere"</div>
                            <ul class="space-y-2.5 text-[14px]">
                                <li><a href="https://github.com/isaacvay/yav.rs" target="_blank" rel="noreferrer" class="ulink">"GitHub"</a></li>
                                <li><a href="https://docs.rs/yav" target="_blank" rel="noreferrer" class="ulink">"docs.rs"</a></li>
                                <li><a href="https://github.com/isaacvay/yav.rs/issues" target="_blank" rel="noreferrer" class="ulink" data-i18n="footer.link.issues">"Issues"</a></li>
                            </ul>
                        </div>
                    </div>
                </div>
                <div class="wrap overflow-hidden">
                    <div class="wordmark" aria-hidden="true">"yav.rs"</div>
                </div>
                <div class="border-t border-[rgba(236,233,227,0.08)]">
                    <div class="wrap min-h-14 py-3 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-2 sm:gap-4 font-mono text-[11.5px] text-dim">
                        <span>
                            <span data-i18n="footer.copyright_prefix">"© 2026 Isaac Yav & contributors — "</span>
                            <a href="/privacy" class="hover:text-paper transition-colors underline underline-offset-2" data-i18n="footer.privacy">"Privacy & Security"</a>
                            <span data-i18n="footer.license_suffix">" — MIT / Apache-2.0"</span>
                        </span>
                        <span class="flex items-center gap-2 shrink-0"><span class="dot dot-ok"></span><span data-i18n="footer.status">"All systems operational"</span></span>
                    </div>
                </div>
            </footer>
            {motion_script()}
            {ui_script}
        </div>
    }
}
