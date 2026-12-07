//! Beginner-friendly 12-lesson curriculum with 3-step explanations,
//! Editorial Blueprint .ide-window syntax-highlighted code boxes, quick presets,
//! editable live sandboxes, compiled HTML inspection, and quick checks.

use yav::prelude::*;
use yav::icons::{render_icon, IconSize};

pub struct LessonSpec {
    pub idx: usize,
    pub slug: &'static str,
    pub mode: &'static str,
    pub filename: &'static str,
    pub mod_key: &'static str,
    pub mod_en: &'static str,
    pub title_key: &'static str,
    pub title_en: &'static str,
    pub lede_key: &'static str,
    pub lede_en: &'static str,
    pub s1_t_key: &'static str,
    pub s1_t_en: &'static str,
    pub s1_d_key: &'static str,
    pub s1_d_en: &'static str,
    pub s2_t_key: &'static str,
    pub s2_t_en: &'static str,
    pub s2_d_key: &'static str,
    pub s2_d_en: &'static str,
    pub s3_t_key: &'static str,
    pub s3_t_en: &'static str,
    pub s3_d_key: &'static str,
    pub s3_d_en: &'static str,
    pub p1_key: &'static str,
    pub p1_en: &'static str,
    pub p1_code: &'static str,
    pub p2_key: &'static str,
    pub p2_en: &'static str,
    pub p2_code: &'static str,
    pub tip_d_key: &'static str,
    pub tip_d_en: &'static str,
    pub starter_code: &'static str,
    pub ex_q_key: &'static str,
    pub ex_q_en: &'static str,
    pub ex_before: &'static str,
    pub ex_placeholder: &'static str,
    pub ex_after: &'static str,
    pub ex_answers: &'static str,
    pub ex_hint_key: &'static str,
    pub ex_hint_en: &'static str,
}

const L1_DEF: &str = "# 1. Install the Yav CLI once\ncargo install yav-cli\n\n# 2. Create a new project folder\nyav new my-app\n\n# 3. Start your local server\ncd my-app && yav dev";
const L1_SAAS: &str = "# Install the Yav CLI once\ncargo install yav-cli\n\n# Create a SaaS app with ready-made login & UI\nyav new my-saas --template saas\n\n# Start your local server\ncd my-saas && yav dev --port 3000";

const L2_DEF: &str = "use yav::prelude::*;\n\n// Handles requests to \"/\"\npub async fn index() -> HtmlPage {\n    HtmlPage::new(\"Home\", rsx! {\n        <div class=\"card\">\n            <h1>\"Hello, Yav!\"</h1>\n            <p>\"My first web page built in Rust.\"</p>\n            <Button variant=\"oxide\">\"Get Started\"</Button>\n        </div>\n    })\n}";
const L2_ALT: &str = "use yav::prelude::*;\n\npub async fn index() -> HtmlPage {\n    HtmlPage::new(\"Welcome\", rsx! {\n        <div class=\"card\">\n            <Badge variant=\"ok\" label=\"ONLINE\" />\n            <h1>\"Welcome to my Rust site\"</h1>\n            <p>\"Served fast with zero JavaScript overhead.\"</p>\n        </div>\n    })\n}";

const L3_DEF: &str = "let user_name = \"Alice\";\nlet role = \"Member\";\nlet docs_url = \"/docs\";\n\nrsx! {\n    <div class=\"card\">\n        <h3>{user_name}</h3>\n        <Badge variant=\"ok\" label={role} />\n        <p>Welcome back! Click below to read the guide.</p>\n        <a href={docs_url}>\"Open Documentation\"</a>\n    </div>\n}";
const L3_XSS: &str = "let user_name = \"<script>alert(1)</script>\";\nlet role = \"Visitor\";\nlet docs_url = \"/docs\";\n\nrsx! {\n    <div class=\"card\">\n        <h3>{user_name}</h3>\n        <Badge variant=\"oxide\" label={role} />\n        <p>Notice the script tag is safely escaped as plain text!</p>\n        <a href={docs_url}>\"Open Documentation\"</a>\n    </div>\n}";

const L4_DEF: &str = "let name = \"Isaac\";\nlet is_admin = true;\n\nrsx! {\n    <div class=\"card\">\n        <h3>{name}</h3>\n        if is_admin {\n            <Badge variant=\"ok\" label=\"Admin\" />\n            <p>\"You can edit settings and manage users.\"</p>\n        } else {\n            <Badge variant=\"dim\" label=\"Guest\" />\n            <p>\"Read-only access. Sign in to make changes.\"</p>\n        }\n    </div>\n}";
const L4_GUEST: &str = "let name = \"Isaac\";\nlet is_admin = false;\n\nrsx! {\n    <div class=\"card\">\n        <h3>{name}</h3>\n        if is_admin {\n            <Badge variant=\"ok\" label=\"Admin\" />\n            <p>\"You can edit settings and manage users.\"</p>\n        } else {\n            <Badge variant=\"dim\" label=\"Guest\" />\n            <p>\"Read-only access. Sign in to make changes.\"</p>\n        }\n    </div>\n}";

const L5_DEF: &str = "let steps = [\"Install yav-cli\", \"Write rsx! page\", \"Deploy binary\"];\n\nrsx! {\n    <div class=\"card\">\n        <h3>\"Launch Checklist\"</h3>\n        <ul class=\"list\">\n            for step in steps.iter() {\n                <li>{*step}</li>\n            }\n        </ul>\n    </div>\n}";
const L5_FOUR: &str = "let steps = [\"Install yav-cli\", \"Write rsx! page\", \"Add SQLite ORM\", \"Deploy binary\"];\n\nrsx! {\n    <div class=\"card\">\n        <h3>\"Launch Checklist\"</h3>\n        <ul class=\"list\">\n            for step in steps.iter() {\n                <li>{*step}</li>\n            }\n        </ul>\n    </div>\n}";

const L6_DEF: &str = "---\nlet title = \"Starter Plan\";\nlet tier = \"FREE · 0 KB JS\";\n---\n\n<div class=\"scoped-box yav-s-c49a\">\n    <Badge variant=\"oxide\" label={tier} />\n    <h3>{title}</h3>\n    <slot>\"Everything you need to launch a fast site.\"</slot>\n    <Button variant=\"solid\">\"Choose Plan\"</Button>\n</div>\n\n<style scoped>\n.scoped-box.yav-s-c49a { border-left: 3px solid #e0592f; padding: 14px; }\n</style>";
const L6_PRO: &str = "---\nlet title = \"Pro Cluster\";\nlet tier = \"PRO · v0.2.5\";\n---\n\n<div class=\"scoped-box yav-s-c49a\">\n    <Badge variant=\"ok\" label={tier} />\n    <h3>{title}</h3>\n    <slot>\"Unlimited routes, SQLite/PostgreSQL migrations & static export.\"</slot>\n    <Button variant=\"oxide\">\"Upgrade Plan\"</Button>\n</div>\n\n<style scoped>\n.scoped-box.yav-s-c49a { border-left: 3px solid #e0592f; padding: 14px; }\n</style>";

const L7_DEF: &str = "let user_id = 42;\nlet role = \"Maintainer\";\n\n// File: src/routes/users/_id_.rs -> /users/:id\n// Optional folder helpers: loading.rs, error.rs\n\nrsx! {\n    <div class=\"card\">\n        <Badge variant=\"ok\" label=\"ROUTE /users/42\" />\n        <h3>{format!(\"User #{user_id} ({role})\")}</h3>\n        <p>\"Loaded cleanly from src/routes/users/_id_.rs\"</p>\n    </div>\n}";
const L7_ALT: &str = "let user_id = 7;\nlet role = \"Editor\";\n\n// Type-safe link helper: Routes::users_id(7)\n// Streaming fallback: loading.rs\n\nrsx! {\n    <div class=\"card\">\n        <Badge variant=\"oxide\" label=\"ROUTE /users/7\" />\n        <h3>{format!(\"User #{user_id} ({role})\")}</h3>\n        <p>\"Matched via O(k) radix router without config tables.\"</p>\n    </div>\n}";

