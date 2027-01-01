# Agent-power GTM: từ solo builders đến teams

> **Cập nhật 01/01/2027:** Đây là GTM của Phương án A (note app Mac/iPhone) và **không còn là khuyến nghị chính**. Xem [Positioning agent workspace](agent-workspace-positioning.md) và [Decision memo v2](alternative-positioning-memo.md) cho hướng chính (open-source agent workspace + fact ledger).

**Ngày:** 31/12/2026. **Trạng thái:** đề xuất cho chủ sản phẩm quyết, chưa duyệt, chưa phải kế hoạch đã chốt. Tên **Kepcove** là đề xuất đang chờ legal; nếu đổi tên, thay tên trong toàn bộ tài liệu. Các nhãn: `[researched]` = bằng chứng công khai; `[assumption]` = giả định cần kiểm chứng.

Tài liệu liên quan: [nghiên cứu thị trường](../research/market-research.md), [phân khúc và kênh](../research/segments-and-channels.md), [brand strategy](../brand/name-and-brand-strategy.md), [founder brief](founder-brief.md).

## 0. Tóm tắt điều hành

1. **Chưa thể launch như note app Mac/iPhone.** `[validated]` Factkeep 0.2 là agent workspace mã nguồn mở, desktop là Tauri webview; mobile lab chưa có iOS build, chưa offline, chưa package. GTM 90 ngày tới phải là **kiểm chứng nhu cầu + private beta + xây nền**, không phải một chiến dịch đại chúng.
2. **Beachhead: solo builder đã dùng agent hằng ngày**, không phải mọi solo builder. Họ đã trả tiền cho ChatGPT/Claude, dùng Claude Code/Codex/Cursor, ghi chú trong Apple Notes + Obsidian/Notion, và đang tự vá lỗi bằng tay. Expansion: AI adopters knowledge worker. Monetization: team 2-50.
3. **Agent power là cả sản phẩm và kênh phân phối.** Sản phẩm: agent file, link, cập nhật, phát hiện cái cũ, đề xuất cho người duyệt. Kênh: open-source Factkeep + MCP server + agent-led onboarding + thư viện playbook + MCP registry + nội dung kỹ thuật có thật.
4. **Giá thử nghiệm:** Free/Local cho open-source; Pro 8-10 USD/tháng hoặc 79-99 USD/năm; Teams 15-20 USD/người/tháng. Không bán credit AI; người dùng mang agent/model của họ. Đây là giả định cần test, không phải giá chốt.
5. **Kênh ưu tiên:** r/ClaudeCode, r/ObsidianMD, Hacker News, GitHub/MCP Registry; sau đó Product Hunt, r/macapps, r/PKMS, MacStories/Mac Power Users, newsletter AI; team qua founder-led sales và đối tác.
6. **North Star:** Weekly Tended Notes (WTN), số note được agent chăm hoặc xác minh nguồn và được người duyệt trong tuần. Không đo "số note đã tạo" hay "số agent đã chạy".

## 1. Điểm xuất phát thật

| Điều kiện | Hiện tại | Hệ quả GTM |
|---|---|---|
| App Mac/iPhone | Desktop macOS là Tauri webview; iOS chưa build; mobile lab mới Android web-shell | Không nói "native Mac/iPhone"; không launch App Store |
| Capture/editor/import/offline/sync | Có page editor, capture, folder/Obsidian; chưa có importer Apple Notes/Notion; mobile 1.0 không offline | Chưa làm demo "thay Apple Notes"; cần ít nhất importer + capture + duyệt ổn định |
| Agent/trust layer | Có fact ledger, nguồn, lịch sử, stale, duyệt, MCP/CLI, roles | Đây là thứ để kể; nhưng cần onboarding không cần terminal |
| Người dùng thật | Chưa có; chưa có agent thật chạy hết Start | Cần 20 phỏng vấn, 30-50 beta, 5 team pilot |
| Package/store | Chưa có package; tự build; chưa có store account | Cần package, ký, kênh cài đặt trước khi launch |
| Đội ngũ/ngân sách | Chưa rõ | Kế hoạch dưới đây giả định 1-2 người làm GTM + product-owner + engineer |

`[validated]` từ README, Vision, CHANGELOG 0.2, mobile/README.md, docs/research/mobile/release-1.0-plan.md.

