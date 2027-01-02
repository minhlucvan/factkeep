# 03 — Content & SEO: Kepcove 0.6 → 1.0

**Ngày:** 01/01/2027. **Trạng thái:** kế hoạch cho owner duyệt, chưa công bố. **Nền tảng:** định vị/claim/ICP ở [00-marketing-plan.md](00-marketing-plan.md); copy website ở [01-website-copy.md](01-website-copy.md); kênh/launch ở [02-launch-playbook.md](02-launch-playbook.md).

> **Đa ngôn ngữ (cập nhật 01/01/2027 tối):** kế hoạch content/SEO dưới đây là **bản English**. Bản tiếng Việt (`/vi/`) theo [localization-plan.md](../strategy/localization-plan.md) L2 (0.8, hoặc 0.9 nếu thiếu người); cần nghiên cứu keyword tiếng Việt riêng, không dịch keyword máy móc; biên tập native + legal cho comparison/pricing/security; hreflang hai chiều; không claim "Vietnamese supported" trước gate L2. Chưa có lịch bài tiếng Việt chi tiết trong tài liệu này; owner chốt L-D1 (scope/timing/ngân sách) trước khi lập.

**Nguyên tắc:** mỗi bài chỉ claim tính năng đã ship tới version ghi trên bài; **không** dùng "Notion clone"/"AI-powered"/"autopilot" ở tiêu đề/hero; "Notion Agent alternative"/"open-source Notion Agent" chỉ cho SEO/comparison; mọi so sánh trung thực, có ngày kiểm chứng, nguồn, disclaimer và nêu điểm mạnh đối thủ; không bịa số, khách hàng hay case study; mọi số thị trường có URL + ngày hoặc ghi `[assumption]`. **SEO là kênh dài hạn (3-6 tháng), không phải kênh chính cho 0.7** — 0.7 dựa vào launch + cộng đồng + sales; content là nền cho 0.8-1.0.

---

## 1. Content pillars

| # | Pillar | Câu hỏi độc giả | Phân khúc | Funnel | Format chính | Bằng chứng/version | CTA |
|---|---|---|---|---|---|---|---|
| P1 | **Receipts: fact ledger & trust** | "Làm sao biết điều agent viết có đúng, từ đâu, ai duyệt? Sửa thì lịch sử ra sao?" | Solo builder, AI adopter, team lead | TOFU → MOFU | Essay, explainer, teardown, mini-eval | `[v0.4]` fact ledger, as-of, stale, approvals/mandates; `[v0.6]` quote-check; `[v0.7]` accepted-under-mandate | Self-host; beta; docs |
| P2 | **Agent teams at work** | "Agent team làm việc thật khác chatbot thế nào? Plan, task, lock, handoff, duyệt?" | Solo builder, team, agency | MOFU → BOFU | Tutorial, use-case demo, workflow teardown | `[v0.4]` tasks/plans/playbooks, agents as pages; `[v0.6]` admin/researcher; `[v0.7]` writer/builder, plan-first, one conversation, team kits, playbooks app, mandates | Team pilot; quickstart; agency partner |
| P3 | **Own your data & open source** | "Dữ liệu nằm đâu? Có mang đi được không? Có bị khóa/credit không?" | Solo builder, AI adopter, team | TOFU → MOFU | Essay, comparison, self-host guide | `[v0.4]` MIT/Apache-2.0, Markdown/Git/SQLite, vault, no token markup; `[v0.6]` installer; `[v0.9]` tree/rights/search, SSO/OIDC, private spaces + desks, encryption at rest (khi ship) | GitHub; quickstart; pricing |
| P4 | **Sources with receipts** | "Connector đưa dữ liệu vào thế nào? Quote có được kiểm? Nguồn đổi thì sao?" | Solo builder, team, agency | MOFU → BOFU | Tutorial, technical explainer, comparison | `[v0.6]` folder + RSS, tray, quote-check, stale; `[v0.8]` Git/REST/Claude sessions | Quickstart; team pilot |
| P5 | **Comparisons & alternatives** | "So với Notion Agent/Paperclip/Qotion/Busabase/Alook/AppFlowy/Palimpsest/Obsidian thì sao? Cái nào hợp với tôi?" | Mọi phân khúc | BOFU | Comparison page, roundup | Chỉ tính năng đã ship tới version của trang; đối thủ kiểm chứng lại tại ngày publish | Self-host; team pilot; docs |
| P6 | **Build in public & honest measurements** | "Đội này có đáng tin không? Họ đo cái gì, thua ở đâu?" | AI adopter, developer, team | TOFU → MOFU | Essay số liệu, eval report, changelog | `[v0.4]` các eval nội bộ; mỗi release có "what we measured" | GitHub; newsletter; docs |
| P7 | **Teams & agencies (buyer guides)** | "Team 2-50/agency nên triển khai thế nào? Chi phí, bảo mật, audit, pilot?" | Team, agency | MOFU → BOFU | Guide, checklist, case study (khi có consent), webinar | `[v0.7/v0.8]` pilot, audit/cost; `[v0.9]` SSO/OIDC, private spaces + desks, encryption at rest, audit export | Team pilot; partner |

