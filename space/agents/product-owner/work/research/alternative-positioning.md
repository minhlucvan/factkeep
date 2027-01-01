# Nghiên cứu định vị thay thế: open-source agent workspace cho human + agent teams

**Ngày:** 01/01/2027. **Chế độ:** research web; chưa có phỏng vấn người dùng. **Mục đích:** đánh giá định vị "open-source Notion Agent / own data / connectors / agent team / second brain" và so sánh với phương án note app Mac/iPhone. `[researched]` = có nguồn; `[assumption]` = suy luận cần kiểm chứng. **Baseline sản phẩm:** tag `v0.4.0` (31/12/2026); lịch release ở [release plan 0.5 → 1.0](../strategy/release-plan-0.5-1.0.md).

Báo cáo gốc: [open-source workspace](open-source-workspace.md), [agent team platforms](agent-team-platforms.md), [connectors/memory](connectors-memory-market.md), [GTM open-source workspace](oss-agent-workspace-gtm.md), [naming fit](name-fit-alternative.md), [note app market](market-research.md).

## 0. Tóm tắt điều hành

1. `[researched]` **Định vị này gần với sản phẩm hiện tại hơn hẳn note app Mac/iPhone.** `v0.4.0` đã có fact ledger, pages/kinds/properties, views, trusted HTML, spaces as code, agents as pages, marketplace, runner/DeepAgent, tasks (sequence/fan-out/locks), playbooks, approvals/mandates, MCP/CLI, vault Markdown/Git, SQLite, Mac desktop app, Office files. Nó chưa có connectors tự động, built-in agents đầy đủ, package manager hay cloud, nhưng hạt nhân đúng với "human + agent team collaboration".
2. `[researched]` **Nhưng "open-source Notion Agent" là red ocean.** AppFlowy 81k sao, AFFiNE 83,5k, Qotion 274 sao sau 8 ngày, Busabase 930, Synaptane, Outline/Docmost, chưa kể Notion Agent (24h, 150+ MCP), OpenAI ChatGPT Space và Google Workspace agentic. Định vị "Notion clone" sẽ bị so từng tính năng.
3. `[researched]` **"Agent team" cũng đã có leader.** Paperclip (MIT, self-host, 122k sao) là control plane cho agent team: org chart, role, task, review/approval, budget cứng, 46 connector/MCP, chạy Claude Code/Codex/Gemini/Cursor/Hermes. AgentTeams 6,4k sao; Alook 1,7k; Synapse 548. Không nên đấu ở tầng này.
4. `[researched]` **Cửa hẹp còn lại là fact ledger / record layer.** Chưa ai ghép đủ: fact cấp claim + nguồn/as-of/lịch sử/stale + approval/mandate + agent team tasks/locks + self-host + MCP nhiều agent + dữ liệu Markdown/Git/SQLite. Palimpsest làm claim ledger cá nhân; Busabase làm change request/context DB; Paperclip làm agent control plane; Notion làm agent trong workspace. Giao thoa này là chỗ Kepcove có thể sở hữu.
5. `[researched]` **Nhu cầu tin cậy có bằng chứng.** EY 1.754 lãnh đạo: 99% từng gặp sự cố/near miss với agent trong 12 tháng, chỉ 6% có chuỗi monitor/detect/recover; 55% xếp độ tin cậy vào ba rào cản hàng đầu. Multi-agent thất bại 40-60% trên task thực tế theo IEEE 2026. Okta: 65% lãnh đạo tin chính sách AI rõ, 57% nhân viên nói ngược lại; >20% người dùng tool chưa duyệt chia sẻ mật khẩu, 28% chia sẻ thông tin ngân hàng.
6. `[researched]` **Connectors đã thành table stakes, nhưng "connector tạo bằng chứng" chưa.** MCP registry ~97k server (12/2026) nhưng 67% tool/90% lượt tải là software dev; Zapier/Composio/n8n thắng truy cập; Zep/Cognee/Unstructured xử lý memory/ingestion; chưa ai bán "fact này đứng trên item này, trích đúng câu này, tự stale khi nguồn đổi". `add-sources` của Factkeep (0/26 task) là đúng hướng nếu ship sớm.
7. `[researched]` **Giá/WTP:** Notion Agent mạnh nhưng credit gây phản ứng; AppFlowy Pro $12/member/tháng; Busabase Plus $10/Pro $20/seat; Paperclip MIT self-host; Alook human seats free, $20/$40 per bot/machine. Team 2-50 có thể trả 15-25 USD/seat/tháng cho governance/audit, nhưng chưa có bằng chứng họ trả riêng cho "fact ledger"; cần beta trả tiền.
8. `[assumption]` **Khuyến nghị:** định vị **open-source agent workspace for human + agent teams**, với khác biệt **fact ledger / record layer**: "Facts your team and its agents can act on." Không dùng "open-source Notion Agent" trên hero; chỉ dùng cho SEO/so sánh. Không đấu Paperclip/Notion/AppFlowy/Alook ở chức năng của họ; bổ trợ và giữ sự thật.

