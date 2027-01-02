# GTM cho open-source agent workspace: kênh, launch, offer và 90 ngày

**Ngày:** 01/01/2027. **Người làm:** lead tổng hợp từ research nội bộ và nguồn công khai (có tham chiếu nhánh GTM). **Baseline sản phẩm:** tag `v0.4.0`; lịch release ở [release plan 0.5 → 1.0](../strategy/release-plan-0.5-1.0.md). Không tuyên bố Factkeep đã ship tính năng chưa có. `[researched]` = có nguồn; `[assumption]` = giả định cần kiểm chứng.

Báo cáo liên quan: [alternative positioning](alternative-positioning.md), [open-source workspace](open-source-workspace.md), [agent team platforms](agent-team-platforms.md), [connectors/memory](connectors-memory-market.md), [phân khúc và kênh cho note app](segments-and-channels.md).

## 0. Tóm tắt

- **Định vị GTM:** "Open-source agent workspace for human + agent teams" với khác biệt **fact ledger / receipts**. Không bán "open-source Notion Agent" trên hero; dùng "Notion Agent alternative" cho SEO/so sánh.
- **Beachhead:** solo builder/AI adopter đã dùng agent hằng ngày (Claude Code/Codex/Cursor; notes Apple Notes/Obsidian/Notion). Expansion: AI adopters knowledge worker. Monetization: team 2-50. Design partners: AI automation agency/consultant.
- **Kênh chính:** GitHub, Hacker News, Product Hunt, r/selfhosted, r/LocalLLaMA, r/AI_Agents, r/ClaudeCode, r/ObsidianMD, r/Notion, r/PKMS, r/SideProject; MCP Registry/awesome lists; newsletter/podcast/YouTube; agency partners.
- **Offer:** open-source self-host free; Cloud/Pro $12-15/user/tháng; Teams $20-25/user/tháng; Enterprise custom; không markup token.
- **90 ngày:** 20 phỏng vấn + 10 design partner → beta riêng (package + connectors + built-in agents + hosted staging) → GitHub/Show HN/PH → 5 team pilot. **Chưa launch đại chúng trước khi có demo agent thật.**
- **Claim guardrail:** không hứa "trả lời tốt hơn" hay "agent thông minh hơn". Vision ghi nhóm agent dùng server đúng 389/400, so với 399/400 khi dùng chung thư mục Git, nhưng dùng ít token hơn 56%. Thông điệp đúng: có nguồn, có lịch sử, có duyệt, đỡ tốn ngữ cảnh; không phải chất lượng câu trả lời.

## 1. Nỗi đau và ngôn ngữ người dùng

### 1.1 Nỗi đau cốt lõi

