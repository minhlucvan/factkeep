# Bản đồ đối thủ và khoảng trống định vị note app 2025-2026

**Ngày truy cập mọi nguồn: 31/12/2026.** Giá là USD theo trang công bố. `[researched]` = có nguồn công khai; `[assumption]` = suy luận của analyst; `[estimate]` = số bên thứ ba, chưa được công ty xác nhận. Đây là nghiên cứu thị trường, không phải tuyên bố tính năng Factkeep đã ship.

## 0. Tóm tắt điều hành

- `[researched]` **Agent thành mặc định; tin cậy agent là khác biệt.** Notion 24 giờ + 3 mức duyệt [S3][S6]; Obsidian Connectors cho mọi agent (25/11/2026) [S19]. Notion có verified pages [S7], version history [S4]; Tana có decision traces [S42]; chưa ai có fact-level ledger cho cá nhân.
- `[researched]` **Giá hai cực; AI credit thay "unlimited".** Team: Notion Business 20 USD, Tana 15-19, Granola 14 [S1][S42][S54]; Apple: Bear 39,99/năm, Ulysses 39,99, Apple Notes 0 [S29][S34][S22]; credit: Notion 1.500+500, Tana 500-5.000, Heptabase 100-8.100 [S3][S39][S48]. 2,9% người Mỹ trả AI lớn (4/2026), gần như tất cả dưới 30 USD/tháng [S68].
- `[researched]` **2026 củng cố:** Mem đóng cửa 15/1/2027 [S51]; Fathom về Superhuman [S58]; Tana tách sản phẩm [S41]; Granola 1,5 tỷ USD [S55]; Otter vay 320M USD [S62].
- `[assumption]` **Cửa Factkeep:** ghi chú cá nhân Mac/iPhone, agent chỉ ghi khi có nguồn + người duyệt, local-first, memory thuộc người dùng; tránh đánh trực diện Notion/Obsidian/Apple Notes/meeting summary.

## 1. Bản đồ category và phân tầng thị trường

`[researched]` Thị trường note app ước 11,02 tỷ USD (2025) lên 13,3 tỷ USD (2026), CAGR 20,6% [S67].

`[researched]` Bản đồ gồm năm tầng: (1) workspace/all-in-one (Notion, Evernote, OneNote) bán seat + credit; (2) local-first PKM và networked thought (Obsidian, Logseq, Anytype, Tana, Capacities, Reflect, Heptabase, Mem, Roam) free + sync/credit, Obsidian dẫn đầu, Logseq DB beta, Mem đóng cửa, Reflect open source; (3) Apple-native (Apple Notes, Bear, Craft, Agenda, Ulysses) free + 30-100 USD/năm; (4) AI meeting/capture (Granola, Fathom, Otter, Notion Notetaker, Tana, Google Foresight, ElevenAI) 14-35 USD/seat, cạnh tranh vốn gay gắt nhất; (5) AI-native và cloud RAG (Mem, Saner, Gemini Notebook, ChatGPT Projects) freemium/credit, mạnh hỏi đáp, không lưu note [S1][S15][S29][S31][S33][S35][S36][S46][S51][S54][S20].

### Hồ sơ 10 đối thủ chính