const L8_DEF: &str = "#[server(\"/api/invite\")]\npub async fn send_invite(\n    session: Session,\n    csrf: CsrfToken,\n    form: ValidatedForm<InviteInput>,\n) -> ActionResponse {\n    session.rotate_id();\n    ActionResponse::redirect_with_errors(\"/invite\", &form.errors)\n}";
const L8_ALT: &str = "#[server(\"/api/invite\")]\npub async fn send_invite(\n    session: Session,\n    csrf: CsrfToken,\n    form: ValidatedForm<InviteInput>,\n) -> ActionResponse {\n    // Test invalid submission in the Preview pane on the right!\n    session.rotate_id();\n    ActionResponse::redirect_with_errors(\"/invite\", &form.errors)\n}";

const L9_DEF: &str = "#[derive(Model)]\n#[table(\"tasks\")]\npub struct Task {\n    #[primary_key]\n    pub id: i64,\n    #[unique]\n    pub slug: String,\n    pub title: String,\n    #[belongs_to(User)]\n    pub owner_id: i64,\n}";
const L9_PRI: &str = "#[derive(Model)]\n#[table(\"tasks\")]\npub struct Task {\n    #[primary_key]\n    pub id: i64,\n    #[unique]\n    pub slug: String,\n    pub title: String,\n    pub priority: i32,\n    #[belongs_to(User)]\n    pub owner_id: i64,\n}";

const L10_DEF: &str = "rsx! {\n    <div class=\"card\">\n        <input yav:filter-target=\".api-row\" placeholder=\"Filter routes...\" />\n        <button yav:toggle=\"#secret-panel\">\"Toggle API Key\"</button>\n        <div id=\"secret-panel\" hidden>\"Key: yav_live_demo_9821\"</div>\n    </div>\n}";
const L10_ALT: &str = "rsx! {\n    <div class=\"card\">\n        // Notice we did not write any custom JS!\n        <input yav:filter-target=\".api-row\" placeholder=\"Type 'api' or 'vitals'...\" />\n        <button yav:toggle=\"#secret-panel\">\"Reveal Secret\"</button>\n        <div id=\"secret-panel\" hidden>\"Key: yav_live_demo_9821\"</div>\n    </div>\n}";

const L11_DEF: &str = "rsx! {\n    <StatCard title=\"Requests\" value=\"124,500 / sec\" trend=\"+18.4%\" />\n    <QuotaBar label=\"Memory Used (18 MB / 64 MB)\" pct={28} />\n    <Badge variant=\"ok\" label=\"Healthy\" />\n}";
const L11_HIGH: &str = "rsx! {\n    <StatCard title=\"Requests\" value=\"298,400 / sec\" trend=\"+42.0%\" />\n    <QuotaBar label=\"Memory Used (56 MB / 64 MB)\" pct={88} />\n    <Badge variant=\"oxide\" label=\"High Load\" />\n}";

const L12_DEF: &str = "let active_theme = \"editorial-blueprint\";\n\n// Export static HTML ready for hosting:\n// $ yav export --output dist --base-url https://yav.rs\n\nrsx! {\n    <ThemeSelector default_theme={active_theme} />\n    <Badge variant=\"ok\" label=\"Zero-FOUC Active\" />\n}";
const L12_LIGHT: &str = "let active_theme = \"nordic-paper\";\n\n// Export static HTML ready for hosting:\n// $ yav export --output dist --base-url https://yav.rs\n\nrsx! {\n    <ThemeSelector default_theme={active_theme} />\n    <Badge variant=\"oxide\" label=\"Light Theme\" />\n}";

