//! Interactive Book & Step-by-Step Guide (/book) — Editorial Blueprint.

use yav::prelude::*;
use yav::icons::{render_icon, IconSize};
use axum::extract::Request;
use crate::layouts::*;
use crate::components::*;

pub async fn book(_req: Request) -> yav::server::HtmlPage {
    let page = rsx! {
        <AppLayout>
            // Sticky Sub-Header / Breadcrumb Bar
            <div class="border-b border-rule bg-ink/90 backdrop-blur-md sticky top-14 z-20">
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

            // Main Interactive Book Workspace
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

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-8 xl:gap-12 items-start">
                    <BookSidebar />
                    <div id="book-main-col" class="lg:col-span-9 min-w-0 space-y-8">
                        // Welcoming Orientation Card (clean, plain-language guide)
                        <div class="plate bg-ink-2 p-5 sm:p-6 space-y-4">
                            <span class="tick tl"></span><span class="tick tr"></span><span class="tick bl"></span><span class="tick br"></span>
                            <div class="label label-oxide font-mono" data-i18n="book.hero.kicker">
                                "INTERACTIVE YAV.RS BOOK · START FROM ZERO"
                            </div>
                            <h2 class="text-[22px] sm:text-[26px] font-bold text-paper tracking-[-0.03em] leading-snug" data-i18n="book.hero.title">
                                "Learn Yav.rs without getting lost."
                            </h2>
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
        if (!synPane || !editPane) return;

        if (mode === 'edit') {
            synPane.classList.add('hidden');
            editPane.classList.remove('hidden');
            editPane.classList.add('flex');
            if (editTab) editTab.classList.add('active');
            if (synTab) synTab.classList.remove('active');
            var ed = document.getElementById('book-code-' + idx);
            if (ed) ed.focus();
        } else {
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
            window.runBookLesson(idx);
            // Special demo helpers for forms / toggle / theme presets
            var key = btn.getAttribute('data-i18n') || '';
            if (key === 'book.l8.p2') {
                var inp = document.getElementById('book-demo-email-' + idx);
                if (inp) { inp.value = 'invalid-email'; window.bookDemoFormSubmit({ preventDefault: function () {} }, idx); }
            } else if (key === 'book.l8.p1') {
                var inp2 = document.getElementById('book-demo-email-' + idx);
                if (inp2) { inp2.value = 'alex@yav.rs'; window.bookDemoFormSubmit({ preventDefault: function () {} }, idx); }
            } else if (key === 'book.l10.p2') {
                window.bookDemoToggle(idx);
            } else if (key === 'book.l12.p2') {
                window.bookDemoTheme(idx, '#f7f5f0', '#1f1e1c', 'nordic-paper');
            }
        }
    };

    window.resetBookCode = function (idx) {
        var ed = document.getElementById('book-code-' + idx);
        if (!ed) return;
        ed.value = ed.getAttribute('data-default') || '';
        window.runBookLesson(idx);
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
            window.runBookLesson(idx);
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

    // Extract balanced `{ ... }` body following `rsx!` anywhere in a Rust function
    function extractRsxBlock(code) {
        var m = code.match(/rsx!\s*\{/);
        if (m) {
            var start = m.index + m[0].length;
            var depth = 1, i = start, inStr = false;
            while (i < code.length && depth > 0) {
                var c = code[i];
                if (inStr) {
                    if (c === '\\') { i += 2; continue; }
                    if (c === '"') inStr = false;
                } else {
                    if (c === '"') inStr = true;
                    else if (c === '{') depth++;
                    else if (c === '}') {
                        depth--;
                        if (depth === 0) return code.slice(start, i);
                    }
                }
                i++;
            }
            return code.slice(start);
        }
        if (code.indexOf('---') !== -1) {
            return code.replace(/^---[\s\S]*?---/, '').replace(/<style[\s\S]*?<\/style>/g, '');
        }
        return code;
    }

    function expandRsxToHtml(code, env) {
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

        body = body.replace(/class:([a-zA-Z0-9_-]+)=\{\s*([a-zA-Z0-9_]+)\s*\}/g, function (_, cls, v) {
            return env[v] ? 'class="' + cls + '"' : '';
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
            return '<button type="button" class="btn-demo ' + vr + '">' + escapeHtml(inner.replace(/^\s*"|"$/g, '')) + '</button>';
        });

        body = body.replace(/<StatCard\s+([^>]*?)\/>/g, function (_, attrs) {
            var tM = attrs.match(/title="([^"]*)"/);
            var vM = attrs.match(/value="([^"]*)"/);
            var trM = attrs.match(/trend="([^"]*)"/);
            return '<div class="stat-card">' +
                '<div class="text-[11px] font-mono uppercase text-[#8d8982]">' + escapeHtml(tM ? tM[1] : 'Metric') + '</div>' +
                '<div class="flex items-baseline justify-between gap-2 pt-1">' +
                '<span class="text-xl font-bold text-[#ece9e3] font-mono">' + escapeHtml(vM ? vM[1] : '0') + '</span>' +
                '<span class="text-xs font-mono text-[#9cc69b]">' + escapeHtml(trM ? trM[1] : '') + '</span>' +
                '</div></div>';
        });

        body = body.replace(/<QuotaBar\s+([^>]*?)\/>/g, function (_, attrs) {
            var lM = attrs.match(/label="([^"]*)"/);
            var pM = attrs.match(/pct=\{(\d+)\}/);
            var pct = pM ? Math.min(100, parseInt(pM[1], 10)) : 50;
            return '<div class="quota-box space-y-1.5">' +
                '<div class="flex justify-between text-xs font-mono"><span class="text-[#c9c5bd]">' + escapeHtml(lM ? lM[1] : 'Quota') + '</span><span class="text-[#e0592f]">' + pct + '%</span></div>' +
                '<div class="w-full h-2 bg-[#080809] rounded-sm overflow-hidden"><div class="h-full bg-[#e0592f]" style="width:' + pct + '%"></div></div>' +
                '</div>';
        });

        body = body.replace(/<slot>([\s\S]*?)<\/slot>/g, function (_, inner) {
            return '<p>' + escapeHtml(inner.replace(/^\s*"|"$/g, '')) + '</p>';
        });

        body = body.replace(/<>/g, '').replace(/<\/>/g, '');

        body = body.replace(/href=\{([^}]+)\}/g, function (_, expr) {
            var v = String(evalExpr(expr, env));
            var safe = /^\s*(javascript|vbscript):/i.test(v) ? '#' : v;
            return 'href="' + escapeHtml(safe) + '"';
        });
        body = body.replace(/\{([^}]+)\}/g, function (_, expr) {
            return escapeHtml(evalExpr(expr, env));
        });

        body = body.replace(/>(\s*)"((?:[^"\\]|\\.)*)"(\s*)</g, function (_, s1, txt) {
            return '>' + escapeHtml(txt.replace(/\\"/g, '"')) + '<';
        });

        // Clean blank lines for tidy HTML Output inspection
        return body.split(/\r?\n/).map(function (l) { return l.trimEnd(); }).filter(function (l) { return l.trim().length > 0; }).join('\n').trim();
    }

    window.runBookLesson = function (idx) {
        var sec = document.getElementById('lesson-' + idx);
        var ed = document.getElementById('book-code-' + idx);
        var resView = document.getElementById('book-res-view-' + idx);
        var htmlView = document.getElementById('book-html-view-' + idx);
        var rt = document.getElementById('book-rt-' + idx);
        if (!sec || !ed || !resView || !htmlView) return;

        var t0 = performance.now();
        var code = ed.value || '';
        var mode = sec.getAttribute('data-lesson-mode') || 'rsx';
        updateSyntaxPane(idx, code, mode);

        var env = parseEnv(code);
        var renderedHtml = '';
        var inspectHtml = '';

        if (mode === 'cli') {
            var cmds = code.split(/\r?\n/).filter(function (l) {
                var s = l.trim();
                return s.length > 0 && !s.startsWith('#');
            });
            var tplMatch = code.match(/--template\s+([a-z0-9-]+)/i);
            var tplName = tplMatch ? tplMatch[1] : 'minimal';
            renderedHtml =
                '<div class="font-mono text-xs space-y-2 text-[#ece9e3] bg-[#070709] p-4 border border-white/10 rounded">' +
                cmds.map(function (c) { return '<div class="text-[#e0592f]">$ <span class="text-[#ece9e3]">' + escapeHtml(c) + '</span></div>'; }).join('') +
                '<div class="pt-2 text-[#9cc69b]">✓ CLI ready (yav-cli v0.2.5)</div>' +
                '<div class="text-[#9cc69b]">✓ Template "' + escapeHtml(tplName) + '" created</div>' +
                '<div class="text-[#c9c5bd]">→ Listening at http://127.0.0.1:3000</div>' +
                '</div>';
            inspectHtml = '# Terminal Session Ready\n# Generated files: Cargo.toml, package.yavml, src/routes/index.rs\n# Server: http://127.0.0.1:3000';
        } else if (mode === 'forms') {
            renderedHtml =
                '<form onsubmit="window.bookDemoFormSubmit(event, ' + idx + ')" class="space-y-3 p-4 border border-white/10 bg-[#111112] rounded">' +
                '<div class="flex items-center justify-between text-xs font-mono"><span class="text-[#ece9e3] font-semibold">Team Invite Form</span><span class="text-[#9cc69b]">CSRF Protected</span></div>' +
                '<div class="space-y-1"><label class="block text-xs font-mono text-[#8d8982]">Email address</label>' +
                '<input id="book-demo-email-' + idx + '" type="text" placeholder="alex@company.com" class="w-full px-3 py-1.5 text-xs font-mono bg-[#080809] border border-white/15 rounded text-[#ece9e3] outline-none focus:border-[#e0592f]" /></div>' +
                '<button type="submit" class="btn btn-sm btn-oxide font-mono cursor-pointer">Send Invite</button>' +
                '<div id="book-demo-form-msg-' + idx + '" class="text-xs font-mono text-[#8d8982]">Try sending without "@" to see validation feedback.</div>' +
                '</form>';
            inspectHtml = '<form method="post" action="/api/invite">\n  <input type="hidden" name="_csrf" value="token..." />\n  <input type="email" name="email" aria-invalid="false" />\n  <button type="submit">Send Invite</button>\n</form>';
        } else if (mode === 'orm') {
            var tblM = code.match(/#\[table\("([^"]+)"\)\]/);
            var tbl = tblM ? tblM[1] : 'tasks';
            var cols = [];
            var idxs = [];
            code.split(/\r?\n/).forEach(function (ln, i, allLines) {
                var fm = ln.match(/pub\s+([a-zA-Z0-9_]+)\s*:\s*([a-zA-Z0-9_<>]+)/);
                if (fm) {
                    var cname = fm[1], cty = fm[2];
                    var sqlTy = cty === 'i64' || cty === 'i32' ? 'INTEGER' : 'TEXT';
                    var prev = i > 0 ? allLines[i - 1] : '';
                    var extra = prev.indexOf('#[primary_key]') !== -1 ? ' PRIMARY KEY AUTOINCREMENT' : ' NOT NULL';
                    cols.push('  ' + cname + ' ' + sqlTy + extra);
                    if (prev.indexOf('#[unique]') !== -1) idxs.push('CREATE UNIQUE INDEX idx_' + tbl + '_' + cname + ' ON ' + tbl + '(' + cname + ');');
                    if (prev.indexOf('#[belongs_to') !== -1) idxs.push('CREATE INDEX idx_' + tbl + '_' + cname + ' ON ' + tbl + '(' + cname + ');');
                }
            });
            var sqlOut = 'CREATE TABLE IF NOT EXISTS ' + tbl + ' (\n' + cols.join(',\n') + '\n);\n' + idxs.join('\n');
            renderedHtml =
                '<div class="space-y-2.5 font-mono text-xs">' +
                '<div class="text-[#9cc69b] font-semibold">✓ SQL Generated by yav db diff</div>' +
                '<pre class="p-3 bg-[#070709] border border-white/10 rounded text-[#ece9e3] whitespace-pre-wrap">' + escapeHtml(sqlOut.trim()) + '</pre>' +
                '</div>';
            inspectHtml = sqlOut.trim();
        } else if (mode === 'micro') {
            renderedHtml =
                '<div class="p-4 border border-white/10 bg-[#111112] rounded space-y-3">' +
                '<div class="flex flex-wrap gap-2 items-center justify-between">' +
                '<input type="text" oninput="window.bookDemoFilter(this.value, ' + idx + ')" placeholder="Filter routes..." class="px-3 py-1.5 text-xs font-mono bg-[#080809] border border-white/15 rounded text-[#ece9e3] outline-none focus:border-[#e0592f] flex-1" />' +
                '<button type="button" onclick="window.bookDemoToggle(' + idx + ')" class="btn btn-sm btn-oxide font-mono cursor-pointer">Toggle API Key</button>' +
                '</div>' +
                '<div id="book-demo-list-' + idx + '" class="space-y-1 text-xs font-mono">' +
                '<div class="api-row px-2.5 py-1 bg-[#080809] border border-white/5 text-[#c9c5bd]">GET /api/users</div>' +
                '<div class="api-row px-2.5 py-1 bg-[#080809] border border-white/5 text-[#c9c5bd]">POST /_actions/invite</div>' +
                '<div class="api-row px-2.5 py-1 bg-[#080809] border border-white/5 text-[#c9c5bd]">GET /_yav/vitals</div>' +
                '</div>' +
                '<div id="book-demo-secret-' + idx + '" class="hidden p-2.5 bg-[#9cc69b]/10 border border-[#9cc69b]/30 text-xs font-mono text-[#9cc69b]">Key: yav_live_demo_9821</div>' +
                '</div>';
            inspectHtml = '<input yav:filter-target=".api-row" placeholder="Filter routes..." />\n<button yav:toggle="#secret-panel">Toggle API Key</button>\n<div id="secret-panel" hidden>Key: yav_live_demo_9821</div>';
        } else if (mode === 'theme') {
            var activeTh = env.active_theme || 'editorial-blueprint';
            var initBg = activeTh === 'nordic-paper' ? '#f7f5f0' : '#111112';
            var initFg = activeTh === 'nordic-paper' ? '#1f1e1c' : '#ece9e3';
            renderedHtml =
                '<div id="book-theme-stage-' + idx + '" class="p-4 border border-white/15 rounded space-y-3" style="background:' + initBg + ';color:' + initFg + '">' +
                '<div class="flex items-center justify-between"><span class="font-mono text-xs text-[#e0592f]">Theme: ' + escapeHtml(activeTh) + '</span>' +
                '<span class="px-2 py-0.5 text-[10px] font-mono bg-[#9cc69b]/15 text-[#9cc69b] rounded">Zero-FOUC</span></div>' +
                '<div class="grid grid-cols-2 gap-2 font-mono text-[11px]">' +
                '<button type="button" onclick="window.bookDemoTheme(' + idx + ', \'#111112\', \'#ece9e3\', \'editorial-blueprint\')" class="p-2 border border-current/20 rounded text-left cursor-pointer hover:border-[#e0592f]">Editorial Blueprint</button>' +
                '<button type="button" onclick="window.bookDemoTheme(' + idx + ', \'#09090b\', \'#a5b4fc\', \'obsidian-minimal\')" class="p-2 border border-current/20 rounded text-left cursor-pointer hover:border-[#6366f1]">Obsidian Minimal</button>' +
                '<button type="button" onclick="window.bookDemoTheme(' + idx + ', \'#f7f5f0\', \'#1f1e1c\', \'nordic-paper\')" class="p-2 border border-current/20 rounded text-left cursor-pointer hover:border-[#c85a32]">Nordic Paper</button>' +
                '<button type="button" onclick="window.bookDemoTheme(' + idx + ', \'#031008\', \'#9cc69b\', \'cyber-terminal\')" class="p-2 border border-current/20 rounded text-left cursor-pointer hover:border-[#9cc69b]">Cyber Terminal</button>' +
                '</div></div>';
            inspectHtml = '<html data-theme="' + escapeHtml(activeTh) + '">\n  <!-- Exported static files in dist/ -->\n</html>';
        } else {
            var expanded = expandRsxToHtml(code, env);
            var extraCss = mode === 'sfc'
                ? '<style>.scoped-box.yav-s-c49a{border-left:3px solid #e0592f;padding:14px;background:#111112;border-radius:4px;}</style>'
                : '';
            renderedHtml = extraCss + '<div class="book-preview-stage space-y-2.5 text-sm text-[#ece9e3]">' + expanded + '</div>';
            inspectHtml = expanded;
        }

        resView.innerHTML = renderedHtml;
        htmlView.textContent = inspectHtml;
        if (rt) {
            var dt = Math.max(0.02, performance.now() - t0).toFixed(2);
            rt.textContent = 'SSR · ' + dt + 'ms';
        }
    };

    window.bookDemoFormSubmit = function (e, idx) {
        if (e && e.preventDefault) e.preventDefault();
        var inp = document.getElementById('book-demo-email-' + idx);
        var msg = document.getElementById('book-demo-form-msg-' + idx);
        if (!inp || !msg) return;
        var val = (inp.value || '').trim();
        if (!val || val.indexOf('@') === -1) {
            inp.setAttribute('aria-invalid', 'true');
            inp.style.borderColor = '#d77a6a';
            msg.style.color = '#d77a6a';
            msg.textContent = 'Invalid email (aria-invalid="true") — your input is kept intact!';
        } else {
            inp.removeAttribute('aria-invalid');
            inp.style.borderColor = '#9cc69b';
            msg.style.color = '#9cc69b';
            msg.textContent = '✓ Invite sent safely for ' + val;
        }
    };

    window.bookDemoFilter = function (q, idx) {
        var box = document.getElementById('book-demo-list-' + idx);
        if (!box) return;
        var s = (q || '').toLowerCase();
        box.querySelectorAll('.api-row').forEach(function (r) {
            r.style.display = (!s || r.textContent.toLowerCase().indexOf(s) !== -1) ? 'block' : 'none';
        });
    };

    window.bookDemoToggle = function (idx) {
        var el = document.getElementById('book-demo-secret-' + idx);
        if (el) el.classList.toggle('hidden');
    };

    window.bookDemoTheme = function (idx, bg, fg, label) {
        var st = document.getElementById('book-theme-stage-' + idx);
        if (!st) return;
        st.style.background = bg;
        st.style.color = fg;
        var title = st.querySelector('span');
        if (title) title.textContent = 'Theme: ' + label;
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
