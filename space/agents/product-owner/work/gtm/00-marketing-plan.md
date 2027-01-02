# 00 — Kế hoạch marketing Kepcove: 0.6 → 1.0

**Ngày:** 01/01/2027. **Người làm:** marketing lead (product-owner team). **Trạng thái:** đề xuất để chủ sản phẩm quyết, **chưa duyệt, chưa công bố**. **Baseline sản phẩm:** tag `v0.4.0` (31/12/2026), đọc bằng `git show v0.4.0:...`; không dùng working tree 0.2. **Nguyên tắc:** gate thắng ngày; không claim tính năng trước khi ship; không bịa số, khách hàng hay case study; cloud chỉ là giả thuyết có điều kiện.

Tài liệu này là bản đồ tổng. Các bản thi hành nằm cạnh:

- [01-website-copy.md](01-website-copy.md) — copy tiếng Anh cho website, pricing, about, docs/landing, SEO, FAQ.
- [02-launch-playbook.md](02-launch-playbook.md) — checklist từng release, Show HN, Product Hunt, Reddit, newsletter, YouTube, agency partners, launch post nháp, measurement, rollback.
- [03-content-seo.md](03-content-seo.md) — content pillars, 20 bài, comparison pages, keyword clusters, editorial calendar.
- [04-sales-playbook.md](04-sales-playbook.md) — team ICP, discovery, demo script, pilot, objections, security, CRM, agency partner.

Nguồn nội bộ: [release plan 0.5 → 1.0](../strategy/release-plan-0.5-1.0.md), [localization plan EN + VI](../strategy/localization-plan.md), [positioning + product + GTM](../strategy/agent-workspace-positioning.md), [decision memo v2](../strategy/alternative-positioning-memo.md), [brand strategy](../brand/brand-strategy-agent-workspace.md), [GTM open-source workspace](../research/oss-agent-workspace-gtm.md), [định vị thay thế](../research/alternative-positioning.md), [open-source workspace](../research/open-source-workspace.md), [agent team platforms](../research/agent-team-platforms.md), [connectors/memory](../research/connectors-memory-market.md).

> **Cập nhật 01/01/2027 tối (đa ngôn ngữ):** chính sách là **English mặc định/fallback + tiếng Việt (`vi-VN`) là ngôn ngữ đầu tiên được hỗ trợ đầy đủ**; audit trên `release/0.5` (0.5.0). Theo [localization-plan.md](../strategy/localization-plan.md): L1 tiếng Việt beta hành trình lõi ở 0.7 (nếu đạt, ghi nhãn beta); L2 full EN+VI UI/CLI/lỗi/docs T1/website `/vi/` ở 0.8 (hoặc 0.9 nếu thiếu người); L3 nội dung đa ngôn ngữ/team/agent/docs T2/RTL readiness ở 0.9. **Không claim "Vietnamese supported/full" trước gate L1/L2.** Marketing/website `/vi/`: copy bản địa hóa phải qua biên tập native, giữ claim register + limits; tagline/CTA tiếng Việt là bản nháp trong brand book §5.4, test 10-15 người; pricing USD/VND, thanh toán, terms/privacy tiếng Việt, hỗ trợ là quyết định owner L-D1; không đăng máy dịch chưa review. Các kế hoạch marketing trước đó viết cho website English; bản `/vi/` là surface bổ sung theo L2. Baseline sản phẩm hiện tại là `release/0.5` (0.5.0); các dòng `[0.4 ✓]`/`[0.5]` cần rà lại khi cập nhật lớn.

---

## 0. Tóm tắt một trang

| Hạng mục | Chốt đề xuất | Trạng thái |
|---|---|---|
| Brand công khai | **Kepcove** là brand duy nhất; **Factkeep rút khỏi mọi bề mặt công khai**; không "built on Factkeep" | `[proposal]`, cần owner + legal |
| Category | **Open-source agent workspace for human + agent teams** | `[proposal]` |
| Định vị một câu | The fact ledger for human + agent teams. | `[proposal]` |
| Tagline chính | **Facts your team and its agents can act on.** | `[proposal]` |
| CTA / tagline phụ | **Bring your agents. Keep the facts.** | `[proposal]` |
| Brand line | **Knowledge that keeps its word.** | `[proposal]` |
| Campaign hook | **Your second brain has a team.** | `[proposal]`, cần test |
| Hero alternate (từ README v0.4) | **Where agent teams work. Under human watch.** | `[0.4 ✓]` câu chữ gốc; dùng làm campaign/hero alternate, **không thay tagline chính** |
| Khác biệt cốt lõi | Fact ledger / receipts: nguồn, as-of, lịch sử, stale, duyệt, mandate; dữ liệu trong file mở | `[0.4 ✓]` cho lõi; connector quote-check `[0.6 →]` |
| Beachhead | Solo builder / AI adopter đã dùng agent hằng ngày (Claude Code, Codex, Cursor; notes Obsidian/Notion/Apple Notes) | `[assumption]` cần phỏng vấn |
| Expansion | AI adopters knowledge worker | `[assumption]` |
| Monetization | Team 2-50 (agency, studio, startup, research/ops) | `[assumption]` |
| Design partners | AI automation agency, Notion/Obsidian consultant, Mac/iOS studio | `[assumption]` |
| Offer thử nghiệm | Open-source self-host **free**; Pro $12-15/seat/tháng (năm); Teams $20-25/seat/tháng (năm); Enterprise custom. **Cloud là giả thuyết có điều kiện.** Không markup token; BYO agent/model | `[assumption]`, owner quyết |
| North Star | **Weekly Verified Outputs (WVO)**: pages/tasks/reports do agent tạo, có nguồn và được người duyệt mỗi tuần | `[proposal]` |
| 90 ngày (đến 31/03/2027) | 20 phỏng vấn; 10 design partner; 0.6 private beta 20-30 người; 0.7 public beta 30-50 active, ≥40% activation, ≥20% W4; 5 team pilot; 3 câu chuyện được duyệt; 10+ trả/cam kết ở 0.8 | Một phần là **gate** của release plan |
| 6 tháng (đến 30/06/2027) | 0.9 RC + enterprise pilot 1-2; 8-15 team trả tiền (~40-80 seat); 5 case study; 2-3 agency partner; 800+ waitlist | `[assumption]`, calibrate sau 0.6 |
| GA | **Gate-first:** 1.0 **Q1/2028** (mốc 31/01/2028) nếu giữ Roadmap gate "2 store + 5 plugin do người khác viết pass suites 6 tháng"; **31/07/2027 chỉ khi owner định nghĩa lại gate (D11 của release plan / D16 dưới đây)**. 0.9 RC 01/04/2027 là bản ổn định. Gate thắng ngày | `[proposal]`, owner quyết |
| Ngân sách giả định 7 tháng | ~$27k (thấp) / ~$50-55k (cơ sở) / ~$85k (cao), phần lớn là legal, security audit, design, nội dung | `[assumption]`, owner quyết |
| Điều kiện tiên quyết | Legal/domain Kepcove; 10 design partner; demo agent thật; installer; self-host docs; không có cloud trước khi ship | `[proposal]` |

**Một câu cho cả đội:** Chúng ta không bán "AI thông minh hơn". Chúng ta bán **sự thật có nguồn, thay đổi có duyệt và dữ liệu thuộc về người dùng**, cho những người đã đưa agent vào công việc thật.

---

## 1. Căn cứ, quy ước và claim guardrail

### 1.1 Nguồn sự thật

| Loại | Nguồn | Cách dùng |
|---|---|---|
| Sản phẩm đã ship | tag `v0.4.0`: `CHANGELOG.md`, `README.md`, `docs/limits.md`, `docs/start.md`, `SECURITY.md`, `knowledge/Vision.md` | Chỉ những gì tag xác nhận mới được ghi `[0.4 ✓]` |
| Kế hoạch release | [release-plan-0.5-1.0.md](../strategy/release-plan-0.5-1.0.md) + các proposal `knowledge/changes/*` | Ghi `[0.6 →]`…`[1.0 →]`, **không dùng như đã ship** |
| Định vị/thương hiệu | [agent-workspace-positioning.md](../strategy/agent-workspace-positioning.md), [brand-strategy-agent-workspace.md](../brand/brand-strategy-agent-workspace.md) | Nguồn cho tagline, thông điệp, ICP, offer |
| Thị trường | `work/research/*.md` (snapshot 01/01/2027, có URL gốc) | Trích dẫn kèm ngày + nguồn; số cần kiểm lại khi publish |
| Giả định của marketing | Ghi rõ `[assumption]` | Không biến thành số liệu trong copy công khai |

### 1.2 Quy ước nhãn

- `[0.4 ✓]` — đã ship trong v0.4.0 (31/12/2026), kiểm chứng được từ tag.
- `[0.5 nội bộ]` — `release/0.5` đã là 0.5.0 (01/01/2027) với Home/onboarding/vault/router/self-update; **chưa có i18n**; **không public launch**; baseline thực tế 0.5.0, các claim 0.5 cần rà lại trước khi dùng.
- `[0.6 →]` — dự kiến 18/01/2027 (private beta): sources folder/RSS, built-in agents admin/researcher, custom harness cho admin, second secret, marketplace hoàn tất, onboarding một dòng, brand switch.
- `[0.7 →]` — dự kiến 01/02/2027 (public beta): writer/builder, plan-first, talk-to-agents-anywhere, team kits, playbooks trong app, accept-by-mandate.
- `[0.8 →]` — dự kiến 15/02/2027 (**hoặc 22/02/2027 nếu cần 3 tuần**; team beta): scripts-in-a-box, apps/actions, share plugins, Git/REST/Claude-session connectors, measure/cost, audit/cost, bắt đầu thu tiền self-host/support. **Không còn search/index/tree — dời sang 0.9.**
- `[0.9 →]` — dự kiến 01/04/2027 (RC; theme **Security, scale & enterprise**): tree/rights/search/index (keep-one-tree, describe-one-interface, save-the-index, find-and-explore — dời từ 0.8), SSO/OIDC (SAML/SCIM chỉ nếu có khách trả + owner duyệt), private spaces + desks (quyền cấp space; page giữ trong space; **không** ACL từng page cho từng người), encryption at rest cho server folder + backup (E2E/client-side sau 1.0 trừ khi owner duyệt riêng), audit export, Postgres/S3 **chỉ nếu** có named user + owner duyệt, external security audit; cloud **nếu** owner duyệt. **0.9 RC không phụ thuộc Postgres/S3/cloud; gate 0.9 không còn "2 store/5 plugin" — ecosystem là điều kiện GA 1.0.**
- `[1.0 →]` — **Q1/2028 (mốc 31/01/2028) nếu giữ Roadmap gate**; **31/07/2027 chỉ khi owner định nghĩa lại gate (D11 của release plan / D16)**: store contract + plugin protocol ổn định, migration, docs, support, SLA, bằng chứng ecosystem (2 store + 5 plugin do người khác viết pass suites 6 tháng).
- `[cloud?]` — chỉ đúng khi **owner sửa Vision** (hiện Vision ghi "also not a hosted service") **và** cloud đã ship + kiểm chứng. Trước đó: **không bán, không hứa ngày, không ghi giá như đã có**.
- `[đo nội bộ]` — số từ eval trong repo, nêu đúng điều kiện đo, không ngoại suy.
- `[researched]` — nguồn công khai (ghi URL + ngày truy cập). `[assumption]` — giả định cần kiểm chứng.

**Luật vàng:** một câu chỉ được đăng khi (a) tính năng đã có trong tag release đã publish, (b) đã được người phụ trách release xác nhận, (c) có trong claim register dưới đây. Nếu thiếu một điều: không đăng, hoặc ghi rõ "coming in 0.x, not yet available".

### 1.3 Claim register — điều được nói theo version

> Đây là danh sách gốc dùng chung cho website, launch, content và sales. Khi release xong, cập nhật cột "Trạng thái" từ `→` sang `✓` sau khi kiểm tra tag + release notes.