**Tỷ lệ nội dung:** 35% P1-P2 (giá trị/niềm tin), 25% P4-P6 (bằng chứng/own data), 25% P5 (BOFU), 15% P7 (team/agency). Không làm nội dung "AI productivity hacks" chung chung; không đu trend không liên quan.

---

## 2. 20 bài cụ thể

> "Version" = version mà mọi claim sản phẩm trong bài phải nằm trong đó. Bài ghi `v0.7` chỉ đăng sau khi 0.7 publish; bài `v0.4-0.6` có thể đăng từ 0.6. Cột "Ngày" là tuần dự kiến (xem lịch mục 5). Tất cả tiêu đề là tiếng Anh (thị trường chính); Việt hóa sau 0.7.

| # | Title | Angle / nội dung chính | Funnel | CTA | Version | Ngày |
|---|---|---|---|---|---|---|
| A1 | **Your agent team has a memory problem. It's called trust.** | Essay nêu vấn đề: agent viết nhiều nhưng không ai biết cái gì đúng, từ đâu, ai duyệt. Dẫn EY 99% sự cố/near miss, 6% có monitor-detect-recover; Mem đóng cửa; "1/5 người Obsidian dùng vault làm agent memory". Không bán giải pháp vội; kết bằng nguyên tắc fact ledger + mời beta. | TOFU | Request invite / read the thesis | `v0.4-0.6` | Jan W3 |
| A2 | **What is a fact ledger? (And why a wiki is not one)** | Explainer: fact vs page vs database; source, date, version, as-of, stale, rest-on, approval, mandate. Ví dụ cụ thể (giá, ngày giao, cam kết khách). So sánh nhẹ với wiki/Notion/Obsidian, không dìm. | MOFU | Read quickstart / Start self-hosting | `v0.4` | Jan W4 |
| A3 | **Corrections, not overwrites: how a fact keeps its history** | Walkthrough: một giá đổi → version mới; take-back; vì sao không xoá (old version stays readable); cách đọc history; giới hạn (không xoá được fact, chỉ đánh dấu wrong). | MOFU | Read docs: history | `v0.4` | Mar W1 |
| A4 | **When a source changes: how stale facts find you** | Stale propagation qua chuỗi fact; "what is out of date says so"; ví dụ 1 nguồn đổi làm 4 trang báo cũ; giới hạn: không tự sửa, không biết mọi trang. Thêm nguồn RSS/folder (0.6): item đổi/mất → fact báo. | MOFU | Read docs: out-of-date / sources | `v0.4` + `v0.6` | Mar W2 |
| A5 | **Approvals and mandates: letting agents move fast without losing control** | Default ask; approved vs "accepted under the mandate"; mandate giới hạn theo chỗ, checks, số/ngày, hết hạn; take back; exceptions. Khi nào nên dùng mandate (feed giá), khi nào không (contract). Giới hạn: checks chỉ v0.7; agent không duyệt. | MOFU | Read docs: mandates | `v0.4` + `v0.7` | Mar W3 |
| A6 | **Receipts for AI work: source, date, version, approval** | Định nghĩa "receipt" thực dụng cho công việc hằng ngày: mở một output bất kỳ, chỉ ra nguồn/ngày/phiên bản/người duyệt; checklist 5 câu kiểm tra một output agent; vì sao "verified page" cấp trang chưa đủ. | MOFU | Read docs: views/review / Start | `v0.4` + `v0.6` | Mar W4 |
| A7 | **How we measured our agent workspace — and where it lost to a shared Git folder** | Công bố thẳng các eval nội bộ: 389/400 vs 399/400; 85,6 vs 97,8/100; model cost thấp hơn; 24.279 task không mất việc; 1.632 tấn công không lộ; 12 jobs 136/144 (một bảng sai ngày). Nói rõ điều kiện đo, script thay agent, một lần chạy thật. Kết: khi nào folder là đủ. | TOFU/MOFU | Read evals in repo / GitHub | `v0.4` | Jan W4 |
| A8 | **A team, not a chatbot: how agent teams actually get work done** | Workflow tổng: source → researcher → plan → writer/builder → approve → output → stale. Built-in agents admin/researcher/writer/builder; tasks/plan/locks/handoff; playbooks. Kèm giới hạn: không chat agent-agent, không autopilot. | MOFU | Start self-hosting / team pilot | `v0.7` | Feb W1 |
| A9 | **Plan first: why agent work should wait for a plan** | Plan as page; người duyệt đúng version; steps thành tasks; mỗi page vẫn chờ duyệt riêng; plan ghi Writes/After/Needs/Not by/New agent; max 100 steps; khi nào không cần plan. So sánh với "plan mode" của coding agent (không dìm). | MOFU | Read docs: tasks / Book pilot | `v0.7` | Feb W1 |
| A10 | **Inside the built-in agents: admin, researcher, writer, builder** | Mỗi agent: việc gì, đọc gì, ghi gì, hỏi gì, không làm gì; cài một press, đọc handbook, yes; chạy trên runner Mac (dsh + DeepSeek key + token/ngày) hoặc window (Claude Code); giới hạn wall/OS, dữ liệu gửi model. | MOFU | Read docs: agents / Start | `v0.6` + `v0.7` | Feb W2 |
| A11 | **Tasks with locks and handoffs: the unglamorous part of agent teams** | Task sequence/fan-out/locks/handoff; câu hỏi cho người; duplicate-task risk; scope; agent tối đa work; vì sao lock quan trọng khi nhiều agent cùng ghi. Từ v0.4; cập nhật cách dùng với plan/playbook ở 0.7. | MOFU | Read docs: agent-team / tasks | `v0.4` + `v0.7` | Feb W2 |
| A12 | **From an RSS feed to an approved brief: the weekly tend** | Use case thực tế (công ty bịa): kết nối RSS + folder; reader đề xuất fact có quote; runner check; researcher/writer; plan; người duyệt; brief + task; stale. Dùng demo space; không bịa khách. | BOFU | Start self-hosting / team pilot | `v0.6` + `v0.7` | Feb W3 |
| A13 | **Client brain for agencies: a shared fact ledger your client can verify** | Agency workflow: 1 client space (tách khỏi client khác); nguồn khách; deliverable có nguồn/duyệt; audit; handoff; export. Nêu rõ giới hạn 0.7-0.8 (no SSO/OIDC, no private spaces, no encryption at rest, no cloud; self-host). CTA partner. | BOFU | Apply to be a partner / Talk to us | `v0.7` + `v0.8` | Feb W4 |
| A14 | **Playbooks: how repeated work becomes repeatable (and signed)** | Playbook/run/steps; yes/no; skip/stop; max 20 steps; mỗi page vẫn duyệt; playbook không thay thế plan cho việc mới; dùng cho release process, weekly report, onboarding. | MOFU | Read docs: repeated-work | `v0.4` (CLI/MCP) + `v0.7` (app) | Feb W3 |
| A15 | **Own your data means files that still work when we're gone** | Mem đóng cửa 15/01/2027 như case cảnh báo; Markdown/Git/SQLite; facts as Markdown/CSV/JSON; license MIT/Apache-2.0; không token markup; không usage data; "leave with everything" — kèm giới hạn thật (no encryption at rest yet, space đọc chung). | TOFU | GitHub / Start self-hosting | `v0.4` | Jan W3 |
| A16 | **Self-hosted agent workspace: what it takes in 2027** | Hướng dẫn đánh giá self-host: server ai chạy, dữ liệu ở đâu, backup, TLS, agent key, limits, update; checklist 10 câu hỏi trước khi chọn; so sánh nhẹ với cloud-only. Kèm quickstart + limits. | MOFU | Read quickstart / Start self-hosting | `v0.6` + `v0.7` | Mar W1 |
| A17 | **Bring your own agent: Claude Code, Codex, Cursor and MCP** | MCP/CLI/HTTP; plugin/skill Claude Code có sẵn; "works with the agents you already use, such as Claude Code (with our plugin)"; các MCP client khác theo protocol, chưa test hết; agent key/role; những gì agent không làm được. Không claim "tested end to end" với mọi agent. | MOFU | Read docs: your-agent / agents | `v0.4` | Feb W4 |
| A18 | **Open source, no token markup: why we don't sell AI credits** | Triết lý giá: core free MIT/Apache; không credit casino; BYO agent/model; Teams bán onboarding/support/hosting nếu có; benchmark công khai (Notion $10/$20 + credit; AppFlowy $12; Busabase $10/$20; Alook $20/$40 per bot) có nguồn + ngày; không hứa cloud. | MOFU | Read pricing / Start self-hosting | `v0.4-0.8` | Mar W2 |
| A19 | **Connectors that produce receipts, not ETL pipelines** | Connector khác ETL/Zapier/Composio/MCP registry thế nào: item vào tray, raw content không vào store, quote-check, source item/version, stale; chỉ folder+RSS (0.6), Git/REST/Claude sessions (0.8); không viết ngược nguồn; không catalog 2.000 app. Dẫn MCP registry 97.033 server (dataset 17/12/2026) làm bối cảnh "connector là table stakes". | MOFU | Read sources docs / Start | `v0.6` + `v0.8` | Jan W5 |
| A20 | **Connecting a folder (or an RSS feed) to your fact ledger: a walkthrough** | Tutorial từng bước thật, ảnh chụp bản 0.6: tạo source → duyệt → tray → reader → fact có quote → runner check → approve/mandate → nguồn đổi → stale. Không bước nào dùng tính năng 0.7-0.8. | BOFU | Start self-hosting | `v0.6` | Feb W2 |

