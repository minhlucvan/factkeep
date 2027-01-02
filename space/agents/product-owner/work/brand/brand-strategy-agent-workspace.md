# Kepcove: định vị và thương hiệu cho open-source agent workspace

**Ngày:** 01/01/2027. **Trạng thái:** đề xuất của product-owner cho chủ sản phẩm quyết, chưa duyệt, chưa công bố. **Định vị này thay thế định vị note app Mac/iPhone trong [name-and-brand-strategy.md](name-and-brand-strategy.md) làm hướng chính.** Tài liệu cũ vẫn giữ làm phương án B/phase 2.

Tài liệu liên quan: [Decision memo v2](../strategy/alternative-positioning-memo.md), [release plan 0.5 → 1.0](../strategy/release-plan-0.5-1.0.md), [brand book](brand-book.md), [brand rollout plan](brand-rollout-plan.md), [nghiên cứu thị trường](../research/market-research.md), [đối thủ open-source workspace](../research/open-source-workspace.md), [agent team platforms](../research/agent-team-platforms.md), [connectors/memory](../research/connectors-memory-market.md), [naming fit](../research/name-fit-alternative.md), [GTM open-source workspace](../research/oss-agent-workspace-gtm.md).

## 0. Quyết định tóm tắt

| Hạng mục | Đề xuất | Trạng thái |
|---|---|---|
| Brand công khai | **Kepcove** cho workspace, CLI/package, docs, cloud | `[proposal]`, cần legal |
| Brand engine | **Factkeep bị rút khỏi bề mặt công khai**; chỉ còn codename nội bộ tạm thời | `[proposal]` |
| Kiến trúc | **A': Kepcove là brand duy nhất**; đổi repo/CLI/package khỏi Factkeep | `[proposal]` |
| Category descriptor | **Open-source agent workspace for human + agent teams** | `[proposal]` |
| Tagline chính | **Facts your team and its agents can act on.** | `[proposal]`, đã kiểm tra trùng sơ bộ |
| CTA/tagline phụ | **Bring your agents. Keep the facts.** | `[proposal]`, đã kiểm tra trùng sơ bộ |
| Tagline thứ ba | **Agents do the work. The facts stay kept.** | `[proposal]` |
| Brand line | **Knowledge that keeps its word.** | `[proposal]` |
| Campaign hook | **Your second brain has a team.** | `[proposal]`, cần test |
| Cảm xúc mục tiêu | Calm command: biết bản ghi đang được giữ, agent đang làm việc, và mình vẫn kiểm soát | `[proposal]` |
| Beachhead | Solo builder/AI adopter đã dùng agent hằng ngày; expansion team 2-50 | `[assumption]` cần phỏng vấn |

**Một câu:** Kepcove là open-source agent workspace cho human + agent teams: connector mang dữ liệu vào, agent làm ra pages/tasks/output thật, mọi sự thật có nguồn và mọi thay đổi có phê duyệt, dữ liệu nằm trong file của bạn.

## 1. Vì sao Kepcove, và vì sao bỏ Factkeep khỏi bề mặt công khai

### 1.1 Factkeep không còn dùng được

`[researched]` Nghiên cứu naming ngày 01/01/2027 phát hiện:

- **FactKeep Limited** (Anh, company no 16223670) đang hoạt động, thành lập 02/2025; website **factkeep.io** sống, định vị "Verified knowledge infrastructure", "Facts, kept. That is the promise", "captures claims, checks them against trusted sources and stores them as a living record". Đây gần như cùng lời hứa với sản phẩm.
- **factkeep.com** đã có chủ từ 2007, đang là trang "Fact Keep".
- **RandomCodeSpace/factkeep** (MIT, tạo 26/12/2026) là "shared memory for AI coding agents: one Rust server, one SQLite file, MCP over HTTPS", giữ bản cũ; cùng ngách.
- Repo hiện tại `minhlucvan/factkeep` mới 0 sao, chưa có package, chưa có người dùng thật.