| # | Điều muốn nói | Version | Bằng chứng / điều kiện | Cách nói an toàn | Không được nói |
|---|---|---|---|---|---|
| C01 | Mỗi sự thật có nguồn, ngày, phiên bản; sửa là thêm phiên bản, không ghi đè; không xoá | `[0.4 ✓]` | CHANGELOG 0.1/0.4; README "Facts with a history" | "Corrections add a version; nothing is overwritten." | "Xoá được fact", "bất biến tuyệt đối" |
| C02 | Fact rests on exact versions; nguồn đổi thì fact phía trên báo stale | `[0.4 ✓]` | CHANGELOG 0.1; docs/out-of-date.md; README | "When a source changes, the facts that rest on it say so." | "Tự sửa", "tự động đúng lại", "bảo đảm mọi trang luôn đúng" |
| C03 | Past views: xem đúng những gì đã ghi/đã công khai tại một ngày; không hiện điều tương lai | `[0.4 ✓]` | CHANGELOG 0.1; knowledge/specs past-views | "Look at what was recorded and public as of a day." | "Time travel", "audit-grade chống sửa lịch sử" |
| C04 | Pages, properties, kinds, rules, computed values/checks; views (bảng, board, card, list, lịch, bar, line, progress, text) | `[0.4 ✓]` | CHANGELOG 0.2/0.4; docs/views.md, docs/kinds.md | Liệt kê đúng loại view; nói "made by an agent or from a folder, approved by a person" | "Notion database", "formula editor", "tạo view bằng nút trong app" (app không có form view.toml) |
| C05 | Trusted HTML: script chỉ chạy khi một người tin đúng version; Stop/Take it back; không agent/mandate nào tin được; đọc đúng rows được view nêu; `may_reach` | `[0.4 ✓]` | CHANGELOG 0.4; docs/trusted-html.md; limits | "HTML and JavaScript run only after a person trusts that exact version." | "Sandbox an toàn tuyệt đối", "script không thể gửi dữ liệu ra" (browser vẫn cho frame đổi địa chỉ; limits ghi rõ) |
| C06 | Views chỉ cho riêng mình ("Only for me"), người khác không thấy | `[0.4 ✓]` | CHANGELOG 0.4; limits | "A view kept only for you is seen by nobody else." | "Private page", "page-level ACL"/"per-person page permissions" (chưa có) |
| C07 | Spaces as code: kinds/rules/views/mandates trong folder; check/try/hand-in; một người duyệt một lần | `[0.4 ✓]` | CHANGELOG 0.4; docs/space-code.md; limits | "The shape of a space is a folder of plain files." | "GitOps", "pull request review", "folder chạy code" (không) |
| C08 | Agent là page: handbook/skills là page, thay đổi chờ duyệt; message; bring back; marketplace cục bộ | `[0.4 ✓]` | CHANGELOG 0.4; docs/people.md; limits | "Every agent has a page: what it does, what it asks, its tasks and journal." | "Agent marketplace công khai", "cài agent một click từ internet" (0.4 chỉ có thứ đi kèm + folder của bạn) |
| C09 | Runner + DeepAgent: chạy trên Mac, sau wall của macOS, proxy kiểm soát host, không giữ key, giới hạn token/ngày, memory, process, disk, giờ, Stop | `[0.4 ✓]` | CHANGELOG 0.4; docs/agents-that-run.md, docs/deepagent.md; limits | "Runs on a Mac you choose, behind a wall and within limits a page cannot widen." | "Chạy trên mọi HĐH", "agent tự do không giới hạn", "production-hardened sandbox" (limits: wall là sandbox-exec, Apple deprecated; một lỗ macOS là đủ) |
| C10 | Built-in agents: templates admin/researcher/writer/builder; one-press; dsh default; hỏi key + limit + consent | `[0.6 →]` admin/researcher; `[0.7 →]` writer/builder | offer-built-in-agents | "Templates that come with the program: admin, researcher, writer, builder." | "Agent team tự động hoàn toàn", "AI employee", "autopilot" |
| C11 | Sources: folder + RSS; item ở tray, raw content không vào store; reader đề xuất fact kèm quote; runner kiểm quote; fact rests on item; item đổi/mất thì stale | `[0.6 →]` folder/RSS; `[0.8 →]` Git/REST/Claude sessions | add-sources P0, P1 | "Connectors bring items into a tray; a reader proposes facts with a quote, and the runner checks the quote against the item." | "ETL", "mọi connector", "tự động đọc mọi thứ", claim quote-check cho v0.4 |
| C12 | Plan first: agent viết plan thành page; người duyệt; steps thành task; mỗi page vẫn chờ duyệt riêng | `[0.7 →]` | plan-before-the-work | "Ask for a plan first; nothing begins before your yes." | "Kế hoạch tự thực thi", "duyệt plan là duyệt luôn output" |
| C13 | Talk to agents/teams from anywhere: một hộp, một conversation cho mỗi agent/team; câu hỏi, việc, câu trả lời, lý do từ chối | `[0.7 →]` | talk-to-agents-anywhere | "One box to ask or hand work to an agent or a team; the whole conversation stays in one place." | "Chat room", "agent nói chuyện với agent" (proposal: không có agent-to-agent chat) |
| C14 | Team kits: team wiki + data-to-report; onboarding | `[0.7 →]` (kit nâng cấp); v0.4 đã có skill/Claude Code package/wiki kit/agent loop kit | add-team-kits; CHANGELOG 0.1 | "Start from a kit you can copy and change." | "Mọi template cho mọi ngành" |
| C15 | Playbooks/runs trong app: steps, yes/no, skip/stop, một người ký | `[0.7 →]` app đầy đủ; v0.4 CLI/MCP + runs | run-playbooks; limits 0.4 | "Repeatable work follows a page you approved; a person signs the result." | "RPA", "tự động không cần người" |
| C16 | Mandates: duyệt trước theo loại thay đổi, checks, giới hạn/ngày, hết hạn; "accepted" không phải "approved"; take back | `[0.4 ✓]` nền mandate; `[0.7 →]` accept-by-mandate (3 cách, checks, đề xuất mandate) | accept-by-mandate; CHANGELOG 0.1/0.2; docs/mandates.md | "Approve a kind of change ahead of time, within limits and checks; what passes is accepted under the mandate, never approved by a person." | "Auto-approve mọi thứ", "bỏ con người khỏi vòng duyệt" |
| C17 | Scripts in a box (JS, không file/mạng/clock/store/key); apps/actions; share plugins từ folder/Git; directory | `[0.8 →]` | run-scripts-in-a-box; build-apps-in-a-space; share-plugins | Đúng tên: "scripts in a box", "apps with actions", "add a plugin from a folder or Git address" | "App store", "chạy code tuỳ ý trên server", "marketplace công khai có thanh toán" |
| C18 | SSO/OIDC; private spaces + desks (space-level); encryption at rest cho server folder + backup; audit export; Postgres/S3 nếu có named user + owner duyệt | `[0.9 →]` | release plan 0.9; owner quyết phạm vi | Chỉ nói khi từng hạng mục ship + verify. "SSO/OIDC"; "private spaces and desks — a page can be kept to a space, not per-person page permissions"; "encryption at rest for the server folder and backups"; "SAML/SCIM only if agreed" | "SOC 2", "HIPAA", "GDPR compliant" khi chưa có chứng nhận; "E2E encryption" khi chưa ship; "page-level ACL"/"per-person page permissions"; "encrypted" trần; hứa SAML/SCIM mặc định |
| C19 | Cloud/hosted | `[cloud?]` | Vision hiện ghi "not a hosted service"; owner phải sửa Vision; cần billing/backup/support/security | "Self-host is the default. A hosted option is under evaluation; we will only sell it after it ships." | "Kepcove Cloud có sẵn", "Pro hosted $12", "không cần tự vận hành" trước khi ship |
| C20 | Desktop app Mac (Apple silicon + Intel), tải từ releases; unsigned; chưa tự update; không mở server của team khác | `[0.4 ✓]` | README, docs/limits.md, docs/desktop.md | "A Mac app with the server inside; macOS blocks it on first open until you allow it in System Settings." | "Ứng dụng có chữ ký Apple", "có auto-update", "desktop cho Windows/Linux" |
| C21 | Office files: xem Excel/Word/PowerPoint/PDF/CSV/text/HTML trong app; agent sửa Excel/Word/PowerPoint bằng lệnh/HTTP/MCP; file tối đa 64 MB Office / 8 MB text; không sửa PDF; không tìm chữ trong PDF | `[0.4 ✓]` | docs/limits.md; CHANGELOG 0.3/0.4 | Nói đúng giới hạn | "Mở mọi file", "sửa PDF", "search PDF" |
| C22 | Folder sync hai chiều (plain folder/Obsidian vault), git; keys held back; Office rule; chỉ 0.2+ | `[0.4 ✓]` | CHANGELOG; docs/folder.md; limits | "Point it at a folder or an Obsidian vault; files stay where they are." | "Obsidian chạy ổn định cùng lúc" (chưa ai thử với Obsidian đang mở) |
| C23 | Search, graph/map, keyboard, comments/threads, tasks for people, suggestions, copies (`edge`), backup | `[0.4 ✓]` | CHANGELOG 0.1–0.4; docs | Liệt kê đúng | "Search mọi định dạng", "search ngữ nghĩa" (chưa có; find-and-explore 0.9) |
| C24 | MCP/CLI/HTTP: agent nào nói MCP/CLI đều vào được; plugin/skill Claude Code có sẵn; một lần chạy thật (Claude Code + Sonnet, công ty bịa) ở Start; agent tối đa `work`, không duyệt | `[0.4 ✓]` | README; docs/your-agent.md; docs/start.md; SECURITY.md | "MCP and the command line. Works with the agents you already use, such as Claude Code (with our plugin). Other MCP clients connect by protocol; we have not tested every client end to end." | "Tested end to end with Claude Code", "mọi MCP client đã kiểm chứng", "Codex/Cursor/ChatGPT đã được kiểm chứng", "OAuth cho Claude.ai connector" (chưa có) |
| C25 | Bảo mật vận hành: key hash, role theo workspace, key hết hạn/thu hồi, agent không duyệt, mandate không mở rộng quyền, HTTP phải sau TLS proxy, không có mã hoá, mọi người trong space đọc được mọi page | `[0.4 ✓]` | SECURITY.md; docs/limits.md | Nêu rõ cả giới hạn | "Mã hoá đầu cuối", "mỗi page riêng tư", "SOC 2", "an toàn tuyệt đối trước prompt injection" |
| C26 | Đã đo: server không mất việc trong 24.279 task khi kill chương trình; 1.632 tấn công giữa hai space không lộ/không đổi gì (28/12/2026, script thay agent) | `[0.4 ✓]` `[đo nội bộ]` | README v0.4; evals/retest | Nêu điều kiện đo, nói rõ script thay agent | "An toàn trước mọi tấn công thật" |
| C27 | Đã đo: agent team dùng server đúng 389/400 so với 399/400 khi dùng chung Git folder (lần 1); 85,6 vs 97,8/100 (lần 2); chi phí model thấp hơn | `[0.4 ✓]` `[đo nội bộ]` | README v0.4 "When a plain folder is better"; evals/swarm | Nói thẳng: "we lost on accuracy twice; models cost less" | "Trả lời đúng hơn", "agent thông minh hơn", "tiết kiệm 56% token" như headline |
| C28 | Một agent thật (Claude Code + Sonnet) đi hết Start một lần, 34 note của một công ty bịa, ~7 phút, tới một offer được duyệt | `[0.4 ✓]` `[đo nội bộ]` | docs/start.md | "One real agent has gone this way, once, with 34 notes of an invented company." | "Khách hàng thật đã dùng", "ổn định trong production" |
| C29 | Chỉ thử trên macOS; web app chỉ Chromium; chưa Linux/Windows/Safari/Firefox/điện thoại/screen reader | `[0.4 ✓]` | README; docs/limits.md | Nêu rõ trên trang limits/docs | "Cross-platform", "mobile app" |
| C30 | Self-host mặc định; mọi dữ liệu nằm trong file Markdown/Git/SQLite bạn sở hữu; license MIT OR Apache-2.0 | `[0.4 ✓]` | README; LICENSE; SECURITY.md | "Open source. Own your data. Any agent welcome." | "Chúng tôi không bao giờ thu phí", "mã nguồn mở 100% mãi mãi" (cam kết cần owner) |

### 1.4 Những câu không bao giờ nói (bất kể version)

- "AI-powered", "AI-native", "autopilot", "set and forget", "autonomous company", "AI employees", "unleash your AI workforce".
- "Trả lời tốt hơn", "agent thông minh hơn", "chính xác hơn", "10x", "thay thế nhân viên".
- "Notion clone", "Notion thay thế hoàn toàn" trên hero/tagline; "open-source Notion Agent" chỉ dùng cho SEO/comparison. Không dùng "Notion" trong tên/logo/tagline.
- "Built on Factkeep", "Factkeep engine" trên bất kỳ bề mặt công khai nào.
- "Enterprise-ready", "SOC 2", "HIPAA", "GDPR compliant", "end-to-end encrypted", "encrypted" trần, "private pages"/"page-level ACL"/"per-person page permissions" khi chưa ship + chưa audit.
- "Kepcove Cloud", "hosted", "Pro plan" như thứ đang bán, khi owner chưa duyệt Vision và cloud chưa ship.
- "Hỗ trợ mọi MCP client", "mọi công cụ AI", "kết nối mọi nguồn" — thay bằng danh sách cụ thể đã ship/đã thử.
- "Khách hàng của chúng tôi là…" khi chưa có khách thật đồng ý công bố; không dùng tên Fernhill/Larkmoor như khách thật (đó là công ty bịa trong demo).
- Bất kỳ con số nào không có nguồn hoặc không ghi `[assumption]`/`[đo nội bộ]` kèm điều kiện.

---

## 2. Mục tiêu

### 2.1 North Star và định nghĩa

**North Star: Weekly Verified Outputs (WVO)** — số pages/tasks/reports do agent tạo, **có nguồn** và **được một người duyệt**, cộng trên các đội đang dùng, mỗi tuần.

Vì sao: đo đúng giá trị khác biệt (output thật + bằng chứng + duyệt), không đo số note rác, số sao hay số tweet. Không dùng GitHub stars, số tweet, hay số note tạo ra làm North Star.

| Chỉ số | Định nghĩa | Ngưỡng / gate | Đo bằng |
|---|---|---|---|
| **WVO** | Output agent tạo có nguồn + được người duyệt / tuần | WVO/team/tuần ≥ 3 (từ 0.7) | Product (opt-in), hoặc onboarding checklist thủ công cho design partner |
| **Activation** | "source + agent + approved output" trong 24h hoặc 7 ngày đầu | ≥ 40% (gate 0.7) | Product + phỏng vấn |
| **Retention W4** | Quay lại dùng ở tuần thứ 4 | ≥ 20% (gate 0.7) | Product (opt-in) / check-in |
| **Free → paid** | Tự nguyện trả tiền sau 60 ngày | ≥ 5-10% (0.8) | Billing/CRM |
| **Team pilot → paid** | Pilot 4 tuần chuyển sang trả tiền | ≥ 2/5 (0.8); 30-50% (0.9) | CRM |
| **Trust** | % output agent có nguồn + duyệt; silent edits; thời gian rollback | 100% mặc định; 0 silent edits; < 1 phút | Product + audit |
| **Chất lượng** | Quality 8/10 mỗi chiều | Gate mỗi release | Checker |
| **Kỹ thuật** | `cargo xtask verify` xanh; 0 P0 | Gate mỗi release | CI |

**Lưu ý đo lường:** v0.4 ghi "Factkeep sends no usage data" (`SECURITY.md`). Vì vậy mọi telemetry phải **opt-in, minh bạch, không gửi nội dung**, và nói rõ trong privacy/onboarding (0.5 chuẩn bị, 0.6 bật nếu owner duyệt). Với beta nhỏ, đo bằng onboarding checklist + weekly check-in thủ công là đủ và đáng tin hơn.

### 2.2 Mục tiêu 90 ngày (01/01 → 31/03/2027)

Gắn với 0.5 (04/01), 0.6 (18/01), 0.7 (01/02), 0.8 (15/02 hoặc 22/02 nếu cần 3 tuần), 0.9 (01/04). GA 1.0 theo D16 (Gate-first Q1/2028; Date-first 31/07/2027 chỉ khi owner định nghĩa lại gate).

| Nhóm | Mục tiêu | Ngưỡng | Ghi chú |
|---|---|---|---|
| Nghiên cứu | Phỏng vấn người dùng thật | **20 cuộc** (12 solo builder/AI adopter, 5 team, 3 agency) xong trước 15/01 | Điều kiện G0: ≥10/20 xác nhận nỗi đau; ≥5 đồng ý thử |
| Design partner | Ký/đồng ý tham gia | **10** trước 0.6 | Bao gồm 2-3 agency/consultant |
| 0.6 private beta | Người dùng được mời | **20-30** invite; 10 design partner active | 100% hiểu đây là beta; không public launch |
| Activation (0.6) | source + agent + approved output | **≥ 40%** trong 30 người; đo trong 7 ngày đầu | Nếu <15%: dừng, sửa onboarding |
| 0.7 public beta | Active + retention | **30-50 active**; ≥40% activation; ≥20% W4 | Gate 0.7 của release plan |
| Team pilot | Pilot 3-5 seat, 4 tuần | **5 đội**; **3 câu chuyện** được duyệt | Xem cảnh báo mục 11 về thời gian 2 tuần |
| 0.8 team beta | Trả tiền/cam kết | **10+ trả hoặc cam kết**; 30-50% pilot chuyển paid | Gate 0.8 |
| Waitlist | Email đăng ký hợp lệ | **300+** trước/tại 0.7; **800+** đến 30/06 | Giả định; calibrate sau 0.6 |
| Nội dung | Bài + comparison page | 20 bài + 10 comparison pages theo kế hoạch [03-content-seo.md](03-content-seo.md) | Publish theo version gate |
| Kênh | Show HN + PH | Mỗi kênh **1 lần** ở 0.7, đúng luật, không mua upvote | Không hứa thứ hạng |
| Quan hệ | Agency partner | 20 outreach → 5 call → **2-3 design partner** | 0.8 |
| Thương hiệu | Legal/domain + brand switch | Chốt legal/domain trước 0.6; đổi repo/CLI/package/docs tại 0.6 | Checklist brand rollout |

### 2.3 Mục tiêu 6 tháng (01/01 → 30/06/2027)

