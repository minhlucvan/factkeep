# Bản đồ open-source workspace và Notion Agent 2026: khoảng trống cho Factkeep

**Ngày:** 01/01/2027. **Người làm:** market/competitor analyst (product-owner). **Trạng thái:** draft, chưa duyệt. Nguồn web truy cập **01/01/2027**; giá/tính năng theo tuyên bố nhà cung cấp. `[researched]` có URL; `[estimate]` số bên thứ ba; `[assumption]` suy luận của analyst. Trạng thái Factkeep 0.2 từ bàn giao nội bộ, không phải nguồn web; báo cáo không tuyên bố Factkeep đã có tính năng được mô tả. **Cập nhật 01/01/2027:** baseline hiện tại là tag `v0.4.0` (xem [release plan 0.5 → 1.0](../strategy/release-plan-0.5-1.0.md)); các nhận định "0.2" trong báo cáo là snapshot lịch sử của nghiên cứu.

## 0. Tóm tắt điều hành

- `[researched]` Notion 2026 đã là "AI workspace" đầy đủ: Agent tới 24 giờ, 150+ MCP connection, ba mức approval, verified pages, version history, AI credits [S1][S2][S3][S4][S5]. Đối thủ trực diện còn có ChatGPT Space và Google Workspace [S35][S39].
- `[researched]` Open-source alternative mạnh ở docs, wiki, database, PM; AI chỉ là lớp phụ: Outline/Docmost có AI Q&A và MCP, không agent teams; NocoDB 200+ tool MCP nhưng agent không chạy self-host; AppFlowy/AFFiNE/Anytype có AI/MCP nhưng thiếu approval và provenance; Huly AI TBD, hosted đóng [S12][S15][S17][S22][S23][S25][S29].
- `[researched]` Gần nhất là **Plane** (agent mặc định đề xuất, có phân quyền/approval) và **Baserow** (agent builder beta, human approval, MCP 75+ tool); sau đó **Anytype** và **AFFiNE** [S27][S29][S30][S15].
- `[researched]` Khoảng trống hẹp: **Paperclip** chiếm agent teams có quản trị; **Palimpsest** chiếm claim ledger có nguồn; **Cabinet/Moryflow** chiếm markdown KB + agent [S37][S38].
- `[assumption]` Chưa ai ghép đủ fact ledger cấp claim, agent teams có vai trò/duyệt, self-host không khóa seat, MCP hai chiều, dữ liệu Markdown/Git/SQLite thuộc người dùng. Cửa hẹp của Factkeep, không phải thị trường trống.
- `[researched]` Rào cản: network effect, connector/template Notion; enterprise (SSO, audit, self-host); UX; credit; niềm tin OSS [S2][S10][S11][S13][S29]. `[assumption]` Tránh "open-source Notion alternative", "AI operating system", "agentic workspace", "second brain" làm nhãn chính; dùng "agent workspace" kèm "own-data" hoặc "with receipts".

## 1. Bản đồ 17 sản phẩm

### 1.1 Workspace, wiki và PKM