**Hệ quả:** dùng Factkeep làm brand chính, hay "built on Factkeep", đều tạo rủi ro nhầm thương hiệu, SEO, pháp lý và cộng đồng. Đổi bây giờ rẻ hơn nhiều so với sau khi có người dùng. **Khuyến nghị A': rút Factkeep khỏi README, CLI, package, website, slide, email; đổi repo/CLI/package sang Kepcove; archive repo cũ; không dùng "built on Factkeep".**

### 1.2 Kepcove vẫn sạch

`[researched]` `kepcove.com`, `.app`, `.dev`, `.io`, `.org` đều trống tại 01/01/2027; GitHub `kepcove`, X `@kepcove` chưa có người; App Store/web không có sản phẩm trùng; chưa thấy nhãn hiệu KEPCOVE trong tìm kiếm. Đây là tài sản hiếm: tên 2 âm tiết, dễ đọc, dễ viết, không sáo AI, "keep" nối vào giữ sự thật, "cove" là nơi kín gió.

### 1.3 Rủi ro của Kepcove

`[assumption]` Kepcove từng được thiết kế cho "agent-tended notebook" cá nhân: quiet, riêng tư, một người. Với open-source agent workspace, "cove" có thể gợi nơi ẩn náu, không gợi team/agent/output. Cần bù bằng:

- Descriptor rõ: "Open-source agent workspace for human + agent teams."
- Bằng chứng open-source ngay từ ngày đầu: GitHub, license, self-host, CLI/MCP, connectors, docs.
- Hình ảnh/ngôn ngữ có "ledger", "receipts", "tasks", "agents", "output", không chỉ "quiet notes".
- Test 10-15 người (solo builder, AI adopter, team lead): họ có hiểu đây là workspace cho team + agent, không phải app ghi chú cá nhân? Nếu đa số hiểu sai, hoặc legal chặn, kích hoạt tên mới (C).

### 1.4 Việc cần làm ngay

1. Mua `kepcove.com`, `.dev`, `.io`, `.app`, `.org`; giữ GitHub org `kepcove`, X `@kepcove`; chụp xác nhận.
2. Luật sư tra USPTO/EUIPO/UKIPO/IP Việt Nam lớp 9/42 (cân nhắc 35/41) cho KEPCOVE; tra Factkeep Limited/factkeep.io nếu còn ý định dùng Factkeep dù chỉ nội bộ; rà cách dùng "Notion" trong trang so sánh.
3. Đổi repo/CLI/package/docs khỏi Factkeep; archive repo cũ; cập nhật license/README; không công bố Factkeep là engine.
4. Test tên/descriptor/tagline với 10-15 người trước khi in.

## 2. Category và định vị

### 2.1 Category

**Open-source agent workspace for human + agent teams.** `[proposal]`

Đây là category mô tả, không phải brand. Có thể nói ngắn "agent workspace" khi đã có descriptor; tránh dùng trần vì "agent workspace", "AI workspace", "agentic workspace" đang bị nhiều sản phẩm và big tech dùng. Không dùng "open-source Notion Agent" làm tên/hero; chỉ dùng cho SEO/trang so sánh.

**Định vị một câu:** "The fact ledger for human + agent teams." `[proposal]` Đây là cách nói ngắn nhất về khác biệt: không phải nơi agent chat, không phải org chart, mà là nơi sự thật được giữ và công việc được ghi.

### 2.2 Positioning statement

> Cho solo builders và team nhỏ muốn agent làm việc thật, **Kepcove** là open-source agent workspace nơi con người và agent team dùng chung một fact ledger: connector mang dữ liệu cần thiết vào, agent tạo pages/tasks/output thật, và mọi sự thật đều có nguồn, mọi thay đổi đều được duyệt. Khác với Notion Agent, các bản open-source Notion clone, chat-first agent tools hay agent control plane, dữ liệu của bạn nằm trong file mở và bản ghi vẫn đúng.

### 2.3 Villain, hero, inciting event