**Nguyên tắc GTM:** không hứa tính năng chưa ship; không gọi là native nếu là webview; không gọi là Mac/iPhone note app khi iOS chưa có; không dùng "AI tự làm hết" khi sản phẩm yêu cầu duyệt.

## 2. Phân khúc và thứ tự

### 2.1 Beachhead: solo builder đã dùng agent hằng ngày

**Định nghĩa:** indie hacker, freelance dev/designer, consultant, creator một người, một-person studio; dùng Mac + iPhone; đã trả tiền cho ChatGPT Plus/Claude Pro; dùng Claude Code/Codex/Cursor; ghi chú trong Apple Notes + Obsidian/Notion; cảm thấy đau khi phải dán lại ngữ cảnh hoặc sửa lỗi agent.

**Tiêu chí tuyển:** 1) có ít nhất 20 note thật trong Apple Notes/Obsidian/Notion; 2) dùng agent hằng ngày hoặc vài lần/tuần; 3) đã từng mất ngữ cảnh hoặc phải sửa note do AI; 4) tự trả tiền cho ít nhất một AI service; 5) sẵn sàng thử beta và trả lời phỏng vấn 30 phút. `[assumption]`

**Vì sao nhóm này:** họ có đúng nỗi đau, đúng kỹ năng thử MCP/CLI, quyết định trong ngày, ở gần cộng đồng agent/Obsidian, và là người tạo case study cho nhóm sau. Họ nhạy giá nên phải có bản local/open-source rõ ràng.

**Không nhắm:** solo builder không dùng AI (sẽ so với Apple Notes giá 0); người chỉ muốn editor đơn giản; team enterprise; người chỉ muốn meeting summary.

### 2.2 Expansion: AI adopters knowledge worker

Consultant, researcher, operator, founder, marketer dùng ChatGPT/Claude hằng ngày, Mac + iPhone, muốn AI nhớ ngữ cảnh nhưng không muốn dựng MCP/terminal. Mở khi: capture iPhone nhanh, importer Apple Notes/Markdown, onboarding không cần terminal. Họ đông hơn nhưng ít kiên nhẫn với sản phẩm kỹ thuật. `[assumption]`

### 2.3 Monetization: teams 2-50

Agency, studio, startup, research team cần shared memory có duyệt, audit, phân quyền. Bán theo seat, pilot 3-5 seat, 2-6 tuần. Không phải beachhead vì chu kỳ mua dài, cần security review, thay đổi thói quen; không bán enterprise khi chưa có SSO/compliance. `[assumption]`

### 2.4 Bảng offer theo phân khúc

| Phân khúc | Offer | Giá thử nghiệm | Kênh chính | Bằng chứng cần có trước khi bán |
|---|---|---|---|---|
| Solo builder dùng agent | "Notes your agent can read, and you can trust." Bản local/open-source; Pro có sync + iPhone + tending queue + receipts | Free/Local; Pro 8-10 USD/tháng hoặc 79-99 USD/năm | r/ClaudeCode, r/ObsidianMD, Hacker News, GitHub, MCP Registry | Video 2 phút: import vault, agent file/link, duyệt, xem nguồn |
| AI adopter | "Bring your own AI. Give it your context. Keep the receipts." | 8-10 USD/tháng; có thể dùng chung Pro | AI newsletter, YouTube Tool Finder/Thomas Frank, MacStories/Mac Power Users, Product Hunt | Onboarding không terminal; chính sách dữ liệu; so sánh với ChatGPT memory |
| Team 2-50 | "Shared facts for people and agents. Approve what agents write." | 15-20 USD/seat/tháng; pilot 3-5 seat | Founder-led sales, đối tác agency/consultant, r/AI_Agents, LinkedIn | Case study pilot; audit log; phân quyền; migration từ Notion/Obsidian |

Giá là `[assumption]` để test; chưa phải quyết định. Xem mục 5.

## 3. Định vị và thông điệp

- **Category:** agent-tended notebook. "Agentic notebook" cho tệp kỹ thuật/GTM.
- **Positioning:** cho solo builders và team nhỏ dùng AI hằng ngày, Kepcove là cuốn sổ được agent chăm sóc: agent file, link, cập nhật, còn bạn duyệt điều quan trọng. Mỗi thay đổi có nguồn, có lịch sử, file vẫn của bạn.
- **Villain:** maintenance tax và trust gap.
- **Tagline:** "Notes that keep their word."
- **Product line:** "The notebook that keeps itself current."
- **Brand/campaign line:** "A quiet cove for everything you want to keep."
- **CTA:** "Bring your notes. Bring your agent."
- **Ba trụ:** agent làm việc, bạn quyết định; mỗi ghi chú có bằng chứng; dữ liệu vẫn của bạn.

