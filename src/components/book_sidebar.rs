//! W3Schools-style left tutorial chapter navigation sidebar with progress bar and search filter.

use yav::prelude::*;
use yav::icons::{render_icon, IconSize};

#[component]
pub fn BookSidebar() -> Node {
    rsx! {
        <aside class="hidden lg:block lg:col-span-3 sticky top-20 h-[calc(100vh-5.5rem)] select-none">
            <nav class="toc sidebar-scroll h-full overflow-y-auto overscroll-contain pr-3 space-y-5 text-xs" aria-label="Tutorial book navigation" data-i18n-aria-label="book.side.aria">
                
                // Search tutorials input
                <div class="relative">
                    <input
                        id="book-search-input"
                        type="text"
                        placeholder="Filter tutorials..."
                        data-i18n-placeholder="book.side.filter_ph"
                        oninput="filterBookNav(this.value)"
                        class="w-full bg-sunk border border-rule rounded px-3 py-1.5 text-[12px] font-mono text-paper placeholder:text-dim outline-none focus:border-oxide transition-colors"
                    />
                    <span class="absolute right-2.5 top-2 text-[10px] text-faint font-mono">"ESC"</span>
                </div>

                // W3Schools-style progress meter
                <div class="plate bg-sunk p-3 space-y-2 border border-rule">
                    <div class="flex items-center justify-between font-mono text-[11px]">
                        <span class="text-paper font-semibold" data-i18n="book.side.progress_lbl">"Course Progress"</span>
                        <span id="book-progress-text" class="text-ok font-bold">"0 / 12"</span>
                    </div>
                    <div class="w-full h-1.5 bg-ink rounded overflow-hidden">
                        <div id="book-progress-bar" class="h-full bg-[#22c55e] transition-all duration-300" style="width:0%"></div>
                    </div>
                    <div class="flex justify-end">
                        <button type="button" onclick="window.resetBookProgress()" class="text-[10px] font-mono text-dim hover:text-oxide transition-colors cursor-pointer" data-i18n="book.side.reset_prog">
                            "Reset progress"
                        </button>
                    </div>
                </div>

                // Module 1
                <div class="book-nav-group space-y-1.5">
                    <div class="label text-[11px] font-mono uppercase tracking-wider text-oxide font-semibold flex items-center gap-1.5">
                        {render_icon("zap", IconSize::Sm, Some("w-3.5 h-3.5 text-oxide"), None)}
                        <span data-i18n="book.side.g1">"Module 1 · Fundamentals"</span>
                    </div>
                    <div class="space-y-0.5">
                        <button type="button" onclick="window.selectBookLesson(1)" data-book-nav="1" class="book-nav-item is-active w-full text-left flex items-center justify-between">
                            <span data-i18n="book.l1.nav">"01 · Intro & CLI Setup"</span>
                            <span class="book-done-dot hidden text-[#22c55e] font-mono text-[10px]">"✓"</span>
                        </button>
                        <button type="button" onclick="window.selectBookLesson(2)" data-book-nav="2" class="book-nav-item w-full text-left flex items-center justify-between">
                            <span data-i18n="book.l2.nav">"02 · Hello YavApp"</span>
                            <span class="book-done-dot hidden text-[#22c55e] font-mono text-[10px]">"✓"</span>
                        </button>
                        <button type="button" onclick="window.selectBookLesson(3)" data-book-nav="3" class="book-nav-item w-full text-left flex items-center justify-between">
                            <span data-i18n="book.l3.nav">"03 · RSX Syntax & Props"</span>
                            <span class="book-done-dot hidden text-[#22c55e] font-mono text-[10px]">"✓"</span>
                        </button>
                    </div>
                </div>

                // Module 2
                <div class="book-nav-group space-y-1.5">
                    <div class="label text-[11px] font-mono uppercase tracking-wider text-oxide font-semibold flex items-center gap-1.5">
                        {render_icon("code", IconSize::Sm, Some("w-3.5 h-3.5 text-oxide"), None)}
                        <span data-i18n="book.side.g2">"Module 2 · Logic & UI"</span>
                    </div>
                    <div class="space-y-0.5">
                        <button type="button" onclick="window.selectBookLesson(4)" data-book-nav="4" class="book-nav-item w-full text-left flex items-center justify-between">
                            <span data-i18n="book.l4.nav">"04 · Conditionals (if / else)"</span>
                            <span class="book-done-dot hidden text-[#22c55e] font-mono text-[10px]">"✓"</span>
                        </button>
                        <button type="button" onclick="window.selectBookLesson(5)" data-book-nav="5" class="book-nav-item w-full text-left flex items-center justify-between">
                            <span data-i18n="book.l5.nav">"05 · Loops & Lists (for)"</span>
                            <span class="book-done-dot hidden text-[#22c55e] font-mono text-[10px]">"✓"</span>
                        </button>
                        <button type="button" onclick="window.selectBookLesson(6)" data-book-nav="6" class="book-nav-item w-full text-left flex items-center justify-between">
                            <span data-i18n="book.l6.nav">"06 · Components & .yav"</span>
                            <span class="book-done-dot hidden text-[#22c55e] font-mono text-[10px]">"✓"</span>
                        </button>
                    </div>
                </div>

                // Module 3
                <div class="book-nav-group space-y-1.5">
                    <div class="label text-[11px] font-mono uppercase tracking-wider text-oxide font-semibold flex items-center gap-1.5">
                        {render_icon("server", IconSize::Sm, Some("w-3.5 h-3.5 text-oxide"), None)}
                        <span data-i18n="book.side.g3">"Module 3 · Full-Stack & Data"</span>
                    </div>
                    <div class="space-y-0.5">
                        <button type="button" onclick="window.selectBookLesson(7)" data-book-nav="7" class="book-nav-item w-full text-left flex items-center justify-between">
                            <span data-i18n="book.l7.nav">"07 · File Routing & Params"</span>
                            <span class="book-done-dot hidden text-[#22c55e] font-mono text-[10px]">"✓"</span>
                        </button>
                        <button type="button" onclick="window.selectBookLesson(8)" data-book-nav="8" class="book-nav-item w-full text-left flex items-center justify-between">
                            <span data-i18n="book.l8.nav">"08 · Forms, CSRF & PRG"</span>
                            <span class="book-done-dot hidden text-[#22c55e] font-mono text-[10px]">"✓"</span>
                        </button>
                        <button type="button" onclick="window.selectBookLesson(9)" data-book-nav="9" class="book-nav-item w-full text-left flex items-center justify-between">
                            <span data-i18n="book.l9.nav">"09 · ORM & Migrations"</span>
                            <span class="book-done-dot hidden text-[#22c55e] font-mono text-[10px]">"✓"</span>
                        </button>
                    </div>
                </div>

                // Module 4
                <div class="book-nav-group space-y-1.5">
                    <div class="label text-[11px] font-mono uppercase tracking-wider text-oxide font-semibold flex items-center gap-1.5">
                        {render_icon("layers", IconSize::Sm, Some("w-3.5 h-3.5 text-oxide"), None)}
                        <span data-i18n="book.side.g4">"Module 4 · Zero-JS & Export"</span>
                    </div>
                    <div class="space-y-0.5">
                        <button type="button" onclick="window.selectBookLesson(10)" data-book-nav="10" class="book-nav-item w-full text-left flex items-center justify-between">
                            <span data-i18n="book.l10.nav">"10 · Micro-Actions (yav:*)"</span>
                            <span class="book-done-dot hidden text-[#22c55e] font-mono text-[10px]">"✓"</span>
                        </button>
                        <button type="button" onclick="window.selectBookLesson(11)" data-book-nav="11" class="book-nav-item w-full text-left flex items-center justify-between">
                            <span data-i18n="book.l11.nav">"11 · 117+ UI & Motion"</span>
                            <span class="book-done-dot hidden text-[#22c55e] font-mono text-[10px]">"✓"</span>
                        </button>
                        <button type="button" onclick="window.selectBookLesson(12)" data-book-nav="12" class="book-nav-item w-full text-left flex items-center justify-between">
                            <span data-i18n="book.l12.nav">"12 · Themes, i18n & Export"</span>
                            <span class="book-done-dot hidden text-[#22c55e] font-mono text-[10px]">"✓"</span>
                        </button>
                    </div>
                </div>

                // Sidebar tip card
                <div class="plate bg-sunk p-3.5 text-[11.5px] font-mono text-dim space-y-1.5 border border-rule">
                    <div class="text-paper flex items-center gap-2 font-semibold">
                        <span class="dot dot-ok"></span>
                        <span data-i18n="book.side.rt_title">"W3Schools-Style Live Lab"</span>
                    </div>
                    <p class="text-[11px] leading-relaxed text-mute" data-i18n="book.side.rt_desc">
                        "Edit Rust & RSX snippets on the left, click Run » to inspect live rendered UI and XSS-safe HTML output on the right."
                    </p>
                </div>
            </nav>
        </aside>
    }
}