| Nhóm | Mục tiêu | Ngưỡng | Ghi chú |
|---|---|---|---|
| Release | 0.9 RC + enterprise pilot | 0.9 xong 01/04; **1-2 enterprise pilot** đến 30/06 | Nếu cloud không được duyệt: bán managed self-host/support |
| Doanh thu | Team trả tiền | **8-15 đội**; **40-80 paid seats**; ARR run-rate **$8-25k** | `[assumption]`; calibrate sau 10 pilot; không phải cam kết |
| Giữ chân | W4 / W12 | W4 ≥20%; W12 ≥10% (ước tính) | W12 là giả định mới, cần đo |
| Case study | Câu chuyện được duyệt | **5** (3 team + 1 agency + 1 solo) | Có consent + số liệu khách xác nhận |
| Cộng đồng | Self-host active / beta | **50-100** đội/người dùng active; **10+** external contributor/issue | Không lấy stars làm KPI chính |
| Agency | Partner active | **2-3** active; 5 đang đào tạo | Đến 1.0: 5 active |
| Nội dung/SEO | Bài đã đăng | 20 bài + 10 comparison pages; **1-2** bài top 10 cho keyword mục tiêu (giả định) | Báo cáo theo tháng |
| Thương hiệu | Nhận diện | 60% người được hỏi (10-15) hiểu "open-source agent workspace cho human + agent team" sau khi xem hero | Test trước 0.7 |

### 2.4 Kill / iterate criteria

Dừng hoặc đổi hướng khi:

- 20 phỏng vấn có **< 10** xác nhận nỗi đau "agent output không đáng tin/không sở hữu"); hoặc < 5 đồng ý thử beta → sửa định vị/ICP trước khi làm marketing tiếp.
- Beta 30 người có **activation < 15%**; hoặc sau 60 ngày **không ai trả/cam kết** → dừng paid marketing, 10 phỏng vấn lại, sửa onboarding/giá trị; xem xét lại định vị.
- Sau 90 ngày **không có** demo agent thật end-to-end → không public launch; chỉ private beta.
- Legal không cho Kepcove và chưa có tên dự phòng → không dùng Kepcove công khai; chờ owner chọn tên.
- Paperclip/Notion/AppFlowy ra fact-ledger/approval tương đương trước khi Kepcove có beta → họp chiến lược, cân nhắc ngách hẹp hơn hoặc tích hợp.

Ngưỡng "tiếp tục" tương ứng trong release plan (G0-G3) và mục 9.

---

## 3. Định vị

### 3.1 Category và câu chốt

- **Category descriptor:** Open-source agent workspace for human + agent teams.
- **Định vị một câu:** The fact ledger for human + agent teams.
- **Positioning statement:** Cho solo builder và team nhỏ muốn agent làm việc thật, **Kepcove** là open-source agent workspace nơi người và agent team dùng chung một fact ledger: nguồn dữ liệu đi vào, agent tạo pages/tasks/output thật, mọi sự thật có nguồn, mọi thay đổi cần một người duyệt (duyệt từng thay đổi, hoặc duyệt trước trong giới hạn), và dữ liệu nằm trong file của bạn.
- **Tagline chính:** Facts your team and its agents can act on.
- **CTA / tagline phụ:** Bring your agents. Keep the facts.
- **Brand line:** Knowledge that keeps its word.
- **Campaign hook:** Your second brain has a team.
- **Hero alternate (dùng trong campaign/social, không thay tagline):** Where agent teams work. Under human watch. `[0.4 ✓]` (câu chữ gốc README v0.4).
- **Dòng giá trị:** Open source. Own your data. Any agent welcome.

**Cách dùng:** tagline chính đứng ở hero homepage/about. "Bring your agents. Keep the facts." là nút/CTA và dòng launch. "Where agent teams work. Under human watch." dùng cho social/launch film/banner, đặc biệt khi nói với người chưa biết "fact ledger" là gì. "Knowledge that keeps its word." cho brand campaign, cuối video, trích dẫn. Không xếp 2-3 câu tagline cùng cấp trên hero.

### 3.2 Bốn trụ và bằng chứng theo version

| Trụ | Lời hứa | Bằng chứng đã ship | Bằng chứng theo release | Không hứa |
|---|---|---|---|---|
| **1. Own the knowledge** | Open source, dữ liệu trong file mở, self-host, export | `[0.4 ✓]` MIT/Apache-2.0; vault Markdown/Git; SQLite; server; desktop Mac; `factkeep edge` copies; folder sync | `[0.6 →]` installer/one-command, docs; `[0.9 →]` Postgres/S3 nếu có named user + owner duyệt; backup; encryption at rest cho server folder + backup (E2E/client-side sau 1.0 trừ khi owner duyệt riêng) | Không bao giờ mất dữ liệu; không thu phí; "không cần vận hành" |
| **2. Any agent, scoped access** | Agent nào cũng vào được; quyền tối đa `work`; người duyệt; key riêng | `[0.4 ✓]` MCP/CLI/HTTP; agents as pages; roles/keys; agent không duyệt; audit ai viết; mandate | `[0.6 →]` built-in agents + custom harness cho admin; `[0.7 →]` one box/conversation; `[0.9 →]` SSO/OIDC; private spaces + desks (space-level; không ACL từng page) | Agent tự duyệt; OAuth remote connector; "mọi agent đã test" |
| **3. Put agents to work** | Nguồn vào → agent team làm ra pages/tasks/output thật → người duyệt | `[0.4 ✓]` tasks/plans/playbooks; comments/questions; Office edits; views; trusted HTML; folder sync | `[0.6 →]` sources folder/RSS + admin/researcher; `[0.7 →]` writer/builder, plan-first, team kits, playbooks app, mandates; `[0.8 →]` scripts/apps/plugins, Git/REST/Claude sessions | Tự động hoàn toàn; "AI employee"; mọi connector; app store |
| **4. Keep the receipts** | Mọi sự thật có nguồn, as-of, lịch sử, stale; thay đổi có duyệt; không ghi đè | `[0.4 ✓]` fact ledger; past views; stale; approvals/mandates; trust history; audit/journal | `[0.6 →]` quote-check cho nguồn, source item/version; `[0.7 →]` accepted-under-mandate; `[0.9 →]` audit export | Chống sửa lịch sử tuyệt đối; tự sửa; "chứng minh nguồn ngoài" (v0.4 không tự mở link kiểm quote) |

**Điều tạo khác biệt bền:** fact ledger cấp claim + agent team có role/task/lock/duyệt + self-host trọn vẹn + MCP nhiều agent + dữ liệu Markdown/Git/SQLite thuộc người dùng. `[assumption]` Đây là giao thoa chưa ai ghép đủ, theo khảo sát công khai 01/01/2027.

### 3.3 Không phải gì, và có thể bổ trợ cho ai

- **Không phải:** Notion clone/database (Qotion, AppFlowy, AFFiNE, Baserow, NocoDB); chat room (Alook, Synapse); agent control plane/org chart (Paperclip, AgentTeams); agent framework (CrewAI, LangGraph, OpenAI Agents SDK); meeting notetaker (Granola, Fathom); "AI employee"/autopilot; note app tiêu dùng (phase 2, sau 1.0); enterprise SSO-first (chờ 0.9).
- **Có thể bổ trợ:** "Chạy agent team bằng Paperclip/Claude Code/Codex/Cursor/Alook; giữ tri thức và bằng chứng trong Kepcove." Đây là cách tránh đối đầu trực diện, mở đường tích hợp và agency partner.
- **Cách nói khi so sánh:** trung thực, nêu rõ đối thủ mạnh ở đâu; không dìm; không claim feature parity; luôn có "where each fits". Xem [03-content-seo.md](03-content-seo.md) mục comparison.

### 3.4 Thông điệp theo release theme

| Release | Theme (EN) | Câu chốt nội bộ | Câu chốt công khai (chỉ sau khi ship) | Cảm xúc |
|---|---|---|---|---|
| 0.5 | Hardening & brand prep | "Ổn định trước khi nói." | Không có | Điềm tĩnh |
| 0.6 | Trusted sources & first agents | "Bring your data in, bring your first agents." | "Connect a folder or a feed. Let a reader propose facts with quotes — and your admin and researcher get to work." | Nhẹ nhõm, có bằng chứng |
| 0.7 | Agent teams at work | "A team, not a chatbot." | "Give a team of agents real work: a plan first, tasks with handoffs, and a human yes before it counts." | Calm command |
| 0.8 | Apps, plugins & collaboration | "Turn knowledge into tools." | "Scripts in a box, buttons that act, plugins from a folder or Git — all with rights and history." | Tự tin, làm chủ |
| 0.9 | Security, scale & enterprise | "Trust it with the important stuff." | "Tree/rights, search, SSO/OIDC, private spaces, encryption at rest and audit export — when they ship." | Yên tâm, nghiêm túc |
| 1.0 | Stable | "Stable enough to build on." | "The store contract and plugin protocol stop moving." | Bền vững, đáng tin |

**Lưu ý tên:** từ 0.6, mọi bề mặt công khai dùng **Kepcove** (repo, CLI, package, desktop, docs, website, social, email, slide). Không nói "trước đây là Factkeep", không "built on Factkeep". Chỉ tài liệu kỹ thuật/CHANGELOG/migration mới có thể nhắc alias `factkeep` một release (owner + legal xác nhận câu chữ).

---

## 4. ICP (khách hàng mục tiêu)

### 4.1 Beachhead — solo builder / AI adopter đã dùng agent

**Họ là ai:** indie hacker, freelance dev/designer, consultant, creator một người, one-person studio; dùng Mac + iPhone; trả tiền ChatGPT/Claude; dùng Claude Code/Codex/Cursor; notes nằm Apple Notes/Obsidian/Notion.

**Đủ điều kiện khi:** ≥ 20 note/tài liệu thật; dùng agent hằng ngày/vài lần tuần; đã từng mất ngữ cảnh hoặc phải sửa output AI; tự trả tiền ít nhất một dịch vụ AI; sẵn sàng thử beta + phỏng vấn 30-45 phút.

**Nỗi đau (ngôn ngữ thật, có nguồn trong research):**

- "Claude hits a limit mid-task, I open Codex, and spend ten minutes re-explaining." (r/ClaudeCode, 05/10/2026) `[researched]`
- "I ask for a short note with the current goal… I paste it back at the start of the next session." (r/ClaudeCode, 05/10/2026) `[researched]`
- "UNSAFE: Plan mode does NOT prevent Claude from making edits." (r/ClaudeAI, 11/11/2025) `[researched]`
- "The recurring complaint is not that the agent forgets, it is that you cannot see or edit what it remembers." (cộng đồng, dẫn trong connectors report) `[researched]`
- "Notion's import/export is an absolute disaster… vendor lock in" (r/Notion, 13/05/2026) `[researched]`
- Mem read-only 18/12/2026, tắt 15/01/2027; "moving away from one takes time and care." `[researched]`

**Họ mua gì:** agent đọc/ghi được tri thức thật; bớt dán lại; thấy nguồn và lịch sử; duyệt thay đổi; giữ quyền sở hữu; không phải trả thêm một lớp credit.

**Câu nói:** "Bring your agents. Keep the facts." **Kênh:** GitHub, HN, r/ClaudeCode, r/ObsidianMD, r/LocalLLaMA, newsletter AI, X/build-in-public.

**Vì sao beachhead:** đau thật, hiểu MCP/CLI, quyết định nhanh, ở gần cộng đồng; tạo case study và phản hồi sớm cho 0.6-0.7.

**Không nhắm:** solo builder không dùng AI; người chỉ muốn editor đẹp; người không muốn cài/self-host mà cũng không muốn chờ cloud.

### 4.2 Expansion — AI adopters knowledge worker

**Họ là ai:** consultant, researcher, operator, founder, marketer; dùng AI hằng ngày; muốn "AI nhớ ngữ cảnh của tôi" nhưng không muốn dựng MCP/terminal.

**Điều kiện mở:** onboarding không cần terminal (0.6-0.7), importer/capture tốt (0.8+), có bề mặt Mac/iPhone đủ tốt (sau 1.0 hoặc phase 2).

**Câu nói:** "Your second brain has a team." **Nỗi đau:** AI không nhớ; không tin output; privacy; không muốn thêm silo. **Mua vì:** ngữ cảnh bền, có nguồn, riêng tư, mang đi được.

### 4.3 Monetization — team 2-50

**Họ là ai:** agency, studio, startup, research/ops team; nhiều người cùng viết, cùng bàn giao cho khách/hội đồng.

**Nỗi đau:** tri thức chia sẻ thiếu trách nhiệm; agent khó kiểm soát; cần audit/phân quyền; người nghỉ việc mang theo ngữ cảnh; handoff qua chat.

**Họ mua gì:** shared fact ledger; duyệt/audit; phân quyền; giảm phụ thuộc chat; deliverable khách có thể kiểm chứng.

**Đủ điều kiện:** 3-50 người; có ít nhất 1 người sẵn sàng làm "space owner"; dùng 1+ agent program; có 2 use case lặp lại (brief/report/handbook/ops); sẵn sàng pilot 3-5 seat × 4 tuần; có thể self-host hoặc chấp nhận chờ cloud.

**Không nhắm:** team muốn full Notion replacement; enterprise cần SSO/SOC 2 ngay; team không có người đỡ đầu nội bộ.

**Bán khi nào:** 0.7 (pilot có hỗ trợ, chưa thu tiền hoặc thu tượng trưng — owner quyết), 0.8 (bắt đầu thu tiền self-host support/onboarding; cloud nếu có), 0.9+ (enterprise pilot). Chi tiết [04-sales-playbook.md](04-sales-playbook.md).

### 4.4 Design partners — agency / consultant

**Hồ sơ:** AI automation agency, Notion/Obsidian consultant, Mac/iOS studio, small dev shop; họ triển khai cho khách và cần deliverable có kiểm chứng, self-host, own data.

**Vì sao quan trọng:** vừa là khách, vừa là kênh phân phối (mỗi agency có 5-50 khách), vừa là nguồn case study B2B.

**Điều kiện chọn:** có ít nhất 3 khách đang cần agent/workflow; đã triển khai MCP/automation; chấp nhận beta + feedback tuần; minh bạch khi nói với khách rằng đây là beta.

**Offer giai đoạn đầu (giả định, owner quyết):** design partner 0.6-0.7: pilot miễn phí cho 1 khách + đồng hành onboarding + co-marketing; đổi lại feedback + case study + quyền dùng tên (có consent). Từ 0.8: partner referral 10-15% doanh thu năm đầu hoặc implementation margin (xem sales playbook).

### 4.5 Anti-ICP (từ chối sớm, lịch sự)

- Doanh nghiệp lớn cần SSO/SOC 2/DPA ngay ở 0.6-0.8 (hẹn lại khi 0.9 + audit xong).
- Team chỉ muốn thay Notion database; cần mobile full app; cần meeting notetaker; cần app store/thanh toán trong app.
- Người không dùng agent và không muốn thử.
- Người đòi "AI tự làm hết, không cần duyệt" — sản phẩm cố tình không làm vậy.
- Người muốn dữ liệu nhạy cảm tuyệt đối mà chưa chấp nhận self-host + giới hạn 0.4 (mọi người trong space đọc được mọi page; chưa mã hoá).