Không dùng: "second brain", "all-in-one workspace", "AI note taker", "agentic meeting platform", "AI-powered/copilot", "thay thế Apple Notes", "AI tự viết hết". `[researched]` lý do trong [brand strategy](../brand/name-and-brand-strategy.md).

## 4. Agent power: vòng lặp sản phẩm và vòng lặp GTM

### 4.1 Vòng lặp sản phẩm: Tending Loop

1. **Capture:** người dùng ghi nhanh trên iPhone/Mac hoặc import note cũ.
2. **Tend:** agent đọc ngữ cảnh, file, link, phát hiện note cũ, đề xuất cập nhật.
3. **Approve:** người dùng thấy nguồn, thay đổi, lý do; duyệt, từ chối hoặc để sau.
4. **Receipt:** note được cập nhật với nguồn, ngày, phiên bản, người duyệt.
5. **Reuse:** agent khác hoặc lần sau đọc được ngữ cảnh đã được duyệt; người dùng không phải dán lại.
6. **Loop:** càng nhiều note được tend, càng nhiều ngữ cảnh đáng tin; càng nhiều agent dùng, càng có lý do ở lại.

**Không phải vòng lặp:** "AI tạo thêm note" hay "chat nhiều hơn". Nếu agent chỉ viết mà không có duyệt/nguồn, sản phẩm chỉ là một người viết nhanh hơn, không tạo được tài sản tin cậy.

### 4.2 Vòng lặp GTM: Agent-led growth

- **Open-source engine (Factkeep):** mã nguồn mở, CLI/MCP, self-host; thu hút developer và tạo niềm tin. `[researched]` Open-source/local-first hút HN tốt (Anytype, Reflect Open), nhưng không tự động thành doanh thu; cần chuyển đổi sang bản Pro được đóng gói.
- **MCP distribution:** đăng MCP server lên MCP Registry, GitHub, danh sách Claude/ChatGPT/Cursor connectors; người dùng cài bằng một dòng. `[researched]` MCP đã thành hạ tầng; registry có hàng chục nghìn server. Đây là kênh phân phối, không phải moat.
- **Agent-led onboarding:** một "setup agent" đọc thư mục/vault, đề xuất cấu trúc, file/link note mẫu, tạo playbook; người dùng duyệt. Trải nghiệm đầu tiên là "agent làm việc thật", không phải form cài đặt.
- **Thư viện playbook:** các playbook dùng được ngay: Weekly Review, Client Brief, Research Memory, Content Pipeline, Team Handbook, Decision Log. Mỗi playbook là một lý do quay lại và một tài sản SEO/community.
- **Nhà cung cấp agent như kênh:** "works with Claude, ChatGPT, Cursor, Codex"; demo với từng agent; hướng dẫn cài. Không khóa vào một nhà cung cấp; đây là điểm bán cho AI adopters.
- **User-generated playbooks:** người dùng chia sẻ playbook/template; mời team; mỗi note chia sẻ có nguồn/trace (nếu người dùng chọn). Cần kiểm soát spam.
- **Nội dung kỹ thuật thật:** "fact ledger khác vector store thế nào", "agent sửa note thì duyệt ra sao", "MCP server của Factkeep", "so sánh trung thực với Obsidian Connectors/Reflect Open". Đây là kênh học hỏi và tạo uy tín, không phải quảng cáo.
- **Design partners:** 10-20 người dùng đầu, white-glove onboarding, đổi feedback lấy case study; không đổi tiền lấy tên giả.

### 4.3 "Agent power" cần ship gì trước

**Must-have cho beta:** import Obsidian/Markdown (và Apple Notes nếu làm được); capture nhanh trên Mac; agent qua MCP/CLI; tending queue rõ ràng; nguồn/lịch sử; duyệt/từ chối/undo; onboarding không cần terminal; bản Mac dùng được (không chỉ web). iOS TestFlight nếu có. **Không cần trước beta:** full graph, plugin marketplace, mobile full editor, SSO, billing complexity, meeting recording.

**Later:** App Intents/Siri, Shortcuts, widgets, Apple Watch, offline mobile, E2E encryption, page-level privacy, SSO/SAML, audit export, admin console. Không hứa trước.