| Đối thủ | Định vị và giá (31/12/2026) | Nền tảng | Agent/AI | Mạnh/Yếu | Dữ liệu, funding, revenue |
|---|---|---|---|---|---|
| **Notion** | AI workspace team + agent [S9]; Free, Plus 10, Business 20 USD/seat/tháng (năm); credit 1.500+500 [S1][S3] | Web, Mac/Win, iOS/Android [S10] | Agent 24h, MCP 150+, duyệt 3 mức, verified pages [S2][S3][S4][S6][S7] | Mạnh: network effect, DB. Yếu: credit, lock-in, free bị siết [S11] | 100M users, 62% Fortune 100 [S9]; tender 270M USD ở 11 tỷ [S8] |
| **Obsidian** | PKM local-first, 100% user-supported [S15][S19]; free, Sync 4, Publish 8 USD/tháng [S15] | Mac/Win/Linux, iOS/Android; không web app [S15][S18] | Không AI native; Connectors mọi agent ghi Markdown/Bases/Canvas [S19] | Mạnh: 8.000+ plugin, 97% hài lòng [S17][S18]. Yếu: không native AI, duyệt phụ thuộc client [S18] | Không công bố MAU; ước 1,5M MAU, 25M USD ARR [estimate] [S21] |
| **Apple Notes** | Ghi chú mặc định, 0 USD [S22] | Mac, iPhone, iPad [S22] | Apple Intelligence tóm tắt transcript; Markdown import thành rich text; không agent sửa; Shortcuts tạo/append [S22][S23][S20] | Mạnh: 2,5 tỷ thiết bị, mặc định, Siri/App Intents. Yếu: không API mở, không provenance [S26][S24][S25][S20] | Không có thống kê [S26] |
| **Bear** | Markdown Apple-first + web [S29]; core free, Pro 3,99/39,99 USD từ 24/11/2026 [S29] | Mac, iPhone, iPad, Web [S29] | CLI, Claude Connector, MCP; Claude hỏi trước khi sửa; note mã hóa khóa; macOS-only [S30] | Mạnh: thiết kế, Markdown, privacy. Yếu: agent qua MCP, không provenance [S30] | Không tìm thấy users/funding |
| **Tana** | Outliner PKM + Tana mới "agentic meeting platform" [S41]; Outliner Free/Plus 8/Pro 14 USD [S39]; Tana mới Free/Pro 15-19 USD, Business từ 30 [S42] | Outliner desktop+mobile; Tana mới Mac/Win/Linux [S39][S41] | Tana mới: BYO Claude/ChatGPT, MCP, decision traces, agent hỏi trước khi sửa [S40][S41][S42] | Mạnh: decision traces. Yếu: phức tạp, tách 2 sản phẩm, pivot lên team | Không tìm thấy users/funding |
| **Capacities** | PKM object, bootstrapped [S43][S45]; Free, Pro 11,99/119,88 USD, Believer từ 14,99/149,88, Plus top-up [S43][S44] | Web, Win, macOS, Linux, iOS, Android [S43] | AI chat, điền property, tóm tắt; REST API; remote MCP [S43] | Mạnh: bootstrapped, 6 nền tảng. Yếu: top-up, không provenance | Bootstrapped, không investor [S45] |
| **Reflect** | Reflect Open local-first, mã nguồn mở, Markdown, 14/7/2026 [S46]; Mac free, iPhone TestFlight [S46] | Mac + iPhone TestFlight; chưa web/iPad [S46] | AI chat có citation; key riêng; note private không gửi AI; MCP sửa bằng coding agent [S46][S47] | Mạnh: local Markdown, privacy, citation. Yếu: beta, không approval/provenance | Không tìm thấy users/funding |
| **Heptabase** | PKM trực quan [S48]; Pro 11,99/107,88, Premium 23,99/215,88, Premium+ 71,99/647,88 USD; credit 100/1.800/8.100 [S48] | Mac, Win, Linux, iOS, Android, web [S50] | AI Agent, AI Tutor; MCP/CLI; BYO key; on-demand chỉ tính khi sửa thành công [S48] | Mạnh: học sâu, BYO key. Yếu: credit đắt, niche, không provenance | Seed 1,7M USD; cash-flow dương [S49] |
| **Mem** | AI-first memory/notes [S51]; không bán gói mới, read-only 18/12/2026, tắt 15/1/2027 [S51] | Web, iOS, Mac, Windows [S77] | Mem Agent nhắn iMessage/WhatsApp/email/Slack; MCP [S51] | Mạnh: ý tưởng memory/agent sớm. Yếu: đóng cửa; bài học portability | Đóng cửa 16/11/2026 [S51] |
| **Granola** | AI notepad cho họp liên tục [S54][S55]; Basic 0, Business 14 USD/user/tháng, Enterprise từ 35 [S54] | Desktop Mac/Win, iOS, Android, Apple Watch [S54] | AI notes, chat, MCP/API, Agent Briefs [S54] | Mạnh: distribution, bot-free. Yếu: meeting-centric, không provenance | Định giá 1,5 tỷ USD 25/3/2026; Series C 125M [S55] |