pub const LESSONS: &[LessonSpec] = &[
    LessonSpec {
        idx: 1,
        slug: "intro",
        mode: "cli",
        filename: "terminal — zsh",
        mod_key: "book.l1.mod",
        mod_en: "Part 1 · Start Here",
        title_key: "book.l1.title",
        title_en: "Install Yav & Create Your First App",
        lede_key: "book.l1.lede",
        lede_en: "You only need Rust installed on your computer. Three short commands install the CLI tool, create your app folder, and launch a live server — without Node.js or npm.",
        s1_t_key: "book.l1.s1_t",
        s1_t_en: "Install the CLI once",
        s1_d_key: "book.l1.s1_d",
        s1_d_en: "Download the yav tool onto your computer using Rust's standard cargo install yav-cli.",
        s2_t_key: "book.l1.s2_t",
        s2_t_en: "Create a new folder",
        s2_d_key: "book.l1.s2_d",
        s2_d_en: "yav new my-app generates starter routes, Cargo.toml, and CSS ready to edit immediately.",
        s3_t_key: "book.l1.s3_t",
        s3_t_en: "Start the dev server",
        s3_d_key: "book.l1.s3_d",
        s3_d_en: "yav dev builds your app and opens http://127.0.0.1:3000 with live reload as you code.",
        p1_key: "book.l1.p1",
        p1_en: "Minimal starter",
        p1_code: L1_DEF,
        p2_key: "book.l1.p2",
        p2_en: "SaaS template",
        p2_code: L1_SAAS,
        tip_d_key: "book.l1.tip_d",
        tip_d_en: "Keep yav dev running in your terminal while coding — every time you save a file, the browser updates automatically.",
        starter_code: L1_DEF,
        ex_q_key: "book.l1.ex_q",
        ex_q_en: "Complete the command to create a new project folder named my-app:",
        ex_before: "yav ",
        ex_placeholder: "command",
        ex_after: " my-app",
        ex_answers: "new",
        ex_hint_key: "book.l1.ex_hint",
        ex_hint_en: "Hint: the command word is new.",
    },
    LessonSpec {
        idx: 2,
        slug: "hello",
        mode: "rsx",
        filename: "src/routes/index.rs",
        mod_key: "book.l2.mod",
        mod_en: "Part 1 · Start Here",
        title_key: "book.l2.title",
        title_en: "Write Your First Page with rsx!",
        lede_key: "book.l2.lede",
        lede_en: "A web page in Yav is just an async Rust function returning HtmlPage. Inside rsx! { ... }, you write normal HTML tags right inside your Rust code.",
        s1_t_key: "book.l2.s1_t",
        s1_t_en: "Define an async page",
        s1_d_key: "book.l2.s1_d",
        s1_d_en: "Every route handler returns HtmlPage, giving the browser a <title> and HTML body.",
        s2_t_key: "book.l2.s2_t",
        s2_t_en: "Write HTML in rsx!",
        s2_d_key: "book.l2.s2_d",
        s2_d_en: "Inside rsx! { ... }, write headings <h1>, paragraphs <p>, or UI buttons like <Button>.",
        s3_t_key: "book.l2.s3_t",
        s3_t_en: "Zero JS by default",
        s3_d_key: "book.l2.s3_d",
        s3_d_en: "Rust turns rsx! into fast server HTML directly — the browser gets a finished page right away.",
        p1_key: "book.l2.p1",
        p1_en: "Hello World",
        p1_code: L2_DEF,
        p2_key: "book.l2.p2",
        p2_en: "Custom card",
        p2_code: L2_ALT,
        tip_d_key: "book.l2.tip_d",
        tip_d_en: "Try switching to \"Edit code\", changing \"Hello, Yav!\" to your own name, and pressing Run ».",
        starter_code: L2_DEF,
        ex_q_key: "book.l2.ex_q",
        ex_q_en: "Which macro lets you write HTML tags directly inside Rust code?",
        ex_before: "let page = ",
        ex_placeholder: "macro!",
        ex_after: " { <h1>\"Hi\"</h1> };",
        ex_answers: "rsx!",
        ex_hint_key: "book.l2.ex_hint",
        ex_hint_en: "Hint: three letters plus ! (rsx!).",
    },
    LessonSpec {
        idx: 3,
        slug: "rsx",
        mode: "rsx",
        filename: "src/routes/profile.rs",
        mod_key: "book.l3.mod",
        mod_en: "Part 1 · Start Here",
        title_key: "book.l3.title",
        title_en: "Show Rust Variables & Keep Text Safe",
        lede_key: "book.l3.lede",
        lede_en: "Put any Rust variable inside curly braces {name} to show it on the page. Yav automatically makes text safe so nobody can inject malicious scripts.",
        s1_t_key: "book.l3.s1_t",
        s1_t_en: "Wrap variables in {...}",
        s1_d_key: "book.l3.s1_d",
        s1_d_en: "Write <h3>{user_name}</h3> or href={docs_url} to plug Rust values right into markup.",
        s2_t_key: "book.l3.s2_t",
        s2_t_en: "Use normal attributes",
        s2_d_key: "book.l3.s2_d",
        s2_d_en: "Both quoted strings \"/docs\" and curly expressions {docs_url} work inside tags.",
        s3_t_key: "book.l3.s3_t",
        s3_t_en: "Built-in XSS guard",
        s3_d_key: "book.l3.s3_d",
        s3_d_en: "If user_name holds <script>, Yav displays it harmlessly as text instead of running it.",
        p1_key: "book.l3.p1",
        p1_en: "Normal profile",
        p1_code: L3_DEF,
        p2_key: "book.l3.p2",
        p2_en: "Test XSS (<script>)",
        p2_code: L3_XSS,
        tip_d_key: "book.l3.tip_d",
        tip_d_en: "Click \"Test XSS (<script>)\" above, then switch the right panel to \"HTML Output\" — you will see < safely converted to &lt;.",
        starter_code: L3_DEF,
        ex_q_key: "book.l3.ex_q",
        ex_q_en: "Fill in the braces to display the Rust variable name inside the <h1> tag:",
        ex_before: "<h1>",
        ex_placeholder: "{variable}",
        ex_after: "</h1>",
        ex_answers: "{name}",
        ex_hint_key: "book.l3.ex_hint",
        ex_hint_en: "Hint: wrap name in { and } ({name}).",
    },
    LessonSpec {
        idx: 4,
        slug: "if-else",
        mode: "rsx",
        filename: "src/components/nav.rs",
        mod_key: "book.l4.mod",
        mod_en: "Part 2 · Dynamic Pages",
        title_key: "book.l4.title",
        title_en: "Show or Hide Content with if / else",
        lede_key: "book.l4.lede",
        lede_en: "Show different content depending on a user's state using plain Rust if and else right inside rsx! — no awkward template attributes like v-if or ternaries.",
        s1_t_key: "book.l4.s1_t",
        s1_t_en: "Write normal Rust if",
        s1_d_key: "book.l4.s1_d",
        s1_d_en: "Place if is_admin { ... } cleanly between HTML elements inside rsx!.",
        s2_t_key: "book.l4.s2_t",
        s2_t_en: "Add an else block",
        s2_d_key: "book.l4.s2_d",
        s2_d_en: "Show a friendly fallback message or badge whenever the condition is false.",
        s3_t_key: "book.l4.s3_t",
        s3_t_en: "Clean HTML output",
        s3_d_key: "book.l4.s3_d",
        s3_d_en: "Only the active branch is sent to the browser — hidden branches stay completely out of the HTML.",
        p1_key: "book.l4.p1",
        p1_en: "Admin (true)",
        p1_code: L4_DEF,
        p2_key: "book.l4.p2",
        p2_en: "Guest (false)",
        p2_code: L4_GUEST,
        tip_d_key: "book.l4.tip_d",
        tip_d_en: "Click \"Guest (false)\" above to flip is_admin from true to false and watch both the Preview and HTML Output update immediately.",
        starter_code: L4_DEF,
        ex_q_key: "book.l4.ex_q",
        ex_q_en: "Which keyword provides the fallback HTML block when an if check is false?",
        ex_before: "if is_admin { <p>\"Yes\"</p> } ",
        ex_placeholder: "keyword",
        ex_after: " { <p>\"No\"</p> }",
        ex_answers: "else",
        ex_hint_key: "book.l4.ex_hint",
        ex_hint_en: "Hint: the 4-letter Rust keyword else.",
    },
    LessonSpec {
        idx: 5,
        slug: "loops",
        mode: "rsx",
        filename: "src/components/list.rs",
        mod_key: "book.l5.mod",
        mod_en: "Part 2 · Dynamic Pages",
        title_key: "book.l5.title",
        title_en: "Repeat HTML Items with for Loops",
        lede_key: "book.l5.lede",
        lede_en: "To turn an array or list of items into HTML elements, use a standard Rust for loop inside rsx!. No .map() chains or key warnings needed.",
        s1_t_key: "book.l5.s1_t",
        s1_t_en: "Iterate a slice or Vec",
        s1_d_key: "book.l5.s1_d",
        s1_d_en: "Write for step in steps.iter() { ... } right inside your <ul> or <div>.",
        s2_t_key: "book.l5.s2_t",
        s2_t_en: "Render each row",
        s2_d_key: "book.l5.s2_d",
        s2_d_en: "Inside the loop body, write <li>{*step}</li> to generate one list item per entry.",
        s3_t_key: "book.l5.s3_t",
        s3_t_en: "Group with fragments",
        s3_d_key: "book.l5.s3_d",
        s3_d_en: "Need to return two tags next to each other? Wrap them in <> ... </> with zero wrapper DOM node.",
        p1_key: "book.l5.p1",
        p1_en: "3 checklist steps",
        p1_code: L5_DEF,
        p2_key: "book.l5.p2",
        p2_en: "Add 4th step",
        p2_code: L5_FOUR,
        tip_d_key: "book.l5.tip_d",
        tip_d_en: "Try clicking \"Add 4th step\" or adding your own strings inside let steps = [...] to see the list grow automatically.",
        starter_code: L5_DEF,
        ex_q_key: "book.l5.ex_q",
        ex_q_en: "What two-character opening tag groups sibling elements in RSX without adding an extra HTML wrapper?",
        ex_before: "rsx! { ",
        ex_placeholder: "tag",
        ex_after: " <h1>\"A\"</h1><p>\"B\"</p> </> }",
        ex_answers: "<>",
        ex_hint_key: "book.l5.ex_hint",
        ex_hint_en: "Hint: <> (matched by </>).",
    },
    LessonSpec {
        idx: 6,
        slug: "components",
        mode: "sfc",
        filename: "src/components/PlanCard.yav",
        mod_key: "book.l6.mod",
        mod_en: "Part 2 · Dynamic Pages",
        title_key: "book.l6.title",
        title_en: "Create Reusable Components & .yav Files",
        lede_key: "book.l6.lede",
        lede_en: "Stop repeating the same card or alert markup. Turn it into a reusable component — either as a Rust #[component] function or a clean .yav file with scoped CSS.",
        s1_t_key: "book.l6.s1_t",
        s1_t_en: "Declare props at top",
        s1_d_key: "book.l6.s1_d",
        s1_d_en: "Set variables or inputs in the top --- header so each card can show a different title or tier.",
        s2_t_key: "book.l6.s2_t",
        s2_t_en: "Insert child content",
        s2_d_key: "book.l6.s2_d",
        s2_d_en: "Wherever you write <slot />, Yav injects whatever text or tags the caller passes inside the component.",
        s3_t_key: "book.l6.s3_t",
        s3_t_en: "Keep CSS isolated",
        s3_d_key: "book.l6.s3_d",
        s3_d_en: "Rules in <style scoped> only style this component, so classes never clash across your app.",
        p1_key: "book.l6.p1",
        p1_en: "Starter Card",
        p1_code: L6_DEF,
        p2_key: "book.l6.p2",
        p2_en: "Pro Card",
        p2_code: L6_PRO,
        tip_d_key: "book.l6.tip_d",
        tip_d_en: "Yav deduplicates <style scoped> automatically — even if you render 50 <PlanCard /> boxes on a page, its CSS is emitted once.",
        starter_code: L6_DEF,
        ex_q_key: "book.l6.ex_q",
        ex_q_en: "Which tag inside a .yav template gets replaced by the component's nested child content?",
        ex_before: "<div class=\"card\">",
        ex_placeholder: "<tag />",
        ex_after: "</div>",
        ex_answers: "<slot />|<slot/>|<slot></slot>",
        ex_hint_key: "book.l6.ex_hint",
        ex_hint_en: "Hint: <slot />.",
    },
    LessonSpec {
        idx: 7,
        slug: "routing",
        mode: "routing",
        filename: "src/routes/users/_id_.rs",
        mod_key: "book.l7.mod",
        mod_en: "Part 3 · Routes & Data",
        title_key: "book.l7.title",
        title_en: "Turn Files Under src/routes/ Into URLs",
        lede_key: "book.l7.lede",
        lede_en: "There is no giant routing table to maintain. Put a file in src/routes/ and Yav maps its path directly to a URL — including dynamic IDs like /users/42.",
        s1_t_key: "book.l7.s1_t",
        s1_t_en: "Folder structure = URLs",
        s1_d_key: "book.l7.s1_d",
        s1_d_en: "src/routes/index.rs serves /, about.rs serves /about, and users/index.rs serves /users.",
        s2_t_key: "book.l7.s2_t",
        s2_t_en: "Dynamic params (_id_.rs)",
        s2_d_key: "book.l7.s2_d",
        s2_d_en: "Wrap a filename in underscores (_id_.rs) to capture /users/42 cleanly in Rust.",
        s3_t_key: "book.l7.s3_t",
        s3_t_en: "Loading & error screens",
        s3_d_key: "book.l7.s3_d",
        s3_d_en: "Drop loading.rs or error.rs in any folder to wrap routes with instant loading or 5xx fallbacks.",
        p1_key: "book.l7.p1",
        p1_en: "User #42",
        p1_code: L7_DEF,
        p2_key: "book.l7.p2",
        p2_en: "User #7 (Editor)",
        p2_code: L7_ALT,
        tip_d_key: "book.l7.tip_d",
        tip_d_en: "Use generated Routes::users_id(42) helpers to build links in Rust — if you rename a route later, the compiler catches broken links immediately.",
        starter_code: L7_DEF,
        ex_q_key: "book.l7.ex_q",
        ex_q_en: "Which special filename in a route folder shows a streaming loading screen while content loads?",
        ex_before: "src/routes/dashboard/",
        ex_placeholder: "filename",
        ex_after: " -> loading screen",
        ex_answers: "loading.rs|_loading.rs",
        ex_hint_key: "book.l7.ex_hint",
        ex_hint_en: "Hint: loading.rs.",
    },
    LessonSpec {
        idx: 8,
        slug: "forms",
        mode: "forms",
        filename: "src/routes/invite.rs",
        mod_key: "book.l8.mod",
        mod_en: "Part 3 · Routes & Data",
        title_key: "book.l8.title",
        title_en: "Accept & Validate Forms Safely",
        lede_key: "book.l8.lede",
        lede_en: "Handling user submissions can be tricky. Yav checks CSRF tokens automatically, validates fields into typed Rust structs, and keeps form values + errors intact on redirect.",
        s1_t_key: "book.l8.s1_t",
        s1_t_en: "Built-in CSRF shield",
        s1_d_key: "book.l8.s1_d",
        s1_d_en: "Include CsrfToken in your handler — requests without a matching token are rejected safely.",
        s2_t_key: "book.l8.s2_t",
        s2_t_en: "Preserve fields on error",
        s2_d_key: "book.l8.s2_d",
        s2_d_en: "redirect_with_errors keeps what the user typed so they don't have to re-fill a whole form.",
        s3_t_key: "book.l8.s3_t",
        s3_t_en: "Refresh session on login",
        s3_d_key: "book.l8.s3_d",
        s3_d_en: "Call session.rotate_id() when a user signs in so old session IDs can never be hijacked.",
        p1_key: "book.l8.p1",
        p1_en: "Try valid email ->",
        p1_code: L8_DEF,
        p2_key: "book.l8.p2",
        p2_en: "Show error demo ->",
        p2_code: L8_ALT,
        tip_d_key: "book.l8.tip_d",
        tip_d_en: "Try submitting the form right inside the Preview panel — leave out @ to trigger aria-invalid, then enter a valid address.",
        starter_code: L8_DEF,
        ex_q_key: "book.l8.ex_q",
        ex_q_en: "Which Session method refreshes the session ID when a user logs in?",
        ex_before: "session.",
        ex_placeholder: "method()",
        ex_after: ";",
        ex_answers: "rotate_id()|rotate_id",
        ex_hint_key: "book.l8.ex_hint",
        ex_hint_en: "Hint: rotate_id().",
    },
    LessonSpec {
        idx: 9,
        slug: "orm",
        mode: "orm",
        filename: "src/models/task.rs",
        mod_key: "book.l9.mod",
        mod_en: "Part 3 · Routes & Data",
        title_key: "book.l9.title",
        title_en: "Describe Database Tables as Rust Structs",
        lede_key: "book.l9.lede",
        lede_en: "No need to hand-write CREATE TABLE SQL or install external migration CLIs. Add #[derive(Model)] to a Rust struct and Yav creates the SQL schema and typed queries for you.",
        s1_t_key: "book.l9.s1_t",
        s1_t_en: "Name your SQL table",
        s1_d_key: "book.l9.s1_d",
        s1_d_en: "Put #[derive(Model)] and #[table(\"tasks\")] right above your struct definition.",
        s2_t_key: "book.l9.s2_t",
        s2_t_en: "Mark keys & links",
        s2_d_key: "book.l9.s2_d",
        s2_d_en: "#[primary_key], #[unique], and #[belongs_to(User)] tell SQLite/PostgreSQL how rows connect.",
        s3_t_key: "book.l9.s3_t",
        s3_t_en: "Auto-generate SQL diffs",
        s3_d_key: "book.l9.s3_d",
        s3_d_en: "Run yav db diff to compare your structs against the live database and generate safe SQL.",
        p1_key: "book.l9.p1",
        p1_en: "Basic Task struct",
        p1_code: L9_DEF,
        p2_key: "book.l9.p2",
        p2_en: "Add priority: i32",
        p2_code: L9_PRI,
        tip_d_key: "book.l9.tip_d",
        tip_d_en: "Click \"Add priority: i32\" above and look at the Preview panel — it immediately includes priority INTEGER NOT NULL in the SQL.",
        starter_code: L9_DEF,
        ex_q_key: "book.l9.ex_q",
        ex_q_en: "Which derive macro turns a Rust struct into a Yav database model with auto-migrations?",
        ex_before: "#[derive(",
        ex_placeholder: "Macro",
        ex_after: ")]",
        ex_answers: "Model",
        ex_hint_key: "book.l9.ex_hint",
        ex_hint_en: "Hint: Model.",
    },
    LessonSpec {
        idx: 10,
        slug: "microactions",
        mode: "micro",
        filename: "src/components/filter.rs",
        mod_key: "book.l10.mod",
        mod_en: "Part 4 · Polish & Deploy",
        title_key: "book.l10.title",
        title_en: "Open Panels & Filter Lists Using HTML Attributes",
        lede_key: "book.l10.lede",
        lede_en: "Need a button that toggles a panel or a search box that filters items as you type? Add a yav:* attribute in your HTML — Yav handles the click and keyboard logic for you.",
        s1_t_key: "book.l10.s1_t",
        s1_t_en: "Toggle any ID",
        s1_d_key: "book.l10.s1_d",
        s1_d_en: "Add yav:toggle=\"#panel\" on a button to show or hide #panel on click with proper ARIA state.",
        s2_t_key: "book.l10.s2_t",
        s2_t_en: "Live list search",
        s2_d_key: "book.l10.s2_d",
        s2_d_en: "Put yav:filter-target=\".api-row\" on an <input> to hide rows that don't match what you type.",
        s3_t_key: "book.l10.s3_t",
        s3_t_en: "Loaded only if needed",
        s3_d_key: "book.l10.s3_d",
        s3_d_en: "Pages that don't use yav:* attributes ship 0 bytes of JavaScript (yav check --zero-js verifies it).",
        p1_key: "book.l10.p1",
        p1_en: "Interactive demo",
        p1_code: L10_DEF,
        p2_key: "book.l10.p2",
        p2_en: "Toggle secret ->",
        p2_code: L10_ALT,
        tip_d_key: "book.l10.tip_d",
        tip_d_en: "Type \"users\" in the search box or click \"Toggle API Key\" inside the Preview panel to test yav:* behavior live.",
        starter_code: L10_DEF,
        ex_q_key: "book.l10.ex_q",
        ex_q_en: "Which attribute turns a button into an automatic show/hide toggle for #panel?",
        ex_before: "<button ",
        ex_placeholder: "yav:...",
        ex_after: "=\"#panel\">\"Open\"</button>",
        ex_answers: "yav:toggle",
        ex_hint_key: "book.l10.ex_hint",
        ex_hint_en: "Hint: yav:toggle.",
    },
    LessonSpec {
        idx: 11,
        slug: "ui-motion",
        mode: "ui",
        filename: "src/components/stats.rs",
        mod_key: "book.l11.mod",
        mod_en: "Part 4 · Polish & Deploy",
        title_key: "book.l11.title",
        title_en: "Drop In Built-In Cards, Meters & Badges",
        lede_key: "book.l11.lede",
        lede_en: "Yav comes with 117+ styled components out of the box. Import them directly inside rsx! or copy any component into your own folder with yav add so you can customize every class.",
        s1_t_key: "book.l11.s1_t",
        s1_t_en: "Use UI tags directly",
        s1_d_key: "book.l11.s1_d",
        s1_d_en: "Write <StatCard />, <QuotaBar />, or <Badge /> in rsx! without installing any UI library.",
        s2_t_key: "book.l11.s2_t",
        s2_t_en: "Update props cleanly",
        s2_d_key: "book.l11.s2_d",
        s2_d_en: "Change numbers, percentages (pct={28}), or color variants right inside Rust.",
        s3_t_key: "book.l11.s3_t",
        s3_t_en: "Customize with yav add",
        s3_d_key: "book.l11.s3_d",
        s3_d_en: "Run yav add button to copy clean RSX component files into src/components/.",
        p1_key: "book.l11.p1",
        p1_en: "Healthy (28%)",
        p1_code: L11_DEF,
        p2_key: "book.l11.p2",
        p2_en: "High load (88%)",
        p2_code: L11_HIGH,
        tip_d_key: "book.l11.tip_d",
        tip_d_en: "Try clicking \"High load (88%)\" or editing pct={28} in \"Edit code\" to watch the QuotaBar meter fill up.",
        starter_code: L11_DEF,
        ex_q_key: "book.l11.ex_q",
        ex_q_en: "Which CLI command copies a built-in UI component file into your own src/components/ folder?",
        ex_before: "yav ",
        ex_placeholder: "cmd",
        ex_after: " button",
        ex_answers: "add",
        ex_hint_key: "book.l11.ex_hint",
        ex_hint_en: "Hint: add (used like yav add button).",
    },
    LessonSpec {
        idx: 12,
        slug: "themes-export",
        mode: "theme",
        filename: "dist/ & package.yavml",
        mod_key: "book.l12.mod",
        mod_en: "Part 4 · Polish & Deploy",
        title_key: "book.l12.title",
        title_en: "Switch Themes & Export Your Finished App",
        lede_key: "book.l12.lede",
        lede_en: "Once your pages look great, Yav lets visitors pick from 8 themes with zero reload flicker and exports your site into clean HTML + CSS files ready for any web host or CDN.",
        s1_t_key: "book.l12.s1_t",
        s1_t_en: "8 themes, zero flash",
        s1_d_key: "book.l12.s1_d",
        s1_d_en: "Drop in <ThemeSelector /> and Yav applies theme colors before the browser paints the page.",
        s2_t_key: "book.l12.s2_t",
        s2_t_en: "Export static HTML",
        s2_d_key: "book.l12.s2_d",
        s2_d_en: "yav export --output dist saves pre-rendered HTML pages, CSS, and sitemap.xml to dist/.",
        s3_t_key: "book.l12.s3_t",
        s3_t_en: "Deploy anywhere",
        s3_d_key: "book.l12.s3_d",
        s3_d_en: "Upload dist/ to Cloudflare, Netlify, or GitHub Pages — or run the compiled Rust server binary.",
        p1_key: "book.l12.p1",
        p1_en: "Editorial (Dark)",
        p1_code: L12_DEF,
        p2_key: "book.l12.p2",
        p2_en: "Nordic Paper (Light)",
        p2_code: L12_LIGHT,
        tip_d_key: "book.l12.tip_d",
        tip_d_en: "Click the theme cards in the Preview panel on the right to preview dark and light palettes live.",
        starter_code: L12_DEF,
        ex_q_key: "book.l12.ex_q",
        ex_q_en: "Which CLI command saves your whole app as static HTML files inside dist/?",
        ex_before: "$ ",
        ex_placeholder: "command",
        ex_after: " --output dist",
        ex_answers: "yav export",
        ex_hint_key: "book.l12.ex_hint",
        ex_hint_en: "Hint: yav export.",
    },
];