## 1. Bản đồ cạnh tranh

### 1.1 Open-source workspace / Notion alternatives

| Sản phẩm | Định vị | Giá tham chiếu | AI/agent/MCP | Khoảng trống với Factkeep |
|---|---|---|---|---|
| **AppFlowy** | Self-hosted AI workspace cho team | Pro $12/member/tháng (năm); self-host | AI search/meeting notes/local AI; MCP toolkit cộng đồng; 81k sao | Không có fact-level provenance/approval; self-host từng bị giới hạn 1 seat |
| **AFFiNE** | Docs + whiteboard + database; local-first | Free/Pro/Team ~$10/seat; 83,5k sao | MCP chính thức; AI viết/tóm tắt | Không có agent approval/provenance cấp fact; agent chưa sâu |
| **Anytype** | Local-first, object-based, riêng tư | Free/Plus $4/Pro $8/Ultra $16; 13,4M USD vốn | AI Ally beta, MCP nội bộ, native agent alpha | Approval/agent team còn sớm |
| **Qotion** | "Open-source, self-hosted Notion alternative that your AI agents can use too" | MIT, self-host | Live pages, databases, comments, teamspaces, offline, MCP; 274 sao sau 8 ngày (tạo 23/12/2026) | Agent dùng workspace; chưa có fact ledger/agent team/approval sâu |
| **Busabase** | "The Brain for Agents", context database/workspace | MIT; Cloud Free/Plus $10/Pro $20/seat; 930 sao | Bases, docs, skills, apps, workflows; Change Requests + field diff + review + provenance; any agent qua Skill/MCP/OpenAPI/CLI/ACP | Gần nhất ở "agent workspace có review"; chưa có fact-level immutable ledger/stale/task graph? Cần kiểm chứng |
| **Synaptane** | Self-hosted team second brain trong Git | Apache-2.0, self-host; 6 sao | Markdown, MCP, nightly AI tidy-up, page verification/review, budgets/undo | Gần "fact/receipt" cá nhân-team; chưa có agent team/tasks/playbooks |
| **Outline/Docmost** | Wiki self-host cho team | Outline $0-$5; Docmost $6/seat; AI/MCP ở gói trả phí | AI Q&A/MCP; quyền/audit | Không có agent đề xuất/duyệt/fact ledger |
| **NocoDB/Baserow/Teable** | Database/Airtable alternatives | $10-45/seat | MCP 75-200+ tool; agent builder/approval ở Baserow beta | Database-centric; thiếu knowledge/fact layer |

### 1.2 Agent team / control plane / chat