| Sản phẩm | Định vị, mô hình, giá | AI/agent/MCP | Quyền/approval, dữ liệu | Mạnh/yếu |
|---|---|---|---|---|
| **AppFlowy** | Notion alt; AGPL; cloud/self-host; Free, Pro 12 USD/member/tháng [S12] | AI notes/search, Local AI; MCP cộng đồng [S12][S14] | Permission groups; PDF; chưa approval | Đa nền tảng; $6,4M seed; yếu open-core, self-host 1 seat [S13][S14] |
| **AFFiNE** | Docs+whiteboard+DB local-first; MIT editor; Team/self-host 10 USD/seat [S15] | AI viết/tóm tắt; MCP chính thức, credential theo client [S15] | Chưa approval; local-first | All-in-one; $8M pre-A thứ cấp [S16]; yếu enterprise maturity |
| **Anytype** | Local-first, object-based; self-host any-sync free; Plus 4, Pro 8, Ultra 16 USD/tháng [S17] | AI Ally beta, MCP nội bộ, native agent alpha [S17] | Chưa approval/provenance; local, mã hóa | Own-data, P2P; $13,4M 2023 [S18]; yếu alpha/beta |
| **SiYuan** | PKM Markdown local-first; local free; sync S3/WebDAV $64 trọn đời; cloud $148 [S19] | AI editing/agents model riêng; MCP plugin [S19] | Không approval; local Markdown | Giá một lần, offline; yếu UX, không quy trình team [S19] |
| **Logseq** | Outliner AGPL; DB beta; sync trả phí sponsor, self-host được [S20] | DB version có MCP server/CLI; mobile/sync alpha [S20] | Chưa approval; graph local | Cộng đồng PKM; yếu DB beta, agent mỏng [S20] |
| **Joplin** | Note app mở, local-first; Cloud Basic 2,99, Pro 5,99, Teams 7,99 EUR/user/tháng; server từ 3,33 EUR [S21] | Cloud AI beta tóm tắt/hỏi đáp; MCP cộng đồng [S21] | Chưa agent/approval; SQLite/Markdown, export [S21] | Ổn định, E2EE, 13,7 triệu lượt tải [S21]; yếu agent team |
| **Outline** | Wiki team; Community $0; Standard $3, Business $4/user/tháng; on-prem $4, Enterprise $5 [S22] | MCP mọi gói; AI Q&A Business; 20+ integration, API [S22] | Groups, SSO/SAML, audit; DB self-host | Wiki chỉn chu, self-host tốt; yếu AI chỉ Q&A [S22] |
| **Docmost** | Wiki thay Confluence; Community free; Business 6 USD/seat/tháng, tối thiểu 10 seat [S23] | AI Search/Assistant, MCP ở gói trả phí; admin chọn đọc hoặc đọc/ghi [S23] | Quyền theo space; Postgres self-host; chưa approval | AI/MCP trên hạ tầng mình; yếu không có agent team [S23][S24] |
| **Focalboard** | Kanban self-host; standalone bị bỏ; CVE 2026 không vá [S31] | Không có AI/agent | Không khuyến nghị dùng mới | Rủi ro bảo mật; bài học duy trì OSS [S31] |

### 1.2 Database, vận hành và quản lý công việc

| Sản phẩm | Định vị, giá | AI/agent/MCP | Dữ liệu, quyền, mạnh/yếu |
|---|---|---|---|
| **NocoDB** | Airtable alt; Community self-host free; cloud Plus 12, Business 24, Scale 45 USD/seat/tháng [S25] | MCP 200+ tool; AI fields; AI agents cloud-only, không có self-host [S25] | Self-host DB, API/CSV; 35.000+ công ty dùng CE [S25]; $11M seed 2022 thứ cấp [S26]. Yếu: thiếu wiki/fact, agent không self-host |
| **Baserow** | Airtable alt + agent builder; Premium 10, Advanced 18 USD/user/tháng; self-host trả phí tương đương [S27] | Agent builder beta: trigger, MCP, human approval, agent permissions; MCP 75+ tool [S27] | Self-host DB, API/export; $5,1M seed 2022 [S27]. Yếu: beta, database-centric, agent self-host chưa rõ |
| **Teable** | Database kiểu Airtable; Pro 13,33 USD (gốc 24), Business 20 USD (gốc 36)/seat/tháng trả năm [S28] | AI field, AI chat, IM Bot Slack/Telegram CRUD; credits theo seat [S28] | Self-host/cloud, API/export; authority matrix, SSO. Yếu: credit, không provenance; funding mâu thuẫn [S28] |
| **Huly** | All-in-one chat/PM/CRM/docs; self-host EPL-2.0 free; cloud 0, 19,99, 99,99, 399,99 USD/tháng [S29] | AI "TBD", không MCP/agent rõ ràng [S29] | Self-host vẫn chạy; hosted đã đóng, repo đóng băng, CBInsights ghi bị mua 9/2/2026 [S29] |
| **Plane** | PM + wiki; cloud Free tới 12 user, Pro 6, Business 13 USD/seat/tháng; self-host cùng giá từ 10 seat [S30] | Plane AI bằng credit; Plane Agent mặc định "read and propose", admin chọn hành động [S30] | Self-host/cloud; agent phân quyền, duyệt, workflow approval; 50.000+ team, $4M seed [S30]. Yếu: PM-centric |

### 1.3 Hạ tầng agent (không phải workspace thay Notion)

