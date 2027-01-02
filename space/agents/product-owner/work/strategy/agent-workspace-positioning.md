# Open-source agent workspace: positioning, product và GTM plan

**Ngày:** 01/01/2027 (cập nhật tối). **Trạng thái:** đề xuất cho chủ sản phẩm quyết, chưa duyệt, chưa công bố. **Đây là phương án chính mới (B);** phương án note app Mac/iPhone trước đó (A) được giữ làm phase 2/surface. **Baseline sản phẩm:** tag `v0.4.0` (31/12/2026); cập nhật: `release/0.5` đã đặt `0.5.0` (Home/onboarding/vault/router/self-update; chưa có i18n). Lịch release 0.5-1.0 chi tiết ở [release plan 0.5 → 1.0](release-plan-0.5-1.0.md); đa ngôn ngữ ở [localization-plan.md](localization-plan.md).

Tài liệu liên quan: [Decision memo v2](alternative-positioning-memo.md), [release plan 0.5 → 1.0](release-plan-0.5-1.0.md), [product engineering plan](product-engineering-plan.md), [localization plan EN + VI](localization-plan.md), [brand strategy mới](../brand/brand-strategy-agent-workspace.md), [nghiên cứu thị trường](../research/market-research.md), [open-source workspace](../research/open-source-workspace.md), [agent team platforms](../research/agent-team-platforms.md), [connectors/memory](../research/connectors-memory-market.md), [naming fit](../research/name-fit-alternative.md), [GTM open-source workspace](../research/oss-agent-workspace-gtm.md).

## 0. Tóm tắt điều hành

1. **Định vị đề xuất:** Kepcove là **open-source agent workspace cho human + agent teams**, với khác biệt cốt lõi là **fact ledger**: connector mang dữ liệu vào, agent team làm ra pages/tasks/output thật, mọi sự thật có nguồn và mọi thay đổi có phê duyệt, dữ liệu nằm trong file của bạn.
2. **Không định vị là "open-source Notion Agent" hay "agent team control plane".** Đó là hai red ocean: Notion/AppFlowy/AFFiNE/Qotion/Obsidian ở tầng workspace; Paperclip (122k sao), AgentTeams, Alook, Synapse ở tầng agent team. Kepcove nên là **record/fact layer** nằm giữa, bổ trợ cho các công cụ đó.
3. **Beachhead:** solo builder/AI adopter đã dùng agent hằng ngày; expansion team 2-50; design partner là AI automation agency/consultant. Không nhắm team muốn full Notion replacement hay enterprise cần SSO ngay.
4. **Product fit cao nhưng chưa đủ:** `v0.4.0` đã có fact ledger, pages/kinds/properties, views, trusted HTML, spaces as code, agents as pages, marketplace, runner/DeepAgent, tasks/plans/playbooks, approvals/mandates, MCP/CLI, vault/SQLite/server, Mac desktop app, Office files; nhưng connectors (`add-sources` 0/26, còn mở 26), built-in agents (`offer-built-in-agents` 7/16, còn mở 9), package manager, hosted cloud, SSO/encryption, real agent proof còn thiếu. **0.6 là private beta (18/01/2027), 0.7 public beta (01/02), 0.8 team beta (15/02 hoặc 22/02), 0.9 RC (01/04); 1.0 GA Q1/2028 nếu giữ Roadmap gate, hoặc 31/07/2027 chỉ khi owner định nghĩa lại gate (xem release plan §2.1).** Chi tiết: [release plan](release-plan-0.5-1.0.md). (Quy ước task: `xong/tổng`.)
5. **Tên:** **Kepcove** là brand công khai duy nhất; **rút Factkeep khỏi bề mặt công khai** vì trùng FactKeep Limited/factkeep.io/factkeep.com/repo cùng ngách; đổi repo/CLI/package sớm. (Chi tiết ở [brand strategy](../brand/brand-strategy-agent-workspace.md).)
6. **Offer:** open-source self-host free; Cloud/Pro $12-15/user/tháng (năm); Teams $20-25/user/tháng; Enterprise self-host support/SSO custom. Không markup token; BYO model/agent. Giá là giả thuyết cần test.
7. **North Star:** **Weekly Verified Outputs (WVO)**: pages/tasks/reports do agent tạo, có nguồn và được người duyệt mỗi tuần.
8. **Claim guardrail:** không hứa "trả lời tốt hơn" hay "agent thông minh hơn". Vision ghi nhóm agent dùng server đúng 389/400, so với 399/400 khi dùng chung thư mục Git, nhưng dùng ít token hơn 56%. Thông điệp đúng: có nguồn, có lịch sử, có duyệt, đỡ tốn ngữ cảnh; không phải chất lượng câu trả lời.
9. **Đa ngôn ngữ (mới):** English là mặc định/fallback; **tiếng Việt (`vi-VN`) là ngôn ngữ đầu tiên được hỗ trợ đầy đủ**. UI/CLI/docs/site EN+VI theo lộ trình L0-L4; UI theo người dùng, nội dung theo tác giả; **không tự động dịch fact/quote/nguồn**; bản dịch là dẫn xuất có nguồn/stale. Cần 1 maker i18n + 1 biên tập Việt; không đủ người thì dời/cắt, không gọi full. Chi tiết: [localization-plan.md](localization-plan.md).

