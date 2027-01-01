# Nghiên cứu thị trường: note app cho Mac + iPhone trong kỷ nguyên agent

> **Cập nhật 01/01/2027:** Báo cáo này là bối cảnh cho Phương án A (note app Mac/iPhone) và vẫn hữu ích cho người dùng, đối thủ, WTP và hệ sinh thái Apple. Khuyến nghị chính hiện tại là [Phương án B](../strategy/alternative-positioning-memo.md): open-source agent workspace + fact ledger; xem thêm [nghiên cứu open-source workspace](open-source-workspace.md), [agent team platforms](agent-team-platforms.md), [connectors/memory](connectors-memory-market.md).

**Ngày:** 31/12/2026. **Chế độ:** nghiên cứu web. **Chưa có phỏng vấn người dùng thật.** `[researched]` = bằng chứng công khai có link; `[assumption]` = suy luận cần kiểm chứng. Đây là tài liệu tổng hợp; bốn báo cáo gốc nằm cạnh file này: [đối thủ](competitor-landscape.md), [phân khúc và kênh](segments-and-channels.md), [hệ sinh thái Apple](apple-ecosystem.md), [sàng lọc tên](name-screening.md).

## 0. Tóm tắt điều hành

1. `[researched]` **Đây là một thị trường lớn, đông và đã bị agent hóa.** Notion đã có Agent chạy tới 24 giờ, duyệt nhiều mức, verified pages và MCP; Obsidian ra connector chính thức cho Claude, ChatGPT, Cursor, Copilot; Apple Notes có Markdown export, Shortcuts và Siri AI tạo/sửa note. "Có AI" hoặc "có MCP" không còn là khác biệt.
2. `[researched]` **Khác biệt còn lại là tin cậy.** Chưa đối thủ phổ thông nào làm fact-level provenance cho cá nhân: mỗi khẳng định có nguồn, ngày, phiên bản, người duyệt, và tự nói khi nguồn đổi. Notion làm ở cấp trang cho team; Tana có decision traces cho team; Reflect có citation trong chat; Obsidian, Bear, Apple Notes không có.
3. `[researched]` **Cầu trả tiền cá nhân rất hẹp.** Chỉ 2,9% người Mỹ trả cho ít nhất một dịch vụ AI lớn tính đến 4/2026; gần như tất cả gói cơ bản dưới 30 USD/tháng; retention 20-45%. Tiền dễ đến từ team hơn, nhưng team mua chậm và đòi hỏi nhiều.
4. `[assumption]` **Beachhead đúng là solo builder đã dùng agent hằng ngày**, không phải mọi solo builder. Expansion là AI adopters knowledge worker; monetization là team 2-50. Đây là giao của ba nhóm người dùng chủ sản phẩm nêu, không phải ba chiến dịch song song.
5. `[researched]` **Tên đẹp gần như đã bị chiếm.** Kept, Cairn, Tended, Tendril, Memini, Flyleaf, Skein, Weft, Tarn, Carrel đều đã là app note/AI hoặc sản phẩm phần mềm. Cần một tên coined, sở hữu được, và phải tra trademark trước khi công bố. Đề xuất theo báo cáo naming: **Kepcove** (top 1), Kepren (top 2), Kepnest (top 3), chờ luật sư xác nhận.
6. `[validated]` **Product truth chưa theo kịp định vị.** Factkeep 0.2 là fact ledger/agent workspace mã nguồn mở; desktop macOS là cửa sổ Tauri mở web app; mobile mới ở lab, chưa có iOS build, chưa có offline, chưa có package. Vision nói rõ "không phải notes editor". Muốn bán note app Mac/iPhone phải mở rộng sản phẩm, không chỉ đổi tên.

## 1. Những điều research phát hiện ngoài brief