| Sản phẩm | Định vị | Giá/traction | Điểm mạnh | Khoảng trống |
|---|---|---|---|---|
| **Paperclip** | MIT self-host agent team control plane | 122k sao; MIT; Cloud beta waitlist | Org chart, 4 human roles, tasks, review/approval stages, budget cứng, 46 connector/MCP, Claude Code/Codex/Gemini/Cursor/Hermes | Không phải fact ledger/knowledge base; output ở task/PR/file, không có nguồn/as-of/stale cấp fact |
| **AgentTeams** | Multi-agent runtime/Manager-Workers/Matrix rooms | Apache-2.0; 6,4k sao | Task state machine, handoff, approvals, K8s, enterprise | Runtime/orchestration; không có workspace tri thức/fact ledger |
| **Alook** | Human-agent-agent chat rooms | Apache-2.0; 1,7k sao; human free, $20/$40 per bots | 10 local CLIs, persistent agent identity, schedules, triggers, memory, privacy filters | Chat-centric; không có docs/database/task graph/fact ledger |
| **Synapse** | Conversation-centric AI workspace | Apache-2.0; 548 sao; early | Actors, remote agents, grants ledger, memory spaces, devices, automation | Conversation-centric; chưa có fact ledger/pages/tasks? |
| **Claude Agent Teams / CrewAI / LangGraph / OpenAI Agents SDK** | Framework/runtime | Free/paid; frameworks | Orchestration, handoff, HITL, tracing | Không có workspace tri thức, approval mặc định, fact ledger |

### 1.3 Personal claim ledger / second brain

- **Palimpsest** (Apache-2.0): claim-level knowledge base on Notion/Obsidian; 7 relations; sources/anchors; exact undo; approval gate; Telegram/mobile; no team/tasks/MCP? Direct competitor to "personal receipts"; not team work.
- **Obsidian/Notion/Reflect/Capacities/Tana** have connectors/MCP but not fact-level provenance.
- **Mem** shuts down 15/01/2027; strong own-data warning.

### 1.4 Big tech

- **Notion Agent**: 24h tasks, computer/browser use, 150+ MCP, approval, verified pages, credit (1,500+500/seat), 100M users.
- **OpenAI ChatGPT Space**, **Google Workspace agentic workspace**, **Cloudflare OS**: they are defining "agent workspace"; Factkeep cannot win by generic label.

## 2. Năm phát hiện chiến lược

### 2.1 "Open-source Notion Agent" không phải cửa, mà là bẫy so sánh

`[researched]` AppFlowy, AFFiNE, Qotion, Busabase, Docmost, Outline, NocoDB, Baserow đều đã có docs/database/wiki/AI/MCP; AppFlowy/AFFiNE hơn 80k sao. Notion có 150+ MCP, 24h agent. Nếu Kepcove định vị là "Notion Agent mã nguồn mở", người dùng sẽ so database, template, connector, quyền, UX, migration; `v0.4` vẫn thua ở database/connector catalog/UX đại chúng. `[assumption]` "Open-source Notion Agent" chỉ nên là trang SEO/so sánh, không phải hero.

### 2.2 "Agent team" đã có Paperclip/AgentTeams/Alook/Synapse

`[researched]` Paperclip 122k sao, MIT, self-host, org chart, budgets, approvals, 46 connectors; AgentTeams 6,4k; Alook 1,7k. Đây là những sản phẩm mạnh, nhanh. `[assumption]` Kepcove không nên đấu ở "quản trị đội agent" hay "chat room"; nên là **lớp ghi nhận sự thật/công việc** mà các công cụ đó cần. Có thể tích hợp: "chạy agent team bằng Paperclip/Claude Code/Alook; giữ tri thức và bằng chứng trong Kepcove."

### 2.3 Khác biệt bền nhất là fact ledger + task/playbook graph + own files

`[researched]` Notion verified pages cấp trang; Tana decision traces ở Business; Palimpsest claim-level nhưng cá nhân; Busabase Change Requests theo record/field; Paperclip task/review/approval nhưng không phải fact ledger. Chưa ai ghép: fact-level nguồn/as-of/stale + agent team task/sequence/lock + approval/mandate + Markdown/Git/SQLite + MCP nhiều agent. `[assumption]` Đây là chỗ Kepcove có thể sở hữu; nhưng cần chứng minh người dùng trả tiền cho "facts/receipts", không chỉ cho tiện lợi.

### 2.4 Connectors: truy cập đã commodity, bằng chứng chưa

`[researched]` MCP registry ~97k server (12/2026); Zapier/Composio/n8n thắng OAuth/connector; Zep/Cognee/Unstructured thắng ingestion/memory; nhưng không ai bán "fact đứng trên item, quote được kiểm, tự stale". `add-sources` của Factkeep (folder/RSS/Git/REST/Claude sessions, tray, quote-check, source version, mandate) đúng hướng. `[assumption]` Ship folder+RSS trước; không đua connector catalog; raw content không vào store; budget theo nguồn.