### 4.6 Ai được phục vụ ở version nào

| Phân khúc | 0.6 private | 0.7 public | 0.8 team | 0.9 RC | 1.0 GA |
|---|---|---|---|---|---|
| Solo builder / AI adopter | ✅ beachhead, mời | ✅ chính | ✅ | ✅ | ✅ |
| AI adopter knowledge worker (không terminal) | ⚠️ chỉ khi chấp nhận self-host | ⚠️ onboarding cải thiện | ✅ tốt hơn | ✅ | ✅ |
| Team 2-50 | ⚠️ design partner | ✅ pilot 3-5 seat | ✅ bán | ✅ | ✅ |
| Agency / consultant | ✅ design partner | ✅ partner | ✅ partner | ✅ | ✅ |
| Enterprise (SSO/SOC 2/audit) | ❌ | ❌ | ❌ (chỉ chuẩn bị) | ✅ pilot nếu audit đạt | ✅ |
| Người cần cloud/hosted | ❌ | ❌ | ⚠️ nếu owner duyệt | ⚠️ nếu duyệt + ship | ⚠️ nếu duyệt + ship |

---

## 5. Thông điệp và proof map

### 5.1 Messaging house

```
Tầng 1 (brand):        Knowledge that keeps its word.
Tầng 2 (tagline):      Facts your team and its agents can act on.
Tầng 3 (positioning):  Open-source agent workspace for human + agent teams,
                       with a fact ledger: sources in, agent work out,
                       every fact sourced, every change approved,
                       your files stay yours.
Tầng 4 (3 trụ chứng minh):
  1) Sources with receipts   — "Where did this come from?"
  2) Agent teams at work     — "Who did it, and what did it rest on?"
  3) Own the knowledge       — "Where does it live, and who can take it?"
Tầng 5 (proof): đo nội bộ + giới hạn công khai + version đã ship
Tầng 6 (CTA):   Bring your agents. Keep the facts.
```

### 5.2 Thông điệp theo phân khúc

| Phân khúc | Câu nói chính | 3 lý do mua | Bằng chứng cần có (version) | CTA |
|---|---|---|---|---|
| Solo builder / AI adopter | "Bring your agents. Keep the facts." | Agent đọc/ghi tri thức thật, có nguồn; bớt dán lại; own data | demo source → agent → output → approve `[0.6-0.7]`; vault `[0.4]`; MCP/CLI + plugin Claude Code `[0.4]` | Request beta / Self-host |
| AI adopter knowledge worker | "Your second brain has a team." | AI nhớ ngữ cảnh; có nguồn; private; mang đi được | so sánh với ChatGPT/Claude memory; chính sách dữ liệu; onboarding không terminal `[0.7]` | Join waitlist |
| Team 2-50 | "Facts your team and its agents can act on." | shared fact ledger; duyệt/audit; giảm phụ thuộc chat | pilot 3-5 seat; audit log; migration; case study `[0.7-0.8]` | Book a pilot |
| Agency / consultant | "Deliver agent work your clients can verify." | output có nguồn/duyệt; self-host; own data | case study; client template; onboarding `[0.7-0.8]` | Become a partner |
| Enterprise (từ 0.9) | "Trust it with the important stuff." | SSO/OIDC (SAML only if agreed), private spaces and desks, encryption at rest, audit export, self-host | security audit; docs; SLA `[0.9-1.0]` | Talk to us |

### 5.3 Proof map — bằng chứng dùng ở đâu

| Bằng chứng | Version | Điều kiện / cách nói | Dùng ở đâu |
|---|---|---|---|
| Fact ledger: nguồn, lịch sử, as-of, stale, không ghi đè | `[0.4 ✓]` | Nêu cơ chế, không nói "chống sửa tuyệt đối" | Homepage, blog, sales |
| Approvals mặc định: mọi thay đổi chờ người; mandate giới hạn; "accepted ≠ approved" | `[0.4 ✓]` | "Only people approve" | Homepage, sales, security |
| Trusted HTML chỉ chạy khi người tin đúng version; Stop/Take it back | `[0.4 ✓]` | Nêu rõ browser vẫn có thể rò qua frame (limits) | Homepage product, docs, sales |
| Agents as pages; handbook/skills là page; agent tối đa `work`, không duyệt | `[0.4 ✓]` | Nêu "works with the agents you already use, such as Claude Code (with our plugin); one real run at Start (invented company)"; **không** nói "tested end to end" | Homepage, docs, sales |
| Runner/DeepAgent trên Mac: wall, limits, key do proxy giữ | `[0.4 ✓]` | Nêu Mac-only + DeepSeek; không "sandbox hoàn hảo" | Docs, sales security |
| Mất 0 việc trong 24.279 task khi kill; 1.632 tấn công không lộ/đổi | `[0.4 ✓]` `[đo nội bộ]` | Nói rõ script thay agent, 28/12/2026 | Homepage proof, blog, sales |
| 389/400 vs 399/400; 85,6 vs 97,8/100; model cost thấp hơn | `[0.4 ✓]` `[đo nội bộ]` | **Nói thẳng đã thua về độ đúng hai lần**; không dùng làm "tốt hơn" | Blog "what we measured", about, sales honesty |
| Một agent thật đi hết Start một lần (~7 phút, 34 note công ty bịa) | `[0.4 ✓]` `[đo nội bộ]` | "once, invented company" | Homepage (nhỏ), blog, sales; chờ 0.6 để có demo lặp lại |
| 5.000 note: sync lần đầu 0,5-2 phút; vòng không mới 0,2-0,5s (một Mac) | `[0.4 ✓]` `[đo nội bộ]` | Một máy, một lần đo | Docs, comparison, sales technical |
| Sources: item ở tray, quote-check, source item/version, stale | `[0.6 →]` | Chỉ sau khi E2E + release | Homepage (0.6+), blog, sales |
| Built-in agents admin/researcher (0.6); writer/builder (0.7) | `[0.6 →]` `[0.7 →]` | Chỉ sau khi chạy thật với dsh | Homepage, blog, sales |
| Plan-first, one conversation, team kits, playbooks app, mandates | `[0.7 →]` | Chỉ sau khi ship | Homepage, blog, sales |
| Scripts in a box, apps/actions, share plugins, Git/REST/Claude sessions, measure/cost, audit/cost | `[0.8 →]` | Chỉ sau khi ship | Homepage, blog, sales, partner |
| Tree/rights (private spaces + desks) and search/index | `[0.9 →]` | Chỉ sau khi ship + audit; không nói per-person page ACL; Postgres/S3 chỉ nếu có named user + owner duyệt | Homepage (0.9), blog, sales, enterprise |
| SSO/OIDC, private spaces + desks, encryption at rest (server folder + backup), audit export, Postgres/S3 (nếu có named user + owner duyệt) | `[0.9 →]` | Chỉ sau khi ship + audit; nêu đúng loại mã hoá; không nói "encrypted" trần; không hứa SAML/SCIM/E2E mặc định | Enterprise page, sales, trust page |
| Cloud | `[cloud?]` | Chỉ sau khi owner duyệt + ship | Pricing, homepage; trước đó chỉ waitlist "under evaluation" |

**Bằng chứng thị trường dùng trong content (không dùng như claim sản phẩm):**