**Đối thủ vệ tinh:** Craft (Apple-first + web; Plus 96 USD/năm [S31]); Agenda (free; Premium 34,99-39,99 USD/năm; MCP Mac, không xóa vĩnh viễn [S32][S33]); Ulysses (39,99 USD/năm; Siri AI 15/9/2026 [S34][S35]); Fathom (Team 15/19, Business 25/34 USD; thuộc Superhuman [S58][S59]); Otter (Pro 16,99/8,49, Business 30/24 USD; vay 320M USD [S61][S62]); Logseq (DB beta, MCP [S36]); Anytype (Pro 8 USD, không AI native [S37]); Google Foresight (Mac local-first [S57]).

## 2. Notion, Obsidian, Apple Notes: ba thế lực chi phối

**Notion.** `[researched]` 2.51 (13/5/2025) gộp AI không giới hạn vào Business [S12]; 3.0 (18/9/2025) thành Agents (hơn 20 phút, memory pages/databases, MCP đọc/ghi) [S2]; 3.8 (13/10/2026) thêm 150+ MCP, Skills API, version history [S4]; 19/10/2026 nâng 24 giờ, "Review for me", Auto router rẻ ~90%, credit 1.500+500 [S3]. Agent ở Business 20 USD/seat/tháng; free trần 5.000 block, 512 MB; người dùng phản ứng "trả tiền cho hướng bạn không chọn" [S1][S11].

**Obsidian.** `[researched]` Free; Sync 4, Publish 8 USD/tháng; 100% người dùng tài trợ [S15][S16]. Không AI [S19]. Connectors 25/11/2026 cho mọi agent; agent viết Markdown/Bases/Canvas, CLI/Headless [S19]. 8.000+ plugin/theme; 94% dùng plugin [S17][S18]. Khảo sát 2026: 85% desktop+mobile; 97% hài lòng; 2/5 dùng AI; 1/5 agent memory; hơn nửa AI user trung lập [S18]. 1,5M MAU, 25M USD ARR chỉ là ước tính [S21].

**Apple Notes.** `[researched]` 2,5 tỷ thiết bị Apple; không có thống kê [S26]. Apple Intelligence tóm tắt transcript [S22]; Markdown import thành rich text [S23]; không thư mục/định dạng mở/API, chỉ Shortcuts [S20]; không agent ghi/sửa/duyệt, không provenance. App ngoài đăng ký App Intents `createNote` cho Siri [S24]; Siri iOS 27 hội thoại nhiều lượt [S25]. `[assumption]` Cửa thành bộ nhớ Siri; Apple Notes vẫn mặc định, sàn 0 USD.

## 3. Agent ở đâu trong note app: ghi, sửa, duyệt, nguồn

`[researched]` Ranh giới là ai được ghi, ai duyệt, nguồn nào chống lưng, dữ liệu đi đâu.

