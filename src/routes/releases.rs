//! Releases & Changelog Timeline — Editorial Blueprint.

use yav::prelude::*;
use yav::icons::{render_icon, IconSize};
use axum::extract::Request;
use crate::layouts::*;

pub async fn releases(_req: Request) -> yav::server::HtmlPage {
    let page = rsx! {
        <AppLayout>
            <div class="wrap py-12 sm:py-16 space-y-16 max-w-4xl">
                // Header
                <div class="space-y-4">
                    <div class="inline-flex items-center gap-2 px-3 py-1 bg-ink-2 border border-rule font-mono text-[11px] text-oxide">
                        {render_icon("git-branch", IconSize::Sm, Some("w-3.5 h-3.5 text-oxide"), None)}
                        <span data-i18n="releases.badge">"SEMVER TIMELINE · PRODUCTION CHANGELOG"</span>
                    </div>
                    <h1 class="text-[36px] sm:text-[48px] font-bold text-paper tracking-[-0.03em] leading-tight" data-i18n="releases.title">
                        "Releases & Engineering Changelog"
                    </h1>
                    <p class="text-[16px] text-mute leading-relaxed max-w-2xl" data-i18n="releases.subtitle">
                        "Transparent semver progression, backward-compatibility invariants, and runtime performance benchmarks across every published edition of the Yav toolchain."
                    </p>
                </div>

                // Timeline
                <div class="space-y-12">
                    // Release v0.2.5
                    <section class="plate p-6 sm:p-8 bg-ink-2 space-y-6 relative border-l-2 border-l-ok">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div class="flex items-center gap-3">
                                <span class="text-2xl font-bold font-mono text-paper">"v0.2.5"</span>
                                <span class="px-2.5 py-0.5 text-[11px] font-mono font-semibold bg-sunk text-ok border border-rule" data-i18n="releases.tag.current">
                                    "CURRENT STABLE"
                                </span>
                            </div>
                            <span class="text-xs font-mono text-dim" data-i18n="releases.v025.date">"December 2026"</span>
                        </div>
                        <p class="text-mute text-[14.5px] leading-relaxed" data-i18n="releases.v025.summary">
                            "Full-stack polish and production resilience release adding native MultipartForm uploads up to 10 MB, FormGroup PRG feedback auto-binding with aria-invalid, Session::rotate_id session fixation protection, native PostgreSQL CLI migrations runner, SQLite PRAGMA live schema introspection in yav db diff, batch Model::eager_load_<relation> (eliminating N+1 queries), LiveQuery mutation hooks, .yav route frontmatter HTTP verbs, scoped loading.rs streaming fallbacks, and AssetManifest::head_links_html."
                        </p>
                        <div class="space-y-3 font-sans text-xs">
                            <div class="text-paper font-semibold font-mono uppercase tracking-wider text-[11px]" data-i18n="releases.highlights_lbl">
                                "Highlights & Architectural Additions:"
                            </div>
                            <ul class="space-y-2 text-mute pl-4 list-disc">
                                <li><strong class="text-paper" data-i18n="releases.v025.h1_t">"Multipart Uploads, Auto-Binding & Session Fixation Guard:"</strong><span data-i18n="releases.v025.h1_d">" MultipartForm FromRequest extractor (up to 10 MB UploadedFile), FormFeedback with FormGroup::bind / bound_input preserving PRG values and aria-invalid states, plus Session::rotate_id, login_user, and logout against session fixation."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v025.h2_t">"Live DB Introspection, PostgreSQL Runner, Eager Loading & LiveQuery:"</strong><span data-i18n="releases.v025.h2_d">" Native Rust PostgreSQL CLI runner (PostgresDatabaseAdapter), live SQLite PRAGMA table_info diffing generating UNIQUE INDEX and foreign keys, batch Model::eager_load_<relation> avoiding N+1 queries, and LiveQuery hooks (insert_live, update_live, delete_live)."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v025.h3_t">".yav Route Actions, Streaming loading.rs & AssetManifest::head_links_html:"</strong><span data-i18n="releases.v025.h3_d">" .yav route frontmatter auto-mounts post/put/delete/patch handlers, scoped loading.rs / _loading.rs wraps routes with StreamingHtml fallbacks, exact frontmatter compile line numbers, and AssetManifest::head_links_html / preload_links_html."</span></li>
                            </ul>
                        </div>
                        <div class="pt-4 border-t border-rule flex flex-wrap items-center justify-between text-xs font-mono text-dim gap-2">
                            <span>"crates.io: yav 0.2.5 · yav-cli 0.2.5"</span>
                            <a href="https://github.com/isaacvay/yav.rs/releases" target="_blank" rel="noreferrer" class="text-oxide hover:underline" data-i18n="releases.view_github">
                                "View GitHub Release →"
                            </a>
                        </div>
                    </section>

                    // Release v0.2.4
                    <section class="plate p-6 sm:p-8 bg-ink-2 space-y-6 relative border-l-2 border-l-oxide">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div class="flex items-center gap-3">
                                <span class="text-2xl font-bold font-mono text-paper">"v0.2.4"</span>
                                <span class="px-2.5 py-0.5 text-[11px] font-mono font-semibold bg-sunk text-dim border border-rule" data-i18n="releases.tag.stable">
                                    "STABLE"
                                </span>
                            </div>
                            <span class="text-xs font-mono text-dim" data-i18n="releases.v024.date">"December 2026"</span>
                        </div>
                        <p class="text-mute text-[14.5px] leading-relaxed" data-i18n="releases.v024.summary">
                            "Zero-dependency native Rust SQLite migration runner, AST-based incremental yav db diff, full compilable --template starters (saas, ai-rag, docs), scoped error.rs HTTP 5xx boundaries, ORM pagination helpers, transport-agnostic in-process dispatch, PRG validation redirects, and automatic scoped <style> deduplication."
                        </p>
                        <div class="space-y-3 font-sans text-xs">
                            <div class="text-paper font-semibold font-mono uppercase tracking-wider text-[11px]" data-i18n="releases.highlights_lbl">
                                "Highlights & Architectural Additions:"
                            </div>
                            <ul class="space-y-2 text-mute pl-4 list-disc">
                                <li><strong class="text-paper" data-i18n="releases.v024.h1_t">"Native SQLite Migrations & AST Schema Diff:"</strong><span data-i18n="releases.v024.h1_d">" yav db migrate/rollback/seed execute SQLite natively via SqliteDatabaseAdapter without external binaries; yav db diff parses #[derive(Model)] with syn to emit incremental ALTER TABLE migrations."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v024.h2_t">"Compilable Starters, Scoped Error Boundaries & In-Process Dispatch:"</strong><span data-i18n="releases.v024.h2_d">" Full saas, ai-rag, and docs starters via yav new --template, scoped error.rs boundaries for .yav/.rsx routes, Model::paginate pagination, YavApp::dispatch_in_process, and <style data-yav-scoped> deduplication."</span></li>
                            </ul>
                        </div>
                        <div class="pt-4 border-t border-rule flex flex-wrap items-center justify-between text-xs font-mono text-dim gap-2">
                            <span>"crates.io: yav 0.2.4 · yav-cli 0.2.4"</span>
                            <a href="https://github.com/isaacvay/yav.rs/releases" target="_blank" rel="noreferrer" class="text-oxide hover:underline" data-i18n="releases.view_github">
                                "View GitHub Release →"
                            </a>
                        </div>
                    </section>

                    // Release v0.2.3
                    <section class="plate p-6 sm:p-8 bg-ink-2 space-y-6 relative border-l-2 border-l-oxide">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div class="flex items-center gap-3">
                                <span class="text-2xl font-bold font-mono text-paper">"v0.2.3"</span>
                                <span class="px-2.5 py-0.5 text-[11px] font-mono font-semibold bg-sunk text-dim border border-rule" data-i18n="releases.tag.stable">
                                    "STABLE"
                                </span>
                            </div>
                            <span class="text-xs font-mono text-dim" data-i18n="releases.v023.date">"December 2026"</span>
                        </div>
                        <p class="text-mute text-[14.5px] leading-relaxed" data-i18n="releases.v023.summary">
                            "Single-file .yav component ergonomics (<slot /> expansion and scoped .yav-s-<hash> CSS), ValidatedForm<T> and PersistentJobQueue with retry/dead-letter handling, semantic design tokens, CommandPalette and FormModal composites, automatic yav-ui Tailwind safelisting, yav check --zero-js, and yav new --template."
                        </p>
                        <div class="pt-4 border-t border-rule flex flex-wrap items-center justify-between text-xs font-mono text-dim gap-2">
                            <span>"crates.io: yav 0.2.3 · yav-cli 0.2.3"</span>
                            <a href="https://github.com/isaacvay/yav.rs/releases" target="_blank" rel="noreferrer" class="text-oxide hover:underline" data-i18n="releases.view_github">
                                "View GitHub Release →"
                            </a>
                        </div>
                    </section>

                    // Release v0.2.1 & v0.2.2
                    <section class="plate p-6 sm:p-8 bg-ink-2 space-y-6 relative border-l-2 border-l-oxide">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div class="flex items-center gap-3">
                                <span class="text-2xl font-bold font-mono text-paper">"v0.2.1 – v0.2.2"</span>
                                <span class="px-2.5 py-0.5 text-[11px] font-mono font-semibold bg-sunk text-dim border border-rule" data-i18n="releases.tag.stable">
                                    "STABLE"
                                </span>
                            </div>
                            <span class="text-xs font-mono text-dim" data-i18n="releases.v022.date">"December 2026"</span>
                        </div>
                        <p class="text-mute text-[14.5px] leading-relaxed" data-i18n="releases.v022.summary">
                            "Expanded yav-ui to 117+ components across 58 modules with 14 new SaaS enterprise primitives (AvatarGroup, StatusDot, QuotaBar, KeyValueList, PricingTable, NotificationCenter, ActivityFeed, TreeView, etc.), delivered full-stack saas-tracker SQLite demo, true 0 B JS tree-shaking on static pages, automatic X-CSRF-Token forwarding across micro-actions, real ImageTransformPipeline resizing, and an isolated ready URL banner in yav dev."
                        </p>
                        <div class="pt-4 border-t border-rule flex flex-wrap items-center justify-between text-xs font-mono text-dim gap-2">
                            <span>"crates.io: yav 0.2.2 · yav-cli 0.2.2"</span>
                            <a href="https://github.com/isaacvay/yav.rs/releases" target="_blank" rel="noreferrer" class="text-oxide hover:underline" data-i18n="releases.view_github">
                                "View GitHub Release →"
                            </a>
                        </div>
                    </section>

                    // Release v0.2.0
                    <section class="plate p-6 sm:p-8 bg-ink-2 space-y-6 relative border-l-2 border-l-oxide">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div class="flex items-center gap-3">
                                <span class="text-2xl font-bold font-mono text-paper">"v0.2.0"</span>
                                <span class="px-2.5 py-0.5 text-[11px] font-mono font-semibold bg-sunk text-dim border border-rule" data-i18n="releases.tag.stable">
                                    "STABLE"
                                </span>
                            </div>
                            <span class="text-xs font-mono text-dim" data-i18n="releases.v020.date">"November 2026"</span>
                        </div>
                        <p class="text-mute text-[14.5px] leading-relaxed" data-i18n="releases.v020.summary">
                            "Major full-stack milestone release introducing smart incremental HMR with per-crate change detection, #[server] auto-generated fetch JS wrappers, #[derive(Model)] declarative ORM and #[transactional] macros, unified Auth layer (Session, JWT, Bearer, OIDC), PAdES PDF digital signatures, WebSocket pub/sub channels, DataLoader for GraphQL, resumable chunked uploads, lazy WASM islands, 6 new CLI commands (generate admin, bench, docs, workspace, migrate, page), and Tauri/Mobile/TUI targets."
                        </p>
                        <div class="space-y-3 font-sans text-xs">
                            <div class="text-paper font-semibold font-mono uppercase tracking-wider text-[11px]" data-i18n="releases.highlights_lbl">
                                "Highlights & Architectural Additions:"
                            </div>
                            <ul class="space-y-2 text-mute pl-4 list-disc">
                                <li><strong class="text-paper" data-i18n="releases.v020.h1_t">"Smart Incremental HMR & Per-Crate Detection:"</strong><span data-i18n="releases.v020.h1_d">" Dev engine detects changed crates from file paths, running targeted cargo check -p for sub-second rebuilds. Enhanced live reload preserves cursor and selection state, synchronizes <meta> tags in real-time, and applies smooth DOM morphing transitions."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v020.h2_t">"Typed Server Actions, #[derive(Model)] ORM & #[transactional]:"</strong><span data-i18n="releases.v020.h2_d">" The #[server] macro generates typed client fetch wrappers ({fn_name}_fetch_js()) for transparent RPC. #[derive(Model)] generates fluent type-safe query builders with relation declarations (#[has_many], #[belongs_to]), accompanied by the #[transactional] macro for declarative DB transaction boundaries."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v020.h3_t">"Unified Auth, OIDC Discovery & PAdES PDF Signatures:"</strong><span data-i18n="releases.v020.h3_d">" Integrated AuthConfig supporting Session, JWT, Bearer strategies and per-user rate limiting, paired with full OpenID Connect discovery and token verification. Cryptographic PAdES PDF signer (PadesSigner) applying ISO 32000 ECDSA P-256 signatures over /ByteRange tables."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v020.h4_t">"Real-Time WebSockets, GraphQL DataLoader & Resumable Uploads:"</strong><span data-i18n="releases.v020.h4_d">" Named topic pub/sub broadcasting via WsChannels, GraphQL subscriptions, DataLoader<K,V> with automatic batching to eliminate N+1 queries, and resumable chunked uploads with LocalStorageBackend and image transformation pipelines."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v020.h5_t">"Lazy WASM Islands, RTL Layouts & DevTools Bridge:"</strong><span data-i18n="releases.v020.h5_d">" Lazy hydration for WASM islands with IntersectionObserver directives and inter-island event bus, complete i18n URL prefixing with RTL/LTR text direction detection, and built-in browser DevTools bridge (__YAV_DEVTOOLS__)."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v020.h6_t">"CLI Expansion to 26+ Commands & Monorepos:"</strong><span data-i18n="releases.v020.h6_d">" New commands: yav generate admin (scaffolds complete CRUD admin dashboards), yav bench (automated SSR/routing benchmark suite), yav docs --serve (interactive Storybook gallery), yav workspace (monorepo orchestration), yav migrate (Next.js/Leptos analyzer), and multiplatform deploy targets (Docker, Lambda, Tauri v2, Mobile WebView, TUI)."</span></li>
                            </ul>
                        </div>
                        <div class="pt-4 border-t border-rule flex flex-wrap items-center justify-between text-xs font-mono text-dim gap-2">
                            <span>"crates.io: yav 0.2.0 · yav-cli 0.2.0"</span>
                            <a href="https://github.com/isaacvay/yav.rs/releases" target="_blank" rel="noreferrer" class="text-oxide hover:underline" data-i18n="releases.view_github">
                                "View GitHub Release →"
                            </a>
                        </div>
                    </section>

                    // Release v0.1.8
                    <section class="plate p-6 sm:p-8 bg-ink-2 space-y-6 relative border-l-2 border-l-oxide">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div class="flex items-center gap-3">
                                <span class="text-2xl font-bold font-mono text-paper">"v0.1.8"</span>
                                <span class="px-2.5 py-0.5 text-[11px] font-mono font-semibold bg-sunk text-dim border border-rule" data-i18n="releases.tag.stable">
                                    "STABLE"
                                </span>
                            </div>
                            <span class="text-xs font-mono text-dim" data-i18n="releases.v018.date">"November 2026"</span>
                        </div>
                        <p class="text-mute text-[14.5px] leading-relaxed" data-i18n="releases.v018.summary">
                            "Security and stability update removing inline event handlers in favor of delegated data-* attributes for strict CSP compatibility, fixing HTML minification around <pre> blocks, ensuring deterministic SignalScope JSON serialization, and cleaning obsolete limitations."
                        </p>
                        <div class="space-y-3 font-sans text-xs">
                            <div class="text-paper font-semibold font-mono uppercase tracking-wider text-[11px]" data-i18n="releases.highlights_lbl">
                                "Highlights & Architectural Additions:"
                            </div>
                            <ul class="space-y-2 text-mute pl-4 list-disc">
                                <li><strong class="text-paper" data-i18n="releases.v018.h1_t">"Strict CSP Policy Compliance:"</strong><span data-i18n="releases.v018.h1_d">" All built-in UI components transition from inline onclick handlers to delegated data-* attributes, enabling zero-unsafe-inline Content Security Policies."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v018.h2_t">"HTML Minifier <pre> Tag Preservation:"</strong><span data-i18n="releases.v018.h2_d">" Reordered tag detection ahead of whitespace collapsing in yav_build::minify_html, guaranteeing that preformatted code blocks preserve indentation and whitespace verbatim."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v018.h3_t">"Deterministic Signal Serialization & Escaping:"</strong><span data-i18n="releases.v018.h3_d">" SignalScope::render() now uses insertion-ordered serialization instead of unordered maps for deterministic SSR output, paired with unified \\u003C script escaping in WASM islands."</span></li>
                            </ul>
                        </div>
                        <div class="pt-4 border-t border-rule flex flex-wrap items-center justify-between text-xs font-mono text-dim gap-2">
                            <span>"crates.io: yav 0.1.8 · yav-cli 0.1.8"</span>
                            <a href="https://github.com/isaacvay/yav.rs/releases" target="_blank" rel="noreferrer" class="text-oxide hover:underline" data-i18n="releases.view_github">
                                "View GitHub Release →"
                            </a>
                        </div>
                    </section>

                    // Release v0.1.7
                    <section class="plate p-6 sm:p-8 bg-ink-2 space-y-6 relative border-l-2 border-l-oxide">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div class="flex items-center gap-3">
                                <span class="text-2xl font-bold font-mono text-paper">"v0.1.7"</span>
                                <span class="px-2.5 py-0.5 text-[11px] font-mono font-semibold bg-sunk text-dim border border-rule" data-i18n="releases.tag.stable">
                                    "STABLE"
                                </span>
                            </div>
                            <span class="text-xs font-mono text-dim" data-i18n="releases.v017.date">"November 2026"</span>
                        </div>
                        <p class="text-mute text-[14.5px] leading-relaxed" data-i18n="releases.v017.summary">
                            "Toolchain hardening and reliability release delivering atomic CLI self-replacement on Windows via self_replace, live-streamed compilation output during updates, granular cargo update -p project dependency refreshes, honest offline version skipping, test client proxy isolation (.no_proxy()), and comprehensive intra-doc link repairs across all crates."
                        </p>
                        <div class="space-y-3 font-sans text-xs">
                            <div class="text-paper font-semibold font-mono uppercase tracking-wider text-[11px]" data-i18n="releases.highlights_lbl">
                                "Highlights & Architectural Additions:"
                            </div>
                            <ul class="space-y-2 text-mute pl-4 list-disc">
                                <li><strong class="text-paper" data-i18n="releases.v017.h1_t">"Atomic Windows CLI Update (self_replace):"</strong><span data-i18n="releases.v017.h1_d">" yav update on Windows builds into a temporary root and atomically replaces the running executable with self_replace, eliminating file locking conflicts. Live Cargo build output is streamed directly to stdout instead of remaining silent."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v017.h2_t">"Granular Project Dependency Updates:"</strong><span data-i18n="releases.v017.h2_d">" Project updates now refresh only changed Yav crates with cargo update -p instead of blanket updating the entire workspace lockfile; manifest parsing accurately recognizes [dependencies.yav], targets, and yav.toml."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v017.h3_t">"Honest Offline Fallback & Validation:"</strong><span data-i18n="releases.v017.h3_d">" When offline, remote version checks are transparently reported as skipped rather than masquerading as the CLI version; --force prevents accidental project downgrades, and conflicting update flags (--self/--git with --project) are rejected."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v017.h4_t">"HTTP Test Client Proxy Isolation & Intra-Doc Links:"</strong><span data-i18n="releases.v017.h4_d">" Integration tests enforce .no_proxy() on test clients to eliminate spurious 400 Bad Request errors from system/corporate loopback proxies, alongside resolved intra-doc links across yav-build, yav-icons, yav-macros, and yav-server."</span></li>
                            </ul>
                        </div>
                        <div class="pt-4 border-t border-rule flex flex-wrap items-center justify-between text-xs font-mono text-dim gap-2">
                            <span>"crates.io: yav 0.1.7 · yav-cli 0.1.7"</span>
                            <a href="https://github.com/isaacvay/yav.rs/releases" target="_blank" rel="noreferrer" class="text-oxide hover:underline" data-i18n="releases.view_github">
                                "View GitHub Release →"
                            </a>
                        </div>
                    </section>

                    // Release v0.1.6
                    <section class="plate p-6 sm:p-8 bg-ink-2 space-y-6 relative border-l-2 border-l-oxide">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div class="flex items-center gap-3">
                                <span class="text-2xl font-bold font-mono text-paper">"v0.1.6"</span>
                                <span class="px-2.5 py-0.5 text-[11px] font-mono font-semibold bg-sunk text-dim border border-rule" data-i18n="releases.tag.stable">
                                    "STABLE"
                                </span>
                            </div>
                            <span class="text-xs font-mono text-dim" data-i18n="releases.v016.date">"November 2026"</span>
                        </div>
                        <p class="text-mute text-[14.5px] leading-relaxed" data-i18n="releases.v016.summary">
                            "Comprehensive security audit remediation and enterprise capabilities release introducing 14 opt-in feature-gated integrations (SQLite, PostgreSQL, durable jobs, tagged cache, SMTP, object storage, HTTP LLM, validation, schema codegen, OAuth, Argon2, OTel SDK, a11y, advanced i18n), WASM Island CSP nonces, concurrent and out-of-order dynamic PPR streaming, and hardened RFC 8291 Web Push encryption."
                        </p>
                        <div class="space-y-3 font-sans text-xs">
                            <div class="text-paper font-semibold font-mono uppercase tracking-wider text-[11px]" data-i18n="releases.highlights_lbl">
                                "Highlights & Architectural Additions:"
                            </div>
                            <ul class="space-y-2 text-mute pl-4 list-disc">
                                <li><strong class="text-paper" data-i18n="releases.v016.h1_t">"14 Opt-In Feature Integrations (yav::server::roadmap):"</strong><span data-i18n="releases.v016.h1_d">" Zero runtime bloat: real pooled SqliteDatabaseAdapter / PostgresDatabaseAdapter, SqliteJobQueue durable jobs with claim leasing, MokaCacheAdapter tagged caching, SmtpMailAdapter via lettre, ObjectStoreAdapter, HttpLlmAdapter for OpenAI-compatible endpoints, Argon2Hasher, OAuthTokenClient with PKCE S256, and OTLP OpenTelemetry SDK."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v016.h2_t">"Security Audit Remediations (AUDIT-2026-11-13):"</strong><span data-i18n="releases.v016.h2_d">" WASM Island CSP nonces (.with_nonce(...)), hardened federation proxies with upstream HTTP status checking and loopback isolation, PPR memory bounding (1024-shell cache), and strict script escaping via escape_js_string_literal."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v016.h3_t">"RFC 8291 Web Push & CSRF Hardening:"</strong><span data-i18n="releases.v016.h3_d">" True two-stage HKDF aes128gcm derivation binding the 16-byte salt and last-record delimiter for real push services, SSRF endpoint validation, and production-enforced CSRF protection with CSPRNG secrets."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v016.h4_t">"Concurrent & Out-of-Order PPR Streaming:"</strong><span data-i18n="releases.v016.h4_d">" Parallel slot resolution via join_all for static shells, and out-of-order dynamic streaming via FuturesUnordered + bounded mpsc channels that swap slots in the client DOM as soon as each finishes."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v016.h5_t">"Real-Time AI Token Streaming & Bounded RAG:"</strong><span data-i18n="releases.v016.h5_d">" Native stream_text_channel and stream_text_stream in yav-server::ai for streaming LLM responses token-by-token without buffering, and capacity-bounded VectorIndex with O(N + K log K) selection."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v016.h6_t">"CLI Toolbelt & Dev Server Improvements:"</strong><span data-i18n="releases.v016.h6_d">" Project verification via yav new --check, trailing passthrough arguments in yav test (e.g. yav test my_filter -- --nocapture), and clean SIGINT / Ctrl+C port releasing via ReloadShutdown."</span></li>
                            </ul>
                        </div>
                        <div class="pt-4 border-t border-rule flex flex-wrap items-center justify-between text-xs font-mono text-dim gap-2">
                            <span>"crates.io: yav 0.1.6 · yav-cli 0.1.6"</span>
                            <a href="https://github.com/isaacvay/yav.rs/releases" target="_blank" rel="noreferrer" class="text-oxide hover:underline" data-i18n="releases.view_github">
                                "View GitHub Release →"
                            </a>
                        </div>
                    </section>

                    // Release v0.1.5
                    <section class="plate p-6 sm:p-8 bg-ink-2 space-y-6 relative border-l-2 border-l-oxide">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div class="flex items-center gap-3">
                                <span class="text-2xl font-bold font-mono text-paper">"v0.1.5"</span>
                                <span class="px-2.5 py-0.5 text-[11px] font-mono font-semibold bg-sunk text-dim border border-rule" data-i18n="releases.tag.stable">
                                    "STABLE"
                                </span>
                            </div>
                            <span class="text-xs font-mono text-dim" data-i18n="releases.v015.date">"November 2026"</span>
                        </div>
                        <p class="text-mute text-[14.5px] leading-relaxed" data-i18n="releases.v015.summary">
                            "Milestone enterprise release introducing Model Context Protocol (MCP) server, native AI SDK with streaming UI & Hybrid RAG, WebAuthn Passkeys biometric authentication, 60+ enterprise UI components (Charts, DataGrid, Kanban with O(1) LexoRank, FlowCanvas), proactive resilience (CircuitBreaker, Bulkhead, Multi-Region DB Replicas), modern protocols (GraphQL, TurboStream, Tus v1.0.0 resumable uploads), real-time CRDT collaboration, O(L) Radix RouteTrie with parallel/intercepting slots, security audit remediations, and the complete 20-command yav CLI suite."
                        </p>
                        <div class="space-y-3 font-sans text-xs">
                            <div class="text-paper font-semibold font-mono uppercase tracking-wider text-[11px]" data-i18n="releases.highlights_lbl">
                                "Highlights & Architectural Additions:"
                            </div>
                            <ul class="space-y-2 text-mute pl-4 list-disc">
                                <li><strong class="text-paper" data-i18n="releases.v015.h1_t">"Model Context Protocol (MCP) & Native AI SDK:"</strong><span data-i18n="releases.v015.h1_d">" JSON-RPC 2.0 McpServer exposing live tools, resources, and prompt templates to AI agents (Claude Desktop, Cursor, Copilot), multi-turn Conversation, JSON-Schema ToolRegistry, stream_ui_fragment SSE streaming, cosine VectorIndex, and Reciprocal Rank Fusion (reciprocal_rank_fusion)."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v015.h2_t">"WebAuthn / Passkeys Biometric Auth:"</strong><span data-i18n="releases.v015.h2_d">" Native passwordless FIDO2 authentication (Touch ID, Face ID, Windows Hello, YubiKey) with challenge verification and client scripts via PasskeyManager."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v015.h3_t">"60+ Enterprise UI Components & Charts:"</strong><span data-i18n="releases.v015.h3_d">" Server-rendered SVG charts (LineChart, BarChart, DonutChart, Sparkline, Heatmap, Sankey, Radar), enterprise DataGrid, KanbanBoard with O(1) LexoRank, FlowCanvas with live Bézier curve rerouting, in-app DevTools HUD, Calendar/Scheduler, reactive Spreadsheet formula engine, and pure-Rust 3D ModelViewer."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v015.h4_t">"Proactive Resilience & High Availability:"</strong><span data-i18n="releases.v015.h4_d">" CircuitBreaker with half-open recovery probes, Bulkhead isolation, AdaptiveConcurrencyLimiter, TransactionalOutbox pattern with event bus, and multi-region DbReplicaPool with Read-Your-Own-Writes session stickiness."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v015.h5_t">"Modern Protocols in Pure Rust:"</strong><span data-i18n="releases.v015.h5_d">" Zero-dependency GraphQlSchema with embedded GraphiQL 3.x explorer, Hotwire-compatible TurboStream multi-zone DOM mutations (7 actions), Tus Protocol v1.0.0 resumable chunked uploads with disk spooling, and RFC 8291/8292 Web Push with VAPID."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v015.h6_t">"Real-Time Collaboration & CRDTs:"</strong><span data-i18n="releases.v015.h6_d">" Conflict-free LwwRegister/LwwMap, multiplayer PresenceRoom cursor/selection tracking, LexoRank O(1) fractional ordering, StateMachine statecharts, and SagaWorkflow compensating transactions."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v015.h7_t">"Multi-Tier Distributed Cache & XFetch:"</strong><span data-i18n="releases.v015.h7_d">" L1 in-memory + L2 distributed cache with probabilistic early expiration (XFetch) to completely eliminate cache stampedes, paired with cluster-wide DistributedLock and leader election."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v015.h8_t">"O(L) Radix Route Trie & App Router Slots:"</strong><span data-i18n="releases.v015.h8_d">" Constant O(L) route resolution matching file routing, Parallel Routes (@slot), Intercepting Routes ((.) / (..) / (...)), Optional Catch-All ([[...slug]]), and auto-wiring #[server] Server Actions."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v015.h9_t">"Security Remediations, i18n Lint & 20 CLI Commands:"</strong><span data-i18n="releases.v015.h9_d">" Full yav db suite with SQLite and PostgreSQL runners, Up/Down migrations, SHA-256 tamper-evident journal checks, static site export (yav export), fuzzy search indexing, and security audit hardenings."</span></li>
                            </ul>
                        </div>
                        <div class="pt-4 border-t border-rule flex flex-wrap items-center justify-between text-xs font-mono text-dim gap-2">
                            <span>"crates.io: yav 0.1.5 · yav-cli 0.1.5"</span>
                            <a href="https://github.com/isaacvay/yav.rs/releases" target="_blank" rel="noreferrer" class="text-oxide hover:underline" data-i18n="releases.view_github">
                                "View GitHub Release →"
                            </a>
                        </div>
                    </section>

                    // Release v0.1.4
                    <section class="plate p-6 sm:p-8 bg-ink-2 space-y-6 relative border-l-2 border-l-oxide">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div class="flex items-center gap-3">
                                <span class="text-2xl font-bold font-mono text-paper">"v0.1.4"</span>
                                <span class="px-2.5 py-0.5 text-[11px] font-mono font-semibold bg-sunk text-dim border border-rule" data-i18n="releases.tag.stable">
                                    "STABLE"
                                </span>
                            </div>
                            <span class="text-xs font-mono text-dim" data-i18n="releases.v014.date">"October 2026"</span>
                        </div>
                        <p class="text-mute text-[14.5px] leading-relaxed" data-i18n="releases.v014.summary">
                            "Design & motion runtime update delivering Zero-JS spring physics, GPU cursor effects, an 8-theme OKLCH token engine with anti-FOUC injection, declarative yav:* micro-actions, and complete developer documentation."
                        </p>
                        <div class="space-y-3 font-sans text-xs">
                            <div class="text-paper font-semibold font-mono uppercase tracking-wider text-[11px]" data-i18n="releases.highlights_lbl">
                                "Highlights & Architectural Additions:"
                            </div>
                            <ul class="space-y-2 text-mute pl-4 list-disc">
                                <li><strong class="text-paper" data-i18n="releases.v014.h1_t">"Zero-JS Spring Motion Engine (yav::ui::motion):"</strong><span data-i18n="releases.v014.h1_d">" CSS linear() easing curves and GPU-accelerated ScrollReveal, StaggerList, TextReveal, Parallax, and KineticMarquee components."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v014.h2_t">"Cursor Engine & Tactile Micro-Actions:"</strong><span data-i18n="releases.v014.h2_d">" CursorAura, MagneticButton, SpotlightGrid, and zero-boilerplate yav:toggle, yav:copy, yav:hotkey, and yav:tab directives."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v014.h3_t">"8-Theme System & Anti-FOUC Injection:"</strong><span data-i18n="releases.v014.h3_d">" Pre-calibrated Carbon, Nord, Rose Pine, Brutalist, Tokyo Night, Latte, Catppuccin, and Dracula themes with instant dark-first bootstrap."</span></li>
                            </ul>
                        </div>
                        <div class="pt-4 border-t border-rule flex flex-wrap items-center justify-between text-xs font-mono text-dim gap-2">
                            <span>"crates.io: yav 0.1.4 · yav-cli 0.1.4"</span>
                            <a href="https://github.com/isaacvay/yav.rs/releases" target="_blank" rel="noreferrer" class="text-oxide hover:underline" data-i18n="releases.view_github">
                                "View GitHub Release →"
                            </a>
                        </div>
                    </section>

                    // Release v0.1.3
                    <section class="plate p-6 sm:p-8 bg-ink-2 space-y-6 relative border-l-2 border-l-oxide">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div class="flex items-center gap-3">
                                <span class="text-2xl font-bold font-mono text-paper">"v0.1.3"</span>
                                <span class="px-2.5 py-0.5 text-[11px] font-mono font-semibold bg-sunk text-dim border border-rule" data-i18n="releases.tag.stable">
                                    "STABLE"
                                </span>
                            </div>
                            <span class="text-xs font-mono text-dim" data-i18n="releases.v013.date">"October 2026"</span>
                        </div>
                        <p class="text-mute text-[14.5px] leading-relaxed" data-i18n="releases.v013.summary">
                            "Major server engine modernization introducing Axum 0.8.1 foundation, hyper 1.0 high-concurrency primitives, and the embedded 13,000+ vector icon system with zero network requests."
                        </p>
                        <div class="space-y-3 font-sans text-xs">
                            <div class="text-paper font-semibold font-mono uppercase tracking-wider text-[11px]" data-i18n="releases.highlights_lbl">
                                "Highlights & Architectural Additions:"
                            </div>
                            <ul class="space-y-2 text-mute pl-4 list-disc">
                                <li><strong class="text-paper" data-i18n="releases.v013.h1_t">"Axum 0.8 & hyper 1.0 Foundation:"</strong><span data-i18n="releases.v013.h1_d">" Complete refactor of internal router pipeline for zero-copy buffer streaming and lock-free concurrency."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v013.h2_t">"Embedded 13,000+ Icon Engine (yav-icons):"</strong><span data-i18n="releases.v013.h2_d">" Lucide, MynaUI, and Phosphor sets bundled directly into the binary with size enums."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v013.h3_t">"Sliding-Window Rate Limiting:"</strong><span data-i18n="releases.v013.h3_d">" Cryptographic IP and token-bucket protection against DDoS and automated credential stuffing."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v013.h4_t">"Zero-Tax Pre-Compression:"</strong><span data-i18n="releases.v013.h4_d">" Built-in Brotli and Gzip archive generation during release builds with Blake3 ETags."</span></li>
                            </ul>
                        </div>
                        <div class="pt-4 border-t border-rule flex flex-wrap items-center justify-between text-xs font-mono text-dim gap-2">
                            <span>"crates.io: yav 0.1.3 · yav-cli 0.1.3"</span>
                            <a href="https://github.com/isaacvay/yav.rs/releases" target="_blank" rel="noreferrer" class="text-oxide hover:underline" data-i18n="releases.view_github">
                                "View GitHub Release →"
                            </a>
                        </div>
                    </section>

                    // Release v0.1.2
                    <section class="plate p-6 sm:p-8 bg-ink-2 space-y-6 relative border-l-2 border-l-oxide">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div class="flex items-center gap-3">
                                <span class="text-2xl font-bold font-mono text-paper">"v0.1.2"</span>
                                <span class="px-2.5 py-0.5 text-[11px] font-mono font-semibold bg-sunk text-dim border border-rule" data-i18n="releases.tag.stable">
                                    "STABLE"
                                </span>
                            </div>
                            <span class="text-xs font-mono text-dim" data-i18n="releases.v012.date">"September 2026"</span>
                        </div>
                        <p class="text-mute text-[14.5px] leading-relaxed" data-i18n="releases.v012.summary">
                            "Security hardening update bringing stateless cryptographic sessions, constant-time CSRF token verification, and signed Flash notification cookies."
                        </p>
                        <div class="space-y-3 font-sans text-xs">
                            <div class="text-paper font-semibold font-mono uppercase tracking-wider text-[11px]" data-i18n="releases.highlights_lbl">
                                "Highlights & Architectural Additions:"
                            </div>
                            <ul class="space-y-2 text-mute pl-4 list-disc">
                                <li><strong class="text-paper" data-i18n="releases.v012.h1_t">"HMAC-SHA256 Stateless Sessions:"</strong><span data-i18n="releases.v012.h1_d">" Tamper-proof cookie encoding with constant-time equality checks."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v012.h2_t">"CSRF Guard Form Binding:"</strong><span data-i18n="releases.v012.h2_d">" Automatic hidden token generation and header injection preventing cross-site forgery."</span></li>
                                <li><strong class="text-paper" data-i18n="releases.v012.h3_t">"Standalone Tailwind JIT:"</strong><span data-i18n="releases.v012.h3_d">" Automated binary caching eliminating Node.js, npm, and vite completely."</span></li>
                            </ul>
                        </div>
                        <div class="pt-4 border-t border-rule flex flex-wrap items-center justify-between text-xs font-mono text-dim gap-2">
                            <span>"crates.io: yav 0.1.2 · yav-cli 0.1.2"</span>
                            <a href="https://github.com/isaacvay/yav.rs/releases" target="_blank" rel="noreferrer" class="text-oxide hover:underline" data-i18n="releases.view_github">
                                "View GitHub Release →"
                            </a>
                        </div>
                    </section>

                    // Release v0.1.0 & v0.1.1
                    <section class="plate p-6 sm:p-8 bg-ink-2 space-y-6 relative border-l-2 border-l-dim">
                        <div class="flex flex-wrap items-center justify-between gap-4">
                            <div class="flex items-center gap-3">
                                <span class="text-2xl font-bold font-mono text-paper">"v0.1.0 — Genesis"</span>
                                <span class="px-2.5 py-0.5 text-[11px] font-mono font-semibold bg-sunk text-dim border border-rule" data-i18n="releases.tag.initial">
                                    "INITIAL RELEASE"
                                </span>
                            </div>
                            <span class="text-xs font-mono text-dim" data-i18n="releases.v010.date">"July 2026"</span>
                        </div>
                        <p class="text-mute text-[14.5px] leading-relaxed" data-i18n="releases.v010.summary">
                            "Initial open-source release of the Yav engine: procedural RSX declarative macros, Radix tree file-system router, and multi-stage distroless Docker scaffolding."
                        </p>
                    </section>
                </div>
            </div>
        </AppLayout>
    };

    website_page(
        "Releases & Engineering Changelog — Yav.rs",
        "Semantic versioning timeline, release notes, bug fixes, and feature additions for the Yav framework ecosystem.",
        "/releases",
        page,
    )
}