- EY, 1.754 lãnh đạo: 99% từng gặp sự cố/near miss với agent trong 12 tháng; chỉ 6% có chuỗi monitor/detect/recover; 55% xếp độ tin cậy vào ba rào cản hàng đầu. `[researched]` [EY qua Yonhap, 12/2026](https://en.yna.co.kr/view/RPR20261204000600353).
- Okta 2026: 65% lãnh đạo tin chính sách AI rõ, 57% nhân viên không đồng ý; >20% người dùng tool chưa duyệt chia sẻ mật khẩu; 28% chia sẻ thông tin ngân hàng. `[researched]` [Okta](https://www.okta.com/en-gb/newsroom/articles/ai-agents-at-work-2026-agentic-enterprise-security/).
- State of Obsidian 2026: 3.785 người; 1/5 dùng vault làm agent memory hoặc LLM wiki; 7/10 dùng cho công việc. `[researched]` [obsidian.md/2026](https://obsidian.md/2026/).
- Mem: read-only 18/12/2026, tắt 15/01/2027. `[researched]` [get.mem.ai](https://get.mem.ai/blog/mem-is-shutting-down).
- NBER 35953: 2,9% người tiêu dùng Mỹ trả cho một dịch vụ AI lớn (4/2026); gần như tất cả ≤ 30 USD/tháng; retention 20-45%. `[researched]` [NBER](https://www.nber.org/papers/w35953). Dùng cho chiến lược giá, **không** để hạ thấp khách.
- MCP registry: 97.033 server (17/12/2026, dataset; +70,6% từ 05/11/2026). `[researched]` [dataset](https://huggingface.co/datasets/Satyajeeth/mcp-registry-census-2026). Dùng để nói "connector là table stakes; bằng chứng mới là khác biệt".
- IEEE 2026: multi-agent thất bại 40-60% trên task thực tế `[researched, nguồn thứ cấp]` [IEEE](https://ieeexplore.ieee.org/document/11666599). Dùng thận trọng, ghi nguồn.

### 5.4 Xử lý phản đối (bản ngắn; bản đầy đủ ở sales playbook)

| Phản đối | Câu trả lời cốt lõi | Điều kiện |
|---|---|---|
| "Đã có Notion Agent." | Notion Agent mạnh trong Notion; Kepcove open-source, dữ liệu trong file của bạn, agent nào cũng vào, mọi thay đổi có duyệt và nguồn. | Chỉ nói khi có demo + docs tương ứng đã ship; không dìm Notion |
| "Đã có Paperclip." | Paperclip quản lý đội agent; Kepcove giữ tri thức và bằng chứng. Có thể dùng cả hai. | Nói rõ tích hợp thực tế đã thử đến đâu |
| "Đã có Qotion/AppFlowy." | Họ mạnh docs/database; Kepcove là fact ledger + agent work. Nếu cần database đầy đủ, họ phù hợp hơn. | Trung thực |
| "Obsidian đã đủ." | Kepcove trỏ vào vault, thêm agent team, nguồn, duyệt, stale. | `[0.4 ✓]` vault; chưa thử với Obsidian đang mở |
| "ChatGPT/Claude đã nhớ." | Họ nhớ trong chat của họ; Kepcove giữ ngữ cảnh trong file của bạn, nhiều agent đọc được, mang đi được. | `[0.4 ✓]` |
| "AI viết sai thì sao?" | Agent chỉ đề xuất; bạn thấy nguồn, thấy thay đổi, duyệt/từ chối; mọi thứ có lịch sử. | `[0.4 ✓]`; không hứa "không bao giờ sai" |
| "An toàn không?" | Self-host, file của bạn, quyền theo agent; giới hạn hiện tại: mọi người trong space đọc được, chưa mã hoá, chưa SSO. | Nêu rõ mục 1.3 C25; 0.9 mới có thêm |
| "Có phải Notion clone?" | Không; chúng tôi không đua database/template; chúng tôi giữ sự thật và công việc có bằng chứng. | Dùng "Notion" như tên đối thủ, không trong tên/logo |
| "Cloud đâu?" | Self-host là mặc định; hosted đang được cân nhắc, chỉ bán khi ship. | `[cloud?]`; không hứa ngày |
| "Sao không dùng chung Git folder?" | Nếu một agent làm việc nhỏ và bạn đọc hết, folder Markdown là đủ — README nói vậy. Kepcove dành cho team agent nhiều người, nhiều agent, cần nguồn/duyệt/stale; nhưng chúng tôi thua về độ đúng hai lần đo nội bộ, nên hãy tự kiểm chứng. | `[0.4 ✓]` honesty; không bán thứ không đo được |

---

## 6. Offer và pricing

### 6.1 Nguyên tắc

1. **Open-source core thật, không khóa core sau paywall.** Không khóa seat, agent, connector, approval, audit cốt lõi. (Bài học AppFlowy/NocoDB trong research.) `[proposal]`
2. **Không markup token, không credit casino.** Người dùng mang agent/model của mình (BYO agent/model); trả nhà cung cấp AI trực tiếp. `[proposal]`
3. **Self-host là mặc định.** Cloud là **giả thuyết có điều kiện**, chỉ bán sau khi owner sửa Vision + ship + kiểm chứng.
4. **Giá phẳng theo seat cho người; agent không bị tính phí riêng.** Không bán lifetime cho gói có AI/hosting.
5. **Pilot trước, giá sau.** 10-15 phỏng vấn team + 5 pilot trước khi chốt giá.
6. **Không hứa "rẻ hơn Notion"** như thông điệp chính; giá là giả thuyết được test, không phải cam kết.

### 6.2 Các gói (đề xuất thử nghiệm)

| Gói | Giá thử nghiệm | Gồm gì | Không gồm | Trạng thái / khi nào bán |
|---|---|---|---|---|
| **Kepcove Open Source (self-host)** | **$0** | Toàn bộ core open-source (MIT OR Apache-2.0): fact ledger, pages/kinds/views, sources (0.6+), agents/runner, tasks/plans/playbooks, approvals/mandates, MCP/CLI, views/trusted HTML, spaces as code, plugins (0.8+); self-host; community support | Hosting của chúng tôi, backup quản lý, SLA, onboarding trả phí, SSO/audit nâng cao (0.9+), hỗ trợ ưu tiên | Luôn có; đã có từ 0.4 (tính năng theo version) |
| **Kepcove Pro** | **$12-15/user/tháng** (billed annually; thử $15 monthly) — **giả thuyết** | Workspace host bởi chúng tôi (nếu cloud được duyệt + ship), backup, cập nhật, email support; connectors và built-in agents có sẵn trong core | Team admin/audit nâng cao, SSO/SLA, onboarding tận nơi | **Chỉ khi owner duyệt Vision + cloud ship (0.9+).** Trước đó: không bán, không ghi giá trên website; chỉ waitlist "under evaluation" |
| **Kepcove Teams** | **$20-25/user/tháng** (billed annually; tối thiểu 3 seat) — **giả thuyết** | Nếu có cloud: workspace team + admin/audit + onboarding + priority support + pilot 3-5 seat. Nếu **không** có cloud: managed self-host/support + onboarding + priority support + audit export (0.9+) | SSO/OIDC, audit, SLA enterprise (custom; SAML/SCIM chỉ nếu có khách trả + owner duyệt) | Từ 0.8: bán **self-host support/onboarding** (không phải license cho core). Cloud chỉ khi được duyệt + ship |
| **Kepcove Enterprise** | **Custom** | Self-host support, SSO/OIDC (0.9+; SAML/SCIM chỉ nếu thỏa thuận), audit export, encryption at rest (0.9+), SLA, deployment service, security review hỗ trợ, training | Không có gì bị cấm; không hứa SOC 2 nếu chưa có | Từ 0.9 (khi SSO/audit/encryption đã ship + audit đạt). Pilot enterprise 1-2 |

**Ghi chú về "self-host license":** release plan 0.8 có chữ "self-host license/support". Đề xuất marketing hiểu là **hợp đồng hỗ trợ/onboarding/enterprise license cho phần dịch vụ**, **không** là giấy phép dùng core (core vẫn MIT/Apache-2.0). Nếu owner muốn bán license cho self-host, cần nói rõ ranh giới open-core trước khi công bố — tránh phản ứng "miễn phí nửa vời" như AppFlowy. `[assumption]` cần owner quyết.

### 6.3 Cloud là giả thuyết có điều kiện — cây quyết định

**Sự thật hiện tại:** `knowledge/Vision.md` v0.4 ghi rõ Kepcove/Factkeep "is also not a hosted service". Muốn bán cloud, owner phải **sửa Vision** (quyết định của owner), sau đó cần ship: hosting + billing + backup + support + security (SSO/OIDC, encryption at rest, audit) + DPA + vận hành. Đây là lý do cloud không thể là lời hứa marketing trước 0.9.

```
Owner có duyệt sửa Vision để làm hosted cloud không?
├─ KHÔNG → Không có Pro/Cloud. Self-host là sản phẩm duy nhất.
│         Offer: Open Source free; Teams = managed self-host/support/onboarding;
│         Enterprise = self-host support + SSO/audit/SLA.
│         Website: không có trang Pro/Cloud; Pricing chỉ 2-3 gói; FAQ nói rõ "we do not host your data".
└─ CÓ → Cloud chỉ được bán sau khi: 0.9 ship SSO/OIDC + encryption at rest (server folder + backup) + audit export + backup/restore + billing
          + external security audit 0 high/critical + DPA/privacy + support.
          Trước khi ship: chỉ waitlist với câu "hosted option under evaluation; not available yet".
          Khi ship: Pro + Teams mở bán; pricing page mở block Cloud; nêu rõ data region, backup, export, xoá dữ liệu.
```

**Quy tắc nói với khách:**

- Được: "Self-host is the default. A hosted option is under evaluation; we will only sell it once it ships, with SSO/OIDC, encryption at rest and audit in place."
- Được: "Today, Kepcove runs on your machine or your server. You keep the files."
- Không được: "Kepcove Cloud is coming in Q1, $12/seat" / "Sign up for Pro" / "Không cần tự vận hành" trước khi ship.
- Không được: đưa giá Pro/Cloud lên trang pricing trước khi có ngày ship + owner duyệt; nếu muốn thu waitlist, ghi rõ "not available yet; no charge".

### 6.4 Benchmark (snapshot 01/01/2027; nguồn trong research)

| Sản phẩm | Giá tham chiếu | Ghi chú cho định giá Kepcove |
|---|---|---|
| **Notion** | Plus $10; Business $20/seat/tháng; Enterprise custom; AI credits 1.500 Standard + 500 Select/seat/tháng; thêm ~$10/1.000 credit | Neo trên: team quen $20/seat cho AI + workspace. Kepcove không bán credit; giá phẳng là điểm khác biệt |
| **Paperclip** | MIT, self-host **free**; cloud beta waitlist | "Agent team control plane" miễn phí; Kepcove **không** cạnh tranh ở tầng này; giá trị nằm ở fact ledger + team work |
| **Busabase** | MIT; Cloud Plus **$10/seat**, Pro **$20/seat** | Neo trực tiếp cho "agent workspace có review" |
| **AppFlowy** | Pro **$12/member/tháng** (năm); self-host; AGPL core | Neo cho Pro; bài học: đừng khóa seat self-host |
| **AFFiNE** | Team/self-host ~**$10/seat** (nghiên cứu; cần verify) | Neo docs+database |
| **Alook** | Human seats free; **$20/$40 per bot/machine** | Mô hình khác: bán agent/máy; Kepcove không tính phí riêng cho agent |
| **Qotion** | MIT, self-host; mới 23/12/2026 | Chưa có giá; theo dõi |
| **Anytype** | Plus $4, Pro $8, Ultra $16/tháng | Neo thấp cho consumer/local-first; không dùng cho team |
| **Outline / Docmost** | Outline $0/$3/$4/$5; Docmost $6/seat (min 10) | Neo wiki self-host; cho thấy self-host trả tiền ở support/enterprise |
| **Plane** | Pro $6, Business $13/seat/tháng | Neo PM + agent "read and propose" |
| **OpenHands Teams** | **$500/tháng cho 10 người**, +$50/seat, self-host, RBAC/SSO | Neo cho team self-host có hỗ trợ; chứng minh self-host support có giá |
| **Tana** | Pro $15, Business $30; decision traces từ Business | Neo cho "context + decision traces" |
| **CrewAI** | Free 50 execution/tháng; Enterprise custom | Neo framework; không phải workspace |

**Kết luận benchmark:** vùng hợp lý cho team self-host có hỗ trợ: **$15-25/seat/tháng** (năm); Pro hosted (nếu có): **$12-15/seat/tháng**; Enterprise custom. Không định giá theo credit/usage; không bán token. `[assumption]` — cần 10-15 phỏng vấn team trước khi chốt.

### 6.5 Pricing test theo version

| Giai đoạn | Giá đang bán | Test | Tín hiệu thành công |
|---|---|---|---|
| 0.6 (private) | Chưa bán gì (pilot design partner miễn phí) | Phỏng vấn WTP: "bạn sẽ trả bao nhiêu/seat cho X?" (không dẫn giá trước) | ≥5/10 nói sẵn sàng trả; ≥3 mức giá được nhắc |
| 0.7 (public beta) | Self-host free; pilot team **miễn phí** hoặc phí tượng trưng (owner quyết; đề xuất: miễn phí cho 5 đội pilot đầu, đổi lại feedback + case study) | Van Westendorp rút gọn + 10 cuộc phỏng vấn team; thử 2 mức giá Teams ($20 vs $25) bằng proposal mềm | 5 pilot; ≥2/5 sẵn sàng trả sau pilot |
| 0.8 (team beta) | Self-host support/onboarding: thử **$20/seat/tháng (năm)**; pilot 4 tuần thu tượng trưng hoặc trả trước 1 năm giảm 10-20%; cloud **nếu** duyệt | Thử $20 vs $25; thử minimum 3 seat; thử annual vs monthly | 10+ trả/cam kết; 30-50% pilot chuyển paid |
| 0.9 (RC) | Thêm Enterprise custom; cloud **nếu** duyệt | Security questionnaire + DPA + SLA; giá enterprise theo năm | 1-2 enterprise pilot; 30-50% pilot→paid |
| 1.0 (GA) | Chốt công khai: Open Source free; Teams; Pro (nếu cloud); Enterprise | Founding price cho 100 đội đầu (giữ giá 12 tháng) — owner quyết | Doanh thu run-rate ổn định; churn thấp |

**Chính sách đề xuất:** annual billed = 2 tháng miễn phí so với monthly; không lifetime cho AI/hosting; "founding price" chỉ là giá cố định 12 tháng, không phải cam kết vĩnh viễn; miễn phí 1 seed/training cho agency design partner (owner quyết).

---

## 7. Kênh

### 7.1 Phân tầng

- **Tier 1 (nền, tự làm):** GitHub repo + README/docs, website + SEO (comparison pages), changelog/release notes, demo video, waitlist email, founder-led sales cho team.
- **Tier 2 (cộng đồng, chọn lọc):** Hacker News (Show HN), Product Hunt, Reddit (r/selfhosted, r/AI_Agents, r/ClaudeCode, r/ObsidianMD, r/Notion, r/LocalLLaMA, r/SideProject…), MCP Registry + awesome lists, Discord/Slack cộng đồng.
- **Tier 3 (khuếch đại):** newsletter AI, podcast, YouTube; agency/consultant partners; co-marketing case study.
- **Không làm:** quảng cáo rộng, mua upvote, thuê PR agency, spam cộng đồng, launch khi chưa có bản chạy được, hứa "Notion clone"/"autonomous".

### 7.2 Bảng kênh

| Kênh | Vì sao hợp | Nội dung / cách dùng | Luật / lưu ý | Version |
|---|---|---|---|---|
| **GitHub** | Nơi open-source sống; repo là landing page | README rõ license, self-host, architecture, limits, roadmap; release notes; good first issues; demo space | Repo công khai từ 0.6 (sau brand switch); không hứa tính năng chưa ship; SECURITY.md | 0.6+ |
| **Hacker News (Show HN)** | Launch thật cho open-source chạy được | Phải là thứ dùng thử được; demo + quickstart; trả lời comment | [Show HN rules](https://news.ycombinator.com/showhn.html): không phải landing page, không nhờ upvote; đăng khi có người trả lời | 0.7, 1.0 |
| **Product Hunt** | Đỉnh ngắn cho workspace/agent tool | Gallery + demo + maker comment; không mua upvote | Luật PH thay đổi; kiểm tra chính sách relaunch trước 1.0 | 0.7, 1.0 |
| **r/selfhosted** | Người quan tâm self-host/own data | Guide self-host, own data, giới hạn; tham gia trước | Self-promo 10% + New Project Megathread (nguồn thứ cấp; **kiểm tra lại rules**); khai báo tác giả | 0.6, 0.7, 0.8 |
| **r/AI_Agents** | Người xây agent/đội agent | Bài kỹ thuật: task lock, approval, MCP, provenance, quote-check | Không spam; chia sẻ code/eval thật | 0.7, 0.8 |
| **r/ClaudeCode / r/ClaudeAI** | Đúng beachhead | Trả lời câu hỏi thật trước; bài "handoff/context/duyệt" | Không link bán hàng trước; build trust | 0.6+ |
| **r/ObsidianMD** | Vault + agent | "What we learned pointing agents at an Obsidian vault"; tôn trọng community | Obsidian cấm pure self-promo; chỉ chia sẻ trong Discord `#content-update` (nguồn: research); **kiểm tra lại** | 0.7 |
| **r/LocalLLaMA** | Self-host/BYO model | Self-host, BYO model, no token markup, limits | Kiểm tra rules; tránh hype | 0.7 |
| **r/Notion** | Người có workspace, đau credit/lock-in | Chỉ trong pinned/mega thread nếu luật cho phép; so sánh trung thực | Self-promo chỉ ở thread ghim định kỳ (nguồn LaunchList; **kiểm tra lại**) | 0.7 |
| **r/PKMS, r/SideProject, r/indiehackers** | Build-in-public, PKM | Câu chuyện thật, số liệu thật, disclose | Mỗi sub một luật; không đăng trùng ngày | 0.7, 0.8 |
| **r/macapps** | Mac app | Chỉ khi Mac app đủ dùng; 0.4 đã có app unsigned | Luật dev tự đăng/App Pile; không spam | 0.8+ (nếu phù hợp) |
| **MCP Registry / Glama** | Người tìm MCP server | Đăng MCP server + docs cài 1 dòng | Chỉ đăng bản chạy được; mô tả trung thực | 0.6 (sau release) |
| **awesome lists** | Phân phối dài hạn | awesome-selfhosted, awesome-ai-agents… PR trung thực | Đọc CONTRIBUTING từng list; một số yêu cầu project trưởng thành/hoạt động; **giả định** | 0.7+ |
| **Newsletter AI** | Khuếch đại tới AI adopter/team | Pitch: open-source, fact ledger, own data; demo 3 phút; honest eval | Trả phí hoặc earned; không hứa gì chưa ship | 0.7+ |
| **Podcast** | Chiều sâu kỹ thuật/sản phẩm | Latent Space (MCP/memory/agent infra), Mac Power Users (Mac) | Chuẩn bị câu chuyện "trust layer/own data"; không pitch bán | 0.7+, 1.0 |
| **YouTube** | Demo trực quan | Tool Finder, Thomas Frank, AI Jason, Matthew Berman (theo research) | Gửi demo 2-3 phút; không yêu cầu nói tính năng chưa ship | 0.7+ |
| **Agency/consultant partners** | Kênh B2B, mỗi agency có nhiều khách | Partner kit, pilot cho 1 khách, co-marketing | Hợp đồng rõ, không white-label trước 1.0 (trừ khi owner duyệt), được dùng tên khách (consent) | 0.7+ |
| **X / LinkedIn** | Build-in-public, B2B | Thread tuần: số liệu thật, bài học, demo ngắn; không auto-spam | Ít mà chất; không mua engagement | 0.6+ |
| **Discord/Slack cộng đồng** | Học và hỗ trợ | Tham gia thật, trả lời trước, không spam | Theo luật từng server | 0.6+ |

### 7.3 Luật self-promo (bắt buộc đọc lại trước mỗi lần đăng)

1. **Tham gia trước, bán sau:** tối thiểu 4 tuần tham gia hữu ích (trả lời câu hỏi, chia sẻ bài học) trước khi đăng sản phẩm; không tạo tài khoản mới chỉ để đăng.
2. **Khai báo:** "I'm one of the makers of Kepcove" ở đầu bài; không giả làm người dùng độc lập.
3. **Đúng chỗ:** không đăng link trong comment trả lời câu hỏi nếu sub cấm; dùng profile/bio hoặc chờ thread phù hợp.
4. **Không mua upvote, không nhờ bạn bè, không dùng nhiều tài khoản.** HN/PH/Reddit đều có thể phát hiện và bêu công khai.
5. **Không đăng cùng nội dung một lúc ở nhiều sub; không xoá rồi đăng lại cùng ngày.**
6. **Đọc rules của từng sub trước khi đăng** — rules thay đổi; các ghi chú trong research chỉ là snapshot 01/01/2027.
7. Nếu bị xoá/flag: không tranh cãi; xin lỗi nếu sai; hỏi mod; chờ ≥2-4 tuần mới thử lại; ghi lại vào sổ kênh.
8. **Không hứa feature chưa ship trong comment**; trả lời "not yet, planned for 0.x" kèm link roadmap/docs.

### 7.4 Kênh theo version

| Version | Kênh chính | Kênh phụ | Không làm |
|---|---|---|---|
| 0.5 | Nội bộ; chuẩn bị tài sản (site staging, legal, demo) | — | Không công bố gì |
| 0.6 private | Email/DM 1:1 tới 20-30 design partner; waitlist; release notes trên GitHub; 2 bài nền tảng (blog) | Cộng đồng nơi đã tham gia (không link bán) | Show HN, PH, post launch công khai |
| 0.7 public | Show HN, Product Hunt, blog launch, comparison pages, GitHub release, waitlist email, Reddit (đúng luật), MCP Registry, newsletter pitch, YouTube demo pitch, agency outreach | X/LinkedIn thread, podcast pitch | Không relaunch sau 2 tuần; không spam |
| 0.8 team | Founder-led sales + agency partner; case study; blog apps/plugins; Reddit r/selfhosted/r/AI_Agents (value posts); newsletter/podcast follow-up; webinar nhỏ | YouTube demo "apps/plugins" | Không đốt tiền ads; không hứa enterprise |
| 0.9 RC | Enterprise/agency outreach; security/trust page; audit summary (nếu công bố được); LinkedIn; webinar; docs | Podcast kỹ thuật; newsletter | Không gọi GA; không hứa SOC 2 |
| 1.0 GA | Show HN/PH (nếu sản phẩm đã khác rõ); newsletter; podcast/YouTube; câu chuyện khách hàng; partner program; Reddit; launch film | Event nhỏ/webinar; press list nếu có | Không gọi 1.0 nếu gate chưa đạt |

---

## 8. Launch calendar 0.6 → 1.0

> Nguyên tắc: **gate thắng ngày**. Nếu gate không đạt, dời launch (0.6-0.8 có thể dời từng tuần) hoặc hạ cấp launch (public → private); không hạ gate. Chi tiết từng release ở [02-launch-playbook.md](02-launch-playbook.md).

### 8.1 Tổng bảng

| Release | Ngày | Loại launch | Mục tiêu launch | Kênh chính | Gate trước launch | Người phụ trách |
|---|---|---|---|---|---|---|
| **0.5** | 04/01/2027 (T2) | Nội bộ | Ổn định + brand prep | Không | verify xanh; không P0; legal/domain đang chạy | Lead + owner |
| **0.6** | 18/01/2027 (T2) | **Private beta** | 10 design partner + 20-30 beta hiểu và dùng được | 1:1 email/DM, waitlist, GitHub release notes, 2 bài nền | real connector E2E; admin/researcher chạy thật; brand switch checklist; 10 design partner; Quality 8/10 | Marketing (invite) + owner (design partner) + engineer (release) |
| **0.7** | 01/02/2027 (T2) | **Public beta** | 30-50 active; Show HN/PH; 5 team pilot; 3 câu chuyện | Show HN, PH, blog launch, comparison pages, GitHub, Reddit, newsletter, YouTube, agency | 20-30 beta active; ≥40% activation; ≥20% W4; 5 pilot; 3 case study; real agent E2E; Quality 8/10; no P0 | Marketing lead + owner + design + engineer + checker |
| **0.8** | 15/02/2027 (T2) hoặc **22/02 nếu cần 3 tuần** | **Team beta** (bắt đầu thu tiền self-host/support) | 10+ trả/cam kết; 5 team pilot; 3 case study; agency partner 2-3 | Founder sales, agency, case study, blog apps/plugins, Reddit value, newsletter follow-up, webinar | scripts/apps an toàn; share plugins rõ; Git/Claude/REST sources E2E; audit/cost; 30-50% pilot→paid; Quality; no P0 | Sales (owner) + marketing + engineer + design |
| **0.9** | 01/04/2027 (T5) | **RC / enterprise pilot** | 1-2 enterprise pilot; 2-3 agency active; security/scale trust | Enterprise/agency outreach, trust/security page, LinkedIn, webinar, docs, podcast | Security audit 0 high/critical; tree/rights/search/index pass; SSO/OIDC, private spaces + desks, encryption at rest, audit verified; 0 P0; Quality; **Postgres/S3/cloud không bắt buộc; gate 0.9 không còn 2 store/5 plugin** | Owner + lead + marketing (enterprise content) |
| **1.0** | **Q1/2028 (mốc 31/01/2028)** nếu giữ Roadmap gate; **31/07/2027 chỉ khi owner định nghĩa lại gate (D11/D16)** | **GA** | 15-25 paying teams (hoặc theo gate owner chốt); 5 case study; 5 agency | Show HN/PH (nếu khác rõ), newsletter, podcast/YouTube, customer stories, partner program, docs/community | Theo Roadmap v0.4: **2 store + 5 plugin do người khác viết pass suites 6 tháng**; audit; docs/support/migration; no P0; Quality; owner sign-off | Owner + lead + marketing + sales + design |

### 8.2 Chi tiết từng release

#### 0.6 — Trusted sources & first agents (private beta, 18/01)
- **Mục tiêu:** "Bring your data in, bring your first agents." 20-30 beta invite; 10 design partner; đo activation.
- **Gate go/no-go (T-3):** connector folder/RSS E2E; quote-check; stale khi item đổi; admin/researcher chạy thật với dsh; source key/audit; 10 design partner; Quality 8/10; no P0; brand switch checklist (repo/CLI/package/docs/domain/legal); alias `factkeep` hoạt động; store format không phá dữ liệu.
- **Không làm:** Show HN/PH; đại chúng; cloud; writer/builder; team kits.
- **Asset:** release notes + changelog (bản công khai), README mới, docs/sources + quickstart, demo video 2-3 phút (công ty bịa, agent thật nếu có), 2 bài nền tảng (xem [03-content-seo.md](03-content-seo.md)), email mời beta, onboarding checklist, FAQ giới hạn.
- **Ngày:** 04/01 bắt đầu rename rehearsal; 11/01 feature freeze; 15/01 go/no-go; 18/01 release + mời beta; 19-22/01 onboarding 1:1; 25/01-05/02 check-in.
- **Đo:** invite accepted, first source connected, first approved output, WVO, lỗi onboarding, NPS/feedback.

#### 0.7 — Agent teams at work (public beta, 01/02)
- **Mục tiêu:** "A team, not a chatbot." Public beta; Show HN/PH; 30-50 active; 5 team pilot; 3 câu chuyện.
- **Gate (T-3):** 20-30 beta active; ≥40% activation; ≥20% W4; 5 team pilot; 3 case study; writer/builder; plan-first; talk-to-agents-anywhere; team kits; playbooks app; mandates; real agent E2E; Quality 8/10; no P0.
- **⚠️ Cảnh báo:** 0.6 (18/01) → 0.7 (01/02) chỉ 2 tuần; 5 team pilot + 3 case study + W4 trong 2 tuần là rất căng. Đề xuất: dời public beta 1-2 tuần nếu gate chưa đạt; hoặc owner định nghĩa lại "3 case study" = 3 design-partner story đã được duyệt (không cần khách trả tiền). **Gate thắng ngày.**
- **Asset:** website đầy đủ (hero, product, proof, comparison, pricing ở mức self-host + pilot, FAQ), launch blog, Show HN draft, PH gallery, 10 comparison pages (đăng dần), demo video "source → agent → approve → output", docs quickstart, press/newsletter kit, waitlist email, Reddit posts (đúng luật), YouTube demo.
- **Ngày:** T-10 copy freeze + legal; T-7 staging + demo quay; T-3 go/no-go; T-2 email waitlist "sắp mở"; T0 (01/02) Show HN + blog + PH (PH có thể T+1/T+2 để không dồn); T+1 Reddit value posts; T+2 newsletter follow-up; T+7 review.
- **Đo:** launch scorecard (mục 9); signup→activation; nguồn traffic; chất lượng lead team; hàng đợi hỗ trợ.

#### 0.8 — Apps, plugins & collaboration (team beta, 15/02; hoặc 22/02 nếu cần 3 tuần)
- **Mục tiêu:** "Turn knowledge into tools." Bắt đầu thu tiền self-host support/onboarding; 10+ trả/cam kết; 5 team pilot; 3 case study; 2-3 agency partner.
- **Gate (T-3):** scripts in a box an toàn (cases, limits, không escape); apps/actions có rights/history/undo; share plugins rõ (một người đọc hiểu); Git/Claude/REST sources E2E; measure/cost + audit/cost; 30-50% pilot→paid; 10+ trả/cam kết; Quality; no P0. **Không gồm search/index/tree (dời 0.9).**
- **⚠️ Cảnh báo:** 0.7 (01/02) → 0.8 (15/02) chỉ 2 tuần; theo product engineering 0.8 cần **3 tuần hoặc 7-8 makers**; nếu không đủ thì 0.8 là **22/02/2027** (owner quyết D8/D15). "10+ trả/cam kết" và "30-50% pilot→paid" nên được owner định nghĩa rõ (invoice hay LOI/hợp đồng). Nếu chưa đạt: 0.8 vẫn release kỹ thuật, nhưng **team beta launch** dời 2-4 tuần; không đánh bóng "đã có 10 khách trả" khi chưa có.
- **Asset:** blog apps/plugins + demo; case study 1-2 (có consent); pricing page mở gói Teams self-host; partner kit v1; sales deck; security/trust page; webinar "client brain cho agency"; comparison cập nhật; video apps/plugins.
- **Ngày:** T-7 sales enablement; T-3 go/no-go; T0 release + blog + email; T+1 webinar/partner outreach; T+7 case study; T+14 review.
- **Đo:** paying teams, seats, pilot conversion, partner pipeline, script/app security issues, support load.

#### 0.9 — Security, scale & enterprise (RC, 01/04)
- **Mục tiêu:** "Trust it with the important stuff." RC; tree/rights/search/index; SSO/OIDC; private spaces + desks; encryption at rest; audit export; 1-2 enterprise pilot; 2-3 agency active; cloud **chỉ nếu** owner duyệt + ship; **RC không phụ thuộc Postgres/S3/cloud**.
- **Gate:** external security audit 0 high/critical; tree/rights/search/index pass suite + hai door admin `store.history`/`tasks` đã sửa; SSO/OIDC (SAML/SCIM chỉ nếu có khách trả + owner duyệt); private spaces + desks (space-level; không ACL từng page); encryption at rest cho server folder + backup (E2E/client-side sau 1.0 trừ khi owner duyệt riêng); audit export; backup/restore/migration/upgrade tested; no P0; Quality 8/10; docs/support; cloud/enterprise pilot nếu có. **Postgres/S3 chỉ nếu có named user + owner duyệt và đủ người — không đưa vào gate; gate 0.9 không còn "2 store/5 plugin" (ecosystem là điều kiện GA 1.0, bắt đầu tuyển từ 0.7-0.8).**
- **Asset:** trust/security page (không claim SOC 2 nếu chưa có); enterprise one-pager; security questionnaire answers; DPA mẫu (legal); case study enterprise (khi có); RC release notes; "what changed for security" blog; webinar; LinkedIn/X.
- **Ngày:** audit xong trước 25/03; T-7 docs/DPA; T-3 go/no-go; 01/04 RC; enterprise pilot outreach 01-30/04.
- **Cloud:** nếu owner duyệt, cloud beta có launch riêng **sau khi** ship + audit; không gộp vào RC nếu chưa sẵn sàng. Nếu không duyệt: công bố "managed self-host/support" thay thế.

#### 1.0 — Stable (GA: Q1/2028 nếu giữ Roadmap gate; 31/07/2027 chỉ khi owner định nghĩa lại gate — D11 của release plan / D16)
- **Mục tiêu:** "Stable enough to build on." GA; 5 case study; 5 agency; 15-25 paying teams (owner chốt mục tiêu).
- **Gate (theo Roadmap v0.4):** **"Two stores and five plugins by others pass the suites for six months"**; security audit; docs/support/migration; no P0; Quality 8/10; owner sign-off. **Gate-first (đề xuất):** giữ gate → GA **Q1/2028** (mốc 31/01/2028); 0.9 RC 01/04/2027 là bản ổn định cho người dùng; tuyển store/plugin bên thứ ba từ 0.7-0.8. **Date-first:** GA 31/07/2027 chỉ khi owner chủ động định nghĩa lại gate (2 store hiện có vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng tương thích là cam kết 1.x, đo sau GA) và ghi rõ vào Roadmap/CHANGELOG — không hạ gate âm thầm.
- **Asset:** GA site copy, pricing chốt, customer stories, launch film, docs/community, migration guide, partner program, press/newsletter kit, Show HN/PH mới (nếu sản phẩm đã khác rõ), webinar, changelog "1.0".
- **Ngày:** nếu **Gate-first (đề xuất)**: GA Q1/2028 (mốc 31/01/2028), sau 6 tháng tương thích; 0.9 RC 01/04/2027 là bản ổn định cho người dùng. Nếu **Date-first**: 31/07 là Thứ Bảy → launch week 26-30/07, comms chính 29/07 (hoặc owner dời release lên 29/07). **Owner quyết D11/D16.**
- **Đo:** GA scorecard; ARR; retention; case studies; support SLAs; community.

### 8.3 Nhịp song song

| Tháng | Release | Marketing | Sales/Partner | Nội dung (xem [03](03-content-seo.md)) |
|---|---|---|---|---|
| 01/2027 | 0.5 (04/01), 0.6 (18/01) | Brand prep; phỏng vấn; private beta; 2 bài nền; waitlist | 10 design partner; 5 team phỏng vấn | W2-W4: 3 bài |
| 02/2027 | 0.7 (01/02), 0.8 (15/02 hoặc 22/02) | Public beta launch; Show HN/PH; comparison; team beta; bắt đầu thu tiền | 5 team pilot; 2-3 agency; case study | 6-8 bài + 8 comparison |
| 03/2027 | 0.8 hậu kỳ, 0.9 prep | Case study; webinar; SEO; content apps/plugins; chuẩn bị enterprise | 10+ trả/cam kết; pilot conversion; enterprise list | 4 bài + 2 comparison |
| 04/2027 | 0.9 (01/04) | RC/enterprise; trust; security; webinar | 1-2 enterprise pilot; agency active | 3 bài |
| 05-06/2027 | 0.9 → 1.0 | Case study; SEO; newsletter/podcast; chuẩn bị GA | Mở rộng team; partner program | 4-5 bài |
| 07/2027 | 0.9 hậu kỳ; GA **chỉ nếu Date-first 31/07** | Nếu Gate-first: tiếp tục tích lũy ecosystem + case study; nếu Date-first: GA launch (customer stories, Show HN/PH, launch film) | Partner program; expansion; tuyển store/plugin bên thứ ba | 2-3 bài + roundup cập nhật |
| 08/2027-01/2028 | 1.0 Gate-first (mốc 31/01/2028) | Tích lũy bằng chứng 6 tháng (2 store + 5 plugin bên thứ ba); case study; GA launch khi gate đủ | Partner program; enterprise; cộng đồng | 1-2 bài/tháng + GA launch |

---

## 9. Metrics

### 9.1 Phễu và định nghĩa

```
Awareness        → Website visit / GitHub visit / HN-PH-Reddit impression / newsletter
Interest         → Waitlist signup / beta request / docs visit / demo video view / GitHub star-fork-watch
Activation       → Source connected + agent hired + FIRST APPROVED OUTPUT (24h/7 ngày)
Value            → WVO / team / tuần ≥ 3; seats active; approval usage; tasks/playbooks chạy
Retention        → W4 return ≥ 20%; W12 (ước tính ≥ 10%); WVO không giảm
Revenue          → free → paid ≥ 5-10% sau 60 ngày; pilot → paid ≥ 2/5 (0.8), 30-50% (0.9)
Expansion        → thêm seat, thêm space, thêm use case, giới thiệu
Advocacy         → case study, referral, contributor, agency partner
```

**Bảng KPI theo nhóm:**

| Nhóm | Chỉ số | Định nghĩa | Mục tiêu | Tần suất | Nguồn |
|---|---|---|---|---|---|
| North Star | **WVO** | Output agent có nguồn + người duyệt / tuần | ≥3/team/tuần; tăng sau 0.7 | Tuần | Product opt-in + onboarding |
| Activation | **First Verified Output** | source + agent + approved output trong 24h/7 ngày | ≥40% (0.7) | Tuần | Product + check-in |
| Retention | **W4 return** | Dùng lại ở tuần 4 | ≥20% (0.7) | Tuần | Product / phỏng vấn |
| Trust | **% output có nguồn + duyệt** | Trong mẫu kiểm | 100% mặc định | Release | Product + audit mẫu |
| Trust | **Silent edits / rollback** | Thay đổi không duyệt / thời gian hoàn tác | 0 / <1 phút | Release | Product |
| Revenue | **Teams paying / seats** | Đội trả tiền, seat trả tiền | 8-15 đội / 40-80 seat đến 30/06 | Tháng | CRM/billing |
| Revenue | **Free → paid** | Trả sau 60 ngày | ≥5-10% (0.8) | Tháng | CRM |
| Team | **pilot → paid** | Pilot 4 tuần chuyển trả | ≥2/5 (0.8); 30-50% (0.9) | Tháng | CRM |
| Brand | **Category comprehension** | % hiểu "open-source agent workspace for human + agent team" sau khi xem hero | ≥60% ở 10-15 người | 2 lần (trước 0.7, trước 1.0) | Phỏng vấn nhanh |
| Content | **Organic sessions / ranking / signup từ content** | Theo cluster | Xem [03](03-content-seo.md) | Tháng | Analytics |
| Channel | **Launch scorecard** | Visit, signup, activation, press/comment quality | Theo từng launch | Mỗi launch | Analytics + thủ công |
| Open-source | **Installs, MCP connections, contributors** | Theo dõi, **không phải KPI chính** | — | Tháng | GitHub + opt-in |
| Partner | **Active agency / referral pipeline** | Partner có ≥1 deal/khách | 2-3 (0.8); 5 (1.0) | Tháng | CRM |

**Không dùng làm KPI chính:** GitHub stars, số tweet, số note tạo ra, số waitlist không xác thực.

### 9.2 Dashboard và nhịp báo cáo

- **Dashboard tuần (1 trang):** WVO, active teams, activation trong cohort, W4 cohort đủ chín, waitlist, beta invites, top kênh, lỗi P0/P1, support tickets, pilot status. Gửi owner + lead mỗi thứ Hai.
- **Báo cáo launch (T+7):** scorecard từng kênh, điều học được, hành động.
- **Review tháng:** objective 90 ngày/6 tháng, ngân sách thực vs kế hoạch, quyết định tiếp tục/điều chỉnh.
- **Cohort:** ghi ngày bắt đầu beta/activation để tính W4/W12 đúng; không trộn cohort.
- **Định nghĩa "active":** có ít nhất 1 WVO trong 7 ngày (hoặc 1 lần đăng nhập + 1 hành động có giá trị); ghi rõ trong dashboard để không tự lừa.
- **Data hygiene:** không ghi tên khách/công ty thật vào repo (AGENTS.md); CRM để ngoài repo, có consent; case study có xác nhận bằng văn bản.

### 9.3 Instrumentation và privacy

- **Website:** privacy-friendly analytics (chọn công cụ: Plausible/Fathom/GA4 — owner quyết); không dùng cookie quảng cáo; banner/consent nếu luật yêu cầu (EU/UK); ghi rõ trong privacy policy.
- **Waitlist/email:** double opt-in; nói rõ sẽ gửi gì; link unsubscribe; không bán list.
- **Product:** mặc định **không gửi usage data** (v0.4 SECURITY). Nếu bật: **opt-in**, nói rõ dữ liệu gì (sự kiện hành động, không nội dung page/task), tắt được, không bán cho bên thứ ba. 0.5 chuẩn bị; 0.6 bật nếu owner duyệt; beta thủ công bằng check-in là chính.
- **Beta:** biểu mẫu onboarding + weekly check-in 15 phút + log thủ công (không ghi dữ liệu khách vào repo).
- **UTM:** `utm_source` (hn, ph, reddit_selfhosted, newsletter_neuron…), `utm_medium` (launch, post, email, partner), `utm_campaign` (`0.6-private`, `0.7-public-beta`, `0.8-team-beta`, `0.9-rc`, `1.0-ga`), `utm_content` (asset). Ghi rõ trong sổ kênh.
- **Attribution:** beta/self-host có nhiều điểm mờ (direct, GitHub); dùng câu hỏi onboarding "bạn biết đến Kepcove ở đâu?"; báo cáo cả self-reported.
- **Sổ kênh:** mỗi post ghi ngày, sub/kênh, luật đã đọc, kết quả, phản hồi xấu/tốt, việc tiếp theo — để không lặp lại sai và bảo vệ team khi bị hỏi.

---

## 10. Ngân sách giả định (01/2027 → 07/2027; nếu Gate-first cần thêm giai đoạn GA Q1/2028)

> Toàn bộ là **giả định** để owner duyệt; không phải báo giá. Nhiều hạng mục có thể làm in-kind (founder + marketing lead + designer + engineer). Mức "cơ sở" là đề xuất lập kế hoạch; "thấp" = tối thiểu để đủ gate; "cao" = nếu thuê ngoài nhiều + security audit sâu + sponsor newsletter.

| # | Hạng mục | Thấp (USD) | Cơ sở (USD) | Cao (USD) | Ghi chú / điều kiện |
|---|---|---|---|---|---|
| 1 | Legal: tra cứu nhãn hiệu + nộp đơn (US/UK/EU/VN; lớp 9, 42; cân nhắc 35, 41) | 2.500 | 4.500 | 8.000 | **Bắt buộc trước khi dùng Kepcove công khai**; luật sư địa phương quyết định phạm vi |
| 2 | Domain + email + handles (kepcove.com/.dev/.io/.app/.org, email) | 300 | 500 | 1.000 | Mua ngay 0.5; gia hạn nhiều năm nếu rẻ |
| 3 | Brand/visual: tinh chỉnh logo/mark, site design, illustration, template social | 2.000 | 4.500 | 8.000 | Concept board đã có; cần design system + asset |
| 4 | Website + hosting/staging + demo infra | 700 | 1.200 | 2.500 | Tĩnh + form/waitlist; staging cho beta; không cần cloud trả phí trước 0.9 trừ khi cloud được duyệt |
| 5 | Security audit bên ngoài (0.9 gate) + pen test | 8.000 | 12.000 | 22.000 | **Bắt buộc cho 0.9/1.0**; chọn scope theo báo giá; có thể chia 2 đợt |
| 6 | Tools: analytics, email/waitlist, CRM, design, video | 700 | 1.200 | 2.000 | Không mua tool đắt khi < 100 lead |
| 7 | Nội dung: biên tập/viết thuê, dịch, video demo, ảnh | 3.000 | 8.000 | 18.000 | Có thể in-kind phần lớn; 20 bài + 10 comparison + 3-4 video |
| 8 | Launch production: PH gallery, launch film ngắn, event nhỏ | 500 | 1.500 | 3.500 | Tái dùng asset; không thuê agency |
| 9 | Newsletter/podcast/YouTube: sponsor hoặc hợp tác trả phí | 0 | 2.500 | 6.000 | Chỉ sau 0.7 khi đã có activation; ưu tiên earned |
| 10 | Events/travel/agency workshop | 0 | 1.500 | 3.000 | Chỉ khi có lịch phù hợp; webinar online thay thế |
| 11 | Buffer 15% | 2.700 | 5.500 | 11.000 | Dự phòng trượt release, audit phát sinh |
| 12 | Giai đoạn GA Q1/2028 (chỉ nếu Gate-first, 08/2027-01/2028): nội dung/case study/ecosystem/launch | 5.000 | 9.000 | 15.000 | **Chưa tính trong tổng 7 tháng**; nếu Date-first 31/07/2027 thì dùng cho launch GA trong 07/2027 |
| | **Tổng 7 tháng (chưa gồm #12)** | **~20.400** | **~42.900** | **~85.000** | Làm tròn: **~$20k / ~$43k / ~$85k**. Nếu owner cắt: giữ #1, #5, #2, #4; cắt #9, #10 trước |
| | **Tổng nếu Gate-first (gồm #12)** | **~25.400** | **~51.900** | **~100.000** | Làm tròn: **~$25k / ~$52k / ~$100k** đến GA Q1/2028 |

**Nhân sự giả định (không tính vào tiền mặt nếu in-kind):** 1 marketing lead (toàn thời gian giai đoạn launch, hoặc 0.7 FTE); owner 20-30% (design partner, sales, quyết định); designer 30-50% (0.6-0.8); engineer 10-20% (docs, demo, release); content contractor 0.3-0.5 FTE (từ 0.7); sales = owner + marketing (0.8-0.9); checker 10% (số liệu, Quality). **Không thuê PR agency, không chạy paid ads trong 90 ngày đầu.** `[assumption]` cần owner xác nhận.

**Cách đo ROI:** không đo bằng "impressions"; đo bằng chi phí trên mỗi design partner/paying team/case study; so sánh kênh theo activated team, không theo traffic.

**Nếu Gate-first (GA Q1/2028, mốc 31/01/2028):** ngân sách 7 tháng ở trên phủ 0.6-0.9 RC; giai đoạn 08/2027-01/2028 thêm khoảng **$5-15k** (nội dung/case study/ecosystem/GA), tùy mức thuê ngoài. Nếu Date-first (GA 31/07/2027, cần định nghĩa lại gate): dùng #12 cho launch GA trong 07/2027. `[assumption]`

---

## 11. Rủi ro

| # | Rủi ro | Mức | Dấu hiệu sớm | Giảm thiểu | Owner |
|---|---|---|---|---|---|
| R1 | **Overclaim / claim trước version** (nghiêm trọng nhất) | Cao | Copy nhắc tính năng chưa có; sales hứa cloud/SSO; comment nói "có rồi" | Claim register (mục 1.3); version gate trong mọi asset; review chéo marketing↔engineer↔checker trước publish; FAQ nói rõ giới hạn | Marketing lead + lead |
| R2 | **Cloud trái Vision / bán trước khi ship** | Cao | Website có Pro/Cloud; sales nói "sắp có"; khách hỏi mua cloud | Cây quyết định mục 6.3; chỉ waitlist "under evaluation"; owner quyết Vision; không hứa ngày/giá; fallback managed self-host | Owner |
| R3 | **Rename vỡ trải nghiệm** (repo/CLI/package/docs; data; alias) | Cao | Cài đặt lỗi; lệnh cũ không chạy; link chết; mất niềm tin | Rehearsal ở 0.5; alias `factkeep` 1 release; test migration; kiểm tra docs/links trước 0.6; legal trước khi công bố; archive repo cũ | Owner + engineer |
| R4 | **Tên Kepcove chưa legal clearance** | Cao | Luật sư báo xung đột; domain không mua được | Tra cứu trước 0.6; mua domain/handle ngay 0.5; fallback tên (owner chọn); không in ấn/merch trước khi rõ | Owner |
| R5 | **Sản phẩm chưa đủ dùng khi launch** (connector/agent/installer chưa chín) | Cao | E2E fail; onboarding > 15 phút; cần terminal; bug P0 | Gate thắng ngày; private beta trước; demo agent thật; hạ cấp launch public→private nếu gate trượt; không gọi "Notion Agent" | Lead + owner |
| R6 | **Thời gian 0.6→0.7→0.8 quá căng** (5 pilot + 3 case study + 10 trả trong 2 tuần mỗi chặng; theo product engineering 0.8 cần 3 tuần hoặc 7-8 makers) | Cao | Gate không đạt; case study giả/vội; chất lượng tụt | Owner định nghĩa rõ gate (pilot vs trả tiền; case study vs design-partner story); 0.8 có thể 22/02 nếu cần 3 tuần; dời 0.7/0.8 hoặc hạ cấp launch; không bịa số | Owner |
| R7 | **Cạnh tranh dày** (Paperclip 122k sao, AppFlowy/AFFiNE 80k+, Qotion, Busabase, Alook, Synapse, Palimpsest) | Cao | Khách so sánh tính năng; "đã có cái này rồi" | Không đấu control plane/Notion clone/chat; định vị fact ledger; tích hợp; tốc độ; nội dung so sánh trung thực; tập trung ICP hẹp | Marketing + owner |
| R8 | **Self-promo backlash** (bị xoá, bị bêu, accusation clone/spam) | Trung bình | Post bị flag; comment tiêu cực; tài khoản mới | Đọc luật từng kênh; tham gia trước; khai báo; không mua upvote; không đăng trùng; xử lý lịch sự; rút kinh nghiệm vào sổ kênh | Marketing lead |
| R9 | **Sự cố bảo mật / mất dữ liệu / prompt injection trong launch** | Cao | Báo cáo lỗ hổng; connector đọc nội dung độc; agent làm sai | Limits minh bạch; second secret (0.6); source tray/quote-check; duyệt; audit 0.9; incident plan; không claim "an toàn tuyệt đối"; báo cáo riêng tư | Engineer + owner |
| R10 | **WTP team chưa chứng minh / ế khách trả tiền** | Trung bình | Pilot không chuyển; "hay nhưng chưa cần"; giá bị chê | 10-15 phỏng vấn; pilot trả tiền từ 0.8; giá 20-25; case study; agency partner; không đốt tiền ads; kill criteria | Owner + sales |
| R11 | **Gánh nặng self-host/support** | Trung bình | Ticket tăng; onboarding kẹt; lỗi môi trường | Quickstart/Docker; docs; troubleshooting; ưu tiên Mac; cộng đồng; managed support (0.8+) có phí; SLA chỉ khi có nguồn lực | Engineer + marketing |
| R12 | **Kỳ vọng "autonomous company"** | Trung bình | Khách hỏi "cho agent tự làm hết"; nội dung bị hiểu quá | Guardrail claim; nói rõ agent chỉ đề xuất, người duyệt; demo có người duyệt; không dùng "autopilot" | Marketing + sales |
| R13 | **Thương hiệu "Kepcove nghe consumer"** | Trung bình | Người xem hiểu là note app cá nhân | Descriptor rõ; visual ledger/self-host/MCP; test 10-15 người; hero alternate "Where agent teams work. Under human watch."; nếu hiểu sai nhiều → xem xét lại tên | Brand + owner |
| R14 | **Notion/đối thủ đổi luật/giá hoặc ra tính năng tương đương** | Trung bình | Thông báo sản phẩm mới; giá credit thay đổi | Theo dõi hằng tháng; cập nhật comparison (kiểm chứng lại); nhấn own data/self-host/fact-level; không phụ thuộc vào điểm yếu đối thủ | Marketing |
| R15 | **Nội dung/SEO chậm** (SEO cần 3-6 tháng) | Trung bình | Organic gần 0 sau 8 tuần | Không đặt SEO làm kênh chính 0.7; tập trung launch + cộng đồng + sales; content tái dùng; đo signup từ content chứ không chỉ traffic | Marketing |
| R16 | **Không có khách tham gia case study** | Trung bình | Design partner ngại công khai | Consent từ đầu; cho chọn ẩn danh ("một agency 6 người"); không bịa; dùng demo company cho tới khi có khách thật | Sales |
| R17 | **Scope/ngày theo capacity** (release plan §2.1 + product-engineering-plan Phương án B: 0.8 bỏ search/index/tree → dời 0.9; 0.9 RC không phụ thuộc Postgres/S3/cloud; 0.9 gate không còn 2 store/5 plugin; 0.8 cần 3 tuần hoặc 7-8 makers; 1.0 GA Q1/2028 nếu giữ Roadmap gate) | Cao | 0.8/0.9/1.0 trượt hoặc scope đổi; claim/asset không khớp release | Marketing **bám release đã ship**, không giữ claim cho tính năng dời; cập nhật claim register + content calendar + comparison + pricing khi owner chốt D8/D11/D15; 0.8/1.0 là mục tiêu, gate thắng ngày; không nhắc tính năng dời trong launch asset | Owner + marketing |

---

## 12. Việc cần owner quyết

| # | Quyết định | Đề xuất của marketing | Deadline | Nếu chưa có quyết định |
|---|---|---|---|---|
| D1 | **Cloud / Vision:** có sửa Vision để làm hosted Kepcove Cloud không? Nếu không, 0.9 là managed self-host/support (0.9 RC **không** phụ thuộc cloud/Postgres/S3). | Chưa làm cloud trước 0.9; **không bán/hứa cloud**; thu waitlist "under evaluation"; quyết định chính thức trước 15/02/2027 để kịp 0.9/GA | 15/02/2027 | Pricing chỉ self-host; bỏ mọi block Pro/Cloud; sales nói rõ "we do not host your data" |
| D2 | **Rename A':** Kepcove là brand duy nhất; đổi repo/CLI/package/desktop/docs; alias `factkeep` 1 release; archive repo cũ; không "built on Factkeep" | Chốt và làm rehearsal ở 0.5; public switch tại 0.6 | 08/01/2027 | Không public switch; marketing dùng tên tạm nội bộ; trễ 0.6 public |
| D3 | **Tên/legal:** duyệt ngân sách legal + mua domain/handles; nếu legal chặn, chọn fallback | Duyệt legal search + filing (US/UK/EU/VN) và mua domain ngay 0.5 | 08/01/2027 | Không công bố Kepcove; dùng tên nội bộ; rủi ro trễ toàn bộ launch |
| D4 | **Ngày release:** 0.5 04/01, 0.6 18/01, 0.7 01/02, 0.8 15/02 **hoặc 22/02 nếu cần 3 tuần**, 0.9 01/04; 1.0 theo D16 (Gate-first Q1/2028 hay Date-first cần định nghĩa lại gate) | Ưu tiên gate hơn ngày; 0.8 giữ 15/02 chỉ khi đủ 7-8 makers hoặc cắt P0, nếu không 22/02; 0.7 có thể +1-2 tuần; GA theo D16; nếu Date-first cân nhắc weekday (29/07 vs 31/07) | 06/01/2027 | Giữ ngày dự kiến nhưng marketing ghi rõ "mục tiêu, gate quyết định"; 0.8/1.0 không phải cam kết ngày |
| D5 | **Gate 0.7/0.8:** "3 case study" và "10+ trả/cam kết" được định nghĩa thế nào? | 0.7: 3 câu chuyện design partner có consent (chưa cần trả tiền); 0.8: "trả/cam kết" = ≥5 invoice + ≥5 LOI/hợp đồng; 30-50% pilot→paid đo sau 4 tuần | 15/01/2027 | Marketing không thổi phồng; báo cáo riêng "pilot" và "paid"; team beta có thể dời |
| D6 | **Pricing:** duyệt khung Open Source $0; Pro $12-15 (chỉ khi cloud); Teams $20-25; Enterprise custom; không credit; không lifetime | Chốt khung; giá chính xác sau 10-15 phỏng vấn team + 5 pilot; "founding price" 12 tháng cho 100 đội đầu | 20/02/2027 | Pricing page chỉ ghi "self-host free · team pilot · contact us"; không ghi giá chưa chốt |
| D7 | **Privacy/enterprise scope (0.9):** private spaces + desks (space-level; **không** ACL từng page cho từng cá nhân); encryption at rest cho server folder + backup (E2E/client-side sau 1.0 trừ khi owner duyệt riêng); SSO/OIDC (SAML/SCIM chỉ nếu có khách trả + owner duyệt); Postgres/S3 nếu có named user + owner duyệt; audit export; compliance | Làm đúng nhu cầu enterprise pilot đầu tiên; encryption at rest trước; **không claim SOC 2** cho tới khi có | 01/03/2027 | Enterprise messaging chỉ nói những gì 0.9 đã ship; không hứa; không dùng "encrypted" trần |
| D8 | **Ngân sách + nhân sự:** duyệt ~$43k (cơ sở, 7 tháng đến 0.9 RC); nếu Gate-first thêm ~$9k (tổng ~$52k) đến GA Q1/2028; chốt người làm marketing/design/content; 0.8 cần 3 tuần hoặc 7-8 makers, 0.9 cần 6-7 makers | Duyệt tối thiểu #1 legal, #2 domain, #4 website, #5 security audit; phần còn lại theo quý; 1 marketing lead + designer 0.3-0.5; nếu không đủ người: cắt P0 hoặc dời 0.8 sang 22/02 | 08/01/2027 | Làm in-kind; cắt #9/#10; chấp nhận chậm hơn; 0.8 có thể 22/02 |
| D9 | **Thị trường đầu tiên:** global English hay Việt Nam trước | **Global English trước** (ICP + kênh + SEO); Việt Nam là thị trường phụ, nội dung VN sau 0.7 nếu có partner | 15/01/2027 | Mặc định global English; không dịch toàn bộ site |
| D10 | **Agency partner terms:** referral 10-15% hay margin; design partner miễn phí; white-label? | Design partner free (0.6-0.7) đổi feedback + case study; từ 0.8 referral 10-15% hoặc margin 20% (chốt sau 3 partner); **không white-label trước 1.0** | 01/02/2027 | Chưa ký partner; giữ danh sách chờ |
| D11 | **Claim sign-off & pháp lý comparison:** ai duyệt câu chữ; có dùng "Notion" trong comparison không; có cần legal rà không | Marketing + lead duyệt từng release; legal rà 10 comparison pages trước khi đăng; ghi rõ "Notion là nhãn hiệu của chủ sở hữu, không liên kết"; disclaimer | 25/01/2027 | Chỉ đăng comparison đã legal rà; còn lại để draft |
| D12 | **Telemetry/privacy:** opt-in product analytics; công cụ website; xử lý dữ liệu waitlist | Opt-in, không nội dung, tắt được; analytics privacy-friendly; double opt-in; privacy policy trước 0.7 | 10/01/2027 | Đo bằng check-in thủ công + website analytics tối thiểu; không telemetry |
| D13 | **Mục tiêu doanh thu 6 tháng:** 8-15 team, 40-80 seat, ARR $8-25k; mục tiêu GA 15-25 team | Chốt sau 5 pilot đầu; coi là định hướng lập kế hoạch, không phải cam kết | 28/02/2027 | Báo cáo dải thay vì điểm; không đặt KPI cứng cho sales |
| D14 | **Thương hiệu/copy:** duyệt tagline, CTA, hero alternate, tên gói; test 10-15 người trước 0.7 | Duyệt bộ hiện tại; test trước public beta; không đổi tagline chính | 20/01/2027 | Dùng bản hiện tại cho private beta; sửa trước 0.7 |
| D15 | **Scope vs ngày (release plan §2.1 Phương án B):** chấp nhận 0.8 **bỏ search/index/tree → dời 0.9**; 0.8 chỉ scripts/apps/plugins + Git/Claude/REST sources + measure/cost + audit/cost; 0.9 thêm tree/rights/search/index, RC không phụ thuộc Postgres/S3/cloud, gate 0.9 không còn 2 store/5 plugin; 0.6/0.7 cắt P1 nào | Chốt scope tối thiểu để gate đạt; 0.8 15/02 chỉ khi đủ 7-8 makers hoặc cắt P0, nếu không 22/02; **không giữ claim cho tính năng dời**; marketing cập nhật claim register/calendar/pricing theo scope chốt; ưu tiên giữ real E2E, second secret, quote-check, audit | 08/01/2027 | Marketing viết theo release plan §2.1 (0.8 không search/index; 0.9 có tree/rights/search); mọi asset đăng sau release thực tế; không cam kết ngày cho tính năng dời |
| D16 | **Gate 1.0 vs ngày (D11 của release plan):** giữ Roadmap gate "2 store + 5 plugin do người khác viết pass suites 6 tháng" → GA **Q1/2028** (mốc 31/01/2028), 0.9 RC 01/04/2027 là bản ổn định; hay định nghĩa lại gate để GA **31/07/2027** (2 store hiện có + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x)? | **Gate-first (đề xuất):** giữ gate, GA Q1/2028; không gọi 1.0/GA ở 31/07/2027; nếu owner chọn Date-first: phải ghi rõ gate mới vào Roadmap/CHANGELOG và marketing đổi toàn bộ ngày/asset GA | 20/01/2027 | Marketing ghi 1.0 là "Q1/2028 nếu giữ Roadmap gate; 31/07/2027 chỉ khi owner định nghĩa lại gate (D11 của release plan)"; không hứa GA 31/07 |

---

## 13. Hai tuần tới (0.5 prep checklist)

**Tuần 04-10/01/2027:**

- [ ] Owner chốt D1-D3, D5, D8, D9 (cloud, rename, legal, gate definition, budget, market).
- [ ] Legal: bắt đầu tra cứu/nộp đơn Kepcove; mua domain `.com/.dev/.io/.app/.org` + handles; chụp xác nhận.
- [ ] Rename rehearsal trên nhánh: repo/CLI/package/docs/desktop; alias `factkeep`; test cài đặt + migration dữ liệu; ghi lại thời gian.
- [ ] Rà v0.4 limits + release notes; viết "known issues" cho beta; kiểm tra installer/onboarding không cần terminal (hoặc ghi rõ cần).
- [ ] Viết/cập nhật: README v0.6, docs/sources, quickstart, FAQ giới hạn; website staging.
- [ ] Tuyển 20 phỏng vấn (12 solo, 5 team, 3 agency); lịch 05-15/01; mẫu ghi chú + consent.
- [ ] Tuyển 10 design partner (từ mạng lưới + cộng đồng đã tham gia); thư mời beta; tiêu chí chọn.
- [ ] Quay demo 2-3 phút với công ty bịa, agent thật (admin/researcher) — chỉ dùng tính năng đã ship 0.6.
- [ ] 2 bài nền tảng (draft): "Why we built a fact ledger for agent teams" + "What we measured (and where we lost)"; duyệt claim.
- [ ] Waitlist: landing "Private beta — request an invite"; form; xác nhận email; xếp hạng theo tiêu chí ICP.
- [ ] Claim register duyệt lần 1 (mục 1.3); tạo bảng "version → allowed claims" dán lên đầu mọi kênh nội bộ.
- [ ] Chọn công cụ analytics/email/CRM; privacy policy draft; xử lý dữ liệu waitlist.
- [ ] Sổ kênh + quy trình duyệt đăng (2 người duyệt: marketing + lead/engineer).

**Tuần 11-17/01/2027:**

- [ ] Go/no-go 0.6 (15/01): connector E2E, admin/researcher thật, 10 design partner, brand checklist, Quality, no P0.
- [ ] Freeze copy + asset; legal duyệt; test hero với 5-10 người (comprehension).
- [ ] Mời beta (18/01): 20-30 email/DM cá nhân hóa; lịch onboarding 1:1; FAQ.
- [ ] Onboarding checklist + form đo activation; weekly check-in; log phản hồi.
- [ ] Chuẩn bị 0.7: brief cho 10 comparison pages + legal rà; Show HN/PH draft; danh sách newsletter/YouTube/agency.
- [ ] Chốt định nghĩa case study + mẫu consent; bắt đầu ghi chú câu chuyện design partner (chưa công bố).
- [ ] Theo dõi 0.6 hằng ngày trong 2 tuần đầu: lỗi, kẹt onboarding, phản hồi về "fact ledger".

---

## 14. Tài liệu liên quan và nguồn

**Nội bộ:**

- [Release plan 0.5 → 1.0](../strategy/release-plan-0.5-1.0.md) · [Product & engineering plan](../strategy/product-engineering-plan.md)
- [Positioning, product, GTM](../strategy/agent-workspace-positioning.md)
- [Decision memo v2](../strategy/alternative-positioning-memo.md)
- [Brand strategy](../brand/brand-strategy-agent-workspace.md) · [Brand book](../brand/brand-book.md) · [Brand rollout](../brand/brand-rollout-plan.md)
- [GTM open-source workspace](../research/oss-agent-workspace-gtm.md)
- [Định vị thay thế](../research/alternative-positioning.md)
- [Open-source workspace](../research/open-source-workspace.md)
- [Agent team platforms](../research/agent-team-platforms.md)
- [Connectors/memory](../research/connectors-memory-market.md)
- [Phân khúc & kênh](../research/segments-and-channels.md)

**Sản phẩm (tag `v0.4.0`):** `CHANGELOG.md`, `README.md`, `docs/limits.md`, `docs/start.md`, `docs/agents-that-run.md`, `docs/deepagent.md`, `docs/views.md`, `docs/trusted-html.md`, `docs/space-code.md`, `docs/people.md`, `SECURITY.md`, `knowledge/Vision.md`; các proposal `knowledge/changes/{add-sources, offer-built-in-agents, plan-before-the-work, talk-to-agents-anywhere, accept-by-mandate, run-scripts-in-a-box, build-apps-in-a-space, share-plugins, find-and-explore, measure-every-step, add-team-kits, run-playbooks, add-second-secret, run-another-harness}`.

**Nguồn công khai (truy cập 01/01/2027 trừ khi ghi khác):**

- [Notion pricing](https://www.notion.com/pricing), [Notion Agent approvals](https://www.notion.com/help/choose-how-notion-agent-asks-for-your-approval)
- [Paperclip open source](https://paperclip.app/product/open-source/) · [Paperclip GitHub](https://github.com/paperclipai/paperclip)
- [Busabase](https://github.com/busabase/busabase) · [Qotion](https://github.com/fastestdevalive/qotion) · [Alook](https://github.com/alookai/alook) · [Synapse](https://github.com/zai-org/Synapse) · [AgentTeams](https://github.com/agentscope-ai/AgentTeams) · [Synaptane](https://github.com/Synaptane/synaptane) · [Palimpsest](https://github.com/itsskofficial/palimpsest)
- [AppFlowy pricing](https://appflowy.com/pricing) · [AFFiNE pricing](https://affine.pro/pricing) · [Anytype pricing](https://anytype.io/pricing/) · [Outline pricing](https://www.getoutline.com/pricing) · [Docmost pricing](https://docmost.com/pricing) · [Plane pricing](https://plane.so/pricing)
- [EY Trust in Agentic AI (Yonhap)](https://en.yna.co.kr/view/RPR20261204000600353) · [Okta AI Agents at Work 2026](https://www.okta.com/en-gb/newsroom/articles/ai-agents-at-work-2026-agentic-enterprise-security/) · [NBER 35953](https://www.nber.org/papers/w35953) · [IEEE multi-agent failure](https://ieeexplore.ieee.org/document/11666599) (nguồn thứ cấp)
- [State of Obsidian 2026](https://obsidian.md/2026/) · [Mem shutdown](https://get.mem.ai/blog/mem-is-shutting-down) · [MCP registry dataset](https://huggingface.co/datasets/Satyajeeth/mcp-registry-census-2026)
- [Show HN rules](https://news.ycombinator.com/showhn.html) · [Obsidian community guidelines](https://help.obsidian.md/community-guidelines)

**Giới hạn của kế hoạch này:** chưa có phỏng vấn người dùng thật; chưa có dữ liệu traction/retention/doanh thu nội bộ; mọi WTP, kênh, giá, mục tiêu doanh thu là giả định cần kiểm chứng; số đối thủ là snapshot 01/01/2027; chưa có legal clearance cho Kepcove; chưa có chữ ký owner cho ngân sách, ngày, giá, cloud.