| Sản phẩm | Ghi/sửa | Duyệt/undo | Nguồn/provenance | Local files, memory |
|---|---|---|---|---|
| **Notion** | Trang, database, hàng loạt [S2] | Always ask, Review for me (mặc định), Skip all; đọc không duyệt [S6]; version history [S4] | Verified pages cấp trang [S7]; không fact-level | Cloud; memory workspace; MCP [S3] |
| **Tana mới** | Context graph [S41] | Hỏi trước khi sửa; decision traces ở Business [S42]; revision ngữ nghĩa [S40] | Decision traces; revision [S40][S42] | Cloud; MCP |
| **Obsidian / Bear / Agenda** | Agent ngoài ghi file/note [S19][S30][S33] | Obsidian không native; Bear hỏi trước khi sửa; Agenda không xóa vĩnh viễn, note khóa ngoài tầm [S19][S30][S33] | Không; Agenda gửi dữ liệu cho nhà cung cấp AI [S33] | Local Markdown hoặc iCloud; MCP/CLI |
| **Reflect Open** | Chat + MCP sửa [S46][S47] | Không native; note private chặn AI [S46] | Citation trong chat [S46] | Local Markdown; iCloud/Git |
| **Apple Notes / Joplin** | Apple không agent, Shortcuts [S20]; Joplin ghi tắt mặc định [S20] | Joplin "không hỏi trước mỗi lần ghi" [S20] | Không | Apple DB; SQLite |

`[researched]` **Provenance:** Notion verified pages cấp trang [S7]; Tana revision/decision traces cấp team [S40][S42]; Reflect citation trong chat [S46]; các app còn lại không. Chưa ai có fact-level (nguồn, as-of, bản sửa) cho cá nhân.

`[researched]` **Approval:** Notion tốt nhất nhưng là consent/an toàn, không phải bằng chứng [S6]; Obsidian/Bear/Reflect duyệt phụ thuộc client [S19][S30][S46]; Joplin tắt ghi [S20]; Agenda chặn xóa vĩnh viễn nhưng không diff [S33]. 76% sinh viên không chia sẻ note cho AI, 60% do privacy (10/2026) [S70].

`[researched]` **Memory portable:** Mem đóng cửa, phải migrate [S51]. 7/12/2026, liên minh Nvidia/Microsoft/OpenAI/Notion chuẩn context agent; InfoQ nêu MCP, AGENTS.md, Agent Skills, Agent Plugins, Anthropic vắng mặt; Ivan Zhao: chưa có cách tốt bảo đảm tương tác [S74][S75]. `[assumption]` Memory chưa portable; lợi thế thuộc ai sở hữu file.

`[researched]` **Multi-agent, local files:** Notion nhiều Custom Agent [S3][S4]; Obsidian connector mọi agent [S19]; Tana BYO agent [S42]; chưa có chuẩn đề xuất/nguồn/duyệt. Local files: Obsidian/Reflect/Joplin/Logseq; cloud: Apple Notes/Notion/Bear/Craft/Capacities/Heptabase/Tana; Apple Notes không API mở [S20].

## 4. Kinh tế thị trường: ai trả tiền, bao nhiêu, vì sao rời đi

`[researched]` **Bốn mô hình giá.** Seat: Notion 10-20 USD, Tana 15-30, Granola 14-35, Fathom 15-34, Otter 16,99-30, Evernote 14,99-24,99 USD/người/tháng [S1][S42][S54][S59][S61][S66]. Credit: Notion 1.500+500, Tana 500-5.000, Heptabase 100-8.100, Craft 15/50, Capacities top-up [S3][S39][S48][S31][S44]. Storage: Anytype 1GB free/10GB 8 USD [S37]. Local-first free: Obsidian, Reflect Open Mac, Capacities, Apple Notes 0 USD [S15][S46][S45][S22].

`[researched]` **WTP hẹp.** NBER 35953: 2,9% người tiêu dùng Mỹ trả cho ít nhất một dịch vụ generative AI lớn (4/2026), gần như tất cả dưới 30 USD/tháng [S68]. Người dùng chịu trả 30-40 USD/năm cho app Apple-native, 96 USD/năm cho Craft, 215-648 USD/năm cho Heptabase Premium/Premium+ [S29][S34][S32][S31][S48]. `[assumption]` WTP 30-40 USD/năm có thật, nhưng credit đẩy lên 100-500 USD/năm và dễ vấp trần.