| Sản phẩm | Giá | AI/agent/MCP và approval | Vì sao liên quan |
|---|---|---|---|
| **Flowise** | Self-host free; cloud Starter 35, Pro 65 USD/tháng (thứ cấp, 8/10/2026) [S32] | Agentflow V2, Human Input node chờ duyệt/từ chối [S32] | Approval trong workflow; thiếu workspace, fact ledger; Workday mua 8/2025 thứ cấp [S33] |
| **Dify** | Community self-host free; cloud Professional 590, Team 1.590 USD/workspace/năm [S33] | Agent/workflow, Human Input node, MCP [S33] | "Đề xuất, người duyệt" nhưng không lưu tri thức; ~$30M pre-A thứ cấp [S33] |
| **n8n** | Self-host free; cloud Starter 20, Pro 50 EUR/tháng; Business 667 EUR/tháng chỉ self-host [S34] | AI agent node, tool, tích hợp rộng; kiểm soát ở workflow | Mạnh connector, yếu knowledge base/provenance [S34] |

`[assumption]` Factkeep nằm giữa workspace và hạ tầng agent, nơi Notion mở rộng nhanh nhất.

## 2. Notion, Notion Agents và Notion MCP làm chuẩn so sánh

| Tiêu chí | Notion 2026 | Ý nghĩa cho Factkeep `[assumption]` |
|---|---|---|
| Giá | Free, Plus 10, Business 20 USD/seat/tháng, Enterprise custom; 1.500 Standard + 500 Select credit/seat/tháng; thêm 10 USD/1.000 credit [S1][S2][S6] | Agent thuộc Business trở lên; người dùng cá nhân trả cho hướng AI có thể không cần |
| Agent 24h | Agent/Custom Agent chạy tới hơn 24 giờ, computer/browser use, Auto router, chạy theo lịch/trigger [S2][S3] | "Agent chạy nền" không còn là khác biệt; khác biệt là tin cậy và bằng chứng |
| Approval | Always ask; Review for me (mặc định, model riêng kiểm tra an toàn); Skip all; đọc không cần duyệt; Custom Agent có cài đặt riêng [S4] | Approval là table stakes; cơ hội nằm ở diff, nguồn, lịch sử quyết định |
| Verified pages | Verify trang ở Business/Enterprise, có thời hạn hoặc vô thời hạn; hết hạn báo owner; tick xanh [S5] | Xác thực cấp trang, không cấp khẳng định/fact |
| Connectors | 150+ MCP connection (HubSpot, Stripe, GitHub, Jira, Salesforce...); MCP server cho agent ngoài; memory sync; Skills API; admin thu hồi quyền [S2][S3][S9] | Connector là hào cạnh tranh thật; Factkeep 0.2 chưa có |
| API, export, lock-in | API, version history xuyên page/database có attribution, synced DB, cột permission; nhưng cloud-only [S3] | Notion không khóa cứng dữ liệu, nhưng vẫn là cloud; rời bỏ tốn công |
| Điểm yếu | Credit gây phản ứng, siết free; người dùng nói "trả tiền cho hướng mình không chọn"; thiếu client Linux; export/lock-in [S10][S11] | Điểm tựa cho sản phẩm own-data, giá phẳng, không credit AI |

`[estimate]` Notion công bố 100M+ người dùng [S7]; ARR 580-600 triệu USD năm 2026 và định giá 11 tỷ USD đầu 2026 là ước tính thứ ba, chưa xác nhận [S8].

## 3. "Open-source Notion Agent" đã có ai làm chưa?

`[researched]` Chưa tìm thấy sản phẩm nào tự định vị "open-source Notion Agent" với đủ agent teams, approval, provenance, own data, connector và self-host. Các mảnh đang được lắp rất nhanh.