## 5. Offer, giá và đóng gói

### 5.1 Cấu trúc đề xuất

| Gói | Giá thử nghiệm | Gồm gì | Không gồm gì |
|---|---|---|---|
| **Open/Local** | 0 USD | Factkeep engine, CLI/MCP, file local, core notes/tending/receipts; self-host | Sync, app Mac/iPhone thương mại, hosting, team admin |
| **Pro** | 8-10 USD/tháng hoặc 79-99 USD/năm | App Mac/iPhone, sync, tending queue, receipts, playbooks, BYO agent/model | Model/API cost của agent; hosting agent; team |
| **Teams** | 15-20 USD/người/tháng | Shared cove, roles, audit, approval, admin, import/migration, ưu tiên hỗ trợ | SSO/SAML, compliance nâng cao, SLA (chưa có) |

**Vì sao:** `[researched]` NBER: chỉ 2,9% trả AI, gần như tất cả ≤30 USD/tháng; người dùng Apple quen 30-100 USD/năm cho app chỉn chu; team benchmark 15-20 USD/seat (Notion Business 20, Granola 14). **Không bán credit AI**: model cost do người dùng trả qua agent của họ; điều này giảm rủi ro margin và tạo niềm tin "không bị khóa". Không lifetime cho gói có AI; có thể "founding price" cho 100 người đầu, khóa giá 12 tháng.

### 5.2 Cách test giá

- 10-15 phỏng vấn hỏi WTP trước khi công bố giá; test 3 mức: 8, 12, 15 USD/tháng; 79, 99, 129 USD/năm; team 15, 20, 25 USD/seat.
- Trong beta: thu thẻ hay ít nhất cam kết trả; đừng chỉ hỏi "bạn có trả không".
- Đo conversion từ Free/Local sang Pro; nếu <5% sau 60 ngày, xem lại giá trị/giá/ICP.
- Không giảm giá vô hạn; không lifetime nếu chi phí AI/hosting chưa rõ.

### 5.3 Unit economics (giả định, chưa kiểm chứng)

- Doanh thu Pro 8 USD/tháng; Apple lấy 15% (Small Business) hoặc 30%; payment 3-5%; hosting/sync 1-3 USD/người/tháng; support 1-2 USD; còn lại 3-6 USD trước marketing. `[assumption]`
- Team 15-20 USD/seat; chi phí support/audit cao hơn; cần ít nhất 3-5 seat/pilot để có ý nghĩa.
- Không dùng AI credit; nếu sau này bán agent hosted, phải tính credit riêng và minh bạch.
- Không đưa ra dự báo doanh thu khi chưa có beta.

## 6. Kênh và launch

### 6.1 Thứ tự kênh

1. **Cộng đồng agent/Obsidian + Hacker News (ưu tiên 1).** r/ClaudeCode (436k), r/ObsidianMD (370k), Hacker News. Tham gia bằng câu trả lời kỹ thuật, bài "tôi đã thử nối agent vào notes và đây là chỗ vỡ", không phải link bán hàng. Luôn khai báo mình là tác giả. `[researched]` quy mô và luật trong [segments-and-channels.md](../research/segments-and-channels.md).
2. **Phân phối cài đặt.** GitHub, MCP Registry, Show HN, Product Hunt (chỉ khi có bản dùng ngay), Setapp, Raycast, Apple Shortcuts. Đây là nơi "cài thử", không phải nơi tranh luận.
3. **Nội dung/podcast Apple và AI.** MacStories, Mac Power Users, Tool Finder, Thomas Frank, The Neuron, Ben's Bites, Latent Space, Lenny's. Đây là khuếch đại sau khi có demo 2 phút và 3-5 câu chuyện người dùng thật.
4. **Solo builder.** Indie Hackers, r/indiehackers, MicroConf Connect, X build-in-public. Nội dung: doanh thu thật, quyết định sản phẩm, bài học từ lỗi agent, migration guide.
5. **Team.** Founder-led sales và đối tác: agency tự động hóa AI, consultant Notion/Obsidian, studio Mac/iOS, cộng đồng MacStories. Nội dung: case study agency, checklist chuyển tri thức khách hàng, mẫu quy trình duyệt.

### 6.2 Không nên làm