## 1. Vì sao đổi định vị chính

| Tiêu chí | A) Note app Mac/iPhone | B) Open-source agent workspace + fact ledger |
|---|---|---|
| Product fit hiện tại | Thấp: cần iOS, editor, offline, sync, App Store; Vision nói không phải notes editor | Cao: tận dụng fact ledger, tasks, agents, approvals, MCP, spaces, vault |
| Khác biệt | Trust layer + Apple native; khó chứng minh | Fact-level provenance + task/playbook graph + own files; chưa ai ghép đủ |
| Cạnh tranh | Notion/Obsidian/Apple Notes/Bear/Craft/AI notetakers | Notion Agent, AppFlowy/AFFiNE/Qotion/Busabase/Synaptane, Paperclip/AgentTeams/Alook/Synapse, Palimpsest |
| Giá trị/khách | Prosumer, WTP thấp; team khó | Solo + team; ACV cao hơn; open-source + cloud |
| Thời gian tới beta | 6-12+ tháng | 3-4 tháng nếu tập trung |
| GTM | App Store, Product Hunt, Mac/iOS communities | GitHub, HN, selfhosted/AI agent communities, agency partners |
| Rủi ro chính | Product gap, Apple/Notion/Obsidian | Cạnh tranh dày, product gaps, security, support self-host |
| Vai trò | Phase 2/surface (Mac/iPhone client) | **Định vị chính** |

**Lý do:** B dùng đúng tài sản đã có (fact ledger + agent team work protocol + own data), tránh cuộc chiến iOS/App Store/editor/offline, và có thể bán cho team với ACV cao hơn. A vẫn có thể làm sau như một client cho ghi chú/capture trên Mac/iPhone, khi B đã có người dùng và doanh thu.

## 2. Bằng chứng thị trường quyết định

### 2.1 "Open-source Notion Agent" đã đông

- **AppFlowy** (81k sao, AGPL core, Pro $12/member/tháng, self-host, AI search/meeting notes/local AI) và **AFFiNE** (83,5k sao, MCP chính thức).
- **Qotion** (MIT, self-host, Notion alternative + MCP; 274 sao sau 8 ngày, tạo 23/12/2026).
- **Busabase** (MIT, context database/workspace cho agent; Change Requests + review + provenance; Cloud Plus $10, Pro $20/seat; 930 sao).
- **Synaptane** (Apache-2.0, team second brain trong Git, MCP, nightly AI tidy-up, page verification; 6 sao, mới).
- **Outline/Docmost** (wiki self-host + AI/MCP ở gói trả phí).
- **Notion** đã có Agent 24h, 150+ MCP, approval, verified pages, version history, credit; **OpenAI ChatGPT Space** và **Google Workspace** cũng đang định nghĩa "agentic workspace".