| Mức gần | Sản phẩm | Đã có | Còn thiếu |
|---|---|---|---|
| 1 | Plane Agent | Đề xuất thay vì tự sửa, phân quyền admin, approval, self-host, workflow [S30] | Fact/kg, provenance, wiki sâu, own file |
| 1 | Baserow | Agent builder beta, human approval, agent permissions, MCP 75+ tool, self-host [S27] | Lớp docs/fact, agent trưởng thành, độ rõ self-host |
| 2 | Palimpsest | Claim-level, 7 quan hệ, trích dẫn, undo, approval gate, backend Notion/Markdown, Apache-2.0 [S38] | Agent team/org chart, MCP nhiều agent; repo nhỏ |
| 2 | Paperclip | MIT, self-host, agent teams/org chart, review/approval, ngân sách, 40+ app, rule Off/Ask/Allowed, Claude Code/Codex; 112.884 sao tự công bố [S37] | Knowledge base, fact ledger, provenance cấp claim; thiên coding task |
| 2 | Anytype | Local-first, AI Ally, MCP, native agent alpha [S17] | Approval, agent teams, connector chín muồi |
| 3 | AFFiNE, AppFlowy | MCP chính thức/cộng đồng, AI viết/tóm tắt, self-host [S15][S12] | Agent chạy nền, approval, provenance; AppFlowy self-host kẹt 1 seat |
| 3 | Outline, Docmost | Wiki self-host, AI Q&A, MCP, phân quyền, audit [S22][S23] | Agent đề xuất/duyệt, fact ledger |
| 3 | NocoDB, Teable | MCP 200+ tool, AI field/chat, agent trong chat; NocoDB agent cloud-only [S25][S28] | Knowledge/fact, approval, self-host agent |
| 4 | Flowise, Dify, n8n | Human-in-the-loop, MCP, connector mạnh [S32][S33][S34] | Workspace, quyền nội dung, lịch sử bằng chứng |
| 5 | Huly | Nền tảng tất cả trong một | AI TBD, hosted đã đóng [S29] |

## 4. Rào cản cạnh tranh và ai đang thắng ở self-hosted/own-data

- **Network effect.** `[researched]` Notion 100M+ người dùng [S7], 150+ MCP [S3], Skills/template. ChatGPT Space gom team, ChatGPT, agent "Dots" [S35]; Google định vị Workspace là "agentic workspace" [S39].
- **Connector/template.** `[researched]` Notion 150+ MCP [S3]; Baserow 75+ tool [S27]; NocoDB 200+ tool chủ yếu dữ liệu bảng [S25]; Outline 20+ integration [S22]. `[assumption]` Phải chọn nhóm người dùng hẹp và làm thật sâu.
- **Enterprise/compliance.** `[researched]` Outline SSO/SAML, audit [S22]; Plane approval, audit, private deployment [S30]; La Suite Docs được ZenDiS/DINUM hậu thuẫn [S36]. `[assumption]` Enterprise mua sự an tâm.
- **UX.** `[researched]` Logseq DB beta [S20], AppFlowy siết open-core [S13], Huly đóng hosted [S29], Focalboard bị bỏ [S31]. `[assumption]` Factkeep 0.2 build-from-source, chưa có package, chưa thể cạnh tranh UX đại chúng.
- **Giá và AI.** `[researched]` Giá seat OSS 0 đến 24 USD; AI credit ở Notion, Plane, Teable, Dify, Flowise [S1][S28][S30][S33]. NocoDB khóa AI agent khỏi self-host [S25]; AppFlowy khóa seat self-host [S13]. `[assumption]` Người mua self-host nhạy cảm với "miễn phí nửa vời".
- **Monetization OSS.** `[researched]` AppFlowy open-core gây tranh cãi [S13]; Huly đóng hosted [S29]; Focalboard không vá CVE [S31]; Paperclip MIT, Palimpsest Apache-2.0 [S37][S38]. `[assumption]` Open core thật, ranh giới rõ, không khóa dữ liệu hay quyền tự vận hành.

**Ai đang thắng.** `[researched]` Outline/Docmost thắng wiki tự host [S22][S23]; AppFlowy/AFFiNE docs+database [S12][S15]; SiYuan/Joplin/Anytype/Logseq PKM local-first [S17][S19][S20][S21]; NocoDB/Baserow/Teable database [S25][S27][S28]; Plane PM [S30]; La Suite Docs khu vực công [S36]. `[assumption]` Chưa ai thắng "agent team có bằng chứng trên dữ liệu của mình".

## 5. Sáu khoảng trống cho Factkeep

Ba nhãn: **open-source alternative** thay Notion theo tính năng, đông; **agent-native workspace** agent làm chính, người dùng giao việc/duyệt/kiểm bằng chứng, đang nóng; **second brain** PKM cá nhân, ít trả tiền team.