`[researched]` **Churn/switching: tín hiệu, chưa có số.** Notion siết free (5.000 block, 512MB), đẩy AI; một người dùng Reddit (6/12/2026) chuyển note sang Obsidian vì Notion bật lại AI [S11][S76]. Mem đóng cửa sau khi ra agent [S51]. Evernote thay gói, giá năm 99-249,99 USD [S66].

`[researched]` **Làn sóng giá:** 2025 Notion gộp AI không giới hạn [S12]; 2026 Notion chuyển credit [S3], Bear tăng lên 3,99/39,99 [S29], Reflect cho Mac miễn phí [S46], Tana mới bán Pro 15-19 USD [S42]. `[assumption]` Người dùng cá nhân thích free local + gói phẳng, tránh credit.

## 5. Năm khoảng trống định vị

1. **Sổ sự thật có bằng chứng ("notes with receipts").** Mỗi khẳng định có nguồn, as-of, bản sửa mới thay vì ghi đè; agent đề xuất, người duyệt. Bằng chứng: Notion verified pages cấp trang [S7], Tana decision traces [S42], Reflect citation [S46], Obsidian/Bear/Apple Notes không có [S20]; "AI slop" là từ của năm 2025 [S71]. Làm lớp tin cậy cho cá nhân, import/export Apple Notes, Markdown.
2. **Agent ghi có duyệt, có lý do.** Mặc định hỏi, diff rõ, undo, đề xuất kèm nguồn. Bằng chứng: Notion 3 mức [S6], Tana agent commit đề xuất [S40], Agenda chặn xóa [S33], Joplin tắt ghi [S20], Obsidian phụ thuộc client [S19].
3. **Local-first + Apple-native + agent.** Obsidian 85% desktop+mobile, macOS dùng AI nhiều nhất [S18]; Apple mở App Intents/Siri [S24][S25]; nhưng Apple Notes không API/định dạng mở [S20], Reflect Open thiếu web/iPad [S46], Bear MCP macOS-only [S30], Agenda MCP Mac-only [S33].
4. **Memory thuộc người dùng.** Ledger export được, agent nào cũng đọc qua MCP, đồng bộ iCloud/Git. Bằng chứng: Mem đóng cửa [S51]; liên minh Nvidia/Microsoft/OpenAI/Notion thừa nhận context chưa tương tác tốt [S74][S75]; Notion giữ memory trong workspace [S3]; 1/5 người dùng Obsidian dùng vault làm agent memory [S18].
5. **Giá phẳng, miễn phí phần local.** Core + local free, trả phẳng cho sync + agent hoặc BYO key; tránh credit. Bằng chứng: NBER 2,9% trả AI, đa số dưới 30 USD/tháng [S68]; credit ở Notion/Craft/Heptabase/Capacities/Tana [S3][S31][S48][S44][S39]; giá neo 30-40 USD/năm [S29][S34][S32]; Apple Notes 0 USD [S22]. `[assumption]` Gói 50-60 USD/năm có thể tốt hơn 15-25 USD/tháng dạng credit.

`[researched]` **Meeting là bẫy:** Granola 1,5 tỷ USD, Notion Notetaker, Fathom-Superhuman, Otter 320M USD [S55][S5][S58][S62]. Chỉ nên làm đầu vào cho sổ sự thật.

**Cái khó đánh:** Notion (network effect, database, 100M users, >50% YC, 62% Fortune 100, MCP 150+ tool, free plan [S9][S4][S1]); Obsidian (8.000+ plugin, 94% dùng plugin, file local free, 97% hài lòng, 100% user-supported [S17][S18][S16]); Apple Notes (mặc định, 0 USD, 2,5 tỷ thiết bị, Siri/App Intents [S26][S24][S25]); meeting capture (vốn Granola/Notion/Otter). `[assumption]` Factkeep nên làm lớp tin cậy, duyệt, bộ nhớ di động nằm giữa chúng.