fn escape_html(s: &str) -> String {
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

/// Highlights Rust / RSX / .yav / CLI lines using the exact .token-* classes from app.css.
fn highlight_line(line: &str, mode: &str) -> String {
    let trimmed = line.trim_start();
    if mode == "cli" {
        if trimmed.starts_with('#') {
            return format!("<span class=\"token-comment\">{}</span>", escape_html(line));
        }
        if trimmed.is_empty() {
            return String::new();
        }
        let mut out = String::from("<span class=\"text-oxide\">$ </span>");
        let mut first = true;
        for part in line.split(' ') {
            if !first {
                out.push(' ');
            }
            first = false;
            if part.starts_with("--") {
                out.push_str("<span class=\"token-attr\">");
                out.push_str(&escape_html(part));
                out.push_str("</span>");
            } else if matches!(part, "cargo" | "install" | "yav" | "new" | "dev" | "cd" | "&&") {
                out.push_str("<span class=\"token-keyword\">");
                out.push_str(&escape_html(part));
                out.push_str("</span>");
            } else {
                out.push_str(&escape_html(part));
            }
        }
        return out;
    }

    if trimmed.starts_with("//") {
        return format!("<span class=\"token-comment\">{}</span>", escape_html(line));
    }
    if trimmed == "---" {
        return "<span class=\"token-macro\">---</span>".to_string();
    }
    if trimmed.starts_with("#[") {
        return format!("<span class=\"token-macro\">{}</span>", escape_html(line));
    }

    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut out = String::new();

    while i < len {
        let ch = bytes[i] as char;

        // Trailing inline comment
        if ch == '/' && i + 1 < len && bytes[i + 1] == b'/' {
            out.push_str("<span class=\"token-comment\">");
            out.push_str(&escape_html(&line[i..]));
            out.push_str("</span>");
            break;
        }

        // Quoted string literal
        if ch == '"' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push_str("<span class=\"token-string\">");
            out.push_str(&escape_html(&line[start..i]));
            out.push_str("</span>");
            continue;
        }

        // HTML / RSX tags (</tag, <Tag, />, >)
        if ch == '<' && i + 1 < len && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'/' || bytes[i + 1] == b'>') {
            if bytes[i + 1] == b'>' {
                out.push_str("<span class=\"token-tag\">&lt;&gt;</span>");
                i += 2;
                continue;
            }
            let start = i;
            i += 1;
            if i < len && bytes[i] == b'/' {
                i += 1;
                if i < len && bytes[i] == b'>' {
                    out.push_str("<span class=\"token-tag\">&lt;/&gt;</span>");
                    i += 1;
                    continue;
                }
            }
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'-') {
                i += 1;
            }
            let tag_text = &line[start..i];
            let is_comp = tag_text.trim_start_matches(['<', '/']).chars().next().is_some_and(|c| c.is_ascii_uppercase());
            let cls = if is_comp { "token-type" } else { "token-tag" };
            out.push_str(&format!("<span class=\"{cls}\">{}</span>", escape_html(tag_text)));
            continue;
        }

        if (ch == '/' && i + 1 < len && bytes[i + 1] == b'>') || ch == '>' {
            if ch == '/' {
                out.push_str("<span class=\"token-tag\">/&gt;</span>");
                i += 2;
            } else {
                out.push_str("<span class=\"token-tag\">&gt;</span>");
                i += 1;
            }
            continue;
        }

        // Identifiers, keywords, attributes, macros
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b':') {
                i += 1;
            }
            // Check macro !
            if i < len && bytes[i] == b'!' {
                i += 1;
                out.push_str("<span class=\"token-macro\">");
                out.push_str(&escape_html(&line[start..i]));
                out.push_str("</span>");
                continue;
            }
            let ident = &line[start..i];
            // Check HTML attribute ident=
            if i < len && bytes[i] == b'=' {
                out.push_str("<span class=\"token-attr\">");
                out.push_str(&escape_html(ident));
                out.push_str("</span>");
                continue;
            }
            if matches!(
                ident,
                "use" | "pub" | "async" | "fn" | "let" | "mut" | "if" | "else" | "for" | "in" | "struct"
            ) {
                out.push_str("<span class=\"token-keyword\">");
                out.push_str(&escape_html(ident));
                out.push_str("</span>");
            } else if matches!(ident, "true" | "false") {
                out.push_str("<span class=\"token-bool\">");
                out.push_str(&escape_html(ident));
                out.push_str("</span>");
            } else if matches!(
                ident,
                "HtmlPage"
                    | "String"
                    | "i64"
                    | "i32"
                    | "Session"
                    | "CsrfToken"
                    | "ValidatedForm"
                    | "InviteInput"
                    | "ActionResponse"
                    | "Task"
                    | "User"
                    | "Model"
                    | "Routes"
            ) {
                out.push_str("<span class=\"token-type\">");
                out.push_str(&escape_html(ident));
                out.push_str("</span>");
            } else {
                out.push_str(&escape_html(ident));
            }
            continue;
        }

        // Numeric literal
        if ch.is_ascii_digit() {
            let start = i;
            while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            out.push_str("<span class=\"token-num\">");
            out.push_str(&escape_html(&line[start..i]));
            out.push_str("</span>");
            continue;
        }

        out.push_str(&escape_html(&line[i..i + 1]));
        i += 1;
    }

    out
}