- Chạy ads rộng, mua upvote, spam r/Notion hoặc r/ObsidianMD.
- Chỉ dựa vào Product Hunt; launch khi chưa có bản dùng được.
- Hứa thay Apple Notes ngay; hứa native khi là webview; hứa "AI tự làm hết".
- Bán enterprise khi chưa có SSO/compliance.
- Làm "mọi thứ cho mọi người"; làm meeting recorder như cửa chính.

### 6.3 Launch assets

- **Phim 2 phút:** iPhone ghi nhanh -> Mac agent thấy giá/nguồn đổi -> đề xuất sửa 3 note, gắn nhãn cũ -> người duyệt -> mở thư mục, file vẫn ở đó, có lịch sử. Kết bằng tagline.
- **Bài luận "The maintenance tax":** vì sao ghi chú chết vì bảo trì, không vì thiếu app; vì sao agent làm tăng thuế này nếu không có duyệt/nguồn.
- **Manifesto "Agent-tended notes":** agent làm việc nhà, người giữ quyết định; file của bạn; agent nào cũng được.
- **So sánh trung thực:** "Kepcove vs Obsidian + AI plugins", "Kepcove vs Notion Agents", "Kepcove vs Apple Notes"; không nói đối thủ xấu, nói rõ mình mạnh/yếu gì.
- **Migration guide:** Obsidian vault -> Kepcove; Apple Notes export -> Markdown; Notion -> Markdown; chỉ làm khi importer thật sự chạy.
- **Mẫu "Agent memory audit":** một trang checklist để người dùng tự đánh giá notes/agent của họ; dùng làm lead magnet.
- **Thư viện playbook:** Weekly Review, Client Brief, Research Memory, Content Pipeline, Team Handbook, Decision Log.

### 6.4 Tiêu đề launch gợi ý (test A/B)

- "Show HN: Kepcove - an agent-tended notebook where agents propose and you approve" (dùng khi có bản dùng ngay)
- "Your notes are piling up. Your agents are guessing."
- "Notes that keep their word."
- "Bring your notes. Bring your agent."
- "Notes with receipts, for the agent era."

## 7. Kế hoạch 90 ngày

Giả định: product-owner + 1-2 người GTM/design + engineer; ngân sách chưa chốt; iOS chưa build. Nếu iOS không kịp, launch Mac-first và **không** gọi là Mac/iPhone. `[assumption]`

### Phase 0: Kiểm chứng và quyết định (tuần 1-2)

- Chủ sản phẩm chốt định vị, kiến trúc thương hiệu, ngân sách, thị trường đầu tiên (global English hay Việt Nam trước).
- Legal: tra cứu Kepcove, mua domain/handle, nộp trademark nếu đạt; không công bố trước khi cleared.
- 20 phỏng vấn: 12 solo builders dùng agent, 5 AI adopters, 3 team nhỏ. Dùng câu hỏi trong [segments-and-channels.md](../research/segments-and-channels.md), không hỏi "bạn có thích ý tưởng không".
- Landing page waitlist: "Bring your notes. Bring your agent." Không hứa iOS/iPhone; nói rõ bản Mac beta kín và lộ trình.
- Tuyển 10 design partners; thu thập 20 note thật (có sự đồng ý) để test import/tending.
- **Gate G0:** có ít nhất 10/20 người xác nhận nỗi đau và 5 người đồng ý thử beta; nếu không, xem lại ICP/định vị trước khi xây thêm.

### Phase 1: Private beta (tuần 3-6)

- Phạm vi: Mac app + web; import Obsidian/Markdown; capture; agent MCP/CLI; tending queue; receipts; onboarding không cần terminal. iOS TestFlight nếu kịp.
- 30-50 beta, white-glove onboarding; mỗi tuần 2 buổi feedback; đo activation/retention.
- Nội dung kỹ thuật: 3 bài + 1 video demo; đăng trong cộng đồng bằng cách trả lời hữu ích trước, chia sẻ sau.
- **Gate G1:** ít nhất 40% beta hoàn thành activation (import >=20 note, kết nối agent, duyệt >=1 thay đổi trong 24 giờ đầu); 20% quay lại ở tuần 4; 5 người sẵn sàng trả. Nếu không, sửa onboarding/value prop, chưa launch.

### Phase 2: Public beta/launch (tuần 7-10)