1. **Fact ledger có receipt.** `[researched]` Verified pages chỉ cấp trang [S5]; version history ghi ai sửa gì [S3]; người dùng phàn nàn export/lock-in [S10]. `[assumption]` Mỗi khẳng định cần nguồn, as-of, bản sửa mới thay vì ghi đè. Palimpsest chứng minh nhu cầu claim-level [S38] nhưng chưa có team/MCP. Khớp nhất với Factkeep.
2. **Agent teams có vai trò, duyệt, lịch sử quyết định.** `[researched]` Plane Agent đề xuất rồi chờ duyệt [S30]; Baserow có human approval và agent permissions [S27]; Paperclip có org chart, review stage, ngân sách [S37]. `[assumption]` Chưa ai ghép với fact ledger và dữ liệu file.
3. **Self-host trọn vẹn, không bẫy seat.** `[researched]` AppFlowy self-host 1 user, bị phản đối open-core [S13]; NocoDB AI agent không có ở self-host [S25]; Docmost/Outline khóa AI/MCP vào gói trả phí [S22][S23]; Huly đóng hosted [S29]. `[assumption]` Lợi thế cho solo builder, team kỹ thuật.
4. **Markdown/Git/SQLite thuộc người dùng.** `[researched]` SiYuan bán sync một lần $64 [S19]; Anytype self-host free [S17]; Joplin có server riêng [S21]; Logseq có sync self-host [S20]. `[assumption]` Họ chứng minh nhu cầu own-data nhưng thiếu agent team/connector. Factkeep nên chứng minh dữ liệu vẫn dùng được khi không có Factkeep, và agent nào cũng đọc được qua MCP.
5. **MCP hai chiều có quản trị ghi.** `[researched]` Outline, Docmost, NocoDB, AFFiNE, Baserow, Notion đều có MCP; AFFiNE cấp credential riêng theo client [S15]; Notion có admin thu hồi kết nối [S3]. `[assumption]` Ghi qua MCP phần lớn là "đọc/ghi" hoặc "bật/tắt", thiếu diff, nguồn, duyệt từng thay đổi. Cơ hội "MCP có biên bản".
6. **Khu vực công cần chủ quyền dữ liệu.** `[researched]` La Suite Docs được ZenDiS/DINUM hậu thuẫn [S36]; Docmost, Outline nhắm tổ chức, có SSO/audit [S22][S23]. `[assumption]` Hướng mở rộng sau private beta.

## 6. Category và từ ngữ

| Từ ngữ | Bằng chứng đang dùng | Trạng thái và khuyến nghị |
|---|---|---|
| "Open-source Notion alternative" | AppFlowy, AFFiNE, Docmost, La Suite Docs, BookStack [S15][S36] | Bão hòa; chỉ dùng SEO, trang so sánh |
| "AI workspace" | Tiêu đề ứng dụng Notion [S7] | Bão hòa, Notion chiếm; tránh làm nhãn chính |
| "Agent workspace" | Cloudflare OS, OpenAgents, Paperclip [S39][S37] | Mới, phân mảnh; dùng kèm "own-data / with receipts" |
| "Agentic workspace" | Google Workspace [S39] | Google định nghĩa; tránh |
| "Self-hosted AI workspace" | Odysseus, bản "ChatGPT/Claude tự host" [S40] | Mới, dễ bị hiểu là chatbot; dùng cho SEO |
| "Second brain" | Anytype, Notion, Obsidian [S17] | Bão hòa, consumer; dùng như use case |
| "Context layer" | Notion, vendor enterprise [S2][S40] | Bão hòa ở hạ tầng B2B; không dùng cho Factkeep 0.2 |
| "AI operating system" | Cloudflare OS, danh mục agent OS [S39][S40] | Mơ hồ, bão hòa; tránh |
| **Đề xuất** | "Agent workspace on facts you own" / "open-source agent workspace with receipts" | Còn trống tương đối `[assumption]`; giữ "open-source Notion alternative" như cầu nối SEO |

`[assumption]` Không đặt tên theo "Notion Agent": dễ nhầm thương hiệu và khiến khách so với sản phẩm có 150+ connector, 24 giờ chạy nền. Bán bằng chứng, quyền sở hữu dữ liệu, quyền tự vận hành.

## 7. Đã kiểm chứng, còn giả định, nguồn không tìm được