fn render_code_pane_content(code: &str, mode: &str) -> (String, String) {
    let lines: Vec<&str> = code.split('\n').collect();
    let mut gutter = String::new();
    let mut html_lines = String::new();
    for (idx, line) in lines.iter().enumerate() {
        if idx > 0 {
            gutter.push('\n');
            html_lines.push('\n');
        }
        gutter.push_str(&format!("{:02}", idx + 1));
        html_lines.push_str(&highlight_line(line, mode));
    }
    (gutter, html_lines)
}

fn render_prev_next(idx: usize) -> Node {
    let has_prev = idx > 1;
    let has_next = idx < LESSONS.len();
    let prev_id = idx.saturating_sub(1);
    let next_id = idx + 1;

    rsx! {
        <div class="flex items-center justify-between gap-3 py-3 border-y border-rule font-mono text-xs">
            if has_prev {
                <button
                    type="button"
                    onclick={format!("window.selectBookLesson({prev_id})")}
                    class="btn btn-sm btn-line cursor-pointer"
                    data-i18n="book.nav.prev"
                >
                    "« Previous"
                </button>
            } else {
                <span class="px-3 py-1.5 text-faint border border-rule/50 opacity-40 select-none" data-i18n="book.nav.prev">
                    "« Previous"
                </span>
            }

            <span class="text-dim hidden sm:inline font-mono text-[11px]">
                {format!("Lesson {idx:02} / 12")}
            </span>

            if has_next {
                <button
                    type="button"
                    onclick={format!("window.selectBookLesson({next_id})")}
                    class="btn btn-sm btn-oxide cursor-pointer"
                    data-i18n="book.nav.next"
                >
                    "Next Lesson »"
                </button>
            } else {
                <span class="px-3 py-1.5 bg-[#9cc69b]/10 text-[#9cc69b] border border-[#9cc69b]/30 font-semibold" data-i18n="book.nav.complete">
                    "All 12 Complete ✓"
                </span>
            }
        </div>
    }
}