### 2.2 "Agent team" cũng đã đông

- **Paperclip** (MIT, self-host, 122k sao): control plane cho agent team: org chart, 4 human roles, tasks, review/approval stages, budget cứng, 46 connector/MCP, chạy Claude Code/Codex/Gemini/Cursor/Hermes. Đây là leader của "agent team OS".
- **AgentTeams** (Apache-2.0, 6.460 sao): multi-agent runtime, Manager-Workers, Matrix rooms, task state machine, approvals, K8s.
- **Alook** (Apache-2.0, 1.726 sao): shared rooms cho human-human/human-agent/agent-agent; 10 local CLIs, schedules, triggers, memory; human seats free, $20/$40 per bot/machine.
- **Synapse** (Apache-2.0, 548 sao): self-hosted AI workspace, conversation-centric, actors/remote agents, grants ledger, memory spaces, devices, automation.
- **CrewAI/LangGraph/OpenAI Agents SDK/Claude Agent Teams**: orchestration frameworks; không phải workspace tri thức.
- **Palimpsest** (Apache-2.0): claim-level knowledge base tự bảo trì trên Notion/Obsidian; 7 quan hệ claim, nguồn/anchor, undo, approval gate, Telegram/mobile; chưa có team/task/playbook.

### 2.3 Cửa hẹp còn lại

`[assumption]` Chưa ai ghép đủ: **fact ledger cấp claim + agent team có role/task/lock/approval + self-host trọn vẹn + MCP hai chiều cho nhiều agent + dữ liệu Markdown/Git/SQLite thuộc người dùng**. Đây là cửa của Kepcove. Nó hẹp, nhưng khác biệt và khớp tài sản hiện có.