| Trạng thái | Nội dung |
|---|---|
| Đã kiểm chứng `[researched]` | Notion: giá, credit, agent 24h, 150+ MCP, approval, verified pages, version history [S1] đến [S7]. Giá và AI/MCP của 17 sản phẩm [S12] đến [S34]. Huly đóng hosted; AppFlowy open-core, self-host 1 seat; Focalboard không vá CVE [S29][S13][S31]. Paperclip, Palimpsest, Moryflow, Harnis tồn tại [S37][S38]. |
| Còn giả định `[estimate]` | ARR, định giá, người dùng Notion ngoài 100M [S8]. Funding các sản phẩm là nguồn thứ cấp [S14][S16][S18][S26][S27][S30][S33][S34]. "Chưa ai làm đủ năm năng lực" là kết luận từ tài liệu công khai, không phải khảo sát toàn thị trường. WTP của solo builder/team 2-50 chưa kiểm chứng. Khả năng Factkeep đáp ứng là giả định chiến lược. |
| Không tìm được / không thống nhất | Không có ARR hoặc người dùng chính thức cho AppFlowy, AFFiNE, Anytype, Outline, Docmost, NocoDB, Baserow, Teable, Huly, Joplin, Logseq, Flowise. Pricing Flowise không truy cập được, dùng nguồn thứ cấp 8/10/2026 [S32]; trang Dify bị cắt, số cloud lấy từ trang tiếng Trung [S33]. Funding Docmost mâu thuẫn: Tracxn ghi chưa gọi vốn, PitchBook ghi $100K accelerator 15/5/2025 [S24]; Teable cũng vậy [S28]. Chưa rõ Baserow agent builder có đủ trên self-host; Teable self-host có toàn bộ AI như cloud. Chưa có nguồn chính thức xác nhận thương vụ Huly [S29]. Chưa có số liệu độc lập về độ tin cậy, bảo mật, chi phí vận hành; chưa cài thử sản phẩm. |

## 8. Hàm ý và việc cần chủ sản phẩm quyết

`[assumption]` Giữ Factkeep ở **agent-native workspace cho dữ liệu của mình**, với ba bằng chứng trước khi gọi là "Notion Agent": (1) agent đề xuất có nguồn, as-of; (2) người/agent khác duyệt theo vai trò, có biên bản; (3) dữ liệu, lịch sử nằm trong Markdown/Git/SQLite và rời đi được. Chưa định vị "open-source Notion alternative" khi chưa đủ docs, database, permission, UX.

Cần chốt: (a) "agent team + fact ledger" hay "second brain cá nhân"; (b) self-host không khóa seat/agent và mô hình tiền; (c) mở connector/MCP sớm; (d) cạnh tranh Paperclip/Palimpsest hay ngách hẹp; (e) ngân sách, thời hạn 20 phỏng vấn.

## Nguồn (tất cả truy cập 01/01/2027)