pub fn render_lesson(lesson: &LessonSpec) -> Node {
    let idx = lesson.idx;
    let hidden_cls = if idx == 1 {
        "book-lesson space-y-7"
    } else {
        "book-lesson hidden space-y-7"
    };

    let (gutter_str, highlighted_str) = render_code_pane_content(lesson.starter_code, lesson.mode);

    let editor_id = format!("book-code-{idx}");
    let syn_pane_id = format!("book-syn-pane-{idx}");
    let edit_pane_id = format!("book-edit-pane-{idx}");
    let syn_tab_id = format!("book-tab-syn-{idx}");
    let edit_tab_id = format!("book-tab-edit-{idx}");
    let gutter_id = format!("book-gutter-{idx}");
    let lines_id = format!("book-lines-{idx}");
    let res_view_id = format!("book-res-view-{idx}");
    let iframe_id = format!("book-iframe-{idx}");
    let br_title_id = format!("book-br-title-{idx}");
    let br_url_id = format!("book-br-url-{idx}");
    let br_reload_id = format!("book-br-reload-{idx}");
    let html_view_id = format!("book-html-view-{idx}");
    let res_tab_id = format!("book-res-tab-{idx}");
    let html_tab_id = format!("book-html-tab-{idx}");
    let run_time_id = format!("book-rt-{idx}");
    let run_btn_id = format!("book-run-btn-{idx}");
    let ex_input_id = format!("book-ex-input-{idx}");
    let ex_fb_id = format!("book-ex-fb-{idx}");
    let ex_hint_id = format!("book-ex-hint-{idx}");
    let code_bg = if lesson.mode == "cli" {
        "flex flex-1 bg-[#070709] min-h-[380px]"
    } else {
        "flex flex-1 bg-[#0b0b0d] min-h-[380px]"
    };

    rsx! {
        <section id={format!("lesson-{idx}")} data-lesson-idx={idx.to_string()} data-lesson-slug={lesson.slug} data-lesson-mode={lesson.mode} class={hidden_cls}>
            // Lesson Header
            <div class="space-y-3.5">
                <div class="sec-head">
                    <span class="n">{format!("{idx:02}")}</span>
                    <span class="t" data-i18n={lesson.mod_key}>{lesson.mod_en}</span>
                    <span class="sec-rule"></span>
                    <span class="r">{lesson.slug}</span>
                </div>
                <h2 class="text-[26px] sm:text-[34px] font-bold text-paper tracking-[-0.03em] leading-tight" data-i18n={lesson.title_key}>
                    {lesson.title_en}
                </h2>
                <p class="text-mute text-[15.5px] leading-relaxed" data-i18n={lesson.lede_key}>
                    {lesson.lede_en}
                </p>
            </div>

            // Step-by-step plain-language breakdown matching Editorial Blueprint .cells
            <div class="space-y-2.5">
                <div class="label text-[10.5px] text-dim font-mono uppercase tracking-wider flex items-center gap-2">
                    <span class="text-oxide">"→"</span>
                    <span data-i18n="book.steps.heading">"HOW THIS CODE WORKS · STEP BY STEP"</span>
                </div>
                <div class="cells grid-cols-1 md:grid-cols-3 bg-ink-2">
                    <div class="p-4 sm:p-5 space-y-1.5">
                        <div class="font-mono text-[11px] text-oxide">"01"</div>
                        <h3 class="text-[14px] font-semibold text-paper" data-i18n={lesson.s1_t_key}>{lesson.s1_t_en}</h3>
                        <p class="text-[12.5px] text-mute leading-relaxed" data-i18n={lesson.s1_d_key}>{lesson.s1_d_en}</p>
                    </div>
                    <div class="p-4 sm:p-5 space-y-1.5">
                        <div class="font-mono text-[11px] text-oxide">"02"</div>
                        <h3 class="text-[14px] font-semibold text-paper" data-i18n={lesson.s2_t_key}>{lesson.s2_t_en}</h3>
                        <p class="text-[12.5px] text-mute leading-relaxed" data-i18n={lesson.s2_d_key}>{lesson.s2_d_en}</p>
                    </div>
                    <div class="p-4 sm:p-5 space-y-1.5">
                        <div class="font-mono text-[11px] text-oxide">"03"</div>
                        <h3 class="text-[14px] font-semibold text-paper" data-i18n={lesson.s3_t_key}>{lesson.s3_t_en}</h3>
                        <p class="text-[12.5px] text-mute leading-relaxed" data-i18n={lesson.s3_d_key}>{lesson.s3_d_en}</p>
                    </div>
                </div>
            </div>

            // Interactive Code & Result Window — IDENTICAL .ide-window styling to Docs & HomeStudio
            <div class="ide-window">
                <div class="ide-head !h-auto flex-col sm:flex-row sm:!h-[38px] !items-stretch sm:!items-center justify-between !p-0">
                    <div class="flex items-stretch h-[38px] border-b sm:border-b-0 border-rule min-w-0">
                        <button
                            id={syn_tab_id}
                            type="button"
                            onclick={format!("window.switchBookCodeMode({idx}, 'view')")}
                            class="ide-tab-btn active flex-1 sm:flex-initial justify-center truncate"
                        >
                            if lesson.mode == "cli" {
                                {render_icon("terminal", IconSize::Sm, Some("w-3.5 h-3.5 text-oxide shrink-0"), None)}
                            } else {
                                {render_icon("code", IconSize::Sm, Some("w-3.5 h-3.5 text-oxide shrink-0"), None)}
                            }
                            <span class="truncate">{lesson.filename}</span>
                        </button>
                        <button
                            id={edit_tab_id}
                            type="button"
                            onclick={format!("window.switchBookCodeMode({idx}, 'edit')")}
                            class="ide-tab-btn flex-1 sm:flex-initial justify-center"
                        >
                            {render_icon("file-text", IconSize::Sm, Some("w-3 h-3 text-oxide shrink-0"), None)}
                            <span data-i18n="book.tryit.tab_edit">"Edit code"</span>
                        </button>
                    </div>

                    <div class="flex items-center justify-end gap-2 px-3 py-1.5 sm:py-0 sm:pr-2.5 shrink-0">
                        <button
                            type="button"
                            onclick={format!("window.copyBookCode({idx}, this)")}
                            class="text-dim hover:text-oxide transition-colors cursor-pointer text-[11px] flex items-center gap-1.5 font-mono px-2 py-1"
                        >
                            {render_icon("copy", IconSize::Sm, Some("w-3 h-3 text-oxide"), None)}
                            <span data-copy-label="" data-i18n="common.copy" class="text-oxide font-medium">"copy"</span>
                        </button>
                        <button
                            type="button"
                            onclick={format!("window.resetBookCode({idx})")}
                            class="text-dim hover:text-paper transition-colors cursor-pointer text-[11px] font-mono px-2 py-1"
                            data-i18n="book.tryit.reset"
                        >
                            "Reset"
                        </button>
                        <button
                            id={run_btn_id}
                            type="button"
                            onclick={format!("window.runBookLesson({idx}, true)")}
                            class="btn btn-sm btn-oxide !h-7 !px-3 !text-[11px] font-mono cursor-pointer"
                            data-i18n="book.tryit.run"
                        >
                            "Run »"
                        </button>
                    </div>
                </div>

                // Exact 50 / 50 Split Workspace: `TRY:` (left) sits on the exact same line as `Preview | HTML Output` (right)
                <div class="grid grid-cols-1 lg:grid-cols-2 divide-y lg:divide-y-0 lg:divide-x divide-rule">
                    // Left 50%: Try Presets Strip + Code Pane (Syntax or Editable)
                    <div class="flex flex-col min-w-0">
                        <div class="px-3.5 min-h-[42px] py-1.5 border-b border-rule bg-[#0e0e11] flex flex-wrap items-center gap-2 font-mono text-[11px]">
                            <span class="text-dim uppercase tracking-wider text-[10px]" data-i18n="book.tryit.try_lbl">"Try:"</span>
                            <button
                                type="button"
                                data-preset-code={lesson.p1_code}
                                onclick={format!("window.applyBookPreset({idx}, this)")}
                                class="px-2.5 py-0.5 border border-rule-2 bg-ink-2 text-paper-2 hover:border-oxide hover:text-paper transition-colors cursor-pointer"
                                data-i18n={lesson.p1_key}
                            >
                                {lesson.p1_en}
                            </button>
                            <button
                                type="button"
                                data-preset-code={lesson.p2_code}
                                onclick={format!("window.applyBookPreset({idx}, this)")}
                                class="px-2.5 py-0.5 border border-rule-2 bg-ink-2 text-paper-2 hover:border-oxide hover:text-paper transition-colors cursor-pointer"
                                data-i18n={lesson.p2_key}
                            >
                                {lesson.p2_en}
                            </button>
                        </div>

                        <div id={syn_pane_id} class={code_bg}>
                            <div id={gutter_id} class="select-none text-right pr-3 text-faint border-r border-rule font-mono text-[13px] leading-[1.75] py-4 pl-3 whitespace-pre">
                                {Node::raw(gutter_str)}
                            </div>
                            <pre class="code flex-1 pl-3.5 pr-4 py-4 overflow-x-auto text-[13px] leading-[1.75] m-0">
                                <code id={lines_id}>{Node::raw(highlighted_str)}</code>
                            </pre>
                        </div>

                        <div id={edit_pane_id} class="hidden flex-1 flex-col bg-[#080809] min-h-[380px]">
                            <textarea
                                id={editor_id}
                                data-default={lesson.starter_code}
                                spellcheck="false"
                                rows="14"
                                onkeydown={format!("window.handleBookEditorKey(event, {idx})")}
                                class="w-full flex-1 bg-[#080809] text-paper font-mono text-[13px] leading-[1.75] p-4 outline-none resize-y min-h-[344px] selection:bg-oxide/30"
                            >{lesson.starter_code}</textarea>
                            <div class="px-4 py-1.5 border-t border-rule text-[10.5px] font-mono text-dim bg-ink" data-i18n="book.tryit.edit_hint">
                                "Edit any variable or text above, then press Run » (or Ctrl+Enter)"
                            </div>
                        </div>
                    </div>

                    // Right 50%: Preview | HTML Output Tabs (same line as TRY:) + Real Browser Viewport
                    <div class="bg-sunk flex flex-col min-w-0">
                        <div class="px-3.5 h-[42px] border-b border-rule flex items-center justify-between bg-[#101012] font-mono text-[11px]">
                            <div class="flex items-center gap-3 h-full">
                                <button
                                    id={res_tab_id}
                                    type="button"
                                    onclick={format!("window.switchBookResultTab({idx}, 'res')")}
                                    class="h-full px-1 border-b-2 border-oxide text-paper font-medium cursor-pointer"
                                    data-i18n="book.tryit.tab_res"
                                >
                                    "Preview"
                                </button>
                                <button
                                    id={html_tab_id}
                                    type="button"
                                    onclick={format!("window.switchBookResultTab({idx}, 'html')")}
                                    class="h-full px-1 border-b-2 border-transparent text-dim hover:text-paper cursor-pointer"
                                    data-i18n="book.tryit.tab_html"
                                >
                                    "HTML Output"
                                </button>
                            </div>
                            <span id={run_time_id} class="text-[10.5px] font-mono text-[#9cc69b]">"SSR · 0.04ms"</span>
                        </div>

                        <div id={res_view_id} class="flex-1 flex flex-col min-h-[380px] bg-white">
                            // Real Browser Chrome Header (Window Dots + Dynamic <title> Tab + Live URL Bar)
                            <div class="bg-[#18181b] border-b border-rule px-3 py-2 space-y-2 select-none">
                                <div class="flex items-center gap-3">
                                    <div class="flex items-center gap-1.5 shrink-0">
                                        <span class="w-2.5 h-2.5 rounded-full bg-[#e0592f]/80 inline-block"></span>
                                        <span class="w-2.5 h-2.5 rounded-full bg-[#eab308]/80 inline-block"></span>
                                        <span class="w-2.5 h-2.5 rounded-full bg-[#9cc69b]/80 inline-block"></span>
                                    </div>
                                    <div class="flex items-center gap-1.5 px-2.5 py-0.5 bg-[#0b0b0d] border border-rule rounded-t text-[10.5px] font-mono text-paper max-w-[220px] truncate">
                                        <span class="w-1.5 h-1.5 rounded-full bg-[#e0592f] inline-block shrink-0"></span>
                                        <span id={br_title_id} class="truncate">"Yav App"</span>
                                    </div>
                                </div>
                                <div class="flex items-center gap-2">
                                    <button
                                        id={br_reload_id}
                                        type="button"
                                        onclick={format!("window.runBookLesson({idx}, true)")}
                                        title="Reload preview"
                                        class="text-dim hover:text-paper transition-transform duration-300 cursor-pointer text-xs font-mono px-1"
                                    >
                                        "↻"
                                    </button>
                                    <div class="flex-1 bg-[#0b0b0d] border border-rule rounded px-2.5 py-1 text-[11px] font-mono text-mute flex items-center gap-2 min-w-0">
                                        <span class="dot dot-ok shrink-0"></span>
                                        <span id={br_url_id} class="truncate">"http://127.0.0.1:3000/"</span>
                                    </div>
                                </div>
                            </div>
                            <iframe
                                id={iframe_id}
                                title="Browser preview"
                                sandbox="allow-scripts allow-forms"
                                class="w-full flex-1 bg-white min-h-[310px] border-0"
                            ></iframe>
                        </div>

                        <pre id={html_view_id} class="hidden flex-1 p-4 min-h-[380px] overflow-auto font-mono text-[12px] leading-relaxed text-[#9cc69b] bg-[#070709] whitespace-pre-wrap break-all m-0"></pre>
                    </div>
                </div>

                <div class="ide-status">
                    <span data-i18n="book.tryit.safe_bar">"Auto-escaped HTML · Zero Client JS"</span>
                    <span class="flex items-center gap-1.5">
                        <span class="dot dot-ok"></span>
                        <span>"HTTP 200 OK"</span>
                    </span>
                </div>
            </div>

            // Single concise tip alert matching Docs .alert-box
            <div class="alert-box alert-oxide items-start text-[13.5px] leading-relaxed text-paper-2">
                {render_icon("sparkles", IconSize::Sm, Some("w-4 h-4 text-oxide shrink-0 mt-0.5"), None)}
                <p data-i18n={lesson.tip_d_key}>{lesson.tip_d_en}</p>
            </div>

            // Friendly Quick Check Exercise
            <div class="plate p-5 sm:p-6 bg-ink-2 space-y-4">
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <span class="label label-oxide font-mono font-semibold" data-i18n="book.ex.badge">"QUICK CHECK"</span>
                    <span class="text-[11px] font-mono text-dim">{format!("Lesson {idx:02} / 12")}</span>
                </div>

                <p class="text-[15px] text-paper font-medium" data-i18n={lesson.ex_q_key}>
                    {lesson.ex_q_en}
                </p>

                <div class="p-4 bg-[#070709] border border-rule font-mono text-[13px] text-paper-2 flex flex-wrap items-center gap-1.5 overflow-x-auto">
                    <span class="text-mute whitespace-pre">{lesson.ex_before}</span>
                    <input
                        id={ex_input_id}
                        type="text"
                        placeholder={lesson.ex_placeholder}
                        data-expected={lesson.ex_answers}
                        onkeydown={format!("if(event.key==='Enter') window.checkBookExercise({idx})")}
                        class="bg-ink-2 border border-rule-2 focus:border-oxide px-2.5 py-1 text-[13px] font-mono text-paper outline-none w-36 sm:w-44 transition-colors"
                    />
                    <span class="text-mute whitespace-pre">{lesson.ex_after}</span>
                </div>

                <div class="flex flex-wrap items-center gap-3">
                    <button
                        type="button"
                        onclick={format!("window.checkBookExercise({idx})")}
                        class="btn btn-sm btn-oxide font-mono cursor-pointer"
                        data-i18n="book.ex.submit"
                    >
                        "Check Answer »"
                    </button>
                    <button
                        type="button"
                        onclick={format!("window.showBookAnswer({idx})")}
                        class="btn btn-sm btn-line font-mono cursor-pointer"
                        data-i18n="book.ex.show_ans"
                    >
                        "Show Answer"
                    </button>
                    <span id={ex_fb_id} class="text-xs font-mono"></span>
                </div>

                <p id={ex_hint_id} class="hidden text-xs font-mono text-oxide" data-i18n={lesson.ex_hint_key}>
                    {lesson.ex_hint_en}
                </p>
            </div>

            // Bottom Navigation Bar
            {render_prev_next(idx)}
        </section>
    }
}

#[component]
pub fn BookLessons() -> Node {
    rsx! {
        <div class="space-y-8">
            for lesson in LESSONS.iter() {
                {render_lesson(lesson)}
            }
        </div>
    }
}