**Quy tắc viết:** mỗi bài có (1) một câu luận điểm, (2) ít nhất một ví dụ cụ thể với dữ liệu bịa hoặc demo space, (3) phần "what this does not do / giới hạn", (4) version note ở cuối ("This post describes v0.x; for what changed see changelog"), (5) nguồn cho mọi số liệu thị trường, (6) disclaimer nếu nhắc đối thủ, (7) CTA phù hợp funnel. Không bài nào kết thúc bằng "contact us" nếu bài ở TOFU; dùng đọc tiếp/beta/GitHub.

---

## 3. Comparison pages

**Policy chung:** mỗi trang so sánh là một bài độc lập, có ngày kiểm chứng, nguồn công khai (trang giá/tài liệu đối thủ), **nêu rõ đối thủ mạnh ở đâu và khi nào nên chọn họ**, nêu giới hạn của Kepcove, không dùng logo đối thủ làm nhãn chính, không nói "Notion clone", không claim tính năng chưa ship. Disclaimer: "Names are trademarks of their owners; we are not affiliated. Information is based on public sources as of [date] and may change." **Legal rà trước khi đăng** (đặc biệt Notion). Cập nhật mỗi release hoặc khi đối thủ đổi giá/tính năng. `[verify before publish]`

| URL | Target keyword | Luận điểm trung thực (nơi mỗi bên hợp) | Giới hạn Kepcove phải nêu | Version | Ngày |
|---|---|---|---|---|---|
| `/compare/notion-agent` | Notion Agent alternative | Notion Agent mạnh: trong Notion, 24h+, approval modes, verified pages, 150+ MCP, credit. Kepcove: open source, self-host, fact-level receipts, approvals/mandates, files you own, BYO agent. Dùng cả hai nếu Notion giữ workspace, Kepcove giữ facts. | Không phải Notion replacement; chưa import Notion; chưa SSO/encryption at rest/private spaces (0.9); không hosted. | `v0.7` | Feb W1 |
| `/compare/paperclip` | Paperclip alternative | Paperclip mạnh: agent team control plane, org chart, roles, budgets, connectors, self-host MIT. Kepcove: fact ledger + team work + receipts, không phải control plane. Có thể chạy agent team bằng Paperclip, giữ facts ở Kepcove. | Chưa có org chart/budget control/connector catalog như Paperclip; không đấu ở tầng quản trị đội agent. | `v0.7` | Feb W1 |
| `/compare/qotion` | Qotion alternative | Qotion: open-source, self-host Notion alternative + MCP, mới 23/12/2026. Kepcove: không phải Notion alternative; fact ledger, approvals, tasks/playbooks, self-host. Nếu cần docs/database đầy đủ → Qotion/AppFlowy. | Không có database/editor/feature parity; chưa có agent sâu như kỳ vọng Notion clone. | `v0.7` | Feb W2 |
| `/compare/busabase` | Busabase alternative | Busabase: context database/workspace cho agent, Change Requests + review, MCP/CLI/OpenAPI, Cloud $10/$20. Kepcove: fact-level immutable history, stale, as-of, task/playbook, self-host first. | Chưa có apps/workflows/skills như Busabase; chưa có cloud; không nói "thay thế". | `v0.7` + `v0.8` | Feb W2 |
| `/compare/alook` | Alook alternative | Alook: chat rooms cho human/agent, local CLIs, schedules, triggers, memory; human seats free, $20/$40 per bot. Kepcove: durable record + approvals + fact ledger; không phải chat. Bổ trợ nhau. | Không phải chat room; không có schedules/triggers như Alook (0.8+); không agent-to-agent chat. | `v0.7` | Feb W2 |
| `/compare/appflowy` | AppFlowy alternative | AppFlowy: self-host AI workspace, docs/database, Pro $12/member; mạnh docs/DB/cộng đồng. Kepcove: fact ledger + agent team + receipts, không phải Notion clone. Nếu cần database/template → AppFlowy/AFFiNE. | Không database/editor parity; template ít; chưa mobile; chưa SSO/OIDC, chưa encryption at rest, chưa private spaces. | `v0.7` | Feb W3 |
| `/compare/palimpsest` | Palimpsest alternative | Palimpsest: claim-level KB cá nhân trên Notion/Obsidian, claim relations, sources/anchors, undo, approval gate; chưa team/tasks. Kepcove: team work, tasks/playbooks, self-host server, agents. | Kepcove chưa có claim-relation graph sâu như Palimpsest; Palimpsest hợp cá nhân. | `v0.7` | Feb W3 |
| `/compare/obsidian` | Obsidian agent workspace | Obsidian: local Markdown, plugins, community; Connectors cho agent. Kepcove: trỏ vào vault, thêm fact ledger, approvals, agents, stale; files vẫn ở chỗ cũ. Không thay Obsidian. | Chưa thử với Obsidian đang mở; chưa có plugin Obsidian; sync hai chiều có giới hạn (xem limits). | `v0.6` + `v0.7` | Feb W3 |
| `/compare/synaptane` | Synaptane alternative | Synaptane: team second brain trong Git, MCP, nightly AI tidy-up, page verification/review; gần "receipts". Kepcove: fact-level history/stale/as-of, task/playbook graph, agent team, self-host. | Chưa có nightly tidy-up; so sánh dựa trên tài liệu công khai, dự án nhỏ — kiểm chứng tại ngày publish. | `v0.7` | Feb W4 |
| `/compare/open-source-notion-agent-alternatives` | open-source Notion Agent alternative | Roundup 8-10 lựa chọn (Kepcove, Qotion, Busabase, AppFlowy, AFFiNE, Docmost, Outline, Palimpsest, Synaptane, Paperclip, Alook) theo tiêu chí: provenance/fact ledger, approvals, self-host, agent, data ownership. Nói rõ "we make Kepcove" và "where each fits"; không xếp hạng trả tiền. | Nêu rõ luận điểm của Kepcove là fact ledger + team work; không nói "tốt nhất"; cập nhật khi có thay đổi. | `v0.7` + `v0.8` | Feb W4 |

