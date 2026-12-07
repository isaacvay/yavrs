//! Interactive Book & Step-by-Step Guide (/book) — Editorial Blueprint.

use yav::prelude::*;
use yav::icons::{render_icon, IconSize};
use axum::extract::Request;
use crate::layouts::*;
use crate::components::*;

pub async fn book(_req: Request) -> yav::server::HtmlPage {
    let page = rsx! {
        <AppLayout>
            // Clean Breadcrumb Bar (non-sticky so it never clips behind h-16 site header on scroll)
            <div class="border-b border-rule bg-ink-2/60">
                <div class="wrap py-3 flex flex-wrap items-center justify-between gap-4 text-xs font-mono">
                    <div class="flex items-center gap-2 text-dim">
                        <a href="/" class="hover:text-paper transition-colors flex items-center gap-1.5 text-mute">
                            {render_icon("book-open", IconSize::Sm, Some("w-3.5 h-3.5 text-oxide"), None)}
                            <span>"yav"</span>
                        </a>
                        <span class="text-faint">"/"</span>
                        <span class="text-paper font-semibold" data-i18n="book.bc.book">"book"</span>
                        <span class="text-faint">"/"</span>
                        <span class="text-oxide" data-i18n="book.bc.course">"step-by-step-guide"</span>
                    </div>
                    <div class="flex items-center gap-3">
                        <div class="flex items-center gap-2 px-2.5 py-1 rounded bg-sunk border border-rule text-dim text-[11px]">
                            <span class="dot dot-ok"></span>
                            <span class="text-paper font-semibold" data-i18n="book.bc.badge">"12 guided lessons · v0.2.5"</span>
                        </div>
                        <a href="/docs" class="hidden sm:inline-flex items-center gap-1.5 text-mute hover:text-paper transition-colors text-[11.5px]">
                            {render_icon("file-text", IconSize::Sm, Some("w-3.5 h-3.5 text-oxide"), None)}
                            <span data-i18n="nav.docs">"Docs"</span>
                        </a>
                    </div>
                </div>
            </div>

            // Critical self-contained layout CSS so /book never breaks even if an older /public/styles.css is cached
            <style>{r#"
                .book-workspace-grid {
                    display: block;
                }
                .book-aside {
                    display: none;
                }
                .book-split-grid {
                    display: grid;
                    grid-template-columns: minmax(0, 1fr);
                }
                .book-ide-body {
                    min-height: 200px;
                }
                .book-preview-frame {
                    min-height: 230px;
                }
                @media (min-width: 1024px) {
                    .book-workspace-grid {
                        display: grid;
                        grid-template-columns: 230px minmax(0, 1fr);
                        gap: 2rem;
                        align-items: start;
                    }
                    .book-aside {
                        display: block;
                        position: sticky;
                        top: 5rem;
                        max-height: calc(100vh - 5.5rem);
                        overflow-y: auto;
                        overscroll-behavior: contain;
                        z-index: 10;
                    }
                    .book-aside-nav {
                        height: auto;
                        overflow: visible;
                    }
                    .book-split-grid {
                        display: grid;
                        grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
                    }
                    .book-ide-body {
                        min-height: 290px;
                    }
                    .book-preview-frame {
                        min-height: 250px;
                    }
                }
            "#}</style>

            // Main Interactive Book Workspace aligned to `.wrap` & `.rails`
            <div class="wrap py-8 sm:py-10">
                // Mobile & Tablet Quick Lesson Selector Strip
                <div class="lg:hidden pb-6">
                    <div class="label pb-2 text-[10.5px] text-dim font-mono flex items-center justify-between">
                        <span data-i18n="book.mobile.jump">"Choose a lesson:"</span>
                        <span class="text-oxide" data-i18n="book.mobile.count">"12 lessons"</span>
                    </div>
                    <div class="flex items-center gap-2 overflow-x-auto pb-2 table-scroll text-xs font-mono">
                        <button type="button" onclick="window.selectBookLesson(1)" data-book-nav="1" class="book-pill px-3 py-1.5 plate bg-ink-2 border-oxide text-paper shrink-0 cursor-pointer" data-i18n="book.l1.nav">"01 · Install & Setup"</button>
                        <button type="button" onclick="window.selectBookLesson(2)" data-book-nav="2" class="book-pill px-3 py-1.5 plate bg-ink-2 text-mute shrink-0 cursor-pointer" data-i18n="book.l2.nav">"02 · Hello World Page"</button>
                        <button type="button" onclick="window.selectBookLesson(3)" data-book-nav="3" class="book-pill px-3 py-1.5 plate bg-ink-2 text-mute shrink-0 cursor-pointer" data-i18n="book.l3.nav">"03 · Variables & Text"</button>
                        <button type="button" onclick="window.selectBookLesson(4)" data-book-nav="4" class="book-pill px-3 py-1.5 plate bg-ink-2 text-mute shrink-0 cursor-pointer" data-i18n="book.l4.nav">"04 · Show / Hide (if)"</button>
                        <button type="button" onclick="window.selectBookLesson(5)" data-book-nav="5" class="book-pill px-3 py-1.5 plate bg-ink-2 text-mute shrink-0 cursor-pointer" data-i18n="book.l5.nav">"05 · Repeating Lists (for)"</button>
                        <button type="button" onclick="window.selectBookLesson(6)" data-book-nav="6" class="book-pill px-3 py-1.5 plate bg-ink-2 text-mute shrink-0 cursor-pointer" data-i18n="book.l6.nav">"06 · Components & .yav"</button>
                        <button type="button" onclick="window.selectBookLesson(7)" data-book-nav="7" class="book-pill px-3 py-1.5 plate bg-ink-2 text-mute shrink-0 cursor-pointer" data-i18n="book.l7.nav">"07 · Pages & URLs"</button>
                        <button type="button" onclick="window.selectBookLesson(8)" data-book-nav="8" class="book-pill px-3 py-1.5 plate bg-ink-2 text-mute shrink-0 cursor-pointer" data-i18n="book.l8.nav">"08 · Handling Forms"</button>
                        <button type="button" onclick="window.selectBookLesson(9)" data-book-nav="9" class="book-pill px-3 py-1.5 plate bg-ink-2 text-mute shrink-0 cursor-pointer" data-i18n="book.l9.nav">"09 · Saving Data (ORM)"</button>
                        <button type="button" onclick="window.selectBookLesson(10)" data-book-nav="10" class="book-pill px-3 py-1.5 plate bg-ink-2 text-mute shrink-0 cursor-pointer" data-i18n="book.l10.nav">"10 · Clicks Without JS"</button>
                        <button type="button" onclick="window.selectBookLesson(11)" data-book-nav="11" class="book-pill px-3 py-1.5 plate bg-ink-2 text-mute shrink-0 cursor-pointer" data-i18n="book.l11.nav">"11 · Ready-Made UI"</button>
                        <button type="button" onclick="window.selectBookLesson(12)" data-book-nav="12" class="book-pill px-3 py-1.5 plate bg-ink-2 text-mute shrink-0 cursor-pointer" data-i18n="book.l12.nav">"12 · Themes & Export"</button>
                    </div>
                </div>

                <div class="book-workspace-grid items-start">
                    <BookSidebar />
                    <div id="book-main-col" class="min-w-0 space-y-6">
                        // Welcoming Orientation Card (clean, plain-language guide)
                        <div class="plate bg-ink-2 p-4 sm:p-5 space-y-2.5">
                            <span class="tick tl"></span><span class="tick tr"></span><span class="tick bl"></span><span class="tick br"></span>
                            <div class="label label-oxide font-mono" data-i18n="book.hero.kicker">
                                "INTERACTIVE YAV.RS BOOK · START FROM ZERO"
                            </div>
                            <h1 class="text-[20px] sm:text-[24px] font-bold text-paper tracking-[-0.03em] leading-snug" data-i18n="book.hero.title">
                                "Learn Yav.rs without getting lost."
                            </h1>
                            <p class="text-[14px] sm:text-[15px] text-mute leading-relaxed" data-i18n="book.hero.desc">
                                "Each chapter breaks one idea into 3 short steps, shows the real code with line-by-line colors, and lets you test changes safely on the right."
                            </p>
                            <div class="flex flex-wrap items-center gap-2 pt-1 font-mono text-[11px] text-paper-2">
                                <span class="px-2.5 py-1 bg-sunk border border-rule" data-i18n="book.hero.step1">"1. Read the 3 short steps"</span>
                                <span class="px-2.5 py-1 bg-sunk border border-rule" data-i18n="book.hero.step2">"2. Try presets or edit code"</span>
                                <span class="px-2.5 py-1 bg-sunk border border-rule" data-i18n="book.hero.step3">"3. Pass the quick check"</span>
                            </div>
                        </div>

                        <BookLessons />
                    </div>
                </div>
            </div>

            {Node::raw(r##"<script>
(function () {
    var DONE_KEY = 'yav_book_done_v1';
    var totalLessons = 12;

    function t(k, fb) {
        return window.yavT ? window.yavT(k, fb) : fb;
    }

    function escapeHtml(s) {
        return String(s)
            .replace(/&/g, '&amp;')
            .replace(/</g, '&lt;')
            .replace(/>/g, '&gt;')
            .replace(/"/g, '&quot;')
            .replace(/'/g, '&#39;');
    }

    // Syntax highlighter matching Editorial Blueprint `.token-*` styles
    function highlightLineJs(line, mode) {
        var trimmed = line.replace(/^\s+/, '');
        if (mode === 'cli') {
            if (trimmed.startsWith('#')) return '<span class="token-comment">' + escapeHtml(line) + '</span>';
            if (!trimmed.length) return '';
            var out = '<span class="text-oxide">$ </span>';
            line.split(' ').forEach(function (part, pi) {
                if (pi > 0) out += ' ';
                if (part.startsWith('--')) out += '<span class="token-attr">' + escapeHtml(part) + '</span>';
                else if (/^(cargo|install|yav|new|dev|cd|&&)$/.test(part)) out += '<span class="token-keyword">' + escapeHtml(part) + '</span>';
                else out += escapeHtml(part);
            });
            return out;
        }
        if (trimmed.startsWith('//')) return '<span class="token-comment">' + escapeHtml(line) + '</span>';
        if (trimmed === '---') return '<span class="token-macro">---</span>';
        if (trimmed.startsWith('#[')) return '<span class="token-macro">' + escapeHtml(line) + '</span>';

        var i = 0, n = line.length, res = '';
        var kwRx = /^(use|pub|async|fn|let|mut|if|else|for|in|struct)$/;
        var boolRx = /^(true|false)$/;
        var typeRx = /^(HtmlPage|String|i64|i32|Session|CsrfToken|ValidatedForm|InviteInput|ActionResponse|Task|User|Model|Routes)$/;

        while (i < n) {
            var ch = line[i];
            if (ch === '/' && line[i + 1] === '/') {
                res += '<span class="token-comment">' + escapeHtml(line.slice(i)) + '</span>';
                break;
            }
            if (ch === '"') {
                var s0 = i++;
                while (i < n) {
                    if (line[i] === '\\' && i + 1 < n) { i += 2; continue; }
                    if (line[i] === '"') { i++; break; }
                    i++;
                }
                res += '<span class="token-string">' + escapeHtml(line.slice(s0, i)) + '</span>';
                continue;
            }
            if (ch === '<' && i + 1 < n && /[a-zA-Z\/>]/.test(line[i + 1])) {
                if (line[i + 1] === '>') { res += '<span class="token-tag">&lt;&gt;</span>'; i += 2; continue; }
                var t0 = i++;
                if (line[i] === '/') {
                    i++;
                    if (line[i] === '>') { res += '<span class="token-tag">&lt;/&gt;</span>'; i++; continue; }
                }
                while (i < n && /[a-zA-Z0-9_-]/.test(line[i])) i++;
                var tag = line.slice(t0, i);
                var bare = tag.replace(/^[<\/]+/, '');
                var isComp = /^[A-Z]/.test(bare);
                res += '<span class="' + (isComp ? 'token-type' : 'token-tag') + '">' + escapeHtml(tag) + '</span>';
                continue;
            }
            if (ch === '/' && line[i + 1] === '>') { res += '<span class="token-tag">/&gt;</span>'; i += 2; continue; }
            if (ch === '>') { res += '<span class="token-tag">&gt;</span>'; i++; continue; }
            if (/[a-zA-Z_]/.test(ch)) {
                var id0 = i;
                while (i < n && /[a-zA-Z0-9_:]/.test(line[i])) i++;
                if (line[i] === '!') {
                    i++;
                    res += '<span class="token-macro">' + escapeHtml(line.slice(id0, i)) + '</span>';
                    continue;
                }
                var ident = line.slice(id0, i);
                if (line[i] === '=') res += '<span class="token-attr">' + escapeHtml(ident) + '</span>';
                else if (kwRx.test(ident)) res += '<span class="token-keyword">' + escapeHtml(ident) + '</span>';
                else if (boolRx.test(ident)) res += '<span class="token-bool">' + escapeHtml(ident) + '</span>';
                else if (typeRx.test(ident)) res += '<span class="token-type">' + escapeHtml(ident) + '</span>';
                else res += escapeHtml(ident);
                continue;
            }
            if (/[0-9]/.test(ch)) {
                var d0 = i;
                while (i < n && /[0-9.]/.test(line[i])) i++;
                res += '<span class="token-num">' + escapeHtml(line.slice(d0, i)) + '</span>';
                continue;
            }
            res += escapeHtml(ch);
            i++;
        }
        return res;
    }

    function updateSyntaxPane(idx, code, mode) {
        var gutterEl = document.getElementById('book-gutter-' + idx);
        var linesEl = document.getElementById('book-lines-' + idx);
        if (!gutterEl || !linesEl) return;
        var lines = String(code || '').split(/\r?\n/);
        var gText = [];
        var lHtml = [];
        for (var i = 0; i < lines.length; i++) {
            gText.push((i + 1 < 10 ? '0' : '') + (i + 1));
            lHtml.push(highlightLineJs(lines[i], mode));
        }
        gutterEl.textContent = gText.join('\n');
        linesEl.innerHTML = lHtml.join('\n');
    }

    function getDoneSet() {
        try {
            var raw = localStorage.getItem(DONE_KEY);
            var arr = raw ? JSON.parse(raw) : [];
            return Array.isArray(arr) ? arr : [];
        } catch (e) {
            return [];
        }
    }

    function saveDoneSet(arr) {
        try { localStorage.setItem(DONE_KEY, JSON.stringify(arr)); } catch (e) {}
        renderProgress();
    }

    function renderProgress() {
        var done = getDoneSet();
        var pct = Math.round((done.length / totalLessons) * 100);
        var txt = document.getElementById('book-progress-text');
        var bar = document.getElementById('book-progress-bar');
        if (txt) txt.textContent = done.length + ' / ' + totalLessons;
        if (bar) bar.style.width = pct + '%';

        document.querySelectorAll('[data-book-nav]').forEach(function (el) {
            var id = parseInt(el.getAttribute('data-book-nav'), 10);
            var dot = el.querySelector('.book-done-dot');
            if (dot) {
                if (done.indexOf(id) !== -1) dot.classList.remove('hidden');
                else dot.classList.add('hidden');
            }
        });
    }

    window.resetBookProgress = function () {
        saveDoneSet([]);
    };

    window.selectBookLesson = function (idx) {
        idx = Math.max(1, Math.min(totalLessons, parseInt(idx, 10) || 1));
        document.querySelectorAll('.book-lesson').forEach(function (sec) {
            var sIdx = parseInt(sec.getAttribute('data-lesson-idx'), 10);
            if (sIdx === idx) {
                sec.classList.remove('hidden');
                if (location.hash !== '#' + sec.getAttribute('data-lesson-slug')) {
                    try { history.replaceState(null, '', '#' + sec.getAttribute('data-lesson-slug')); } catch (e) {}
                }
            } else {
                sec.classList.add('hidden');
            }
        });

        document.querySelectorAll('[data-book-nav]').forEach(function (btn) {
            var bIdx = parseInt(btn.getAttribute('data-book-nav'), 10);
            if (btn.classList.contains('book-pill')) {
                if (bIdx === idx) {
                    btn.classList.add('border-oxide', 'text-paper');
                    btn.classList.remove('text-mute');
                } else {
                    btn.classList.remove('border-oxide', 'text-paper');
                    btn.classList.add('text-mute');
                }
            } else {
                if (bIdx === idx) btn.classList.add('is-active');
                else btn.classList.remove('is-active');
            }
        });

        window.runBookLesson(idx);
        var mainCol = document.getElementById('book-main-col');
        if (mainCol && window.scrollY > 140) {
            window.scrollTo({ top: Math.max(0, mainCol.offsetTop - 96), behavior: 'smooth' });
        }
    };

    window.filterBookNav = function (query) {
        var q = String(query || '').toLowerCase().trim();
        document.querySelectorAll('.book-nav-group').forEach(function (group) {
            var items = group.querySelectorAll('.book-nav-item');
            var count = 0;
            items.forEach(function (item) {
                var match = !q || item.textContent.toLowerCase().indexOf(q) !== -1;
                item.style.display = match ? 'flex' : 'none';
                if (match) count++;
            });
            group.style.display = count > 0 ? 'block' : 'none';
        });
    };

    window.switchBookCodeMode = function (idx, mode) {
        var synPane = document.getElementById('book-syn-pane-' + idx);
        var editPane = document.getElementById('book-edit-pane-' + idx);
        var synTab = document.getElementById('book-tab-syn-' + idx);
        var editTab = document.getElementById('book-tab-edit-' + idx);
        var ed = document.getElementById('book-code-' + idx);
        var sec = document.getElementById('lesson-' + idx);
        if (!synPane || !editPane) return;

        if (mode === 'edit') {
            synPane.classList.add('hidden');
            editPane.classList.remove('hidden');
            editPane.classList.add('flex');
            if (editTab) editTab.classList.add('active');
            if (synTab) synTab.classList.remove('active');
            if (ed) ed.focus();
        } else {
            if (ed && sec) {
                updateSyntaxPane(idx, ed.value || '', sec.getAttribute('data-lesson-mode') || 'rsx');
            }
            editPane.classList.add('hidden');
            editPane.classList.remove('flex');
            synPane.classList.remove('hidden');
            if (synTab) synTab.classList.add('active');
            if (editTab) editTab.classList.remove('active');
        }
    };

    window.switchBookResultTab = function (idx, tab) {
        var resView = document.getElementById('book-res-view-' + idx);
        var htmlView = document.getElementById('book-html-view-' + idx);
        var resTab = document.getElementById('book-res-tab-' + idx);
        var htmlTab = document.getElementById('book-html-tab-' + idx);
        if (!resView || !htmlView) return;

        if (tab === 'html') {
            resView.classList.add('hidden');
            htmlView.classList.remove('hidden');
            if (htmlTab) htmlTab.className = 'h-full px-1 border-b-2 border-oxide text-paper font-medium cursor-pointer';
            if (resTab) resTab.className = 'h-full px-1 border-b-2 border-transparent text-dim hover:text-paper cursor-pointer';
        } else {
            htmlView.classList.add('hidden');
            resView.classList.remove('hidden');
            if (resTab) resTab.className = 'h-full px-1 border-b-2 border-oxide text-paper font-medium cursor-pointer';
            if (htmlTab) htmlTab.className = 'h-full px-1 border-b-2 border-transparent text-dim hover:text-paper cursor-pointer';
        }
    };

    window.applyBookPreset = function (idx, btn) {
        var ed = document.getElementById('book-code-' + idx);
        if (!ed || !btn) return;
        var preset = btn.getAttribute('data-preset-code');
        if (preset !== null) {
            ed.value = preset;
            var key = btn.getAttribute('data-i18n') || '';
            window.runBookLesson(idx, true, key);
        }
    };

    window.resetBookCode = function (idx) {
        var ed = document.getElementById('book-code-' + idx);
        if (!ed) return;
        ed.value = ed.getAttribute('data-default') || '';
        window.runBookLesson(idx, true);
    };

    window.copyBookCode = function (idx, btn) {
        var ed = document.getElementById('book-code-' + idx);
        if (ed && window.copyText) {
            window.copyText(btn, ed.value);
        }
    };

    window.handleBookEditorKey = function (e, idx) {
        if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
            e.preventDefault();
            window.runBookLesson(idx, true);
        }
    };

    window.markBookDirty = function (idx) {
        var rt = document.getElementById('book-rt-' + idx);
        if (rt) {
            rt.textContent = 'Edited · Press Run »';
            rt.className = 'text-[10.5px] font-mono text-oxide';
        }
    };

    function parseEnv(code) {
        var env = {};
        code.split(/\r?\n/).forEach(function (line) {
            var mStr = line.match(/let\s+(?:mut\s+)?([a-zA-Z0-9_]+)\s*=\s*"((?:[^"\\]|\\.)*)"\s*;/);
            if (mStr) { env[mStr[1]] = mStr[2].replace(/\\"/g, '"'); return; }
            var mBool = line.match(/let\s+(?:mut\s+)?([a-zA-Z0-9_]+)\s*=\s*(true|false)\s*;/);
            if (mBool) { env[mBool[1]] = (mBool[2] === 'true'); return; }
            var mNum = line.match(/let\s+(?:mut\s+)?([a-zA-Z0-9_]+)\s*=\s*(\d+(?:\.\d+)?)\s*;/);
            if (mNum) { env[mNum[1]] = Number(mNum[2]); return; }
            var mArr = line.match(/let\s+(?:mut\s+)?([a-zA-Z0-9_]+)\s*=\s*\[([^\]]*)\]\s*;/);
            if (mArr) {
                var items = [];
                var rx = /"((?:[^"\\]|\\.)*)"/g, mm;
                while ((mm = rx.exec(mArr[2])) !== null) items.push(mm[1]);
                env[mArr[1]] = items;
            }
        });
        return env;
    }

    function evalExpr(expr, env) {
        var e = expr.trim();
        if (e.startsWith('*')) e = e.slice(1).trim();
        if (e.startsWith('"') && e.endsWith('"')) return e.slice(1, -1);
        if (env.hasOwnProperty(e)) return env[e];
        var fmt = e.match(/^format!\("([^"]*)"\)/);
        if (fmt) {
            return fmt[1].replace(/\{([a-zA-Z0-9_]+)\}/g, function (_, k) {
                return env.hasOwnProperty(k) ? String(env[k]) : '{' + k + '}';
            });
        }
        return e;
    }

    function extractStyles(code) {
        var css = [];
        code.replace(/<style[^>]*>([\s\S]*?)<\/style>/gi, function (_, inner) {
            css.push(inner);
            return '';
        });
        return css.join('\n');
    }

    // Extract balanced `{ ... }` body following `rsx!` anywhere in a Rust function
    function extractRsxBlock(code) {
        var noStyles = code.replace(/<style[^>]*>[\s\S]*?<\/style>/gi, '');
        var m = noStyles.match(/rsx!\s*\{/);
        if (m) {
            var start = m.index + m[0].length;
            var depth = 1, i = start, inStr = false;
            while (i < noStyles.length && depth > 0) {
                var c = noStyles[i];
                if (inStr) {
                    if (c === '\\') { i += 2; continue; }
                    if (c === '"') inStr = false;
                } else {
                    if (c === '"') inStr = true;
                    else if (c === '{') depth++;
                    else if (c === '}') {
                        depth--;
                        if (depth === 0) return noStyles.slice(start, i);
                    }
                }
                i++;
            }
            return noStyles.slice(start);
        }
        if (noStyles.indexOf('---') !== -1) {
            return noStyles.replace(/^---[\s\S]*?---/, '');
        }
        return noStyles;
    }

    function expandRsxToHtml(code, env) {
        var customCss = extractStyles(code);
        var titleM = code.match(/HtmlPage::new\(\s*"([^"]+)"/);
        var body = extractRsxBlock(code);
        body = body.replace(/(^|\n)\s*\/\/[^\n]*/g, '');

        body = body.replace(/for\s+([a-zA-Z0-9_]+)\s+in\s+([a-zA-Z0-9_]+)(?:\.iter\(\))?\s*\{([\s\S]*?)\}/g, function (_, itemVar, arrVar, tpl) {
            var arr = Array.isArray(env[arrVar]) ? env[arrVar] : [];
            return arr.map(function (val) {
                var localEnv = Object.assign({}, env);
                localEnv[itemVar] = val;
                return tpl.replace(/\{\s*\*?([a-zA-Z0-9_]+)\s*\}/g, function (__, k) {
                    return localEnv.hasOwnProperty(k) ? escapeHtml(localEnv[k]) : '';
                });
            }).join('\n');
        });

        body = body.replace(/if\s+([a-zA-Z0-9_!]+)\s*\{([\s\S]*?)\}\s*(?:else\s*\{([\s\S]*?)\})?/g, function (_, cond, tBranch, fBranch) {
            var neg = cond.startsWith('!');
            var name = neg ? cond.slice(1) : cond;
            var truthy = Boolean(env[name]);
            if (neg) truthy = !truthy;
            return truthy ? (tBranch || '') : (fBranch || '');
        });

        body = body.replace(/<Badge\s+([^>]*?)\/>/g, function (_, attrs) {
            var labelMatch = attrs.match(/label=(?:"([^"]*)"|\{([^}]*)\})/);
            var varMatch = attrs.match(/variant="([^"]*)"/);
            var lbl = labelMatch ? (labelMatch[1] !== undefined ? labelMatch[1] : evalExpr(labelMatch[2], env)) : 'Badge';
            var vr = varMatch ? varMatch[1] : 'ok';
            var cls = (vr === 'ok' || vr === 'oxide' || vr === 'dim') ? vr : 'ok';
            return '<span class="badge ' + cls + '">' + escapeHtml(lbl) + '</span>';
        });

        body = body.replace(/<Button([^>]*)>([\s\S]*?)<\/Button>/g, function (_, attrs, inner) {
            var varMatch = attrs.match(/variant="([^"]*)"/);
            var vr = varMatch && varMatch[1] === 'solid' ? 'solid' : 'oxide';
            var lbl = inner.trim().replace(/^"|"$/g, '').replace(/\\"/g, '"');
            return '<button type="button" class="btn-demo ' + vr + '">' + escapeHtml(lbl) + '</button>';
        });

        body = body.replace(/<StatCard\s+([^>]*?)\/>/g, function (_, attrs) {
            var tM = attrs.match(/title="([^"]*)"/);
            var vM = attrs.match(/value="([^"]*)"/);
            var trM = attrs.match(/trend="([^"]*)"/);
            return '<div class="stat-card">' +
                '<div class="stat-lbl">' + escapeHtml(tM ? tM[1] : 'Metric') + '</div>' +
                '<div class="stat-row">' +
                '<span class="stat-val">' + escapeHtml(vM ? vM[1] : '0') + '</span>' +
                '<span class="stat-trend">' + escapeHtml(trM ? trM[1] : '') + '</span>' +
                '</div></div>';
        });

        body = body.replace(/<QuotaBar\s+([^>]*?)\/>/g, function (_, attrs) {
            var lM = attrs.match(/label="([^"]*)"/);
            var pM = attrs.match(/pct=\{(\d+)\}/);
            var pct = pM ? Math.min(100, parseInt(pM[1], 10)) : 50;
            return '<div class="quota-box">' +
                '<div class="quota-head"><span>' + escapeHtml(lM ? lM[1] : 'Quota') + '</span><strong>' + pct + '%</strong></div>' +
                '<div class="quota-track"><div class="quota-fill" style="width:' + pct + '%"></div></div>' +
                '</div>';
        });

        body = body.replace(/<slot>([\s\S]*?)<\/slot>/g, function (_, inner) {
            return '<p>' + escapeHtml(inner.trim().replace(/^"|"$/g, '').replace(/\\"/g, '"')) + '</p>';
        });

        body = body.replace(/<>/g, '').replace(/<\/>/g, '');

        // Neutralize raw <script tags inside user markup
        body = body.replace(/<\s*\/?\s*script/gi, '&lt;script');

        // Process tags vs text segments cleanly (supports mixed `"Hello, " {name}`!)
        var parts = body.split(/(<[^>]+>)/g);
        for (var p = 0; p < parts.length; p++) {
            var seg = parts[p];
            if (!seg) continue;
            if (seg[0] === '<') {
                parts[p] = seg
                    .replace(/class:([a-zA-Z0-9_-]+)=\{\s*([a-zA-Z0-9_]+)\s*\}/g, function (_, cls, v) {
                        return env[v] ? 'class="' + cls + '"' : '';
                    })
                    .replace(/([a-zA-Z0-9_:-]+)=\{\s*([^}]+)\s*\}/g, function (_, attr, expr) {
                        var val = String(evalExpr(expr, env));
                        if ((attr === 'href' || attr === 'src') && /^\s*(javascript|vbscript):/i.test(val)) val = '#';
                        return attr + '="' + escapeHtml(val) + '"';
                    });
            } else {
                var txt = seg.replace(/\{([^}]+)\}/g, function (_, expr) {
                    return escapeHtml(evalExpr(expr, env));
                });
                txt = txt.replace(/"((?:[^"\\]|\\.)*)"/g, function (_, inner) {
                    return escapeHtml(inner.replace(/\\"/g, '"'));
                });
                parts[p] = txt;
            }
        }
        body = parts.join('');

        var rawLines = body.split(/\r?\n/).filter(function (l) { return l.trim().length > 0; });
        var minIndent = Infinity;
        for (var i = 0; i < rawLines.length; i++) {
            var m = rawLines[i].match(/^\s*/);
            if (m && m[0].length < minIndent) minIndent = m[0].length;
        }
        if (!isFinite(minIndent)) minIndent = 0;
        var cleanHtml = rawLines.map(function (l) {
            return l.slice(minIndent).trimEnd();
        }).join('\n').trim();
        var fallbackTitle = 'Yav App';
        var h1M = cleanHtml.match(/<h1[^>]*>([\s\S]*?)<\/h1>/i);
        if (titleM) fallbackTitle = titleM[1];
        else if (h1M) fallbackTitle = h1M[1].replace(/<[^>]+>/g, '').trim() || 'Yav App';

        return {
            html: cleanHtml,
            css: customCss,
            title: fallbackTitle
        };
    }

    function buildBrowserDoc(bodyInner, extraCss, bodyThemeCss, runtimeScript) {
        var baseCss = [
            '*{box-sizing:border-box;}',
            'body{margin:0;padding:18px 20px;font-family:system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;font-size:14.5px;line-height:1.55;background:#ffffff;color:#0f172a;' + (bodyThemeCss || '') + '}',
            'h1{font-size:1.55rem;font-weight:700;margin:0 0 0.55rem;letter-spacing:-0.02em;line-height:1.2;}',
            'h2{font-size:1.25rem;font-weight:700;margin:0 0 0.5rem;}',
            'h3{font-size:1.05rem;font-weight:600;margin:0 0 0.4rem;}',
            'p{margin:0 0 0.65rem;color:inherit;opacity:0.88;}',
            'a{color:#e0592f;text-decoration:underline;font-weight:500;}',
            'ul,ol{margin:0.4rem 0 0.6rem;padding-left:1.35rem;}',
            'li{margin:0.2rem 0;}',
            'button{font-family:inherit;font-size:13px;padding:7px 14px;border-radius:6px;border:1px solid #cbd5e1;background:#f8fafc;color:#0f172a;cursor:pointer;font-weight:600;}',
            'button:hover{filter:brightness(0.96);}',
            'input{font-family:inherit;font-size:13px;padding:7px 10px;border:1px solid #cbd5e1;border-radius:6px;width:100%;max-width:260px;outline:none;background:#fff;color:#0f172a;}',
            'input:focus{border-color:#e0592f;}',
            '.card{background:#f8fafc;border:1px solid #e2e8f0;border-radius:8px;padding:16px;display:flex;flex-direction:column;gap:8px;margin-bottom:10px;}',
            '.badge{display:inline-flex;width:fit-content;align-items:center;padding:2px 9px;border-radius:999px;font-size:11px;font-family:ui-monospace,monospace;font-weight:600;}',
            '.badge.ok{background:#dcfce7;color:#15803d;border:1px solid #bbf7d0;}',
            '.badge.oxide{background:#ffedd5;color:#c2410c;border:1px solid #fed7aa;}',
            '.badge.dim{background:#e2e8f0;color:#475569;border:1px solid #cbd5e1;}',
            '.btn-demo{display:inline-block;width:fit-content;padding:8px 15px;border-radius:6px;border:0;font-size:13px;font-weight:600;cursor:pointer;}',
            '.btn-demo.oxide{background:#e0592f;color:#ffffff;}',
            '.btn-demo.solid{background:#0f172a;color:#ffffff;}',
            '.stat-card{background:#f8fafc;border:1px solid #e2e8f0;border-radius:8px;padding:13px 15px;margin-bottom:8px;}',
            '.stat-lbl{font-size:11px;text-transform:uppercase;color:#64748b;font-family:ui-monospace,monospace;font-weight:600;}',
            '.stat-row{display:flex;align-items:baseline;justify-content:space-between;margin-top:4px;}',
            '.stat-val{font-size:1.35rem;font-weight:700;color:#0f172a;}',
            '.stat-trend{font-size:12px;font-family:ui-monospace,monospace;color:#16a34a;font-weight:600;}',
            '.quota-box{background:#f8fafc;border:1px solid #e2e8f0;border-radius:8px;padding:12px 14px;margin-bottom:8px;}',
            '.quota-head{display:flex;justify-content:space-between;font-size:12px;margin-bottom:6px;color:#334155;}',
            '.quota-head strong{color:#e0592f;}',
            '.quota-track{height:8px;background:#e2e8f0;border-radius:999px;overflow:hidden;}',
            '.quota-fill{height:100%;background:#e0592f;border-radius:999px;}',
            '.api-row{padding:6px 10px;background:#ffffff;border:1px solid #e2e8f0;border-radius:6px;font-family:ui-monospace,monospace;font-size:12px;margin-top:6px;color:#334155;}',
            '.msg-ok{padding:8px 10px;border-radius:6px;background:#dcfce7;color:#15803d;font-size:12.5px;border:1px solid #bbf7d0;margin-top:8px;}',
            '.msg-err{padding:8px 10px;border-radius:6px;background:#fee2e2;color:#b91c1c;font-size:12.5px;border:1px solid #fecaca;margin-top:8px;}',
            '.sql-pre{background:#0f172a;color:#e2e8f0;padding:12px;border-radius:8px;font-family:ui-monospace,monospace;font-size:12px;overflow-x:auto;white-space:pre-wrap;margin:8px 0 0;}',
            '.tbl{width:100%;border-collapse:collapse;font-size:12px;margin-top:6px;}',
            '.tbl th{text-align:left;padding:6px 8px;background:#f1f5f9;border-bottom:1px solid #cbd5e1;color:#475569;font-size:11px;}',
            '.tbl td{padding:6px 8px;border-bottom:1px solid #e2e8f0;font-family:ui-monospace,monospace;}'
        ].join('');

        return '<!doctype html><html><head><meta charset="utf-8"><style>' + baseCss + '\n' + (extraCss || '') + '</style></head><body>' +
            bodyInner +
            (runtimeScript ? '<' + 'script>' + runtimeScript + '<' + '/script>' : '') +
            '</body></html>';
    }

    window.runBookLesson = function (idx, fromUser, presetKey) {
        var sec = document.getElementById('lesson-' + idx);
        var ed = document.getElementById('book-code-' + idx);
        var iframe = document.getElementById('book-iframe-' + idx);
        var htmlView = document.getElementById('book-html-view-' + idx);
        var rt = document.getElementById('book-rt-' + idx);
        var brTitle = document.getElementById('book-br-title-' + idx);
        var brUrl = document.getElementById('book-br-url-' + idx);
        var reloadBtn = document.getElementById('book-br-reload-' + idx);
        if (!sec || !ed || !iframe || !htmlView) return;

        var t0 = performance.now();
        var code = ed.value || '';
        var mode = sec.getAttribute('data-lesson-mode') || 'rsx';
        updateSyntaxPane(idx, code, mode);

        var env = parseEnv(code);
        var brTabTitle = 'Yav App';
        var brUrlText = 'http://127.0.0.1:3000/';
        var docHtml = '';
        var inspectHtml = '';

        if (mode === 'cli') {
            var appM = code.match(/yav\s+new\s+([a-zA-Z0-9_-]+)/);
            var appName = appM ? appM[1] : 'my-app';
            var tplM = code.match(/--template\s+([a-z0-9-]+)/i);
            var tplName = tplM ? tplM[1] : 'minimal';
            var portM = code.match(/--port\s+(\d+)/);
            var portNum = portM ? portM[1] : '3000';
            brTabTitle = appName + ' · Yav Dev';
            brUrlText = 'http://127.0.0.1:' + portNum + '/';

            var bodyCli =
                '<div class="card">' +
                '<span class="badge ok">● SERVER ONLINE · ' + escapeHtml(appName) + '</span>' +
                '<h1>Welcome to ' + escapeHtml(appName) + '</h1>' +
                '<p>Scaffolded with template <strong>' + escapeHtml(tplName) + '</strong> and running on port ' + escapeHtml(portNum) + '.</p>' +
                '<div style="display:flex;gap:8px;flex-wrap:wrap">' +
                '<button type="button" class="btn-demo oxide">Explore Routes</button>' +
                '<span class="badge dim">0 B Client JS</span>' +
                '</div></div>';
            docHtml = buildBrowserDoc(bodyCli);
            inspectHtml = '# Browser Preview at http://127.0.0.1:' + portNum + '/\n# Project: ' + appName + ' (template: ' + tplName + ')\n# Files: Cargo.toml, package.yavml, src/routes/index.rs';
        } else if (mode === 'forms') {
            var routeM = code.match(/#\[server\("([^"]+)"\)\]/);
            var actionUrl = routeM ? routeM[1] : '/api/invite';
            var redirM = code.match(/redirect_with_errors\(\s*"([^"]+)"/);
            var redirUrl = redirM ? redirM[1] : '/invite';
            brTabTitle = 'Team Invite';
            brUrlText = 'http://127.0.0.1:3000' + redirUrl;

            var autoTestInvalid = (presetKey === 'book.l8.p2') ? 'invalid-email' : (presetKey === 'book.l8.p1' ? 'alex@yav.rs' : '');
            var formHtml =
                '<div class="card">' +
                '<div style="display:flex;justify-content:space-between;align-items:center">' +
                '<h3>Team Invite Form</h3><span class="badge ok">CSRF Protected</span></div>' +
                '<form id="f" onsubmit="return checkForm(event)" style="display:flex;flex-direction:column;gap:8px;margin-top:4px">' +
                '<label style="font-size:12px;font-weight:600;color:#475569">Work Email (' + escapeHtml(actionUrl) + ')</label>' +
                '<input id="em" type="text" placeholder="alex@company.com" value="' + escapeHtml(autoTestInvalid) + '" />' +
                '<button type="submit" class="btn-demo oxide">Send Invite</button>' +
                '</form><div id="msg"></div></div>';

            var formJs =
                'function checkForm(e){if(e)e.preventDefault();var i=document.getElementById("em"),m=document.getElementById("msg"),v=(i.value||"").trim();' +
                'if(!v||v.indexOf("@")===-1){i.setAttribute("aria-invalid","true");i.style.borderColor="#dc2626";m.className="msg-err";m.textContent="Invalid email (aria-invalid=\\"true\\") — input kept via redirect_with_errors!"}' +
                'else{i.removeAttribute("aria-invalid");i.style.borderColor="#16a34a";m.className="msg-ok";m.textContent="✓ ValidatedForm OK — Invite sent to "+v}return false;}' +
                (autoTestInvalid ? 'checkForm();' : '');

            docHtml = buildBrowserDoc(formHtml, '', '', formJs);
            inspectHtml = '<form method="post" action="' + escapeHtml(actionUrl) + '">\n  <input type="hidden" name="_csrf" value="token..." />\n  <input type="email" name="email" />\n  <button type="submit">Send Invite</button>\n</form>';
        } else if (mode === 'orm') {
            var tblM = code.match(/#\[table\("([^"]+)"\)\]/);
            var tbl = tblM ? tblM[1] : 'tasks';
            brTabTitle = 'SQLite Table: ' + tbl;
            brUrlText = 'http://127.0.0.1:3000/_db/' + tbl;

            var cols = [], rowsHtml = [], idxs = [];
            code.split(/\r?\n/).forEach(function (ln, i, allLines) {
                var fm = ln.match(/pub\s+([a-zA-Z0-9_]+)\s*:\s*([a-zA-Z0-9_<>]+)/);
                if (fm) {
                    var cname = fm[1], cty = fm[2];
                    var sqlTy = cty === 'i64' || cty === 'i32' ? 'INTEGER' : 'TEXT';
                    var prev = i > 0 ? allLines[i - 1] : '';
                    var tag = prev.indexOf('#[primary_key]') !== -1 ? 'PK' : (prev.indexOf('#[unique]') !== -1 ? 'UNIQUE' : (prev.indexOf('#[belongs_to') !== -1 ? 'FK' : 'NOT NULL'));
                    var extra = tag === 'PK' ? ' PRIMARY KEY AUTOINCREMENT' : ' NOT NULL';
                    cols.push('  ' + cname + ' ' + sqlTy + extra);
                    rowsHtml.push('<tr><td>' + escapeHtml(cname) + '</td><td>' + sqlTy + '</td><td>' + tag + '</td></tr>');
                    if (tag === 'UNIQUE') idxs.push('CREATE UNIQUE INDEX idx_' + tbl + '_' + cname + ' ON ' + tbl + '(' + cname + ');');
                    if (tag === 'FK') idxs.push('CREATE INDEX idx_' + tbl + '_' + cname + ' ON ' + tbl + '(' + cname + ');');
                }
            });
            var sqlOut = 'CREATE TABLE IF NOT EXISTS ' + tbl + ' (\n' + cols.join(',\n') + '\n);\n' + idxs.join('\n');
            var ormHtml =
                '<div class="card">' +
                '<div style="display:flex;justify-content:space-between;align-items:center"><h3>Table: ' + escapeHtml(tbl) + '</h3><span class="badge ok">SQLite Ready</span></div>' +
                '<table class="tbl"><thead><tr><th>Column</th><th>Type</th><th>Constraint</th></tr></thead><tbody>' + rowsHtml.join('') + '</tbody></table>' +
                '<pre class="sql-pre">' + escapeHtml(sqlOut.trim()) + '</pre></div>';
            docHtml = buildBrowserDoc(ormHtml);
            inspectHtml = sqlOut.trim();
        } else if (mode === 'micro') {
            var parsedMicro = expandRsxToHtml(code, env);
            brTabTitle = 'Zero-JS Demo';
            brUrlText = 'http://127.0.0.1:3000/micro-actions';

            var extraRows =
                '<div style="margin-top:10px">' +
                '<div class="api-row">GET /api/users</div>' +
                '<div class="api-row">POST /_actions/invite</div>' +
                '<div class="api-row">GET /_yav/vitals</div>' +
                '</div>';
            var microJs =
                'document.querySelectorAll("[yav\\\\:toggle]").forEach(function(btn){' +
                'btn.addEventListener("click",function(){var sel=btn.getAttribute("yav:toggle");var t=document.querySelector(sel);if(t){t.hidden=!t.hidden;t.style.marginTop="8px";t.style.padding="8px 10px";t.style.background="#dcfce7";t.style.color="#15803d";t.style.borderRadius="6px";t.style.fontFamily="ui-monospace,monospace";t.style.fontSize="12px";}});' +
                '});' +
                'document.querySelectorAll("[yav\\\\:filter-target]").forEach(function(inp){' +
                'inp.addEventListener("input",function(){var q=inp.value.toLowerCase();var sel=inp.getAttribute("yav:filter-target");document.querySelectorAll(sel).forEach(function(r){r.style.display=(!q||r.textContent.toLowerCase().indexOf(q)!==-1)?"block":"none";});});' +
                '});' +
                (presetKey === 'book.l10.p2' ? 'var b=document.querySelector("[yav\\\\:toggle]");if(b)b.click();' : '');

            docHtml = buildBrowserDoc(parsedMicro.html + extraRows, parsedMicro.css, '', microJs);
            inspectHtml = parsedMicro.html;
        } else if (mode === 'theme') {
            var activeTh = env.active_theme || 'editorial-blueprint';
            if (presetKey === 'book.l12.p2') activeTh = 'nordic-paper';
            brTabTitle = 'Theme: ' + activeTh;
            brUrlText = 'http://127.0.0.1:3000/?theme=' + encodeURIComponent(activeTh);

            var themeMap = {
                'editorial-blueprint': 'background:#0b0b0c;color:#ece9e3;',
                'obsidian-minimal': 'background:#09090b;color:#a5b4fc;',
                'nordic-paper': 'background:#f7f5f0;color:#1f1e1c;',
                'cyber-terminal': 'background:#031008;color:#9cc69b;'
            };
            var initStyle = themeMap[activeTh] || themeMap['editorial-blueprint'];
            var badgeM = code.match(/<Badge[^>]*label="([^"]*)"/);
            var badgeText = badgeM ? badgeM[1] : 'Zero-FOUC Active';

            var thBody =
                '<div style="border:1px solid rgba(128,128,128,0.3);border-radius:8px;padding:16px">' +
                '<div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px">' +
                '<strong id="th-lbl">Theme: ' + escapeHtml(activeTh) + '</strong>' +
                '<span class="badge ok">' + escapeHtml(badgeText) + '</span></div>' +
                '<p style="font-size:13px;margin-bottom:12px">Click any preset to switch this browser document live:</p>' +
                '<div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">' +
                '<button type="button" onclick="setTh(\'#0b0b0c\',\'#ece9e3\',\'editorial-blueprint\')">Editorial Blueprint</button>' +
                '<button type="button" onclick="setTh(\'#09090b\',\'#a5b4fc\',\'obsidian-minimal\')">Obsidian Minimal</button>' +
                '<button type="button" onclick="setTh(\'#f7f5f0\',\'#1f1e1c\',\'nordic-paper\')">Nordic Paper</button>' +
                '<button type="button" onclick="setTh(\'#031008\',\'#9cc69b\',\'cyber-terminal\')">Cyber Terminal</button>' +
                '</div></div>';
            var thJs = 'function setTh(bg,fg,name){document.body.style.background=bg;document.body.style.color=fg;document.getElementById("th-lbl").textContent="Theme: "+name;}';
            docHtml = buildBrowserDoc(thBody, '', initStyle, thJs);
            inspectHtml = '<html data-theme="' + escapeHtml(activeTh) + '">\n  <!-- Pre-rendered static HTML in dist/ -->\n</html>';
        } else {
            var expanded = expandRsxToHtml(code, env);
            brTabTitle = expanded.title || 'Yav App';
            if (mode === 'routing') {
                var rM = code.match(/label="ROUTE\s+([^"]+)"/);
                brUrlText = 'http://127.0.0.1:3000' + (rM ? rM[1] : '/users/' + (env.user_id || 42));
            } else if (idx === 3) {
                brUrlText = 'http://127.0.0.1:3000/profile';
            }
            docHtml = buildBrowserDoc(expanded.html, expanded.css);
            inspectHtml = expanded.html;
        }

        iframe.srcdoc = docHtml;
        htmlView.textContent = inspectHtml;
        if (brTitle) brTitle.textContent = brTabTitle;
        if (brUrl) brUrl.textContent = brUrlText;
        if (rt) {
            var dt = Math.max(0.02, performance.now() - t0).toFixed(2);
            rt.textContent = (fromUser ? 'Ran ✓ · ' : 'SSR · ') + dt + 'ms';
        }
        if (fromUser) {
            // Switch to Preview tab cleanly so user immediately sees their Run » result
            window.switchBookResultTab(idx, 'res');
            if (reloadBtn) {
                reloadBtn.style.transform = 'rotate(360deg)';
                setTimeout(function () { reloadBtn.style.transform = ''; }, 320);
            }
            var resView = document.getElementById('book-res-view-' + idx);
            if (resView) {
                resView.style.outline = '2px solid #e0592f';
                setTimeout(function () { resView.style.outline = ''; }, 320);
            }
        }
    };

    window.checkBookExercise = function (idx) {
        var inp = document.getElementById('book-ex-input-' + idx);
        var fb = document.getElementById('book-ex-fb-' + idx);
        var hint = document.getElementById('book-ex-hint-' + idx);
        if (!inp || !fb) return;

        var given = (inp.value || '').trim().toLowerCase().replace(/\s+/g, ' ');
        var expectedList = (inp.getAttribute('data-expected') || '').split('|').map(function (s) {
            return s.trim().toLowerCase().replace(/\s+/g, ' ');
        });

        if (expectedList.indexOf(given) !== -1 && given.length > 0) {
            fb.className = 'text-xs font-mono text-[#9cc69b] font-semibold';
            fb.textContent = t('book.ex.correct', 'Nice! Lesson marked complete ✓');
            inp.style.borderColor = '#9cc69b';
            if (hint) hint.classList.add('hidden');
            var done = getDoneSet();
            if (done.indexOf(idx) === -1) {
                done.push(idx);
                saveDoneSet(done);
            }
        } else {
            fb.className = 'text-xs font-mono text-[#d77a6a] font-semibold';
            fb.textContent = t('book.ex.wrong', 'Not quite — click Show Hint or check the steps above.');
            inp.style.borderColor = '#d77a6a';
            if (hint) hint.classList.remove('hidden');
        }
    };

    window.showBookAnswer = function (idx) {
        var inp = document.getElementById('book-ex-input-' + idx);
        var hint = document.getElementById('book-ex-hint-' + idx);
        if (!inp) return;
        var first = (inp.getAttribute('data-expected') || '').split('|')[0] || '';
        inp.value = first;
        if (hint) hint.classList.remove('hidden');
    };

    function initBook() {
        renderProgress();
        for (var i = 1; i <= totalLessons; i++) {
            window.runBookLesson(i);
        }
        var hash = (location.hash || '').replace('#', '').trim();
        if (hash) {
            var numMatch = hash.match(/^lesson-(\d+)$/);
            if (numMatch) {
                window.selectBookLesson(parseInt(numMatch[1], 10));
            } else {
                var target = document.querySelector('[data-lesson-slug="' + hash + '"]');
                if (target) {
                    window.selectBookLesson(parseInt(target.getAttribute('data-lesson-idx'), 10));
                }
            }
        }
    }

    document.addEventListener('keydown', function (e) {
        if (e.key === 'Escape') {
            var inp = document.getElementById('book-search-input');
            if (inp && inp === document.activeElement) {
                inp.value = '';
                window.filterBookNav('');
                inp.blur();
            }
        }
    });

    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', initBook);
    } else {
        initBook();
    }
})();
</script>"##)}
        </AppLayout>
    };

    website_page(
        "Interactive Tutorials & Book — Yav.rs",
        "Learn Yav.rs step by step: clear 3-step explanations, live previews, and compiled HTML examples.",
        "/book",
        page,
    )
}