- Chỉ launch khi G1 đạt và có ít nhất 3 case study người dùng thật; nếu iOS chưa có, gọi là "Mac beta", không gọi Mac+iPhone.
- Show HN, Product Hunt, r/macapps, r/PKMS, r/ClaudeCode, r/ObsidianMD (theo luật từng nơi); newsletter/podcast sau khi có demo.
- Mở Pro beta có payment (hoặc cam kết trả); đo conversion.
- **Gate G2:** 100-300 waitlist; 20-40 beta active; 10+ người trả hoặc cam kết trả; 3-5 case study. Nếu không, dừng mở rộng, quay lại sản phẩm.

### Phase 3: Team pilot (tuần 11-13)

- 5 team 3-5 seat; pilot 4 tuần; onboarding white-glove; đo audit/approval use, không chỉ notes.
- Case study team; test giá 15-20 USD/seat; xác định điều kiện để mở Team plan (SSO? export? admin?).
- **Gate G3:** ít nhất 2/5 team muốn trả và gia hạn; nếu không, giữ Team là custom pilot, chưa sản phẩm hóa.

### Kế hoạch 14 ngày tới (nếu chủ sản phẩm đồng ý)

- Ngày 1-3: chốt tên/legal/domain; chốt ICP và 20 người phỏng vấn; viết landing waitlist.
- Ngày 4-7: 8-10 phỏng vấn; test câu chuyện "maintenance tax" và "agent-tended"; ghi lại ngôn ngữ thật.
- Ngày 8-10: 3 bài nội dung + video demo thô; mở waitlist; mời 10 design partners.
- Ngày 11-14: review kết quả; quyết định scope beta; nếu tín hiệu yếu, dừng lại và sửa định vị/ICP. `[assumption]`

## 8. Metrics

**North Star:** **Weekly Tended Notes (WTN)**: số note được agent đề xuất/cập nhật hoặc xác minh nguồn và được người dùng duyệt trong tuần. Đây là chỉ số đo giá trị thật, không đo số note tạo ra hay số agent chạy. `[proposal]`

| Nhóm | Chỉ số | Định nghĩa | Ngưỡng beta đề xuất |
|---|---|---|---|
| Activation | Tỷ lệ activation | Import >=20 note + kết nối agent + duyệt >=1 thay đổi trong 24 giờ | >=40% |
| Retention | W4 return | Người dùng quay lại tuần 4 | >=20% |
| Giá trị | WTN/người/tuần | Note được duyệt có nguồn | >=3 |
| Tin cậy | % thay đổi agent có nguồn + duyệt | Trên tổng thay đổi agent | 100% mặc định; ngoại lệ có lý do |
| Tin cậy | Silent edits | Thay đổi không có trace | 0 |
| Tin cậy | Thời gian rollback | Từ lúc phát hiện đến hoàn tác | <1 phút |
| Doanh thu | Free -> Pro | Trong 60 ngày | >=5% (giả định) |
| Team | Pilot -> trả | Sau 4 tuần | >=2/5 |
| Kênh | Waitlist -> beta | Tỷ lệ mời tham gia | >=30% |
| Guardrail | Capture trên iPhone | Thời gian từ mở app đến lưu | <5 giây (khi có iOS) |

**Instrumentation:** chỉ đo hành vi, không gửi nội dung note; opt-in; không dùng analytics bên thứ ba mặc định; nói rõ trong privacy. `[assumption]`

## 9. Rủi ro và cách giảm

| Rủi ro | Dấu hiệu sớm | Giảm thiểu |
|---|---|---|
| Sản phẩm chưa đủ native, launch sớm | Người dùng gọi là "web wrapper", crash/offline, App Review 4.2 | Gate iOS/capture/offline; không gọi native; Mac-first nếu iOS chưa xong |
| Không có nhu cầu đủ mạnh | Phỏng vấn thấy "hay nhưng không đổi"; activation <40% | Dừng/sửa ICP, value prop; không đốt tiền marketing |
| Không ai trả | Free->Pro <5%; chỉ dùng bản free | Giá/offer/ICP; thử trả một lần; bán team |
| Notion/Obsidian/Apple hấp thụ | Tính năng tương tự ra mắt, giá 0 | Tập trung fact-level trust, local file, agent-agnostic, đa ứng dụng; tốc độ |
| Agent gây mất niềm tin | Một vụ agent sửa sai/không duyệt lan truyền | Mặc định chỉ đề xuất; audit; rollback; minh bạch; không bán "autopilot" |
| Tên bị trùng/bị kiện | Legal báo xung đột | Chọn Kepren (dùng `.app`), Kepnest (xử lý KeepNest), hoặc Kepfield; không công bố trước khi cleared |
| Kênh cộng đồng phản ứng vì self-promo | Bị xóa/bị ban | Đọc luật từng nơi; trả lời hữu ích trước; khai báo tác giả; không spam |
| AI cost/margin | Chi phí model/hosting vượt | BYO agent/model; không bán credit; giá phẳng; đo unit economics |
| Team bán chậm | Pilot không gia hạn | Chỉ mở khi có 2/5 muốn trả; chọn agency/studio nhỏ; founder-led |
| Apple Intelligence/Apple Notes | Apple làm đủ tốt | Không bán tóm tắt; bán trust, nguồn, duyệt, đa agent, file mở |