- **Villain:** "the rented, unverified brain." Agent mạnh nhưng sống trong workspace đóng; open-source clone cho pages nhưng không có trust; chat agent cho rooms nhưng không có tri thức bền; agent control plane quản lý việc nhưng không giữ sự thật; memory silos không có provenance. Càng nhiều agent làm việc, càng khó biết cái gì đúng, ai duyệt, và dữ liệu thuộc ai.
- **Hero:** solo builder / team nhỏ muốn leverage mà vẫn sở hữu tri thức, kiểm soát agent và giữ uy tín với khách/đội.
- **Inciting event:** 2026: agent team đã làm được việc thật (Notion 24h, Paperclip org chart, Claude Agent Teams, Qotion/Busabase agents ghi pages). Nhưng khảo sát EY 1.754 lãnh đạo: 99% tổ chức từng gặp sự cố/near miss với agent trong 12 tháng, chỉ 6% có chuỗi monitor/detect/recover; 55% xếp độ tin cậy vào ba rào cản hàng đầu. `[researched]` [EY](https://en.yna.co.kr/view/RPR20261204000600353). Nút thắt chuyển từ "agent làm được gì" sang "tin cái gì, giữ cái gì, ai duyệt".
- **Wise advisor:** Kepcove, nơi agent làm việc và con người giữ sự thật.

### 2.4 Bốn trụ

1. **Own the knowledge.** Open-source, Markdown/Git/SQLite, self-host, export; không thuê bộ nhớ.
2. **Any agent, scoped access.** MCP/CLI/keys; agent nào cũng vào space; quyền tối đa `work`; người duyệt.
3. **Put agents to work.** Connectors/sources; agent team; tasks/playbooks/locks/handoff; pages/tasks/output thật.
4. **Keep the receipts.** Fact-level source, as-of, version, stale, approval, mandate.

### 2.5 Điều không phải Kepcove

- Không phải Notion clone (Qotion/AppFlowy/AFFiNE); không phải database/Airtable (Baserow/NocoDB).
- Không phải chat room/Discord (Alook/Synapse); không phải agent control plane/org chart (Paperclip/AgentTeams).
- Không phải agent framework (CrewAI/LangGraph); không phải meeting notetaker (Granola/Fathom).
- Không phải "AI employee" platform; không phải "autopilot".
- Không phải "second brain" trần; second brain là use case, không phải category.
- Không phải note app tiêu dùng Mac/iPhone (phase 2, sau).

## 3. Người dùng và phân khúc

| Phân khúc | Họ là ai | Nỗi đau chính | Mua vì | Từ chối vì |
|---|---|---|---|---|
| **Beachhead: solo builder/AI adopter dùng agent** | Indie hacker, freelancer, consultant, creator một người; Mac + iPhone; trả tiền ChatGPT/Claude; dùng Claude Code/Codex/Cursor; notes trong Apple Notes/Obsidian/Notion | Context rải rác; phải dán lại; agent sửa sai; không tin memory; sợ lock-in | Agent đọc/ghi được tri thức thật; mọi thay đổi có nguồn/duyệt; own data; không bị khóa | "Đã có Obsidian/Notion"; sợ app thứ 6; onboarding cần terminal |
| **Expansion: AI adopters knowledge worker** | Consultant, researcher, operator, founder, marketer; dùng AI hằng ngày | AI không nhớ; không tin output; privacy; không muốn thêm silo | AI nhớ ngữ cảnh; receipts; private; mang đi được | AI bloat; "ChatGPT đã nhớ rồi"; phức tạp |
| **Monetization: team 2-50** | Agency, studio, startup, research/ops team | Shared knowledge thiếu trách nhiệm; agent khó kiểm soát; audit/permission; turnover | Shared fact ledger; task/approval; audit; giảm phụ thuộc chat | Change management; thiếu SSO/SOC2; giá; rủi ro AI |
| **Design partners** | AI automation agency, Notion/Obsidian consultant, Mac/iOS studio | Cần deliverable có kiểm chứng cho khách; cần nền tảng self-host | Triển khai cho khách; audit; own data; white-label? | Chưa có case study; hỗ trợ |

**Không nhắm:** team muốn full Notion replacement; enterprise cần SSO/compliance ngay; người không dùng agent; người chỉ muốn editor đơn giản.

**Ranh giới ICP:** "đã dùng agent hằng ngày" + "có ít nhất 20 note/tài liệu thật" + "đau vì phải dán lại hoặc sửa output" + "sẵn sàng thử beta".

## 4. Brand platform

### 4.1 Purpose, mission, belief

- **Purpose:** giúp con người và agent team cùng giữ một bản ghi trung thực, để công việc không mục và niềm tin không mất.
- **Mission:** biến tri thức và công việc của nhóm thành một fact ledger agent nào cũng dùng được, nhưng chỉ con người mới quyết định điều gì đúng.
- **Belief:** agent giỏi đến đâu cũng vô ích nếu không ai biết nó dựa vào đâu. Một hệ thống tốt không chỉ tạo output; nó giữ được lý do, nguồn, và người chịu trách nhiệm.
- **Promise:** "Agent làm việc. Sự thật được giữ." / "Facts your team and its agents can act on."

### 4.2 Cảm xúc mục tiêu

**Calm command.** `[proposal]` Cụ thể: cảm giác kiểm soát điềm tĩnh khi đội agent đang làm việc, bạn biết chúng dựa vào gì, đã làm gì, ai duyệt, và dữ liệu vẫn thuộc về bạn. Không phải "hào hứng với AI", không phải "sợ mất kiểm soát", không phải "áp lực năng suất".

Đây là tiêu chí thiết kế: không neon, không gradient AI, không animation giật, không gamification, không badge đỏ giục giã; đúng là giấy ấm, mực rõ, đường ledger, receipt, khoảng lặng.

### 4.3 Tính cách

**The trusted chief of staff + archivist.** `[proposal]`

- **Điềm tĩnh:** không hét, không "revolutionary", không "autopilot".
- **Chính xác:** nói nguồn, ngày, phiên bản, người duyệt; không nói "có lẽ".
- **Kín đáo:** mặc định riêng tư; nói rõ cái gì rời máy.
- **Ấm áp:** quan tâm đến công việc, không phải "bạn thân AI".
- **Có nguyên tắc:** agent chỉ đề xuất; người duyệt; không xóa; không giả vờ chắc chắn.
- **Có chất open-source:** minh bạch, cụ thể, không marketing sáo; tự tin vào code/data của mình.

### 4.4 Giọng nói

Ngắn, cụ thể, người với người; nói về công việc thật, không nói về "AI". Dùng "bạn", "đội của bạn", "agent", "sự thật", "nguồn", "duyệt", "giữ". Câu dưới 20 từ khi có thể. Không exclamation, không hype.

- **Nên:** "Facts your team and its agents can act on." / "Bring your agents. Keep the facts." / "Agents do the work. The facts stay kept." / "Every fact keeps its source." / "Your data stays yours." / "Any agent welcome. Only people approve."
- **Không nên:** "Unleash your AI workforce." / "Autonomous company." / "AI-powered knowledge OS." / "Your everything workspace." / "Open-source Notion clone." / "Set it and forget it." / "Second brain" trần.

### 4.5 Tagline và thông điệp

- **Tagline chính:** **Facts your team and its agents can act on.** `[proposal]` Nêu lợi ích cuối (facts đáng tin để hành động), khớp human + agent team; đã kiểm tra trùng sơ bộ.
- **CTA/tagline phụ:** **Bring your agents. Keep the facts.** `[proposal]` Mời mọi agent; "keep" nối Kepcove; ngắn, nhịp; dùng cho landing/launch.
- **Tagline thứ ba:** **Agents do the work. The facts stay kept.** `[proposal]` Nói cả output thật và provenance.
- **Brand line:** **Knowledge that keeps its word.** `[proposal]` Dùng cho brand campaign/visual; không thay tagline chính.
- **Campaign hook:** **Your second brain has a team.** `[proposal]` Dùng cho social/launch film; cần test.
- **Dòng giá trị:** "Open source. Own your data. Any agent welcome." `[proposal]`

**Claim guardrail:** không hứa "trả lời tốt hơn", "agent thông minh hơn", "10x". Vision ghi nhóm agent dùng server đúng 389/400, so với 399/400 khi dùng chung thư mục Git, nhưng dùng ít token hơn 56%. Đây là bằng chứng cho "có nguồn, có lịch sử, có duyệt, đỡ tốn ngữ cảnh", không phải cho chất lượng câu trả lời. `[validated]` từ Vision; không dùng câu "trả lời tốt hơn".

**Elevator pitch (30 giây):** "Kepcove is the open-source agent workspace for human + agent teams. Connect your sources, bring the agents you already use, and let them turn what you know into pages, tasks and real outputs. Every fact keeps its source; every change waits for a human yes. Your files stay yours. Facts your team and its agents can act on."

**Boilerplate:** "Kepcove is an open-source agent workspace for human + agent teams. It combines a shared fact ledger, connectors, agent tasks and approvals, so agents can do real work while people keep the truth. It is self-hostable and keeps knowledge in open files." **Chỉ dùng sau khi các năng lực được nêu đã ship.**

### 4.6 Thông điệp theo phân khúc

| Phân khúc | Câu nói chính | Lý do mua | Bằng chứng cần có |
|---|---|---|---|
| Solo builder/AI adopter | "Bring your agents. Keep the facts." | Agent đọc/ghi tri thức thật; receipts; own data; không dán lại | Demo source → agent → output → approve; MCP với Claude/ChatGPT/Cursor |
| AI adopter | "Your second brain has a team." | AI nhớ ngữ cảnh; có nguồn; private; mang đi được | So sánh với ChatGPT/Claude memory; chính sách dữ liệu |
| Team 2-50 | "Facts your team and its agents can act on." | Shared fact ledger; approval/audit; giảm phụ thuộc chat | Pilot 3-5 seat; audit log; migration; case study |
| Agency/consultant | "Deliver agent work your clients can verify." | Output có nguồn/duyệt; self-host; own data; white-label? | Case study; template cho client; hỗ trợ triển khai |

### 4.7 Xử lý phản đối

| Phản đối | Câu trả lời |
|---|---|
| "Đã có Notion Agent." | "Notion Agent mạnh, nhưng nó sống trong Notion và trả bằng credit. Kepcove là open-source, dữ liệu trong file của bạn, agent nào cũng dùng, và mọi sự thật có nguồn/duyệt." (chỉ nói khi đã có bằng chứng) |
| "Đã có Paperclip/agent team." | "Paperclip quản lý đội agent; Kepcove giữ tri thức và bằng chứng. Bạn có thể dùng cả hai: agent làm việc, sự thật ở lại Kepcove." |
| "Đã có Qotion/AppFlowy." | "Họ mạnh docs/database. Kepcove không phải Notion clone; nó là fact ledger + agent work. Nếu bạn cần database đầy đủ, họ phù hợp hơn." |
| "Đã có Obsidian." | "Obsidian giữ file; Kepcove thêm agent team, nguồn, duyệt và stale. Bạn có thể trỏ vào vault." (chỉ nói khi importer/vault thật) |
| "ChatGPT đã nhớ rồi." | "ChatGPT nhớ trong chat của nó. Kepcove giữ ngữ cảnh trong file của bạn, có nguồn, cho nhiều agent đọc, và bạn mang đi được." |
| "AI viết sai thì sao?" | "Agent chỉ đề xuất. Bạn thấy nguồn, thấy thay đổi, duyệt hoặc từ chối. Mọi thứ có lịch sử." |
| "Có an toàn không?" | "Self-host, file của bạn, quyền theo agent; nói rõ cái gì đi ra ngoài. Hiện chưa mã hóa đầu cuối và mọi người trong space đọc được; chúng tôi sẽ nói rõ." |
| "Có phải Notion clone?" | "Không. Chúng tôi không đua database/template. Chúng tôi giữ sự thật và công việc có bằng chứng." |

## 5. Hình ảnh thương hiệu (định hướng)

`[proposal]` Concept board: [kepcove-agent-workspace-board.png](kepcove-agent-workspace-board.png) / [SVG](kepcove-agent-workspace-board.svg). Chưa phải thiết kế cuối.

### 5.1 Mood

**Warm archival + ledger.** Một phòng lưu trữ yên tĩnh, một cuốn sổ tốt, một bảng đối chiếu có dòng kẻ. Không phải "AI futuristic": không gradient tím-xanh, không neural network, không robot, không sparkle, không glassmorphism. Không phải "Notion clone": không trắng-xám vô tính. Không phải "Obsidian dark": không tím đen huyền bí.

### 5.2 Màu

- **Paper:** #F6F1E7
- **Ink:** #1E2A2A
- **Cove:** #2F5D62 (nhấn chính)
- **Moss:** #7A8B6F (phụ, tăng trưởng/được chăm sóc)
- **Clay:** #C97C5D (điểm nhấn, cảnh báo nhẹ)
- **Mist:** #D9E2DD (nền phụ, trạng thái chờ)

Dark mode: #121A1A nền, #EDE6D8 chữ, cove sáng; không neon. WCAG AA; kiểm tra bằng token.

### 5.3 Chữ

UI: SF Pro. Wordmark: humanist serif ấm hoặc warm grotesk, chọn trong creative direction; tránh Inter/Space Grotesk/Poppins/Montserrat. Có thể dùng một serif kiểu sách cho wordmark, UI vẫn SF Pro. Không bắt chước Apple.

### 5.4 Dấu hiệu

**The Margin** (giữ từ concept cũ): một đường dọc mảnh + dấu chấm nguồn, như ghi chú bên lề và nguồn của nó; icon chữ K với chấm nguồn. Rất hợp fact ledger/receipts. Concept board mới dùng icon K + chấm clay; wordmark serif; bảng màu paper/ink/cove. Không dùng não, robot, mạng nhện, tia sáng.

### 5.5 Chuyển động, ảnh, UI

Chuyển động chậm, không bounce; trang "đáp xuống" như giấy; đường ledger chạy; tôn trọng reduced motion. Ảnh thật: bàn làm việc, giấy, bàn tay, Mac/iPhone, code/terminal; không stock ảnh người cười đeo tai nghe. UI: chữ rõ, nguồn/duyệt là first-class, "receipts" nhìn thấy được, không giấu sau menu; open-source/self-host/MCP/connectors là bằng chứng, không phải trang trí.

### 5.6 Fixed core và flexible range

- **Fixed core:** tên Kepcove, dấu hiệu The Margin, palette paper/ink/cove, giọng điềm tĩnh, khoảnh khắc duyệt, receipts (nguồn/lịch sử), open-source/own-data.
- **Flexible:** chiến dịch theo mùa, màu nhấn theo phân khúc, hình ảnh minh họa, giọng technical hơn cho developer, template/playbook. Một flex hợp lệ khi vẫn tạo cảm giác calm command và chứng minh được facts/ownership.

## 6. Kiến trúc thương hiệu và hệ thống tên

### 6.1 Kiến trúc A'

- **Kepcove:** brand công khai duy nhất: open-source workspace, CLI/package, docs, cloud, app Mac/iPhone sau này.
- **Factkeep:** rút khỏi công khai; chỉ codename nội bộ tạm thời; đổi repo/CLI/package sớm; archive repo cũ.
- **Không "built on Factkeep".** Nếu buộc phải công khai engine, phải quay lại bàn legal.
- **Lý do:** FactKeep Limited/factkeep.io/factkeep.com/RandomCodeSpace/factkeep; rủi ro lớn hơn lợi ích giữ tên.

### 6.2 Hệ thống từ

| Từ | Nghĩa | Ghi chú |
|---|---|---|
| **Fact** | một khẳng định có nguồn, ngày, phiên bản | Đơn vị trung tâm |
| **Receipt** | nguồn + as-of + lịch sử + người duyệt | Marketing; UI "Source & history" |
| **Fact ledger** | toàn bộ fact và quan hệ của chúng | Category/positioning |
| **Tending** | hàng đợi thay đổi agent đề xuất | Có thể dùng; UI "Review" |
| **Task ledger** | task, sequence, fan-out, lock, handoff | Agent team work |
| **Playbook** | quy trình lặp lại | Đã có |
| **Mandate** | loại thay đổi được duyệt trước, có giới hạn | Đã có |
| **Space** | nơi người + agent cùng làm | Đã có |
| **Cove** | metaphor cho không gian/team | Không thay "space" trong docs |

### 6.3 Tên gói

- **Kepcove Open Source / Self-host:** free, open-source.
- **Kepcove Cloud / Pro:** $12-15/user/tháng (năm).
- **Kepcove Teams:** $20-25/user/tháng.
- **Kepcove Enterprise:** self-host support, SSO, audit, SLA custom.
- Tránh "Kepcove AI" (AI là tính năng, không phải brand); "Kepcove Notion" (không dùng Notion trong tên).

## 7. Rủi ro thương hiệu

| Rủi ro | Mức | Giảm thiểu |
|---|---|---|
| Factkeep vs FactKeep Limited/factkeep.io/factkeep.com/repo khác | Cao | Bỏ Factkeep khỏi công khai; đổi repo/CLI/package; legal; không "built on Factkeep" |
| Kepcove nghe consumer, khó hút team/dev | Trung bình | Descriptor open-source/team/agent; visual có ledger/self-host/MCP; test 10-15 người; fallback tên mới |
| "Open-source Notion Agent" bị coi là clone | Cao | Không dùng trong tên/hero; chỉ trang so sánh; nói rõ khác biệt fact-level |
| Cạnh tranh Paperclip (122k sao), Qotion/Alook/Synapse/Busabase/AgentTeams | Cao | Không đấu ở agent control plane/chat/Notion clone; định vị fact ledger/record layer; tích hợp/bổ trợ; tốc độ |
| Palimpsest chiếm claim ledger cá nhân | Trung bình | Tập trung team + task/playbook + any agent + self-host; khác biệt rõ; có thể học hỏi UX receipts |
| Sản phẩm chưa có connectors/built-in agents/package | Cao | Không gọi là "Notion Agent"; beta gate; chỉ công bố khi demo thật |
| Dùng chữ Notion trong marketing | Trung bình | Không dùng trong tên/logo/tagline; so sánh trung thực; legal rà |
| Nhãn hiệu Kepcove chưa tra | Chưa rõ | Luật sư lớp 9/42/35/41; nếu xung đột, tên mới C |

## 8. Việc cần chủ sản phẩm quyết

1. Chọn **A'**: Kepcove là brand công khai duy nhất, rút Factkeep, đổi repo/CLI/package. Có đồng ý không?
2. Có đồng ý định vị "fact ledger / record layer cho human + agent teams", không đấu trực diện Paperclip/Notion clone/chat room không?
3. Có đồng ý descriptor + tagline + CTA (mục 0) không; có muốn test tên/descriptor với 10-15 người trước khi in không?
4. Có đồng ý ngân sách legal/domain và việc đổi repo/CLI/package ngay không?
5. Có đồng ý Kepcove là brand cho cả open-source lẫn cloud, hay muốn tách cloud sau?

## 9. Nguồn chính

Tất cả truy cập 01/01/2027.

- [FactKeep](https://www.factkeep.io/), [Our Promise](https://www.factkeep.io/our-promise/), [Factkeep Limited (Companies House 16223670)](https://find-and-update.company-information.service.gov.uk/company/16223670), [factkeep.com](https://factkeep.com/), [RandomCodeSpace/factkeep](https://github.com/RandomCodeSpace/factkeep)
- [Kepcove naming report](../research/name-fit-alternative.md)
- [Notion Pricing](https://www.notion.com/pricing), [Notion Agents](https://www.notion.com/blog/notion-ai-more-for-less)
- [Paperclip open source](https://paperclip.app/product/open-source/), [Paperclip GitHub](https://github.com/paperclipai/paperclip)
- [Qotion](https://github.com/fastestdevalive/qotion), [Alook](https://github.com/alookai/alook), [Synapse](https://github.com/zai-org/Synapse), [Busabase](https://github.com/busabase/busabase), [AgentTeams](https://github.com/agentscope-ai/AgentTeams), [Synaptane](https://github.com/Synaptane/synaptane), [Palimpsest](https://github.com/itsskofficial/palimpsest)
- [AppFlowy](https://appflowy.com/), [AFFiNE](https://affine.pro/), [Anytype](https://anytype.io/)
- [EY Trust in Agentic AI](https://en.yna.co.kr/view/RPR20261204000600353), [NBER 35953](https://www.nber.org/papers/w35953)
- [Mem shutdown](https://get.mem.ai/blog/mem-is-shutting-down), [Obsidian 2026](https://obsidian.md/2026/)