### 2.5 Quyền agent là nỗi đau thật, không phải compliance cho vui

`[researched]` Okta: 65% lãnh đạo tin chính sách rõ, 57% nhân viên nói ngược; >20% người dùng tool chưa duyệt chia sẻ mật khẩu; 28% chia sẻ thông tin ngân hàng. Notion phải thêm permission column, MCP controls, revoke; Paperclip bán per-action Off/Ask/Allowed + hard budgets; Synapse bán grants ledger. `[assumption]` Kepcove có key theo agent, role tối đa `work`, approval, audit, mandates; nên đóng gói "any agent, scoped access" thành tính năng bán được, không chỉ nói "MCP".

### 2.6 Giá: seat cho quyền + agent, không credit casino

`[researched]` Notion 10/20 USD; AppFlowy $12; Busabase $10/$20; Paperclip MIT self-host; Alook free human + $20/$40 per bot/machine; Zep/Cognee/Unstructured tính credit/usage. NBER: 2,9% người Mỹ trả AI, ≤30 USD/tháng, retention 20-45%. `[assumption]` Kepcove: open-source self-host free; Cloud/Pro $12-15/user/tháng; Teams $20-25/seat; BYO model/agent; no token markup; pilot 3-5 seat.

## 3. Định vị đề xuất

- **Brand:** Kepcove (Factkeep rút khỏi công khai; xem [naming fit](name-fit-alternative.md)).
- **Descriptor:** "Open-source agent workspace for human + agent teams."
- **Category shorthand:** "agent workspace with a fact ledger" / "verified agent workspace."
- **Tagline:** "Facts your team and its agents can act on."
- **CTA:** "Bring your agents. Keep the facts."
- **Tagline 3:** "Agents do the work. The facts stay kept."
- **Positioning:** cho solo builders và team nhỏ muốn agent làm việc thật, Kepcove là open-source agent workspace nơi người và agent team dùng chung một fact ledger: connector mang dữ liệu vào, agent tạo pages/tasks/output thật, mọi sự thật có nguồn, mọi thay đổi có duyệt, dữ liệu nằm trong file của bạn.
- **Không phải:** Notion clone, chat room, agent control plane, agent framework, meeting notetaker, AI employee, note app tiêu dùng.
- **Có thể bổ trợ:** Paperclip/Claude Code/Codex/Cursor/Alook, nơi agent làm việc; Kepcove giữ tri thức/bằng chứng.

## 4. ICP và thứ tự

1. **Beachhead:** solo builder/AI adopter đã dùng agent hằng ngày (Claude Code/Codex/Cursor; notes Apple Notes/Obsidian/Notion; trả tiền AI). Họ đau vì context/trust/own data; quyết định nhanh; ở GitHub/HN/Reddit agent/Obsidian.
2. **Expansion:** AI adopters knowledge worker (consultant/researcher/operator/founder/marketer) khi onboarding không cần terminal, capture/import tốt.
3. **Monetization:** team 2-50 (agency/studio/startup/research/ops), pilot 3-5 seat, cần audit/approval/permissions.
4. **Design partners:** AI automation agency, Notion/Obsidian consultant, Mac/iOS studio.

## 5. Điều kiện tiên quyết và rủi ro

- **Product gaps:** connectors (`add-sources` 0/26, còn mở 26), built-in agents (`offer-built-in-agents` 7/16, còn mở 9), package, cloud, real agent end-to-end. 0.6 private beta (18/01/2027); 0.7 public beta (01/02); 1.0 GA (31/07) nếu gate đạt; cloud cần owner quyết định Vision. (Quy ước task: `xong/tổng`.)
- **Cạnh tranh:** Paperclip (122k), AppFlowy/AFFiNE (80k+), Qotion, Busabase, Alook, Synapse, AgentTeams, Palimpsest. Cửa hẹp; phải ship nhanh và khác biệt rõ.
- **Tin cậy:** prompt injection, data exfiltration, quyền agent, audit; nói rõ giới hạn (no E2E, mọi người trong space đọc được, chưa có SSO).
- **Thương hiệu:** Factkeep không dùng công khai; Kepcove nghe consumer; legal/domain; test 10-15 người.
- **WTP:** team 15-25 USD/seat là giả thuyết; cần beta trả tiền; solo chỉ trả nếu gắn công việc/own data.