## 6. Hàm ý cho tên và định vị

`[researched]` Từ đã bị chiếm: "workspace" (Notion [S9]); "second brain" bị mài mòn [S72][S20]; "everything app" (Anytype [S37]); "AI note taker" (Granola/Otter/Notion Notetaker [S54][S61][S5]); "agentic meeting platform" (Tana [S41]); "AI slop" là từ của năm 2025 [S71].

`[assumption]` **Category:** "agentic notebook" cho tệp công nghệ/GTM; với người dùng Apple, nói lợi ích "ghi chú luôn biết mình dựa vào đâu" / "notes that stay true". Định vị: *"The agentic notebook for Mac and iPhone: AI can write, but only what your sources support, and only when you approve."* Tiếng Việt: *"Sổ ghi chú có bằng chứng: agent được ghi, nhưng mỗi điều nó viết đều có nguồn và người duyệt."*

`[assumption]` **Tên:** giữ Factkeep (khớp "fact" + "keep"). Tagline: "Notes that stay true", "Every note has a receipt". Tránh: "second brain", "AI workspace", "all-in-one", "everything app", "AI-powered", "copilot", "memory" không kèm "yours", "revolutionary/10x", ngôn từ gợi "AI tự viết hộ". Kiểm chứng: 10-15 phỏng vấn người dùng Apple Notes; test "receipts"; đo ý định trả 49-59 USD/năm.

## 7. Đã kiểm chứng, còn là giả định, và nguồn không tìm được

| Điều đã kiểm chứng `[researched]` | Điều còn là giả định `[assumption]` |
|---|---|
| Notion: giá, credit, agent 24h, duyệt 3 mức, verified pages, version history, phản ứng [S1][S3][S4][S6][S7][S11] | Người dùng Mac/iPhone sẵn sàng trả cho "bằng chứng" và duyệt từng thay đổi |
| Obsidian: giá, không AI native, connector, 8.000+ plugin, 97% hài lòng, 2/5 dùng AI [S15][S19][S17][S18] | Agent + local-first + iPhone quan trọng hơn "AI mạnh hơn" |
| Apple: Apple Intelligence tóm tắt, Markdown import, không API mở, App Intents/Siri [S22][S23][S20][S24][S25] | Apple cho phép và người dùng đủ tin dùng app ngoài làm "bộ nhớ" |
| Bear/Agenda/Ulysses/Reflect/Tana/Mem/Fathom: các thay đổi 2026 [S29][S30][S33][S35][S46][S41][S51][S58] | Prosumer thích giá phẳng 49-59 USD/năm hơn credit 15-25 USD/tháng |
| Credit chuẩn; chi trả hẹp NBER 2,9%; liên minh context mới [S3][S39][S48][S31][S44][S68][S74] | "Agentic notebook" là category người dùng tự tìm; Notion/Obsidian/Apple khó copy fact ledger 12-18 tháng |

**Nguồn không tìm được (31/12/2026):** số người dùng Apple Notes chính thức [S26]; MAU/doanh thu chính thức của Obsidian [S21]; ARR/users chính thức của Granola [S55]; ARR chính thức của Notion (chỉ ước tính 580M USD [S14]); ARR chính thức của Fathom (chỉ 30M+ USD [S60]); users/funding của Tana, Capacities, Reflect; churn; adoption Notion Agent; điều khoản Superhuman-Fathom; lý do Mem đóng cửa; WTP riêng cho người dùng Apple.

## Nguồn

Tất cả truy cập 31/12/2026.