**Ghi chú:** nếu owner xác nhận có đối thủ "Surge" hoặc cần thêm AFFiNE/AgentTeams/Alook/Synapse, thêm trang riêng khi có đủ nguồn kiểm chứng — **không bịa thông tin**. Mỗi trang comparison cần: TL;DR; "where X is strong"; "where Kepcove is different"; "what you pay"; "where each fits"; "what Kepcove does not do yet"; bottom line; nguồn + ngày; disclaimer; CTA (self-host/pilot). Lưu ý: thông tin đối thủ (giá, tính năng, số sao) là snapshot 01/01/2027 từ research; phải **kiểm chứng lại tại ngày publish**.

---

## 4. Keyword clusters

> Chưa có số lượng tìm kiếm trong research; mọi ưu tiên dưới đây là `[assumption]`, xác minh bằng Google Keyword Planner / Search Console sau 4-8 tuần publish. Không dùng từ khóa phản thương hiệu ("Notion clone") trên hero/title chính.

| Cluster | Keyword chính | Intent | Trang đích | Ưu tiên | Ghi chú |
|---|---|---|---|---|---|
| **A. Category** | open-source agent workspace; agent workspace; self-hosted agent workspace; agent workspace for teams; open-source AI workspace self-hosted | Informational/commercial | `/`, `/self-hosted`, `/about`, A8, A16 | P0 | Từ khóa chính của brand; cạnh tranh với "agent workspace"/"AI workspace" đang bị big tech dùng — thêm "open-source", "self-hosted", "fact ledger" |
| **B. Fact ledger / receipts** | fact ledger; fact ledger for AI; AI provenance; verified knowledge base; source of truth for AI agents; AI agent audit trail; AI approval workflow; stale facts; knowledge with receipts | Informational | A1-A6, `/docs`, `/security` | P0 | Khác biệt cốt lõi; volume có thể thấp nhưng đúng ICP |
| **C. Memory / second brain** | AI agent memory; persistent memory for AI agents; second brain for AI agents; self-hosted agent memory; Markdown agent memory; MCP memory server; context layer for agents | Informational/commercial | A1, A15, A17, `/agents`, `/compare/obsidian` | P1 | Cạnh tranh cao; chỉ đánh bằng góc "own data + receipts + any agent" |
| **D. Comparisons** | Notion Agent alternative; open-source Notion Agent; open-source Notion Agent alternative; Paperclip alternative; Qotion alternative; Busabase alternative; AppFlowy alternative; Obsidian agent workspace; Palimpsest alternative; best open-source agent workspace; self-hosted Notion alternative for agents | Commercial | 10 comparison pages, roundup | P0 cho BOFU | Chỉ dùng "Notion" trong comparison/SEO; trung thực; legal rà |
| **E. Use cases / how-to** | connect RSS to AI agents; agent team workflow; human-in-the-loop AI agents; AI agent approval workflow; self-hosted MCP server for notes; Git-backed knowledge base for agents; how to audit AI agent changes; Obsidian vault AI agents; agency knowledge base for AI | Commercial/informational | A12, A14, A19, A20, A13, docs | P1 | Nhiều long-tail; gắn tutorial + demo thật |
| **F. Team & agency** | shared knowledge base for agents; team fact ledger; AI governance for small teams; AI agency knowledge management; client knowledge base for AI | Commercial | A13, `/partners`, `/team-pilot`, P7 | P1 | BOFU team; gắn pilot + case study |
| **G. Vietnamese (tùy chọn, sau 0.7)** | không gian làm việc agent; sổ sự thật; quản lý tri thức cho AI agent; AI agent tự động ghi chú; thay thế Notion AI | Informational | Bản dịch `/vi/`, 2-3 bài | P2 | Chỉ làm nếu owner chọn VN là thị trường phụ có người duy trì |