- **Agent không có ngữ cảnh:** "Claude hits a limit mid-task, I open Codex, and spend ten minutes re-explaining." (r/ClaudeCode, 05/10/2026) `[researched]` [link](https://www.reddit.com/comments/1wxyjn3/comment/pdz16c1/)
- **Agent sửa quá tay:** "UNSAFE: Plan mode does NOT prevent Claude from making edits." (r/ClaudeAI, 11/11/2025) `[researched]` [link](https://www.reddit.com/r/ClaudeAI/comments/1ou9x6i/)
- **Không thấy memory:** "The recurring complaint ... is not that the agent forgets, it is that you cannot see or edit what it remembers." (cộng đồng, 2026; dẫn trong connectors report) `[researched]`
- **Dữ liệu rải rác:** "Too many tools: I'm constantly switching between apps for tasks, notes, and reminders." (r/ProductivityApps, 16/01/2025) `[researched]` [link](https://www.reddit.com/r/ProductivityApps/comments/1i2m0cq/)
- **Quyền agent bị cấp ẩu:** Okta 2026: 65% lãnh đạo tin chính sách AI rõ, 57% nhân viên nói ngược; >20% người dùng tool chưa duyệt chia sẻ mật khẩu; 28% chia sẻ thông tin ngân hàng. `[researched]` (chi tiết trong connectors report)
- **Tin cậy là nút thắt:** EY 1.754 lãnh đạo: 99% từng gặp sự cố/near miss với agent trong 12 tháng, chỉ 6% có chuỗi monitor/detect/recover; 55% xếp độ tin cậy vào ba rào cản hàng đầu. `[researched]` [EY](https://en.yna.co.kr/view/RPR20261204000600353)
- **Own data:** Mem đóng cửa 15/01/2027; 1/5 người Obsidian dùng vault làm agent memory; Claude memory export còn experimental. `[researched]` [Mem](https://get.mem.ai/blog/mem-is-shutting-down), [Obsidian 2026](https://obsidian.md/2026/)
- **Handoff giữa các session:** "I ask for a short note... paste it back at the start of the next session." (r/ClaudeCode, 05/10/2026) `[researched]` [link](https://www.reddit.com/r/ClaudeCode/comments/1wy932a/do_you_tell_claude_before_running_compact/pe1kva6/)
- **Agent memory append-only:** "most frameworks treat agent memory as append-only... contradictory state that nobody flagged" (r/AI_Agents, 10/06/2026) `[researched]` [link](https://www.reddit.com/r/AI_Agents/comments/1tfqu76/ai_agent_memory_coordination_mastery_pack_stop/oqt05mi/)
- **Dữ liệu bị khóa:** "Notion's import/export is an absolute disaster... vendor lock in" (r/Notion, 13/05/2026) `[researched]` [link](https://www.reddit.com/r/Notion/comments/1tcacbh/notions_importexport_is_an_absolute_disaster/olmoaje/)
- **Chi phí credit:** một người dùng Notion Agent đốt "30,000 credits in less than two weeks" (r/Notion, 25/02/2026); người khác hết 10K credit Business trong khoảng 5 ngày (17/08/2026). `[researched]` [link 1](https://www.reddit.com/r/Notion/comments/1re5rza/those_of_you_who_are_using_custom_agents_already/o7eefty/), [link 2](https://www.reddit.com/r/Notion/comments/1vqoqxl/how_quickly_are_you_hitting_the_notion_ai_agent/p4awlck/)

### 1.2 Ba nhóm và điều họ mua

| Nhóm | Điều họ muốn | Điều họ sợ | Câu nói nên dùng |
|---|---|---|---|
| Solo builder/AI adopter | Agent đọc/ghi tri thức thật; bớt dán lại; giữ quyền sở hữu | Mất dữ liệu, lock-in, phải trả thêm, app thứ 6 | "Bring your agents. Keep the facts." |
| AI adopter knowledge worker | AI nhớ ngữ cảnh; có nguồn; riêng tư; không dựng MCP | AI bịa, privacy, phức tạp | "Your second brain has a team." |
| Team 2-50/agency | Shared fact ledger; approval/audit; giảm phụ thuộc chat; deliverable cho khách | Change management, thiếu SSO, giá, rủi ro AI | "Facts your team and its agents can act on." |

## 2. Kênh và cộng đồng

### 2.1 Bảng kênh (xếp theo mức phù hợp)

| Kênh | Vì sao phù hợp | Lưu ý |
|---|---|---|
| **GitHub** | Nơi open-source/agent/workspace sống; repo là landing page; stars/forks/README quyết định niềm tin | README phải rõ license, self-host, kiến trúc, giới hạn; không hứa quá |
| **Hacker News** | Nhiều thread về open-source Notion/agent workspace; Show HN là kênh launch thật | Cần sản phẩm dùng được + câu chuyện kỹ thuật; tránh marketing; trả lời comment |
| **Product Hunt** | Có thể tạo đỉnh cho workspace/agent tool; Tana/Granola từng #1 | Chỉ launch khi có bản dùng ngay; không mua upvote; chuẩn bị gallery/demo |
| **r/selfhosted** | Người quan tâm self-host/own data; rất hợp "open-source + own data" | Đọc luật self-promo; đóng góp hữu ích trước; tránh spam |
| **r/LocalLLaMA** | Người dùng local-first/agent/MCP; quan tâm privacy/own data | Nhấn self-host/BYO model; tránh hype |
| **r/AI_Agents** | Người xây agent/đội agent; quan tâm orchestration/connectors | Nội dung kỹ thuật: task lock, approval, MCP, provenance |
| **r/ClaudeCode / r/ClaudeAI** | Người dùng agent hằng ngày; đúng beachhead | Trả lời câu hỏi thật; không link bán hàng trước |
| **r/ObsidianMD / r/Notion / r/PKMS** | Người có notes/workspace; đau vì context/lock-in | Cẩn thận luật self-promo; so sánh trung thực |
| **r/SideProject / r/indiehackers** | Solo builder; thích build-in-public | Kể câu chuyện thật, số liệu thật |
| **MCP Registry / Glama / awesome lists** | Phân phối cài đặt; người dùng tìm MCP server | Đăng server; docs cài đặt 1 dòng |
| **Newsletter AI** (The Neuron, Ben's Bites, Latent Space, Lenny's) | Khuếch đại tới AI adopter/team | Trả phí/sponsor; cần demo/case study |
| **YouTube** (Tool Finder, Thomas Frank, AI Jason, Matthew Berman) | Demo trực quan; người dùng Mac/Apple | Gửi bản demo 2-3 phút; không hứa tính năng chưa ship |
| **Podcast** (Latent Space, Mac Power Users) | Chiều sâu kỹ thuật/product; Mac/Apple | Chuẩn bị câu chuyện "trust layer/own data" |
| **Agency/consultant partners** | Kênh B2B; họ triển khai cho khách | Offer pilot/white-label/support; case study |
| **Discord/Slack cộng đồng** | Nơi thảo luận agent/Obsidian/Notion | Không spam; tham gia thật |

`[assumption]` Không nên dựa vào paid ads, mua upvote, hay chỉ Product Hunt. Với open-source, GitHub + HN + cộng đồng selfhosted/AI là nền; PH/newsletter là khuếch đại.

**Luật kênh cần nhớ:** Show HN yêu cầu thứ chạy thử được, không phải landing page, không nhờ bạn bè upvote; Obsidian cấm pure/over self-promotion, chỉ chia sẻ trong Discord `#content-update`; r/selfhosted có quy tắc self-promo 10% và New Project Megathread cho dự án mới (nguồn thứ cấp); Product Hunt ẩn upvote 4 giờ đầu theo thảo luận cộng đồng (chưa có xác nhận chính thức). `[researched]` [Show HN](https://news.ycombinator.com/showhn.html), [Obsidian code](https://github.com/obsidianmd/obsidian-help)

### 2.2 So với kênh của note app Mac/iPhone

- Note app: App Store, MacStories, Mac Power Users, r/macapps, Product Hunt, Apple editorial; cần app native/iOS trước.
- Agent workspace: GitHub, HN, r/selfhosted, r/LocalLLaMA, r/AI_Agents, MCP Registry, agency partners; **không cần App Store/iOS trước**, nhưng cần package/self-host/cloud và demo agent thật.
- Agent workspace dễ tiếp cận developer/team hơn, nhưng cạnh tranh nội dung/launch ồn hơn; cần khác biệt rõ (fact ledger/receipts) để không chìm.

## 3. Launch case và bài học

`[researched]` Một số case tham khảo (chi tiết trong [open-source-workspace.md](open-source-workspace.md), [agent-team-platforms.md](agent-team-platforms.md)):

- **AppFlowy/AFFiNE:** open-source Notion alternatives, 80k+ sao; thắng bằng cộng đồng, đa nền tảng, self-host; nhưng open-core/self-host limit gây phản ứng. Bài học: không khóa seat/agent ở bản self-host; nói rõ ranh giới open-core.
- **Anytype:** HN 414 điểm (2023), local-first/riêng tư; nhưng cộng đồng chưa tự động thành doanh thu. Bài học: local-first hút thiện cảm, cần giá trị công việc/team rõ.
- **Huly:** all-in-one, đóng hosted, repo đóng băng; bài học: không over-scope, không hứa "everything app".
- **Qotion:** mới 8 ngày đã 274 sao; định vị "open-source self-hosted Notion alternative + MCP"; bài học: nhu cầu Notion alternative + agent rất cao, nhưng cạnh tranh trực diện; Factkeep nên tránh đúng nhãn này.
- **Paperclip:** 122k sao, MIT, self-host, agent team control plane; bài học: "agent team + governance" đã có leader; Factkeep nên bổ trợ, không đối đầu.
- **Busabase:** 930 sao, PH top post, context database + change requests; bài học: "agent workspace có review" có cầu; cạnh tranh trực tiếp; cần khác biệt fact-level/stale/task graph.
- **Alook:** 1,7k sao, human seats free, $20/$40 per bot/machine; bài học: mô hình free human + paid agent/machine; chat-first dễ hiểu nhưng thiếu durable knowledge.
- **Granola/Tana (từ research cũ):** design partner/closed beta trước launch; PH/newsletter khuếch đại sau; không big-bang launch.

**Số liệu HN (Algolia, 01/01/2027):** Docmost 551 điểm/217 bình luận (29/06/2024); Huly 466/205 (14/10/2024); Anytype 414/273 (20/07/2023); AppFlowy 304 (16/11/2021; Show HN 2024 chỉ còn 24); OpenHands 198/107 (11/08/2024); Dify 185 (22/04/2024); Zed 1.0 2.153/690 (29/04/2026); Flowise 58 (05/08/2026) và wind down/EOL 31/08/2026. `[researched]` HN thưởng cho "open-source thay thế + demo chạy được + own-data"; spike 300-550 điểm không tự chuyển thành doanh thu. Self-host là điểm nhạy cảm: đừng khóa core self-host; bán quản trị, tuân thủ, hosting, hỗ trợ.

**Pattern:** (1) open-source/self-host + cộng đồng là nền; (2) sản phẩm dùng được ngay + demo thật quan trọng hơn thông cáo; (3) nhãn "Notion clone" hút traffic nhưng kéo so sánh feature parity; (4) agent team/workspace đang nóng, nhiều sản phẩm mới; (5) niềm tin open-source dễ mất nếu khóa tính năng/seat.

## 4. Offer và pricing

| Gói | Giá thử nghiệm | Gồm | Không gồm |
|---|---|---|---|
| **Open Source / Self-host** | 0 USD | Toàn bộ core open-source; CLI/MCP; self-host; community support | Cloud hosting, managed backup, SLA, SSO, onboarding |
| **Cloud/Pro** | $12-15/user/tháng (năm) | Hosted workspace, backup, connectors, built-in agents, email support | Team admin/audit/SSO, SLA |
| **Teams** | $20-25/user/tháng (năm) | Roles/audit/approvals/admin, onboarding, priority support | Enterprise SSO/SLA (custom) |
| **Enterprise** | Custom | Self-host support, SSO/SAML, audit export, SLA, deployment service | Không |

**Nguyên tắc:** open-source core thật, không khóa agent/seat; không markup token; BYO model/agent; giá phẳng, không credit casino; pilot 3-5 seat. Benchmark: Busabase $10/$20, AppFlowy $12, Notion $20, Alook $20/$40 per bot/machine, Paperclip MIT self-host. `[assumption]` Cần 10-15 phỏng vấn team trước khi chốt.

**Benchmark bổ sung:** OpenHands Teams $500/tháng cho 10 người, +$50/seat, self-host, RBAC/SSO, giới hạn 5.000 session/tháng; Plane Cloud Pro $6/Business $13/seat/tháng; Huly Rare $19,99/Epic $99,99/Legendary $399,99 mỗi tháng; CrewAI Free 50 execution/tháng. `[researched]` (chi tiết trong [agent-team-platforms.md](agent-team-platforms.md)).

## 5. Launch 90 ngày

- **Tuần 1-2:** 20 phỏng vấn; 10 design partner; chốt tên/legal/domain (Kepcove only; rút Factkeep); landing "Facts your team and its agents can act on."; chốt scope beta.
- **Tuần 3-6:** beta riêng 20-30; package + connectors folder/RSS/Git + built-in agents + hosted staging; real agent end-to-end demo; đo activation.
- **Tuần 7-10:** GitHub public + Show HN + Product Hunt (khi bản dùng được); comparison pages (Notion Agent, Paperclip, Qotion, Busabase, Alook); 5-10 team pilot; bắt đầu thu tiền.
- **Tuần 11-13:** team pilot 3-5 seat; pricing test; case study; quyết định GA (4-6 tháng).
- **Gate:** G0 10/20 xác nhận đau + 5 design partner; G1 40% activation + 20% W4 + 5 sẵn sàng trả; G2 100-300 waitlist + 20-40 active + 10 trả; G3 2/5 team trả.
- **Điều kiện bắt buộc trước public launch:** một real agent đi hết Start, package cài đặt được, onboarding không cần terminal. Chưa có các thứ này thì chỉ beta riêng, chưa Show HN/Product Hunt đại chúng.

## 6. Metrics

**North Star:** Weekly Verified Outputs (WVO): pages/tasks/reports do agent tạo, có nguồn và được người duyệt/tuần.

- Activation: source + agent + approved output trong 24h/7 ngày (>=40%).
- Retention: W4 return (>=20%); WVO/team/tuần (>=3).
- Trust: % output có nguồn/duyệt (100% mặc định); silent edits = 0; rollback <1 phút.
- Revenue: free -> paid >=5% sau 60 ngày; team pilot -> trả >=2/5.
- Open-source: installs, MCP connections, contributors, self-host instances (nếu đo được); không lấy stars làm KPI chính.
- Mục tiêu beta đề xuất: first approved agent change trong 24h/7 ngày; W4 retention; free -> paid 5-10%; 5 team pilot, 30-50% chuyển paid. `[assumption]`

## 7. Rủi ro GTM

- Cạnh tranh dày (Paperclip, AppFlowy/AFFiNE, Qotion, Busabase, Alook, Synapse, AgentTeams, Palimpsest); tránh đấu trực diện; nhấn fact ledger/receipts.
- "Open-source Notion Agent" backlash/clone; không dùng hero; so sánh trung thực.
- Sản phẩm chưa có connectors/built-in agents/cloud; không launch trước demo thật.
- Self-host support burden; cần Docker/one-command/docs/cloud.
- Security/prompt injection/agent permissions; nói rõ giới hạn; source tray/quote-check/approval/budget.
- Factkeep naming conflict; A' Kepcove only.
- WTP team chưa chứng minh; pilot trả tiền trước khi scale.

## 8. Nguồn chính

Tất cả truy cập 01/01/2027. Xem đầy đủ trong các báo cáo gốc.

- GitHub: [Paperclip](https://github.com/paperclipai/paperclip), [Qotion](https://github.com/fastestdevalive/qotion), [Alook](https://github.com/alookai/alook), [Synapse](https://github.com/zai-org/Synapse), [Busabase](https://github.com/busabase/busabase), [AgentTeams](https://github.com/agentscope-ai/AgentTeams), [Synaptane](https://github.com/Synaptane/synaptane), [Palimpsest](https://github.com/itsskofficial/palimpsest)
- [AppFlowy Pricing](https://appflowy.com/pricing), [AFFiNE](https://affine.pro/), [Anytype](https://anytype.io/)
- [Notion Pricing](https://www.notion.com/pricing), [Notion Agents](https://www.notion.com/blog/notion-ai-more-for-less)
- [EY Trust in Agentic AI](https://en.yna.co.kr/view/RPR20261204000600353), [NBER 35953](https://www.nber.org/papers/w35953)
- [Mem shutdown](https://get.mem.ai/blog/mem-is-shutting-down), [State of Obsidian 2026](https://obsidian.md/2026/)
- Số sao GitHub là snapshot ngày 01/01/2027; Qotion mới tạo 23/12/2026 nên chưa có lịch sử launch dài.