- [S1] https://www.notion.com/pricing
- [S2] https://www.notion.com/blog/notion-ai-more-for-less
- [S3] https://www.notion.com/releases
- [S4] https://www.notion.com/help/choose-how-notion-agent-asks-for-your-approval
- [S5] https://www.notion.com/help/wikis-and-verified-pages
- [S6] https://www.notion.com/help/custom-agent-pricing
- [S7] https://play.google.com/store/apps/details?id=notion.id
- [S8] https://happierleads.com/companies/notion; https://settervc.com/company/notion
- [S9] https://www.thefinancestack.com/ai-finance/connectors/notion-mcp
- [S10] https://github.com/builderio/agent-native/blob/d5e4778cc49f40273b2368cf89854b6ea7fd8fd9/packages/docs/scripts/store-evidence/fieldwork/notion.md
- [S11] https://tech.yahoo.com/ai/deals/articles/notion-ai-pivot-alienating-users-154214032.html; https://tech.yahoo.com/ai/deals/articles/notion-confirms-itll-ai-token-060000326.html
- [S12] https://appflowy.com/pricing
- [S13] https://github.com/AppFlowy-IO/AppFlowy/issues/8779; https://github.com/AppFlowy-IO/AppFlowy-Cloud/issues/1595; https://hub.docker.com/r/mreza0100/appflowy-cloud-agpl
- [S14] https://parsers.vc/startup/appflowy.io/; https://pypi.org/project/appflowy-mcp-toolkit/0.4.0/
- [S15] https://affine.pro/pricing; https://affine.pro/mcp; https://affine.pro/solutions/knowledge-base
- [S16] https://slateindex.ai/brand/affine; https://news.aibase.com/ja/flash/732681304317046359
- [S17] https://anytype.io/pricing/; https://community.anytype.io/t/ai-agent-on-anytype-alpha-demo/30881/63; https://community.anytype.io/t/privacy-sovereignty-and-direction-what-the-anytype-code-the-balderton-thread-and-the-governance-structure-actually-tell-us/30996/5
- [S18] https://parsers.vc/startup/anytype.io/; https://community.anytype.io/t/balderton-capital-vcware-and-anytype-s-future/29542/13
- [S19] https://b3log.org/siyuan/en/pricing.html; https://apps.apple.com/be/app/siyuan/id1583226508
- [S20] https://logseq.io/page/e87c7359-51f7-44fe-87b3-4a0cd9f2dee3/695feeec-88be-4c5b-8bf2-572513c2f730
- [S21] https://joplinapp.org/plans/; https://github.com/laurent22/joplin/blob/77e5534084cbcf4c22b7f30fd78bbeeb3416bcef/readme/about/stats.md; https://zenodo.org/records/18573082
- [S22] https://www.getoutline.com/pricing; https://docs.getoutline.com/s/guide/doc/mcp-6j9jtENNKL
- [S23] https://docmost.com/pricing; https://www.docmost.com/blog/how-to-add-ai-to-your-internal-knowledge-base-4-approaches-for-2026/; https://docmost.com/blog/connect-wiki-to-claude-mcp/
- [S24] https://tracxn.com/d/companies/docmost/__ThS0GhzJkOcAWzL9byNvD09P6wB8wdz_ssLniSLjoHA; https://pitchbook.com/profiles/company/746796-25
- [S25] https://nocodb.com/pricing; https://nocodb.com/docs/mcp.md; https://product-feed.nocodb.com/docs/agents/ai-agents; https://nocodb.com/docs/self-hosting/FAQs
- [S26] https://leadiq.com/c/nocodb/6202fb6a867cb9e678480e01
- [S27] https://baserow.io/pricing; https://profiles.crustdata.com/company/baserow
- [S28] https://teable.ai/pricing; https://teable.ai/blog/new-pricing-more-ai-credits-save-44-yearly; https://pitchbook.com/profiles/company/903613-60; https://tracxn.com/d/companies/teable/__tnsQib0gNCe2-eJiIrQDNkmz5sD60laRHl81hykFCG0
- [S29] https://huly.io/pricing; https://github.com/hcengineering/platform/blob/main/README.md; https://github.com/hcengineering/platform/issues/11033; https://www.cbinsights.com/company/huly/financials
- [S30] https://plane.so/pricing; https://developers.plane.so/self-hosting/govern/plane-ai/ai-credits; https://plane.com/blog/plane-agent-can-do-virtually-anything; https://plane.so/blog/plane-raises-4m-seed
- [S31] https://vuldb.com/cve/CVE-2026-28736; https://github.com/officialjaware/focalboard-reborn/issues/242
- [S32] https://docs.flowiseai.com/tutorials/human-in-the-loop; https://docs.radmodules.dev/docs/modules/Flowise_CloudRun
- [S33] https://dify.ai/pricing; https://github.com/langgenius/dify/discussions/32561; https://dify.ai/zh/pricing/dify-enterprise; https://www.tamradar.com/funding-rounds/dify-series-pre-a-30m
- [S34] https://n8n.io/pricing; https://raw.githubusercontent.com/api-evangelist/n8n/refs/heads/main/plans/n8n-plans-pricing.yml; https://dealroom.co/api/marketmap-render?slug=venortech-agents-orchestration-landscape-2026&theme=light; https://www.tamradar.com/funding-rounds/dify-series-pre-a-30m
- [S35] https://www.zdnet.com/innovation/chatgpt-space-pages-slides-google-workspace-alternative/; https://forkast.news/openais-chatgpt-space-is-now-a-workplace-for-autonomous-agents/
- [S36] https://www.heise.de/en/news/Open-Source-instead-of-Google-Docs-or-Notion-La-Suite-Docs-5-0-0-released-11286151.html
- [S37] https://paperclip.ing/vs/notion-agents/
- [S38] https://github.com/takinoka/moryflow; https://pypi.org/project/palimpsest-notion/; https://pypi.org/project/harnis/1.12.0/
- [S39] https://www.phoronix.com/news/Cloudflare-OS; https://workspace.google.com/blog/product-announcements/introducing-the-gemini-agent-and-minis-in-google-workspace; https://github.com/xianyu110/openagents
- [S40] https://gigazine.net/amp/20260627-odysseus; https://www.quantexa.com/blog/why-ai-agents-need-a-context-layer-and-what-belongs-inside-it/; https://www.cdpinstitute.org/news/patterns/2026-09-14/; https://github.com/aai-labs/awesome-agent-operating-systems