**Kill criteria:** nếu sau 20 phỏng vấn <10 người xác nhận nỗi đau, hoặc beta 30 người có activation <15%, hoặc không ai trả sau 60 ngày, hoặc legal không cho dùng tên và không có phương án, thì dừng mở rộng và xem lại định vị/sản phẩm. Không tiếp tục vì đã đầu tư.

## 10. Việc cần chủ sản phẩm quyết

1. Chốt tên, kiến trúc thương hiệu, domain, legal.
2. Chốt ICP beachhead: "solo builder dùng agent hằng ngày" hay "AI adopters" trước.
3. Chốt phạm vi beta và điều kiện launch: iOS? importer Apple Notes? offline? sync?
4. Chốt giá thử nghiệm và ngân sách 90 ngày.
5. Chốt người phụ trách GTM, nội dung, phỏng vấn, legal.
6. Chốt thị trường đầu tiên: global English hay Việt Nam trước. Nếu Việt Nam trước: cần bản tiếng Việt, kênh cộng đồng Việt, giá VND, hỗ trợ local; nếu global trước: ưu tiên tiếng Anh, cộng đồng quốc tế. `[assumption]`

## 11. Bằng chứng và giới hạn

- `[researched]` Phân khúc, 20 trích dẫn, quy mô cộng đồng, case study launch: [segments-and-channels.md](../research/segments-and-channels.md).
- `[researched]` Notion/Obsidian/Apple Notes, giá, agent features, WTP: [competitor-landscape.md](../research/competitor-landscape.md), [market-research.md](../research/market-research.md).
- `[researched]` Hệ sinh thái Apple, native expectations, App Review: [apple-ecosystem.md](../research/apple-ecosystem.md).
- `[validated]` Product truth: README, Vision, CHANGELOG, mobile release plan.
- `[assumption]` Giá, kênh hiệu quả, thứ tự phân khúc, ngân sách, thời gian 90 ngày. Chưa có phỏng vấn người dùng thật; chưa có dữ liệu nội bộ.

## Phụ lục A: 5 câu sàng lọc người phỏng vấn

1. Bạn đang dùng những app ghi chú nào, trên Mac hay iPhone, cho việc gì?
2. Bạn dùng agent/AI nào hằng ngày, trả tiền cho cái nào?
3. Lần gần nhất bạn phải dán lại ngữ cảnh hoặc sửa note do AI là khi nào?
4. Bạn có sẵn sàng thử một app đọc thư mục/vault của bạn và đề xuất cập nhật không?
5. Nếu app đó tiết kiệm 2 giờ/tuần, bạn trả bao nhiêu/tháng? Bạn sẽ bỏ app nào để trả?

## Phụ lục B: 5 nội dung đầu tiên

1. "The maintenance tax: why your notes die of upkeep, not of forgetting."
2. "Your agent can read your notes. Should it be allowed to edit them?"
3. "Fact ledger vs vector store: what an agent needs to trust a note."
4. "Obsidian Connectors are great. Here's what they still don't do." (trung thực, không dìm)
5. "A week of agent-tended notes: what I approved, what I refused, what I learned."

## Phụ lục C: 5 câu hỏi cho team pilot

1. Ai là người duyệt thay đổi của agent, và duyệt ở mức nào?
2. Tri thức nào phải private, và hiện tại ai đọc được?
3. Nếu agent sửa sai, bao lâu để phát hiện và hoàn tác?
4. Bạn cần audit gì để hài lòng: nguồn, người duyệt, thời điểm, lý do?
5. Nếu chỉ được giữ một trong hai: Notion workspace hay shared memory có bằng chứng, bạn giữ cái nào và vì sao?
