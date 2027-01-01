# Decision memo v2: định vị open-source agent workspace thay cho note app?

**Ngày:** 01/01/2027. **Người nhận:** chủ sản phẩm Factkeep. **Người gửi:** product-owner. **Trạng thái:** đề xuất để quyết, chưa duyệt, chưa công bố.

## Trả lời ngắn

**Có, nên nghiên cứu và nhiều khả năng chọn định vị này làm chính.** Nó gần với product truth hơn hẳn note app Mac/iPhone: `v0.4.0` đã có fact ledger, spaces, agents, tasks, playbooks, approvals và MCP. Nhưng bản chung chung "open-source Notion Agent" đã bị chiếm bởi nhiều sản phẩm mới và mạnh. Vì vậy tôi đề xuất một phiên bản sắc hơn:

> **Kepcove là open-source verified agent workspace cho human + agent teams: own your data, agent nào cũng vào được, agent team làm ra pages/tasks/output thật, và mọi sự thật có nguồn, mọi thay đổi có phê duyệt.**

**Phát hiện naming quan trọng (01/01/2027):** **Factkeep không an toàn để dùng công khai.** Có **FactKeep Limited** (Anh, active, thành lập 02/2025), website **factkeep.io** với lời hứa gần như trùng ("Verified knowledge infrastructure", "Facts, kept"), **factkeep.com** đã có chủ, và repo **RandomCodeSpace/factkeep** cùng ngách "shared memory for AI coding agents" (Rust, SQLite, MCP, giữ bản cũ). Repo hiện tại mới 0 sao, chưa có package/người dùng, nên đổi tên bây giờ rẻ hơn nhiều. **Khuyến nghị A': Kepcove là brand công khai duy nhất; Factkeep chỉ còn là codename nội bộ, rút khỏi README/CLI/package/website; đổi repo/CLI/package sang Kepcove.** Kepcove vẫn sạch: `.com/.app/.dev/.io/.org` trống, GitHub/X trống, chưa thấy nhãn hiệu trùng. Rủi ro còn lại: Kepcove nghe consumer; phải bổ sung descriptor open-source/team/agent và test 10-15 người.