**Cách chọn:** ưu tiên cluster B (khác biệt) + D (BOFU) + E (tutorial có demo) trước; A là nền thương hiệu; C cạnh tranh cao, đánh sau khi có bằng chứng/case study. Không viết bài chỉ để nhồi keyword; mỗi bài phải trả lời một câu hỏi thật và có ví dụ.

---

## 5. Editorial calendar 0.6 → 1.0

> Giả định năng lực: 1 marketing lead + owner/engineer review + designer 0.3-0.5 + content contractor 0.3-0.5 từ 0.7. Nhịp thực tế: 2 bài/tuần trong tháng launch, 1-2 bài/tuần các tháng còn lại. Mỗi bài cần 2 ngày viết + 1 ngày fact-check + 0.5 ngày design. Nếu thiếu người, cắt A-series trước, giữ comparison + tutorial.

| Thời gian | Release/mốc | Bài (A#) | Comparison (C#) | Launch/khác | Tổng |
|---|---|---|---|---|---|
| 04-10/01 | 0.5 nội bộ, 0.6 prep | — (viết A1, A15, A2, A7, A19) | — | Dựng site staging; phỏng vấn 20; legal | 0 |
| 11-17/01 | 0.6 prep | **A1, A15** | — | Waitlist; email mời beta; demo quay | 2 |
| 18-24/01 | **0.6 (18/01)** private beta | **A2, A7** | — | Release notes; onboarding 1:1; 2 bài nền đã đăng | 2 |
| 25-31/01 | 0.6 hậu kỳ | **A19** | — | Copy 0.7 freeze; legal comparison; Show HN/PH draft | 1 |
| 01-07/02 | **0.7 (01/02)** public beta | Launch post; **A8, A9** | **C1, C2** | Show HN, PH, waitlist email, Reddit | 3 + 2 |
| 08-14/02 | 0.7 hậu kỳ | **A10, A11, A20** | **C3, C4, C5** | Reddit value, newsletter, YouTube pitch | 3 + 3 |
| 15-21/02 | **0.8 (15/02 hoặc 22/02)** team beta | Launch post; **A12, A14** | **C6, C7, C8** | Email team, webinar, partner outreach, pricing Teams | 2 + 3 |
| 22-28/02 | 0.8 hậu kỳ | **A13, A17** | **C9, C10** | Case study 1 (consent), webinar, sales enablement | 2 + 2 |
| 01-07/03 | 0.8→0.9 | **A3, A16** | Cập nhật comparison | Case study 2; đo SEO tháng đầu | 2 |
| 08-14/03 | 0.9 prep | **A4, A18** | Cập nhật | Enterprise list; security questionnaire | 2 |
| 15-21/03 | 0.9 prep | **A5** | Cập nhật | Audit xong; DPA; RC notes | 1 |
| 22-31/03 | 0.9 prep | **A6** | Cập nhật | 90-day review; 0.9 go/no-go | 1 |
| 04/2027 | **0.9 (01/04)** RC — Security, scale & enterprise | Release blog "what changed for security, scale and search"; bonus: "Tree, rights and search: what moves where" (khi ship); "Private spaces, desks and space-level rights — not per-person page permissions"; "Encryption at rest: what it covers" (chỉ sau khi ship + audit) | Cập nhật Notion/Paperclip/enterprise | Enterprise pilot outreach; trust page; webinar | 2-3 bonus |
| 05-06/2027 | 0.9 hậu kỳ → GA prep | Case study 3-5; bonus: "6 months of plugins: what third parties built" (chỉ khi đủ bằng chứng); "Migration to 1.0" (trước GA); roundup refresh | Refresh toàn bộ | Chuẩn bị GA (Gate-first Q1/2028, hoặc Date-first nếu owner định nghĩa lại gate); partner program | 2-3/tháng |
| 07/2027 | 0.9 hậu kỳ; GA **chỉ nếu Date-first (31/07/2027, owner định nghĩa lại gate)** | Nếu Gate-first: tiếp tục tích lũy ecosystem + case study; nếu Date-first: GA launch post; customer stories; "Kepcove 1.0: what is stable" | Cập nhật lần cuối | Nếu Date-first: Show HN/PH (nếu khác rõ); newsletter/podcast/YouTube; launch film | 2-3 (Gate-first) / 3-4 (Date-first) |
| 08/2027-01/2028 | **1.0 Gate-first (GA Q1/2028, mốc 31/01/2028)** | Tích lũy bằng chứng 6 tháng (2 store + 5 plugin do người khác viết); case study; GA launch post; "Kepcove 1.0: what is stable" | Cập nhật lần cuối | Show HN/PH (nếu khác rõ); newsletter/podcast/YouTube; customer stories; launch film | 1-2/tháng + GA launch |

**Tổng:** 20 bài A + 10 comparison (Feb) + 4-6 bonus/case study + 5 launch posts (0.7, 0.8, 0.9, GA, và release notes) **đến GA**. Nếu 0.7/0.8 trượt: dịch toàn bộ lịch tương ứng; **không đăng bài claim 0.7 trước khi release**; có thể đăng bài 0.4-0.6 (A1, A2, A7, A15, A19) đúng lịch.

**Đã chốt theo release plan §2.1:** 0.8 **bỏ search/index/tree** (dời 0.9); 0.9 thêm tree/rights/search/index; **0.9 RC không phụ thuộc Postgres/S3/cloud**; gate 0.9 không còn "2 store/5 plugin"; **1.0 GA: Q1/2028 (mốc 31/01/2028) nếu giữ Roadmap gate "2 store + 5 plugin do người khác viết pass suites 6 tháng"; 31/07/2027 chỉ khi owner định nghĩa lại gate (D11)**; 0.9 RC 01/04/2027 là bản ổn định nếu Gate-first. **0.8/1.0 là mục tiêu, gate thắng ngày.** Bài/comparison nào dựa vào tính năng bị dời thì dời hoặc bỏ claim tương ứng; không đăng trước release thực tế.

---

## 6. Distribution

1. **Owned trước:** blog + docs + newsletter. Mỗi bài có internal links tới quickstart/comparison liên quan; ngược lại docs/website link tới bài nền.
2. **Repurpose mỗi bài (1-2 giờ):** X thread 5-8 post (luận điểm + 1 số + 1 giới hạn + link); LinkedIn post 150-250 từ (góc buyer team/agency); ảnh/demo 30-60s; newsletter đoạn trích. Không copy nguyên bài lên LinkedIn/Reddit.
3. **Reddit/HN:** chỉ đăng bài kỹ thuật/kinh nghiệm thật, theo luật từng kênh; không đăng launch mỗi tuần; dùng bài A7 (eval honesty), A11 (task locks), A19 (connectors) cho r/AI_Agents, r/selfhosted; A15/A16 cho r/selfhosted, r/LocalLLaMA; A2/A6 cho r/ObsidianMD/r/PKMS (nếu luật cho phép). Luôn disclose maker, tham gia trước.
4. **Syndication:** Dev.to/Hashnode/Medium với canonical về blog; chỉ sau 48-72h; thêm UTM; không syndicate comparison pages (tránh trùng nội dung thương mại).
5. **Newsletter/podcast/YouTube:** pitch theo từng mốc (xem [02](02-launch-playbook.md)); ưu tiên gửi bài A7 (eval), A12 (use case), A13 (agency) + demo 2 phút. Không trả tiền cho nội dung chưa có activation.
6. **Agency/partner:** partner kit gồm 3 bài A12/A13/A16 + demo space + pilot template; co-marketing case study khi consent; partner có thể dùng bài làm tài liệu bán.
7. **Community:** trả lời câu hỏi ở Discord/Slack/Reddit bằng kiến thức (link docs nếu được phép); ghi lại câu hỏi lặp để thành bài.
8. **SEO technical:** sitemap, canonical, internal links, OG, schema (Article/FAQ/Breadcrumb/SoftwareApplication), ảnh alt, tốc độ, mobile; trang comparison cập nhật "last verified" và ngày; redirect 301 khi đổi URL (vd. `/docs/sources` khi 0.8 mở rộng); không tạo trang tag mỏng.
9. **Launch phối hợp:** bài launch nằm trong [02](02-launch-playbook.md); content không thay thế launch; mỗi bài có UTM `utm_campaign` theo release.

---

## 7. Đo lường

| Nhóm | Chỉ số | Công cụ | Nhịp | Mục tiêu / lưu ý |
|---|---|---|---|---|
| SEO | Impressions, clicks, CTR, vị trí trung bình cho cluster B/D/E | Search Console | Tuần/tháng | Chưa đặt số cứng 8 tuần đầu; xem xu hướng; ưu tiên cluster B/D |
| Traffic | Organic sessions, lượt đọc bài, scroll depth | Analytics privacy-friendly | Tuần | Không phải KPI chính |
| Chuyển đổi | Quickstart start / self-host click / waitlist / team pilot request / partner application từ content | UTM + form + CRM | Tuần | **KPI chính:** content → quickstart/activation/pilot, không chỉ traffic |
| Activation | % người từ content đạt first approved output (nếu đo được) | Product opt-in + onboarding survey | Tháng | "How did you hear about us?" self-reported |
| Newsletter | Subscribers, open/click, unsub | Email tool | Tuần | Chất lượng > số lượng; không mua list |
| Comparison | Conversion rate từng trang; thứ hạng "Notion Agent alternative" | Analytics + GSC | Tháng | Trang nào không chuyển đổi sau 8-12 tuần: sửa angle/CTA hoặc bỏ |
| Niềm tin | Số correction/feedback buộc sửa bài; thời gian cập nhật | Sổ nội dung | Mỗi tháng | Mục tiêu: sửa trong 48h; ghi correction nếu sai công khai |
| Kênh | Referral từ Reddit/HN/newsletter; chất lượng lead | UTM + hỏi onboarding | Mỗi launch | Không lấy điểm HN/PH làm KPI chính |

**Quy trình đo:** (1) gắn UTM mọi link ngoài; (2) onboarding hỏi "how did you hear about us?"; (3) dashboard tháng: top bài theo signup/activation, top cluster; (4) review tháng: giữ/sửa/bỏ; (5) sau 90 ngày: quyết định đầu tư content contractor hay không dựa trên content→activation, không dựa trên traffic.

**Refresh:** comparison pages cập nhật **mỗi release** và khi đối thủ đổi giá/tính năng (kiểm tra lại ít nhất 2 tháng/lần); bài A-series cập nhật version note khi có thay đổi lớn; bài cũ ghi "last verified". **Không** xoá bài sai — sửa + ghi correction + ngày.

---

## 8. Quy trình sản xuất & kiểm duyệt

1. **Brief (1 trang):** keyword + intent, độc giả, luận điểm, dàn ý, proof/version, giới hạn phải nêu, nguồn, CTA, internal links, disclaimer (nếu comparison), người viết/duyệt.
2. **Draft:** tiếng Anh, rõ, cụ thể, không hype; ví dụ dữ liệu bịa/demo space; không nhắc Factkeep; không bịa khách hàng.
3. **Fact-check:** đối chiếu claim register ([00](00-marketing-plan.md) mục 1.3) + release notes/tag; kiểm tra chéo engineer/lead; đối thủ kiểm chứng lại tại ngày publish.
4. **Legal:** comparison + enterprise + câu về đối thủ/giá; disclaimer; trademark.
5. **Publish:** 2 người duyệt (marketing + lead/engineer), ghi sổ publish (ngày, version, người duyệt, link); đăng + phân phối.
6. **Update:** sau mỗi release; sửa lỗi trong 48h; ghi correction công khai nếu sai nội dung; rút bài nếu claim không đứng được (và nói rõ lý do).

**Checklist trước publish:** version note + claim đúng · không Factkeep/Notion clone/AI-powered/autopilot · không claim cloud/Pro/SSO/encryption/private spaces/SOC 2 khi chưa ship · số có nguồn + ngày hoặc `[assumption]` · giới hạn sản phẩm có mặt · comparison có ngày/nguồn/disclaimer/legal · CTA đúng funnel · internal links + UTM · ảnh alt + reduced motion · hai người duyệt.

---

## 9. Nguồn & giả định

- Sản phẩm: tag `v0.4.0`; proposal `knowledge/changes/*`; [release-plan-0.5-1.0.md](../strategy/release-plan-0.5-1.0.md).
- Thị trường/đối thủ: [oss-agent-workspace-gtm.md](../research/oss-agent-workspace-gtm.md), [open-source-workspace.md](../research/open-source-workspace.md), [agent-team-platforms.md](../research/agent-team-platforms.md), [connectors-memory-market.md](../research/connectors-memory-market.md), [segments-and-channels.md](../research/segments-and-channels.md), [alternative-positioning.md](../research/alternative-positioning.md).
- Số liệu dùng trong bài: EY 99%/6%/55%; Okta 65%/57%/>20%/28%; Obsidian 2026 3.785 người/1-5/7-10; Mem tắt 15/01/2027; NBER 2,9%/≤$30/20-45%; MCP registry 97.033 server (17/12/2026, dataset); IEEE 40-60% (nguồn thứ cấp); giá đối thủ snapshot 01/01/2027. Tất cả phải **kiểm chứng lại + ghi ngày** khi publish; chi tiết URL trong [00](00-marketing-plan.md) mục 14 và các báo cáo research.
- **Giả định:** volume keyword, thứ hạng, tỷ lệ chuyển đổi, năng lực sản xuất nội dung, mức độ tiếp nhận của cộng đồng, hiệu quả từng cluster — chưa kiểm chứng; calibrate sau 0.7.