- [S1] Notion Pricing. https://www.notion.com/pricing
- [S2] Notion 3.0 Agents, 18/9/2025. https://www.notion.com/releases/2025-09-18
- [S3] Notion, Agents rebuilt to do more for less, 19/10/2026. https://www.notion.com/blog/notion-ai-more-for-less
- [S4] Notion 3.8, 13/10/2026. https://www.notion.com/releases/2026-10-13
- [S5] Notion Notetaker, 1/12/2026. https://www.notion.com/releases/2026-12-01
- [S6] Notion Help, Agent approval. https://www.notion.com/help/choose-how-notion-agent-asks-for-your-approval
- [S7] Notion Help, Verified pages. https://www.notion.com/help/wikis-and-verified-pages
- [S8] Notion, Tender 270M USD, 26/1/2026. https://www.notion.com/blog/gic-sequoia-index-purchase-notion-shares
- [S9] Notion homepage. https://www.notion.com/
- [S10] Notion download. https://www.notion.com/download
- [S11] Fast Company/Yahoo, Notion AI backlash. https://tech.yahoo.com/ai/deals/articles/notion-ai-pivot-alienating-users-154214032.html
- [S12] Notion 2.51, 13/5/2025. https://www.notion.com/releases/2025-05-13
- [S14] Happierleads, Notion ARR estimate 580M USD, 14/6/2026. https://happierleads.com/companies/notion
- [S15] Obsidian Pricing. https://obsidian.md/pricing
- [S16] Obsidian About. https://obsidian.md/about
- [S17] Obsidian October 2026. https://obsidian.md/blog/2026-obsidian-october/
- [S18] State of Obsidian 2026. https://obsidian.md/2026/
- [S19] Impress Watch, Obsidian Connectors, 30/11/2026. https://forest.watch.impress.co.jp/docs/news/2160294.html
- [S20] Notebookcheck, Your second brain, 31/7/2026. https://www.notebookcheck.net/Your-second-brain-Obsidian-Notion-and-who-lets-the-AI-in.1351962.0.html
- [S21] TACIT/LinkedIn, ước tính Obsidian. https://www.linkedin.com/posts/trytacit_knowledgemanagement-localfirst-obsidian-activity-7510730583560499200-w1u9
- [S22] Apple Support, Apple Intelligence in Notes. https://support.apple.com/en-mo/guide/iphone/iph59143007d/ios
- [S23] Apple Support, Import notes/Markdown, 2/4/2026. https://support.apple.com/en-us/102223
- [S24] Apple Developer, createNote schema. https://developer.apple.com/documentation/appintents/appschema/notesintent/createnote
- [S25] Apple Developer, WWDC26 Apple Intelligence Group Lab. https://developer.apple.com/videos/play/wwdc2026/8011/
- [S26] Youpomme, Apple Notes, 2,5 tỷ thiết bị. https://www.youpomme.com/astuces-ingenieuses-pour-maitriser-apple-notes-comme-un-pro/
- [S29] Bear Blog, Bear Web and new price, 10/11/2026. https://blog.bear.app/2026/11/bear-web-is-almost-here-and-bear-pro-is-getting-a-new-price/
- [S30] Bear, MCP Server, Claude Connector, CLI. https://bear.app/faq/command-line-interface/
- [S31] Craft Help, Plans and Pricing. https://support.craft.do/en/account-and-subscription/subscription-plans/plans-and-pricing
- [S32] Agenda, App Store. https://apps.apple.com/us/app/agenda-%E5%BD%93%E7%AC%94%E8%AE%B0%E9%81%87%E8%A7%81%E6%97%A5%E5%8E%86/id1287445660
- [S33] Agenda for AI agents, MCP. https://agenda.com/ai-agents/
- [S34] Ulysses Pricing. https://ulysses.app/en/pricing/
- [S35] 9to5Mac, Ulysses Siri AI, 15/9/2026. https://9to5mac.com/2026/09/15/ulysses-gets-siri-ai-support-customizable-toolbars-project-templates-more/
- [S36] Bellingcat Toolkit, Logseq. https://bellingcat.gitbook.io/toolkit/more/all-tools/logseq
- [S37] ToolChase, Anytype review, 11/2026. https://toolchase.com/tool/anytype/
- [S39] Tana Outliner Pricing. https://outliner.tana.inc/pricing
- [S40] Tana Current March 2026, 31/3/2026. https://outliner.tana.inc/blog/tana-current-march-2026
- [S41] Tana homepage. https://tana.inc/
- [S42] Tana Pricing. https://tana.inc/pricing
- [S43] Capacities Facts, 5/10/2026. https://capacities.io/about/facts
- [S44] Capacities release 69. https://capacities.io/whats-new/release-69
- [S45] Capacities Believer, bootstrapped. https://capacities.io/believer
- [S46] Reflect Open, 14/7/2026. https://reflect.app/blog/reflect-open
- [S47] Reflect, coding agents, 28/4/2026. https://reflect.app/blog/edit-notes-with-coding-agents
- [S48] Heptabase Plans and pricing, 4/11/2026. https://support.heptabase.com/en/articles/12990121-plans-and-pricing
- [S49] Heptabase, How sustainable. https://support.heptabase.com/en/articles/10364279-how-sustainable-is-heptabase-can-i-easily-export-my-data-and-move-on
- [S50] Heptabase Download. https://heptabase.com/download
- [S51] Mem is shutting down, 16/11/2026. https://get.mem.ai/blog/mem-is-shutting-down
- [S54] Granola Pricing. https://www.granola.ai/pricing
- [S55] StockAnalysis, Granola, 30/12/2026. https://stockanalysis.com/private/granola/
- [S57] TechCrunch, Google local-first Granola competitor, 8/10/2026. https://techcrunch.com/2026/10/08/google-releases-a-new-local-first-granola-competitor/
- [S58] Fathom, now part of Superhuman, 14/9/2026. https://www.fathom.ai/superhuman
- [S59] mefmobile, AI meeting assistants pricing, 11/2026. https://mefmobile.org/free-vs-paid-ai-meeting-assistants-for-sales-calls-when-upgrading-is-worth-it/
- [S60] Nathan Latka/LinkedIn, Fathom ARR, 4/2026. https://www.linkedin.com/posts/nathanlatka_superhuman-acquired-note-taking-app-fathomai-activity-7505313056990867457-Zew5
- [S61] Otter.ai Pricing. https://otter.ai/pricing
- [S62] Business Model Analyst, Otter 320M USD fund, 16/11/2026. https://businessmodelanalyst.com/otter-ai-320-million-customer-value-fund-cohorts/
- [S66] Evernote Help, Starter and Advanced, 22/10/2026. https://help.evernote.com/hc/en-us/articles/46317642175763-Discontinuing-Evernote-Personal-Professional-Introducing-Starter-Advanced-FAQ
- [S67] Research and Markets, Note Taking App Market 2026. https://www.researchandmarkets.com/reports/5790688/note-taking-app-market-report
- [S68] NBER Working Paper 35953, 2026. https://www.nber.org/papers/w35953
- [S70] Notability State of the Student 2026, 9/12/2026. https://www.tmcnet.com/usubmit/2026/12/09/10493695.htm
- [S71] ABC News, AI slop word of the year 2025, 25/11/2025. https://www.abc.net.au/news/2025-11-25/ai-slop-named-macquarie-dictionary-word-of-the-year-2025/106047682
- [S72] 36Kr, xóa second brain 7 năm. https://m.36kr.com/p/3371378101522951
- [S74] SiliconAfrica, AI agent interoperability consortium, 12/2026. https://siliconafrica.org/ai-agent-interoperability-consortium/
- [S75] InfoQ, Nvidia/Microsoft/OpenAI agent context alliance, 12/2026. https://www.infoq.cn/article/9difPfS5lKqh2oeP6yJP
- [S76] AutoBound, Notion to Obsidian, 6/12/2026. https://www.autobound.ai/companies/notion/signals/notion-user-is-actively-transferring-notes-to-obsidian-235b95ca
- [S77] Mem 2.0 Transition Guide. https://get.mem.ai/blog/mem-2-dot-0-transition-guide