## 6. Bảng đã kiểm chứng / giả định

| Đã kiểm chứng `[researched]` | Còn giả định `[assumption]` |
|---|---|
| AppFlowy/AFFiNE/Qotion/Busabase/Synaptane/Outline/Docmost/Paperclip/AgentTeams/Alook/Synapse tồn tại, tính năng, giá, traction | Team 2-50 trả riêng cho fact ledger/approval; WTP 15-25/seat |
| Notion Agent 24h, 150+ MCP, approval, verified pages, credit | Fact-level trust là lý do mua chính, không chỉ tiện lợi |
| Palimpsest claim ledger; Busabase change requests; Paperclip org chart/budgets | Kepcove thắng được ở giao thoa fact ledger + agent team + own data |
| EY 99% sự cố/near miss, 6% kiểm soát; IEEE multi-agent failure 40-60%; Okta credential sharing | Người dùng đủ đau để đổi khỏi Notion/Paperclip/Alook |
| MCP ~97k server; connector/memory market; Mem shutdown; Obsidian 1/5 agent memory | Connectors/quote-check/budget đủ khác biệt để trả tiền |
| `v0.4.0` có fact ledger, views, trusted HTML, agents/marketplace, tasks/approvals, MCP, Mac app; chưa có connectors/built-in agents đầy đủ/cloud | 0.6 private beta; 1.0 GA 31/07/2027 nếu gate đạt |
| Factkeep trùng FactKeep Limited/factkeep.io/factkeep.com/repo khác; Kepcove sạch domain/handle | Kepcove gánh được team/agent; legal cho phép |

## 7. Kết luận

**Có, nên nghiên cứu định vị này, và nó nên là định vị chính.** Nó dùng đúng tài sản Factkeep, có khác biệt rõ (fact ledger + agent team work + own files) và tránh cuộc chiến iOS/App Store/editor. Nhưng nó **không phải thị trường trống**: Paperclip, AppFlowy/AFFiNE, Qotion, Busabase, Alook, Synapse, AgentTeams, Palimpsest đang nhanh. Vì vậy phải định vị hẹp: **không phải Notion clone, không phải agent control plane, không phải chat room, mà là fact ledger/record layer cho human + agent teams.** 90 ngày tới là kiểm chứng + beta riêng, không phải launch đại chúng.

## 8. Nguồn chính

Tất cả truy cập 01/01/2027. Xem danh sách đầy đủ trong các báo cáo gốc.

- [Paperclip open source](https://paperclip.app/product/open-source/), [Paperclip GitHub](https://github.com/paperclipai/paperclip)
- [Qotion](https://github.com/fastestdevalive/qotion), [Alook](https://github.com/alookai/alook), [Synapse](https://github.com/zai-org/Synapse)
- [Busabase](https://github.com/busabase/busabase), [AgentTeams](https://github.com/agentscope-ai/AgentTeams), [Synaptane](https://github.com/Synaptane/synaptane), [Palimpsest](https://github.com/itsskofficial/palimpsest)
- [AppFlowy Pricing](https://appflowy.com/pricing), [AFFiNE](https://affine.pro/), [Anytype](https://anytype.io/)
- [Notion Pricing](https://www.notion.com/pricing), [Notion Agents](https://www.notion.com/blog/notion-ai-more-for-less)
- [EY Trust in Agentic AI](https://en.yna.co.kr/view/RPR20261204000600353), [NBER 35953](https://www.nber.org/papers/w35953)
- [Mem shutdown](https://get.mem.ai/blog/mem-is-shutting-down), [State of Obsidian 2026](https://obsidian.md/2026/)
- [Factkeep naming conflict](https://www.factkeep.io/), [RandomCodeSpace/factkeep](https://github.com/RandomCodeSpace/factkeep), [Kepcove naming report](name-fit-alternative.md)