- **Notion đã không còn là "note app tĩnh".** Notion 3.0 (18/9/2025) biến AI thành agent; bản 19/10/2026 cho agent chạy tới 24 giờ, có computer use, ba mức duyệt, "Review for me", credit 1.500 Standard + 500 Select mỗi seat/tháng, MCP và memory sync. Notion Business 20 USD/seat/tháng là gói có Agent; Plus 10 USD chỉ dùng thử AI. `[researched]` [Notion: Agents rebuilt](https://www.notion.com/blog/notion-ai-more-for-less), [Notion Pricing](https://www.notion.com/pricing).
- **Obsidian đã chọn con đường ngược lại và rất mạnh.** Không AI native, không tài khoản, không analytics; nhưng ngày 25/11/2026 ra Connectors cho Claude, ChatGPT, Cursor, GitHub Copilot, Grok Bot và nhiều agent, dựa trên `obsidian-skills` MIT. Khảo sát State of Obsidian 2026 (3.785 người): 2/5 dùng AI với vault, 1/5 dùng vault làm agent memory hoặc LLM wiki, 97% hài lòng. `[researched]` [Impress Watch](https://forest.watch.impress.co.jp/docs/news/2160294.html), [State of Obsidian 2026](https://obsidian.md/2026/).
- **Apple Notes đã lấp nhiều khoảng trống.** Năm 2026 có Markdown export, Shortcuts Create/Append, và ở iOS 27.3 Siri AI tạo/sửa/xóa note, thư mục, tag. Apple còn mở App Intents cho app bên thứ ba tham gia Siri. "AI tóm tắt ghi chú" không còn là lợi thế bền; lợi thế phải là sự thật, nguồn và phê duyệt. `[researched]` [9to5Mac](https://9to5mac.com/2026/12/15/apple-notes-adds-a-powerful-new-advantage-in-ios-27-3/), [Apple App Intents](https://developer.apple.com/news/?id=gdk2umrf).
- **AI memory là một nghĩa địa.** Mem, từng gọi 23,5 triệu USD do OpenAI dẫn vốn, có Agent, MCP và app ChatGPT, thông báo đóng cửa 15/1/2027 và phải hướng dẫn người dùng chuyển sang Apple Notes, Notion, Obsidian, Google Docs. Reflect chuyển sang bản Open local-first. Đây là bằng chứng mạnh cho "memory phải thuộc người dùng". `[researched]` [Mem shutdown](https://get.mem.ai/blog/mem-is-shutting-down).
- **Niềm tin đang bị thử.** Notion xác nhận sự cố nhà cung cấp AI Fireworks ngày 3/11/2026 làm lộ transcript của dưới 1% workspace. Khảo sát 1.000 người làm toàn thời gian: 19% dùng AI ghi chú họp; lo ngại thiếu chính xác 48%, riêng tư 46%, an toàn dữ liệu 42%. `[researched]` [Notion advisory](https://www.notion.com/security/advisories/security-incident-involving-a-third-party-ai-vendor), [Software Finder](https://softwarefinder.com/resources/ai-note-taking-tools).
- **Tên là một bài toán riêng, không phải chi tiết.** Gần như mọi tên đẹp trong không gian note/memory đã có chủ: Kept.do là app AI iPhone+Mac có notes/tasks/MCP; Cairn.ink là memory map cho AI; Tended có symptom tracker và trademark class 42; Tendril có notes app; Memini có AI memory; Flyleaf, Skein, Weft, Tarn, Carrel, Stoa, Endpaper đều là app note/AI. `[researched]` xem [name-screening.md](name-screening.md).

## 2. Bản đồ thị trường

Quy mô note app toàn cầu bị ước lượng rất khác nhau: 0,8 tỷ, 1,95 tỷ và 11,02 tỷ USD cho cùng năm 2025-2026, tùy định nghĩa. Chỉ nên dùng hướng tăng trưởng, không dùng con số tuyệt đối để định giá. `[researched]` [Research and Markets](https://www.researchandmarkets.com/reports/5790688/note-taking-app-market-report), [GII](https://www.giiresearch.com/report/ires2157667-note-taking-app-market-global-forecast.html).

| Tầng | Đại diện | Giá tham chiếu (31/12/2026) | Thế trận |
|---|---|---|---|
| All-in-one workspace | Notion, Evernote, OneNote | Notion Plus 10, Business 20 USD/seat/tháng (năm) | Notion dẫn đầu; agent và MCP đã mạnh; lock-in và credit là điểm yếu |
| Local-first PKM | Obsidian, Logseq, Anytype, Joplin | Obsidian free; Sync 4 USD/tháng; Publish 8 USD/tháng | Obsidian dẫn đầu; connector cho mọi agent; không AI native; plugin ecosystem 8.000+ |
| Apple-native | Apple Notes, Bear, Craft, Agenda, Ulysses | Apple Notes 0; Bear 39,99 USD/năm; Craft ~96 USD/năm; Agenda 34,99-39,99 USD/năm | Apple Notes là mặc định; Bear/Craft/Agenda cạnh tranh bằng chất lượng native |
| Networked thought | Tana, Capacities, Reflect, Heptabase, Mem | Tana Pro 15-19 USD/tháng; Capacities 11,99 USD/tháng; Heptabase 11,99-71,99 USD/tháng | Tana tách sản phẩm; Reflect Open; Mem đóng cửa; thị trường đang hợp nhất |
| AI meeting/capture | Granola, Fathom, Otter, Notion Notetaker | Granola Business 14 USD; Fathom 15-25 USD; Otter 16,99-30 USD | Cạnh tranh vốn gay gắt; meeting là bẫy nếu chỉ làm summary |
| AI-native notes/memory mới | Saner, Mem, local-first AI notes, Claude/ChatGPT memory | 0-30 USD/tháng | Đông, nhiều cái chết yểu; chưa ai sở hữu "trust layer" |

Nguồn giá chi tiết trong [competitor-landscape.md](competitor-landscape.md).

## 3. Ba thế lực chi phối

### Notion: agent mạnh, nhưng là agent trong workspace của Notion

Notion có lợi thế network effect, database, template, cộng tác và hơn 100 triệu người dùng. Agent của họ đã làm được việc dài hơi, có duyệt, có MCP, có memory. Điểm yếu là AI gắn với workspace, giá Business 20 USD/seat/tháng, credit khó đoán, dữ liệu nằm trên cloud và free tier bị siết. Một bộ phận người dùng phản ứng vì bị đẩy sang AI và phải trả thêm. `[researched]` [Notion](https://www.notion.com/), [Fast Company](https://tech.yahoo.com/ai/deals/articles/notion-ai-pivot-alienating-users-154214032.html).

Hàm ý: không đánh Notion bằng "nhiều tính năng hơn". Đánh bằng nơi Notion yếu: dữ liệu thuộc người dùng, file mở, agent nào cũng dùng được, phê duyệt và nguồn ở cấp sự thật.

### Obsidian: local-first mạnh, nhưng tự làm agent là DIY

Obsidian giữ được người dùng vì file Markdown, offline, plugin, quyền sở hữu và không bị AI ép buộc. Nhưng người dùng phải tự nối Claude Code/Codex/Cursor, tự viết skill, tự dựng sync; mobile chậm; không có lớp duyệt và provenance cấp fact. Connectors mới làm việc nối agent dễ hơn, nhưng càng chứng minh "agent đọc được note" đã thành hàng hóa. `[researched]` [State of Obsidian 2026](https://obsidian.md/2026/), [Obsidian Connectors](https://forest.watch.impress.co.jp/docs/news/2160294.html).

Hàm ý: sản phẩm phải hơn "Obsidian + plugin AI": ít cấu hình, capture tốt trên Apple, và đặc biệt là lớp tin cậy.

### Apple Notes: mặc định không thể đánh bại, nhưng có thể bổ sung

Apple Notes miễn phí, có mặt trên hệ sinh thái hơn 2,5 tỷ thiết bị Apple, mạnh ở capture, Spotlight, chia sẻ, Apple Pencil. Apple không công bố số người dùng Notes. Năm 2026 Apple thêm Markdown export, Shortcuts, Siri AI sửa note. Nhưng Apple Notes không có API mở, không backlink/graph, không agent ghi có duyệt, không provenance. `[researched]` [Apple Notes guide](https://support.apple.com/en-kz/guide/notes/toc/4.11), [Apple Intelligence](https://support.apple.com/en-mo/guide/iphone/iph59143007d/ios), [Notebookcheck](https://www.notebookcheck.net/Your-second-brain-Obsidian-Notion-and-who-lets-the-AI-in.1351962.0.html).

Hàm ý: không hứa "thay Apple Notes". Hứa "một nơi đáng tin hơn cho những gì bạn cần nhớ, vẫn là file của bạn, và agent làm được việc mà Apple Notes không làm".

## 4. Agent: đâu là table stakes, đâu là khác biệt

`[researched]` Bảng đầy đủ trong [competitor-landscape.md](competitor-landscape.md). Tóm tắt:

| Năng lực | Notion | Tana | Obsidian | Bear/Agenda | Apple Notes | Factkeep hiện tại |
|---|---|---|---|---|---|---|
| Agent ghi/sửa note | Có | Có | Qua agent ngoài | Qua MCP/CLI | Không | Có, qua CLI/MCP/server |
| Duyệt thay đổi | 3 mức, Review for me | Agent hỏi trước | Phụ thuộc client | Bear hỏi trước; Agenda chặn xóa | Không | Có; agent chỉ đề xuất, người duyệt |
| Nguồn/provenance | Verified pages cấp trang, version history | Decision traces (team) | Không | Không | Không | Fact-level: nguồn, as-of, lịch sử, stale |
| File local / memory thuộc người dùng | Cloud | Cloud | Có | iCloud/DB | Apple DB | Có, Markdown/Git/SQLite; server cũng được |
| Agent-agnostic | MCP 150+ | BYO agent, MCP | Connectors mọi agent | MCP (Mac) | App Intents, hạn chế | MCP/CLI, bring your own agent |
| Multi-agent, phân quyền | Có, Custom Agents | Có | Không | Không | Không | Có, role/space/task, đang sớm |

**Kết luận:** "agent đọc/ghi note" là table stakes cuối 2026. Khác biệt còn lại là **fact-level truth + approval + portability + agent-agnostic + native Apple**. Đây đúng là tài sản Factkeep đã có, nhưng nó chưa được đóng gói thành trải nghiệm note app.

## 5. Người dùng, nỗi đau và mức trả tiền

### Ba phân khúc

| Phân khúc | Họ là ai | Nỗi đau chính | Mua vì | Từ chối vì |
|---|---|---|---|---|
| Solo builders dùng agent | Indie hacker, freelancer, consultant, creator một người, Mac + iPhone, trả tiền cho ChatGPT/Claude, dùng Claude Code/Codex/Cursor | Ghi chú rải rác; agent không biết ngữ cảnh; phải dán lại; sợ mất việc do agent; ghét subscription | Agent đọc được note thật; giữ corrections; nhanh trên Mac; sở hữu dữ liệu | "Đã có Obsidian/Apple Notes"; sợ app thứ 6; UI chưa native |
| AI adopters | Knowledge worker dùng AI hằng ngày: consultant, researcher, operator, founder, marketer | AI không nhớ ngữ cảnh; phải re-explain; không tin điều AI viết; dữ liệu riêng tư | AI nhớ, có nguồn, có lịch sử, private, không khóa vào một app | AI bloat; "ChatGPT đã nhớ rồi"; không muốn thêm silo |
| Teams 2-50 | Agency, studio, startup, research team | Shared memory thiếu trách nhiệm; agent sửa khó kiểm soát; handoff; phụ thuộc một người | Duyệt được, audit được, phân quyền, giảm phụ thuộc chat | Change management; thiếu SSO/SOC2; giá; rủi ro AI |

Nguồn và 20 trích dẫn tiếng Anh trong [segments-and-channels.md](segments-and-channels.md).

### Nỗi đau bằng lời người dùng

- "Every time I try to use a new tool, I end up going back to Notes." (Hacker News, 25/07/2025) `[researched]` [link](https://news.ycombinator.com/item?id=44684247)
- "Claude hits a limit mid-task, I open Codex, and spend ten minutes re-explaining." (r/ClaudeCode, 05/10/2026) `[researched]` [link](https://www.reddit.com/comments/1wxyjn3/comment/pdz16c1/)
- "You need obsidian running somewhere for Claude to access it. You can't have your computer off." (r/ObsidianMD, 24/09/2026) `[researched]` [link](https://www.reddit.com/comments/1wp9kjz/comment/pbtjr6d/)
- "UNSAFE: Plan mode does NOT prevent Claude from making edits." (r/ClaudeAI, 11/11/2025) `[researched]` [link](https://www.reddit.com/r/ClaudeAI/comments/1ou9x6i/)
- "Activation energy to get a 3rd party AI approved in my org for compliance is enormous." (Hacker News, 31/01/2026) `[researched]` [link](https://news.ycombinator.com/item?id=46835507)
- "I wanted a clean, intuitive note-taking app. Instead, Craft is another convoluted, overengineered mess." (App Store, 19/11/2026) `[researched]` [link](https://apps.apple.com/us/app/craft-notes-docs-tasks/id1487937127)

### Mức trả tiền

- Chỉ 2,9% người tiêu dùng Mỹ trả cho ít nhất một dịch vụ generative AI lớn (4/2026); gần như tất cả gói cơ bản ≤30 USD/tháng; retention hằng năm 20-45%. `[researched]` [NBER 35953](https://www.nber.org/papers/w35953)
- Người dùng Apple trả 30-40 USD/năm cho app chỉn chu: Bear 39,99, Ulysses 39,99, Agenda 34,99-39,99; Craft ~96; Heptabase Premium 215-648. `[researched]` [Bear](https://bear.app/faq/features-and-price-of-bear-pro/), [Ulysses](https://ulysses.app/en/pricing/), [Agenda](https://apps.apple.com/us/app/agenda-notes-meets-calendar/id1287445660)
- Benchmark team: Notion Business 20 USD/seat, Granola Business 14, Fathom 15-25. `[researched]` [Granola](https://www.granola.ai/pricing), [Fathom](https://www.fathom.ai/pricing)
- Cảnh báo: credit đang bị người dùng mệt mỏi; "AI không giới hạn" biến thành credit. Đề xuất của research: giá phẳng cho prosumer, tránh credit; khoảng 8-10 USD/tháng hoặc 79-99 USD/năm; team 15-20 USD/seat/tháng. `[assumption]` để test, không phải giá chốt.

## 6. Khoảng trống và định vị

### Năm khoảng trống

1. **Sổ sự thật có bằng chứng cho cá nhân.** Fact-level provenance, lịch sử, stale detection. Notion verified pages cấp trang cho team; Tana decision traces cho team; chưa ai làm cấp fact cho cá nhân. `[researched]`
2. **Agent ghi có duyệt và có lý do.** Mặc định hỏi, diff rõ, undo; không tự xóa. Notion làm tốt nhưng là consent an toàn, không phải bằng chứng; Obsidian/Bear/Reflect phụ thuộc client; Apple Notes không có. `[researched]`
3. **Local-first + Apple-native + agent.** Obsidian local nhưng DIY; Reflect Open còn sớm; Apple Notes không API mở; Bear/Agenda MCP chỉ Mac. Kết hợp cả ba là ô trống. `[researched]`
4. **Memory thuộc người dùng, không thuộc nhà cung cấp.** Mem đóng cửa; Notion giữ memory trong workspace; liên minh context của Nvidia/Microsoft/OpenAI/Notion thừa nhận chưa có chuẩn tương tác. File mở, export được, agent nào cũng đọc qua MCP. `[researched]`
5. **Giá phẳng, dễ đoán cho prosumer Apple.** Credit ở Notion/Craft/Heptabase/Capacities/Tana; người dùng nhạy giá; gói phẳng 49-99 USD/năm có thể thắng. `[assumption]`

### Định vị đề xuất

**Category:** "agent-tended notebook" (agentic notebook cho tệp công nghệ/GTM). Với người dùng Apple phổ thông, nói lợi ích: "the notebook that keeps itself current" hoặc "notes that stay true".

**Positioning statement:**

> Cho solo builders và team nhỏ dùng AI hằng ngày, **Kepcove** là cuốn sổ được agent chăm sóc: agent file, link và cập nhật ghi chú, còn bạn duyệt điều quan trọng. Khác với Notion, Obsidian hay chat AI, mỗi thay đổi đều có nguồn, có lịch sử, và file vẫn thuộc về bạn.

**Villain:** "the maintenance tax" (thuế bảo trì ghi chú) và "the trust gap" (khoảng trống tin cậy). Càng nhiều agent viết, càng nhiều ghi chú mục; càng nhiều chat, càng ít sự thật. Đây là nỗi đau chưa được đặt tên, không phải "thiếu app ghi chú".

**Hero:** solo builder / AI adopter / team nhỏ muốn nghĩ và làm, không muốn làm nhân viên bảo trì cho bộ não thứ hai.

**Câu chuyện 3 hồi:** (1) Inciting event: agent viết nhanh hơn bao giờ hết, nhưng mỗi câu trả lời lại nằm ở một nơi khác; (2) Obstacles: ghi chú cũ, nguồn đổi, agent sửa sai, không ai biết tin cái nào; (3) Resolution: agent đề xuất, người duyệt, nguồn và lịch sử ở lại, file vẫn của bạn.

**Điều không nên nói:** "second brain" (mòn), "all-in-one workspace" (Notion), "AI note taker" (Granola/Otter), "agentic meeting platform" (Tana), "AI-powered/copilot" (AI slop), "thay thế Apple Notes" (không đáng tin), "AI tự viết hết" (trái với approval).

## 7. Tên: bài học từ thị trường

`[researched]` Tên trong category đang bão hòa. Một số xung đột trực tiếp:

| Tên | Xung đột | Kết luận |
|---|---|---|
| Kept | kept.do là app AI cho iPhone+Mac, có notes/tasks/MCP; keptjournal.com; keptreminded.com; getkept.ae | Loại, trùng định vị trực tiếp |
| Cairn | Cairn.ink là memory map cho AI; Cairn App Store là second brain | Loại |
| Tended | Tended symptom tracker; Tended LLC trademark class 42; nhiều app | Loại |
| Tendril | Tendril notes app; công ty phần mềm | Loại |
| Memini | Memini AI memory/MCP; Memini học thuật | Loại |
| Flyleaf, Skein, Weft, Tarn, Carrel, Stoa, Endpaper | Đều là app note/AI hoặc sản phẩm gần | Loại |
| Factkeep | Trùng factkeep.io; nghe như database/compliance; Vision nói không phải notes editor | Không dùng làm brand note app |

**Kết luận:** cần tên coined, dễ nói, không sáo AI, có `.com` và có thể bảo hộ. Shortlist: **Kepcove** (keep + cove; #1, `.com/.app/.io/.ai/.so/.co/.md` trống, không app/web/nhãn hiệu trùng), **Kepren** (keep + renew; #2, `.com` đã thuộc đơn vị Tây Ban Nha từ 2021, còn `.app/.io/.ai/.md/.co/.so`), **Kepnest** (keep + nest; #3, trùng âm với KeepNest: Screenshot Organizer), **Kepfield** (fallback sạch, ít ấm). Chi tiết, điểm số, rủi ro pháp lý và tagline trong [name-screening.md](name-screening.md) và [brand strategy](../brand/name-and-brand-strategy.md). **Chưa công bố tên trước khi luật sư tra cứu trademark.**

## 8. Khoảng cách sản phẩm và điều kiện tiên quyết

| Điều kiện để nói "note app Mac/iPhone" | Factkeep hiện tại | Khoảng cách |
|---|---|---|
| App Mac native | Cửa sổ Tauri mở web app | Cần native capture, menu bar, hotkey, offline, UI native; hiện chỉ là webview |
| App iPhone | Chưa build iOS; mobile lab mới có Android web-shell; không offline | Cần Xcode, app iOS, TestFlight, capture/Share Sheet/App Intents |
| Editor & capture | Có page editor, capture; chưa phải editor đầy đủ; README nói không phải notes editor | Cần editor nhanh, Markdown/rich text, backlink, graph, import/export |
| Sync & offline | Server/web; mobile 1.0 không offline | Cần sync Mac/iPhone, offline read/write, xung đột |
| Import | Có folder/Obsidian; chưa có importer Apple Notes/Notion | Cần importer Apple Notes, Notion, Markdown |
| Agent & trust | Có fact ledger, duyệt, provenance, stale, MCP/CLI, roles | Đây là lợi thế; cần đóng gói thành trải nghiệm dễ hiểu, không cần terminal |
| Privacy/security | Không mã hóa; mọi người trong space đọc được; chưa có page-level walls | Cần mã hóa/private notes nếu bán cho cá nhân/team; ít nhất nói rõ |
| Distribution | Chưa có package; tự build; chưa có store account | Cần package, ký, App Store/Mac App Store hoặc direct, onboarding |
| Người dùng thật | Chưa có; chưa có agent thật chạy hết Start | Cần 10-20 phỏng vấn, 30-50 beta, 5 team pilot |

**Kết luận:** đây là một sản phẩm mới (note app surface) trên engine Factkeep, không phải bản rebrand của Factkeep 0.2. Không nên công bố "note app Mac/iPhone" trước khi có iOS TestFlight, capture/editor/import/offline đủ dùng.

## 9. Điều đã kiểm chứng và điều còn là giả định

| Đã kiểm chứng `[researched]` | Còn là giả định `[assumption]` |
|---|---|
| Notion Agent 24h, duyệt 3 mức, verified pages, credit, MCP; Obsidian Connectors; Apple Notes Siri AI/Markdown/Shortcuts | Người dùng Mac/iPhone trả tiền cho fact-level trust thay vì dùng free/DIY |
| NBER 2,9% trả AI, ≤30 USD/tháng, retention 20-45% | Mức giá 8-10 USD/tháng hoặc 79-99 USD/năm là đúng |
| Mem đóng cửa, Reflect Open, Notion Fireworks; nhu cầu memory portable | Người dùng đủ đau để đổi khỏi Apple Notes/Notion/Obsidian |
| 2/5 người Obsidian dùng AI, 1/5 dùng làm agent memory | Họ trả tiền cho lớp trust thay vì tự nối agent |
| Tên note/AI đã bão hòa; Kepcove chưa có app/web/nhãn hiệu trùng, 7 TLD trống; Kepren/Kepnest có rủi ro riêng | Kepcove có thể bảo hộ và giành được thiện cảm; cần legal xác nhận |
| Factkeep 0.2 có nền tảng trust layer, nhưng chưa có iOS, offline, package | Có thể ship note app Mac/iPhone trong 6-12 tháng mà không phá Vision hiện tại |

## 10. Nguồn chính

Tất cả truy cập 31/12/2026. Báo cáo gốc có đầy đủ nguồn; dưới đây là các nguồn quan trọng nhất.

- [Notion Pricing](https://www.notion.com/pricing)
- [Notion: Agents rebuilt to do more for less, 19/10/2026](https://www.notion.com/blog/notion-ai-more-for-less)
- [Notion 3.0 Agents, 18/9/2025](https://www.notion.com/releases/2025-09-18)
- [Notion 3.8, 13/10/2026](https://www.notion.com/releases/2026-10-13)
- [Notion security advisory: third-party AI vendor incident, 3/11/2026](https://www.notion.com/security/advisories/security-incident-involving-a-third-party-ai-vendor)
- [Obsidian Pricing](https://obsidian.md/pricing)
- [State of Obsidian 2026](https://obsidian.md/2026/)
- [Impress Watch: Obsidian Connectors, 30/11/2026](https://forest.watch.impress.co.jp/docs/news/2160294.html)
- [Apple Notes guide](https://support.apple.com/en-kz/guide/notes/toc/4.11)
- [Apple Intelligence in Notes](https://support.apple.com/en-mo/guide/iphone/iph59143007d/ios)
- [9to5Mac: Apple Notes and Siri AI, 15/12/2026](https://9to5mac.com/2026/12/15/apple-notes-adds-a-powerful-new-advantage-in-ios-27-3/)
- [Apple Developer: App Intents for Siri, 3/11/2026](https://developer.apple.com/news/?id=gdk2umrf)
- [NBER Working Paper 35953, 10/2026](https://www.nber.org/papers/w35953)
- [Mem is shutting down, 16/11/2026](https://get.mem.ai/blog/mem-is-shutting-down)
- [Reflect Open, 14/7/2026](https://reflect.app/blog/reflect-open)
- [Granola Pricing](https://www.granola.ai/pricing)
- [Fathom Pricing](https://www.fathom.ai/pricing)
- [Bear Pro price and web, 10/11/2026](https://blog.bear.app/2026/11/bear-web-is-almost-here-and-bear-pro-is-getting-a-new-price/)
- [Tana Pricing](https://tana.inc/pricing)
- [Heptabase Plans and pricing](https://support.heptabase.com/en/articles/12990121-plans-and-pricing)
- [Research and Markets: Note Taking App Market 2026](https://www.researchandmarkets.com/reports/5790688/note-taking-app-market-report)
- [Notion 100M users / 750M ARR, Inc.](https://www.inc.com/rebecca-deczynski/notions-ivan-zhao-takes-pride-in-his-product-and-is-betting-11-billion-that-good-design-matters/91428211)
- [SoftFinder: AI note-taking survey, 2026](https://softwarefinder.com/resources/ai-note-taking-tools)
- [Notability State of the Student 2026](https://www.tmcnet.com/usubmit/2026/12/09/10493695.htm)