**Tagline:** "Facts your team and its agents can act on."  
**CTA/tagline phụ:** "Bring your agents. Keep the facts."  
**Brand line:** "Knowledge that keeps its word."  
**Category descriptor:** "Open-source agent workspace for human + agent teams."  
**Kiến trúc thương hiệu (đề xuất A'):** Kepcove là brand công khai duy nhất cho open-source workspace, CLI/package, docs và cloud; **rút Factkeep khỏi mọi bề mặt công khai** và đổi tên repo/CLI/package. Không dùng "built on Factkeep".

## Vì sao đây là hướng đáng theo

1. **Product fit cao.** `v0.4.0` (31/12/2026) đã có: fact ledger với nguồn/lịch sử/stale; pages/kinds/properties; views; trusted HTML; spaces as code; agents as pages, marketplace, runner/DeepAgent, custom harness cho admin; tasks/plans/playbooks; approvals/mandates; MCP/CLI; vault Markdown/Git, SQLite, server; Mac desktop app; Office files. `[validated]` từ tag v0.4.0: README, CHANGELOG, docs/limits, docs/agents-that-run.
2. **Khác biệt thật.** Đối thủ mới mạnh về pages/databases (Qotion, AppFlowy, AFFiNE), chat rooms (Alook, Synapse), agent orchestration (AgentTeams), hay change requests (Busabase), nhưng chưa ai làm **fact-level ledger + approval + task/playbook graph + open files** như một gói cho human + agent teams. Đây là chỗ Factkeep có thể sở hữu.
3. **Thị trường có cầu và có tiền.** AppFlowy và AFFiNE đều hơn 80.000 sao GitHub; Paperclip hơn 122.000; AgentTeams hơn 6.400; Alook hơn 1.700; Busabase hơn 900; Qotion mới 8 ngày đã 274 sao; Busabase bán Cloud 10-20 USD/seat/tháng. `[researched]` Đây là tín hiệu cầu, đồng thời là cảnh báo cạnh tranh.
4. **GTM open-source rõ hơn.** GitHub, Hacker News, Product Hunt, r/selfhosted, r/LocalLLaMA, r/AI_Agents, r/ClaudeCode, cộng đồng agent/Obsidian/Notion; không cần App Store/iOS trước.

## Vì sao bản chung chung "open-source Notion Agent" không đủ

- **Qotion:** "The open-source, self-hosted Notion alternative that your AI agents can use too." MIT; live pages, databases, comments, teamspaces, offline, MCP; 274 sao sau 8 ngày (tạo 23/12/2026). `[researched]` https://github.com/fastestdevalive/qotion
- **AppFlowy:** "Self-hosted AI Workspace for Enterprise Teams", open core, $12/member/month Pro, AI search/meeting notes/local AI; 81.137 sao. `[researched]` https://appflowy.com/pricing
- **AFFiNE:** Notion + Miro + AI; MCP server; 83.512 sao. `[researched]` https://github.com/toeverything/AFFiNE
- **Alook:** open-source AI agent workspace/team chat; human + local coding agents + agent-agent; 10 CLIs, schedules, triggers, memory; Apache-2.0; 1.726 sao; human seats free, $20/$40 per bot/machine tiers. `[researched]` https://github.com/alookai/alook
- **Synapse:** self-hosted AI workspace for digital teammates; conversation-centric; grants ledger; memory spaces; devices; automation; 548 sao. `[researched]` https://github.com/zai-org/Synapse
- **Busabase:** open-source context database/workspace for AI agents; docs/databases/apps/skills; Change Requests with field diff/review; any agent via MCP/CLI/OpenAPI; MIT; 930 sao; Cloud Plus $10/seat, Pro $20/seat. `[researched]` https://github.com/busabase/busabase
- **AgentTeams:** multi-agent runtime with Manager-Workers, Matrix rooms, approvals, task state machine; 6.460 sao. `[researched]` https://github.com/agentscope-ai/AgentTeams
- **Synaptane:** self-hosted team second brain in Git, Markdown, MCP, nightly AI tidy-up, page verification/review, budgets/undo; Apache-2.0; 6 sao (mới). `[researched]` https://github.com/Synaptane/synaptane

**Thêm hai đối thủ sát hơn nữa (phát hiện trong research mới):**

- **Paperclip** (MIT, self-host, 122k sao): control plane cho agent team: org chart, role, task, review/approval, budget cứng, 46 connector/MCP, chạy Claude Code/Codex/Gemini/Cursor/Hermes. Đây là "open-source agent team OS" đã rất mạnh; Factkeep **không nên đấu trực diện** ở tầng quản trị đội agent. `[researched]` https://paperclip.app/product/open-source/
- **Palimpsest** (Apache-2.0, claim-level): knowledge base tự bảo trì trên Notion/Obsidian; claim relations (corroborates/refines/supersedes/contradicts), nguồn + anchor, undo chính xác, approval gate, Telegram/mobile. Đây là đối thủ sát cho "personal claim ledger"; nhưng chưa có team/task/playbook/agent team. `[researched]` https://github.com/itsskofficial/palimpsest

**Kết luận:** "open-source Notion Agent" là một category đã có nhiều người chơi mạnh. Factkeep không nên định vị là "Notion clone", "chat room cho agent", hay "agent team control plane". Nên định vị là **fact ledger / record layer cho human + agent teams**: nơi agent team làm việc thật, nhưng sự thật có nguồn, thay đổi có duyệt, và dữ liệu nằm trong file của bạn. Đây là ô giao thoa giữa Notion Agent (agent trong workspace), Paperclip (quản trị đội agent) và Palimpsest (claim ledger cá nhân) chưa ai lấp đầy.

## Định vị đề xuất

**Category:** verified agent workspace / fact ledger cho human + agent teams.

**Positioning statement:**

> Cho solo builders và team nhỏ muốn agent làm việc thật, **Kepcove** là open-source fact ledger cho human + agent teams: connector mang dữ liệu cần thiết vào, agent team tạo pages/tasks/output thật, và mọi sự thật đều có nguồn, mọi thay đổi đều được duyệt. Khác với Notion Agent, các bản open-source Notion clone, chat-first agent tools hay agent control plane, dữ liệu của bạn nằm trong file mở và cuốn sổ vẫn đúng.

**Không hứa "trả lời tốt hơn".** Vision ghi nhóm agent dùng server đúng 389/400, so với 399/400 khi dùng chung thư mục Git, nhưng ít token hơn 56%. Giá trị bán là nguồn, lịch sử, duyệt, own data, đỡ tốn ngữ cảnh; không phải chất lượng câu trả lời.

**Tagline chính (đề xuất):** "Facts your team and its agents can act on."  
**CTA/tagline phụ:** "Bring your agents. Keep the facts."  
**Tagline thứ ba:** "Agents do the work. The facts stay kept."  
**Brand line:** "Knowledge that keeps its word."  
**Campaign hook:** "Your second brain has a team."  

**Bốn trụ:**
1. **Own the knowledge.** Open-source, Markdown/Git/SQLite, self-host, export; không thuê bộ nhớ.
2. **Any agent, scoped access.** MCP/CLI/keys; agent nào cũng vào space; quyền tối đa là work; người duyệt.
3. **Put agents to work.** Connectors/sources; agent team; tasks/playbooks/locks/handoff; pages/tasks/output thật.
4. **Keep the receipts.** Fact-level source, as-of, version, stale, approval, mandate.

**Villain:** "the rented, unverified brain." Agent mạnh nhưng sống trong workspace đóng; open-source clone cho bạn pages nhưng không có trust; chat agent cho bạn rooms nhưng không có tri thức bền; memory silos không có provenance.

**Hero:** solo builder / team nhỏ muốn leverage mà vẫn sở hữu tri thức và kiểm soát agent.

**Không phải:** Notion clone (Qotion/AppFlowy), chat room (Alook/Synapse), agent control plane/org chart (Paperclip/AgentTeams), agent framework (CrewAI/LangGraph), meeting notetaker, enterprise agent manager, hay note app tiêu dùng. Có thể **bổ trợ** cho các công cụ đó: chạy agent team bằng Paperclip/Claude Code/Alook, nhưng giữ tri thức và bằng chứng trong Kepcove.

## Phân khúc và offer

- **Beachhead:** solo builder/AI adopter đã dùng Claude Code/Codex/Cursor, có notes/folder, muốn agent làm việc trên tri thức của mình, sở hữu dữ liệu và có bằng chứng.
- **Expansion:** team 2-50 (agency, studio, startup, research/ops) cần shared knowledge + agent team + audit/permissions.
- **Design partners:** AI automation agency, Notion/Obsidian consultant, Mac/iOS studio.
- **Offer:** Open-source self-host (Kepcove, mã nguồn mở) free; self-host support/Teams/Enterprise là nguồn thu chính từ 0.8. Cloud/Pro $12-15/user/tháng (năm) chỉ là giả thuyết có điều kiện: Vision hiện nói không phải hosted service, nên chỉ bán sau khi owner sửa Vision và cloud ship (0.9+). Không markup token; BYO model/agent. Đây là giả thuyết, cần test. (Benchmark: Busabase $10/$20, AppFlowy $12, Notion $20, Alook $20/$40 per bot/machine; Paperclip MIT self-host free.)

## Điều kiện tiên quyết trước khi launch

| Cần | Hiện tại | Khoảng cách |
|---|---|---|
| Package/cài đặt | v0.4 có installer/Mac app; chưa có package manager/auto-update | Cần one-command install/Docker/auto-update; onboarding không terminal |
| Connectors tự động | `add-sources` 0/26 (còn mở 26) | 0.6 folder/RSS; 0.8 Git/Claude/REST; quote-check/stale |
| Built-in agent team | `offer-built-in-agents` 7/16 (còn mở 9); `run-dsh-agents` 18/28 (còn mở 10) | 0.6 admin/researcher; 0.7 writer/builder; real agent E2E |
| Agent team workflow | Tasks/plans/playbooks/approvals/MCP + runner/DeepAgent đã có | Chứng minh 1 workflow thật: source → research → draft → task → approval → output |
| Agent nào cũng vào | MCP/CLI/keys; OAuth chưa có | Claude Code/Cursor/Codex được; Claude.ai connector cần OAuth; ghi rõ |
| Own data | File Markdown/Git/SQLite; self-host | Tốt; nhưng chưa mã hóa, mọi người trong space đọc được; 0.9 |
| Hosted/cloud | Chưa có; Vision nói không phải hosted service | Là quyết định của owner; nếu làm, 0.9 beta; nếu không, managed self-host/support |
| Real agent proof | v0.4: dsh thật chạy sau wall một ngày, một space invented | Bắt buộc 0.6: connector/agent thật; 0.7: 10 design partner, 3 workflow thật |

**Kết luận:** v0.4 đã có hạt nhân đủ mạnh cho beta; 0.6-0.8 là beta/team beta, 1.0 dự kiến 31/07/2027. Không gọi GA trước khi connectors + built-in agents + apps/plugins + security/enterprise + real agent proof xong. Note app Mac/iPhone là phase 2 và ít ăn với tài sản hiện tại.

## GTM 90 ngày (tóm tắt)

- **04/01:** release/0.5 đã là 0.5.0 (Home/onboarding/vault/router/self-update); chưa có i18n; brand prep (legal/domain, rename rehearsal) cần xác nhận/nén vào đầu 0.6 trước switch; không launch.
- **18/01:** 0.6 private beta: folder/RSS sources + agent admin/researcher; brand Kepcove; 10 design partner; đo activation "source + agent + approved output".
- **01/02:** 0.7 public beta: writer/builder, plan, team kits, talk-to-agents, playbooks, mandates; Show HN/Product Hunt; 5 team pilot.
- **15/02 (hoặc 22/02):** 0.8 team beta: apps/scripts, share plugins, Git/Claude/REST sources, audit/cost; bắt đầu thu tiền; search/index dời 0.9.
- **01/04:** 0.9 RC: tree/rights/search/index, SSO/OIDC, private spaces + desks, encryption at rest, audit export, Postgres/S3 nếu có named user + owner duyệt, cloud/enterprise quyết định.
- **31/07 hoặc Q1/2028:** 1.0 GA theo quyết định D11 (Roadmap gate 6 tháng); không phải ngày cố định.
- **Đa ngôn ngữ:** English mặc định/fallback + tiếng Việt first-class; L0 nền 0.6, L1 tiếng Việt beta hành trình lõi 0.7, L2 full EN+VI UI/docs T1/website 0.8 (hoặc 0.9 nếu thiếu người), L3 nội dung đa ngôn ngữ/team/agent 0.9; cần 1 maker i18n + 1 biên tập Việt; không tự dịch fact/quote. Chi tiết: [localization-plan.md](localization-plan.md).
- Chi tiết: [release plan](release-plan-0.5-1.0.md).
- **Kênh:** GitHub, HN, Product Hunt, r/selfhosted, r/LocalLLaMA, r/AI_Agents, r/ClaudeCode, r/ObsidianMD, r/Notion, r/PKMS, r/SideProject, awesome-selfhosted, MCP Registry; newsletter/podcast/YouTube; founder-led sales + agency partners.
- **North Star:** Weekly Verified Outputs (WVO): pages/tasks/reports do agent tạo, có nguồn và được người duyệt/tuần.
- **Kill criteria:** 20 phỏng vấn <10 xác nhận nỗi đau; beta activation <15%; không ai trả sau 60 ngày; connectors/agent team không có real demo.

## So với phương án note app Mac/iPhone

| Tiêu chí | Note app Mac/iPhone | Verified agent workspace |
|---|---|---|
| Product fit hiện tại | Thấp: cần iOS, editor, offline, sync, App Store | Cao: tận dụng fact ledger, tasks, agents, approvals, MCP |
| Khác biệt | Trust layer + Apple native; khó chứng minh | Fact ledger + agent team work + own files; độc đáo hơn |
| Cạnh tranh | Notion, Obsidian, Apple Notes, Bear/Craft, AI notetakers | Qotion, Alook, Synapse, Busabase, AgentTeams, Synaptane, AppFlowy/AFFiNE |
| Giá trị/khách | Prosumer, WTP thấp; team khó | Solo + team; ACV cao hơn; open-source + self-host support (cloud nếu duyệt) |
| Thời gian tới beta | 6-12+ tháng | 0.6 private beta 18/01/2027; 0.7 public beta 01/02/2027 nếu gate đạt |
| GTM | App Store, PH, Mac/iOS communities | GitHub, HN, selfhosted/AI agent communities |
| Rủi ro chính | Product gap, Apple/Notion/Obsidian | Cạnh tranh dày, cần connectors/agent proof, security |
| Vai trò đề xuất | Surface/phase 2 | **Định vị chính** |

## Việc cần chủ sản phẩm quyết

1. Có đồng ý chuyển định vị chính sang **verified agent workspace** không; note app Mac/iPhone thành phase 2/surface?
2. Có đồng ý khác biệt cốt lõi là **fact ledger + agent team work + own files** (không phải Notion clone/chat room) không?
3. Có đồng ý Kepcove là brand công khai duy nhất, rút Factkeep khỏi bề mặt công khai và đổi tên repo/CLI/package không? (Nghiên cứu naming 01/01/2027: Factkeep trùng FactKeep Limited, factkeep.io, factkeep.com và một repo cùng ngách; đổi bây giờ rẻ vì repo mới 0 sao, chưa có package/người dùng.)
4. Có đồng ý 90-day beta scope: package + connectors + built-in agents + hosted staging + 10 design partner không?
5. Ngân sách/người phụ trách legal, hosting, connectors, GTM.
6. Thị trường đầu tiên: global English hay Việt Nam trước.

## Tài liệu liên quan

- [Nghiên cứu thị trường ban đầu](../research/market-research.md)
- [Nghiên cứu đối thủ open-source workspace](../research/open-source-workspace.md) (đang hoàn tất)
- [Agent team platforms](../research/agent-team-platforms.md) (đang hoàn tất)
- [Connectors/memory](../research/connectors-memory-market.md) (đang hoàn tất)
- [GTM open-source workspace](../research/oss-agent-workspace-gtm.md) (đang hoàn tất)
- [Tên và kiến trúc thương hiệu](../research/name-fit-alternative.md) (đang hoàn tất)
- [Brand strategy hiện tại](../brand/name-and-brand-strategy.md)
- [Agent-power GTM hiện tại](agent-power-gtm.md)

**Giới hạn:** các báo cáo research mới đang hoàn tất; các con số sao GitHub là snapshot 01/01/2027; chưa có phỏng vấn người dùng, chưa có legal clearance, chưa có dữ liệu traction nội bộ.