**Bằng chứng nhu cầu tin cậy:** EY 1.754 lãnh đạo: 99% từng gặp sự cố/near miss với agent trong 12 tháng, chỉ 6% có chuỗi monitor/detect/recover; 55% xếp độ tin cậy vào ba rào cản hàng đầu. `[researched]` [EY](https://en.yna.co.kr/view/RPR20261204000600353). Multi-agent thất bại 40-60% trên task thực tế theo một bài IEEE 2026; lỗi có thể lan giữa các agent. `[researched]` [IEEE](https://ieeexplore.ieee.org/document/11666599).

**Bằng chứng quyền agent:** Okta: 65% lãnh đạo tin chính sách AI rõ, 57% nhân viên nói ngược lại; hơn 20% người dùng tool chưa duyệt chia sẻ mật khẩu, 28% chia sẻ thông tin ngân hàng. `[researched]` [Okta](https://www.okta.com/) (chi tiết trong connectors report).

**Bằng chứng own-data:** Mem đóng cửa 15/01/2027; 1/5 người dùng Obsidian dùng vault làm agent memory; Claude memory export còn experimental. `[researched]` [Mem shutdown](https://get.mem.ai/blog/mem-is-shutting-down), [State of Obsidian 2026](https://obsidian.md/2026/).

## 3. Định vị

### 3.1 Category và descriptor

- **Descriptor:** "Open-source agent workspace for human + agent teams."
- **Category ngắn:** "agent workspace with a fact ledger" / "verified agent workspace".
- **Không dùng làm nhãn chính:** "open-source Notion Agent", "open-source Notion alternative", "AI workspace", "agentic workspace", "AI operating system", "second brain" trần.
- **Dùng cho SEO/so sánh:** "open-source Notion Agent alternative", "self-hosted AI workspace", "agent team workspace", "second brain for human + agent teams".

### 3.2 Positioning statement

> Cho solo builders và team nhỏ muốn agent làm việc thật, **Kepcove** là open-source agent workspace nơi con người và agent team dùng chung một fact ledger: connector mang dữ liệu cần thiết vào, agent tạo pages/tasks/output thật, và mọi sự thật đều có nguồn, mọi thay đổi đều được duyệt. Khác với Notion Agent, các bản open-source Notion clone, chat-first agent tools hay agent control plane, dữ liệu của bạn nằm trong file mở và bản ghi vẫn đúng.

### 3.3 Thông điệp

- **Tagline chính:** "Facts your team and its agents can act on."
- **CTA/tagline phụ:** "Bring your agents. Keep the facts."
- **Tagline thứ ba:** "Agents do the work. The facts stay kept."
- **Brand line:** "Knowledge that keeps its word."
- **Campaign hook:** "Your second brain has a team."
- **Dòng giá trị:** "Open source. Own your data. Any agent welcome."
- **Elevator pitch:** "Kepcove is the open-source agent workspace for human + agent teams. Connect your sources, bring the agents you already use, and let them turn what you know into pages, tasks and real outputs. Every fact keeps its source; every change waits for a human yes. Your files stay yours."
- **Claim guardrail:** không nói "trả lời tốt hơn", "agent thông minh hơn", "10x"; chỉ nói bằng chứng, lịch sử, duyệt, own data, ít token hơn khi có số đo. Vision: 389/400 so với 399/400 trên một bài kiểm tra, nhưng ít token hơn 56%; không được biến nó thành "trả lời đúng hơn".

### 3.4 Không phải

- Notion clone/database (Qotion/AppFlowy/AFFiNE/Baserow/NocoDB).
- Chat room (Alook/Synapse).
- Agent control plane/org chart (Paperclip/AgentTeams).
- Agent framework (CrewAI/LangGraph/AutoGen).
- Meeting notetaker (Granola/Fathom/Otter).
- "AI employee"/autopilot.
- Note app tiêu dùng (phase 2).

**Có thể bổ trợ:** "Run your agent team in Paperclip/Claude Code/Alook; keep what it learns in Kepcove." Đây là cách tránh đối đầu trực diện và mở kênh tích hợp.

## 4. ICP và phân khúc

### 4.1 Beachhead: solo builder/AI adopter đã dùng agent

- Indie hacker, freelance dev/designer, consultant, creator một người, one-person studio; Mac + iPhone; trả tiền ChatGPT/Claude; dùng Claude Code/Codex/Cursor; notes trong Apple Notes/Obsidian/Notion.
- **Tiêu chí:** >=20 note/tài liệu thật; dùng agent hằng ngày/vài lần tuần; đã từng mất ngữ cảnh hoặc sửa output do AI; tự trả tiền cho ít nhất một AI service; sẵn sàng beta + phỏng vấn.
- **Vì sao:** đau thật, hiểu MCP/CLI, quyết định nhanh, ở gần cộng đồng GitHub/HN/ClaudeCode/Obsidian; tạo case study.
- **Không nhắm:** solo builder không dùng AI; người chỉ muốn editor; team muốn full Notion.

### 4.2 Expansion: AI adopters knowledge worker

Consultant, researcher, operator, founder, marketer; dùng AI hằng ngày; muốn AI nhớ ngữ cảnh, có nguồn, private, mang đi được; không muốn dựng MCP/terminal. Mở khi đã có importer/capture/onboarding tốt.

### 4.3 Monetization: team 2-50

Agency, studio, startup, research/ops; cần shared fact ledger, duyệt, audit, phân quyền; sẵn sàng pilot 3-5 seat, 4 tuần. Bán qua founder-led sales + agency/consultant partner.

### 4.4 Design partners

AI automation agency, Notion/Obsidian consultant, Mac/iOS studio; họ có khách hàng cần deliverable có kiểm chứng/own data; có thể trở thành kênh phân phối và case study.

## 5. Sản phẩm: cần gì để định vị đứng được

### 5.1 Tài sản đã có

Fact ledger (nguồn, lịch sử, as-of, stale); pages/kinds/properties; views; trusted HTML; spaces as code; vault Markdown/Git; SQLite/server; spaces, keys, roles; agents as pages, marketplace, runner/DeepAgent, custom harness cho admin; tasks/plans/playbooks; approvals/mandates; MCP/CLI; web app; Mac desktop app; Office/PDF view/edit. `[validated]` từ tag `v0.4.0`: README, CHANGELOG, docs/limits.

### 5.2 Khoảng cách và thứ tự ship

| Version | Hạng mục | Vì sao | Trạng thái v0.4 |
|---|---|---|---|
| **0.6** | `add-sources` phần 1-2: tray, round, bookmark, folder + RSS, reader, quote-check, source item/version, raw content không vào store | Là khác biệt "connector tạo bằng chứng"; không có nó chỉ là MCP note app thứ N | 0/26 task |
| **0.6** | Package/one-command install, Docker, docs, onboarding | Hiện tự build; không thể beta với người ngoài | Chưa có package manager |
| **0.6** | Built-in agent templates (admin/researcher/writer/builder) + one-click; runner setup; custom harness cho admin | "Agent team" cần dùng được không cần terminal | `offer-built-in-agents` 7/16 (còn mở 9); `run-another-harness` 5/6 (còn mở 1) |
| **0.6** | Real agent end-to-end: source → research → draft → task → approve → output | Chưa có agent thật chạy hết Start | Chưa có |
| **0.6** | Key/role theo agent, audit, revoke, approval queue; MCP HTTP; second secret | Trả lời nhu cầu quyền/audit; agent tối đa `work` | Đã có nền; `add-second-secret` chưa build |
| **0.7** | Writer/builder agent, `plan-before-the-work`, `add-team-kits`, `talk-to-agents-anywhere`, `run-playbooks`, `accept-by-mandate` | Agent team làm việc thật: kế hoạch, handoff, playbook, mandate | Một phần; xem release plan |
| **0.8** | `run-scripts-in-a-box`, `build-apps-in-a-space`, `share-plugins`, Git/Claude/REST sources, `measure-every-step`, audit/cost | Apps/plugins, nguồn mở rộng, đo chi phí | Phần lớn chưa build |
| **0.9** | `keep-one-tree`/`describe-one-interface`/`save-the-index`/`find-and-explore` (dời từ 0.8); SSO/OIDC; private spaces + desks (quyền cấp space, không ACL từng page); encryption at rest; audit export; Postgres/S3 nếu có named user + owner duyệt; cloud/enterprise decision | Bán team/enterprise; cloud chỉ khi owner duyệt Vision | Chưa có |
| **Không làm** | Tự động ghi ngược ra nguồn; ETL hàng triệu dòng; connector catalog 2.000 app; memory graph cloud; full Notion database/editor | Ngoài lợi thế, đối đầu trực diện | Không |

### 5.3 Hero workflows (dùng để demo và bán)

1. **"The weekly tend" (solo):** connect RSS/Git/folder + Claude sessions; agent research → extract claims with quotes → update pages → create follow-up tasks → human approves → stale facts flagged. Output: a weekly brief + task list, all with receipts.
2. **"Client brain" (agency/team):** import client docs; agents maintain a shared fact ledger, produce briefs/reports, create tasks; account lead approves; audit trail; export to client. 
3. **"Research to brief" (AI adopter):** sources stream in; researcher agent extracts; writer agent drafts; editor agent checks; human approves; every claim links to source. 
4. **"Team handbook/ops":** agents keep policies/processes current; playbooks run; approvals; stale pages flagged.
5. **"Agent team standup":** tasks with sequence/fan-out/locks; agents hand off; human sees who did what; output linked to inputs. 

**Không demo:** "AI tạo 100 note" hay "chat với notes"; đó là commodity.

### 5.4 "Agent team" cụ thể

- Agents as members with handbook/role; keys; max `work`; cannot approve.
- Tasks: sequence, fan-out, locks, handoff, depths, daily limits; agents can split tasks; outputs rest on exact input versions.
- Playbooks/runs: steps, yes/no, skip/stop; a person signs.
- Connectors/sources: RSS, folder, Git, REST, Claude sessions; quote check; stale.
- Approvals/mandates: default ask; pre-approved limited changes; one-click undo/take-back.
- **Không hứa:** agent tự lập công ty không người; mọi việc tự động không duyệt; full autonomous coding; chat rooms. 

### 5.5 Quyền, riêng tư, an toàn

- Agent key: 256-bit, one workspace, role `read`/`work`; expire/revoke; audit who wrote.
- Agent cannot approve; scopes/locks; approvals; mandates limited.
- Connectors: raw content stays in tray, not store; quote verification; secrets held back; budgets per source/reader.
- **Giới hạn phải nói rõ:** all members of a space can read all pages; no page-level privacy; no E2E encryption; no source verification of quotes beyond runner check; prompt injection remains a risk; self-host is trust boundary. Do not claim "SOC2/encrypted" until built.
- Team: space = wall; separate workspace for client/private. 

### 5.6 Đóng gói và giá

- **Open-source self-host:** free; MIT/Apache; CLI/package; docs; community support.
- **Cloud/Pro:** $12-15/user/tháng (năm): hosted, backup, connectors, built-in agents, email support; solo/prosumer.
- **Teams:** $20-25/user/tháng (năm): roles/audit/approvals/admin, onboarding, priority support; pilot 3-5 seat.
- **Enterprise:** self-host support, SSO/SAML, audit export, SLA, deployment service: custom.
- **Không markup token:** BYO model/agent; no credit casino. Optional hosted agent credits later if demanded, transparent.
- Benchmark: Busabase $10/$20, AppFlowy $12, Notion $20, Alook $20/$40 per bots, Paperclip MIT self-host. Test with 10-15 teams before locking.
- No lifetime for AI-included; founding price for first 100 maybe (12 months price lock). 

## 6. GTM

### 6.1 Định vị chống ồn

- Không nói "open-source Notion Agent" trên hero; nói "open-source agent workspace with a fact ledger."
- So sánh trung thực: Notion Agent (mạnh, nhưng cloud/credit/lock-in; verified page cấp trang); Paperclip (agent control plane; không phải fact ledger); Qotion/AppFlowy (docs/database; thiếu trust layer); Alook/Synapse (chat/rooms; thiếu durable knowledge); Palimpsest (personal claim ledger; thiếu team/tasks); Busabase (context database; rộng hơn, không phải fact ledger bất biến).
- "Run agents anywhere; keep the facts here." Tích hợp Paperclip/Alook/Claude Code/Codex/Cursor thay vì đối đầu.
- "Open source. Own your data. Any agent welcome.": ba cam kết; nhưng phải chứng minh bằng self-host, license, MCP, file format.

### 6.2 Kênh

1. **GitHub + Hacker News + Product Hunt:** repo open-source, Show HN, launch khi có demo thật. HN là nơi open-source/agent/workspace thảo luận; cần nội dung kỹ thuật thật, không phải quảng cáo.
2. **Reddit:** r/selfhosted, r/LocalLLaMA, r/AI_Agents, r/ClaudeCode, r/ObsidianMD, r/Notion, r/PKMS, r/SideProject, r/macapps (Apple surface sau). Đọc luật self-promo; trả lời hữu ích trước; khai báo tác giả.
3. **Awesome lists/MCP Registry:** awesome-selfhosted, awesome-ai-agents, MCP Registry, Glama; phân phối "cài thử".
4. **Newsletter/podcast/YouTube:** Latent Space, The Neuron, Ben's Bites, Lenny's; Tool Finder, Thomas Frank, AI Jason, Matthew Berman; podcast về agent/open-source. Khuếch đại sau khi có demo/case study.
5. **Agency/consultant partners:** AI automation agency, Notion/Obsidian consultant, Mac/iOS studio; họ triển khai cho khách, cần self-host/audit/own data.
6. **Founder-led sales cho team:** 5-10 team pilot; LinkedIn/X; case study.
7. **Không làm:** ads rộng, mua upvote, spam cộng đồng, launch khi chưa có bản dùng được, hứa "Notion clone" hay "autonomous company".

### 6.3 Launch assets

- **Demo 3 phút:** "The weekly tend" với 3 agents thật: source (RSS/Git/folder) → researcher → writer → task → human approve → receipt/stale. 
- **Bài luận:** "Your agent team has a memory problem. It's called trust." / "Why we built a fact ledger for agent teams." / "Open-source Notion Agent is the wrong question."
- **Trang so sánh:** vs Notion Agent, Paperclip, Qotion, Alook, Busabase, Palimpsest, Obsidian, AppFlowy. Trung thực, không dìm.
- **Self-host guide:** one command, Docker, MCP, connect Claude Code/Cursor/Codex; 5-minute quickstart.
- **Template/playbook:** Weekly Tending, Client Brain, Research Brief, Team Handbook, Decision Log.
- **Open-source repo:** README với license, architecture, security boundaries, roadmap. 
- **Launch post:** "Show HN: Kepcove – open-source agent workspace with a fact ledger" (khi có bản dùng được).

### 6.4 Kế hoạch 90 ngày

Giả định: 1 product-owner + 1-2 engineer + 0.5 design/GTM; ngân sách chưa chốt. `[assumption]` Khung này là GTM; lịch release và gate chính thức nằm ở [release plan 0.5 → 1.0](release-plan-0.5-1.0.md) (0.6 18/01, 0.7 01/02, 0.8 15/02 hoặc 22/02, 0.9 01/04; 1.0 Q1/2028 nếu giữ Roadmap gate hoặc 31/07/2027 nếu owner định nghĩa lại gate; gate thắng ngày).

- **Tuần 1-2, chốt và kiểm chứng:** chủ sản phẩm chốt định vị/tên/kiến trúc A'; legal/domain; 20 phỏng vấn (12 solo builder/AI adopter, 5 team, 3 agency); tuyển 10 design partner; viết landing + 1 workflow demo; chốt scope beta.
- **Tuần 3-6, beta riêng (0.6):** package + connectors P0 (folder/RSS; Git/REST ở 0.8) + built-in agents + onboarding; 20-30 design partner; mỗi tuần feedback; đo activation. Hosted staging chỉ làm nếu owner duyệt hướng cloud; mặc định beta self-host.
- **Tuần 7-10, public beta (0.7):** GitHub public + Show HN + Product Hunt (nếu bản dùng được); comparison pages; 5-10 team pilot; content engine; MCP Registry/awesome lists. Bắt đầu thu tiền team khi 0.8 sẵn sàng; cloud chỉ khi owner duyệt và đã ship.
- **Tuần 11-13, team beta (0.8):** 5 team 3-5 seat; 4 tuần; đo audit/approval; pricing test; case study; chuẩn bị 0.9 RC (01/04) và lộ trình 1.0 GA (xem release plan §2.1, D11).
- **Gate G0:** >=10/20 xác nhận nỗi đau; >=5 design partner đồng ý thử. Nếu không, sửa định vị/ICP.
- **Gate G1:** >=40% beta activation (source + agent + approved output trong 24h/7 ngày); >=20% W4 return; >=5 người sẵn sàng trả.
- **Gate G2:** 100-300 waitlist; 20-40 active; 10+ trả/cam kết; 3-5 case study; trước khi gọi public launch.
- **Gate G3:** >=2/5 team muốn trả/gia hạn; nếu không, giữ team là custom pilot.

### 6.5 Metrics

**North Star:** **Weekly Verified Outputs (WVO)**: pages/tasks/reports do agent tạo, có nguồn và được người duyệt trong tuần.

| Nhóm | Chỉ số | Ngưỡng beta đề xuất |
|---|---|---|
| Activation | source + agent + approved output | >=40% trong 24h/7 ngày |
| Retention | W4 return | >=20% |
| Giá trị | WVO/team/tuần | >=3 |
| Tin cậy | % output agent có nguồn + duyệt | 100% mặc định |
| Tin cậy | silent edits | 0 |
| Tin cậy | thời gian rollback | <1 phút |
| Doanh thu | free -> paid | >=5% sau 60 ngày (giả định) |
| Team | pilot -> trả | >=2/5 |
| Open-source | installs, MCP connections, contributors | theo dõi, không làm KPI chính |

**Instrumentation:** chỉ đo hành vi, không gửi nội dung; opt-in; nói rõ trong privacy.

### 6.6 Kill criteria

- 20 phỏng vấn <10 người xác nhận nỗi đau "agent output không đáng tin/không sở hữu".
- Beta 30 người activation <15% hoặc không ai trả sau 60 ngày.
- Không có real agent end-to-end demo sau 90 ngày.
- Legal không cho Kepcove và không có tên mới khả thi.
- Paperclip/Notion/AppFlowy ra fact-ledger/approval tương đương trước khi Kepcove có beta.

## 7. Rủi ro

| Rủi ro | Mức | Giảm thiểu |
|---|---|---|
| Cạnh tranh dày: Paperclip 122k, AppFlowy/AFFiNE 80k, Qotion/Alook/Synapse/Busabase/AgentTeams | Cao | Không đấu ở control plane/Notion clone/chat; định vị fact ledger/record layer; tích hợp; tốc độ; design partners |
| Product gaps: connectors, built-in agents, package, hosted | Cao | P0 roadmap; beta gate; không gọi "Notion Agent" trước khi có |
| Factkeep name conflict | Cao | A': Kepcove only; đổi repo/CLI/package; legal |
| Kepcove nghe consumer | Trung bình | Descriptor/visual/open-source proof; test; fallback tên mới |
| Security: prompt injection, data exfiltration, agent permissions | Cao | Source tray, quote-check, agent role work, approvals, budgets, self-host; nói rõ giới hạn |
| Trust incidents | Cao | Default propose/approve; audit; rollback; không bán autopilot |
| WTP team chưa chứng minh | Trung bình | 15-20 phỏng vấn team; pilot trả tiền; giá 15-25/seat |
| Self-host support burden | Trung bình | Docker/one-command; docs; cloud cho người không muốn vận hành |
| "Open-source Notion Agent" backlash/clone | Cao | Không dùng trong hero; so sánh trung thực; nhấn fact ledger |
| Big tech (OpenAI/Google/Notion) hấp thụ | Cao | Tập trung own data/self-host/agent-agnostic; ngách team cần kiểm soát |

## 8. Việc cần chủ sản phẩm quyết

1. Chuyển định vị chính sang B (open-source agent workspace + fact ledger); A (note app Mac/iPhone) thành phase 2/surface?
2. Chốt A': Kepcove là brand công khai duy nhất; rút Factkeep; đổi repo/CLI/package?
3. Chốt ICP beachhead (solo builder/AI adopter) và design partner (agency/consultant)?
4. Chốt beta scope 0.6: package + connector folder/RSS + built-in agents + 10 design partner; hosted staging chỉ khi duyệt cloud?
5. Chốt ngân sách/người cho legal, connectors, hosting, GTM; thị trường đầu tiên (global English hay Việt Nam).
6. Chốt offer thử nghiệm (Pro $12-15, Teams $20-25/seat, open-source free).

## 9. Phụ lục: câu hỏi phỏng vấn

1. Bạn đang dùng agent nào hằng ngày, cho việc gì, trả bao nhiêu?
2. Tri thức/notes của bạn đang ở đâu; lần cuối bạn không tin một output của agent là khi nào?
3. Bạn có cho agent ghi vào notes/tasks không? Bạn cần thấy gì trước khi duyệt?
4. Bạn sợ mất gì nhất: dữ liệu, lịch sử, quyền kiểm soát, chi phí?
5. Nếu agent team làm được việc thật, bạn cần gì để tin và trả tiền?
6. Bạn dùng công cụ nào để quản lý agent team (Paperclip, Claude Code, Alook, ...)? Thiếu gì?
7. Bạn cần connectors nào trước (RSS, Git, folder, REST, Claude sessions, email/calendar/docs)?
8. Team của bạn có cần audit/permission/approval không; ai là người duyệt?
9. Bạn sẽ trả bao nhiêu/seat/tháng; mua self-host hay cloud?
10. Nếu Kepcove chỉ làm một việc tốt hơn Notion/Paperclip, đó là việc gì?
