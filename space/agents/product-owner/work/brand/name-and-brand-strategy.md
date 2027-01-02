# Định vị, đặt tên và chiến lược thương hiệu: Kepcove

> **Cập nhật 01/01/2027:** Đây là Phương án A (note app Mac/iPhone) và **không còn là khuyến nghị chính**. Xem [Decision memo v2](../strategy/alternative-positioning-memo.md), [Positioning agent workspace](../strategy/agent-workspace-positioning.md) và [Brand strategy mới](brand-strategy-agent-workspace.md). Nghiên cứu naming mới phát hiện Factkeep trùng FactKeep Limited/factkeep.io/factkeep.com/repo cùng ngách; đề xuất **A'**: Kepcove là brand công khai duy nhất, rút Factkeep khỏi bề mặt công khai. Các câu "Kepcove app + Factkeep engine" trong tài liệu này bị thay thế.

**Ngày:** 31/12/2026. **Trạng thái:** đề xuất của product-owner cho chủ sản phẩm quyết, chưa được duyệt, chưa phải công bố. Tên **Kepcove** là khuyến nghị của báo cáo naming, đang chờ luật sư trademark xác nhận. Các nhãn: `[researched]` = bằng chứng công khai; `[assumption]` = giả định cần kiểm chứng; `[proposal]` = đề xuất thương hiệu.

Tài liệu liên quan: [nghiên cứu thị trường](../research/market-research.md), [sàng lọc tên](../research/name-screening.md), [GTM agent-power](../strategy/agent-power-gtm.md), [founder brief](../strategy/founder-brief.md).

Concept board minh họa hướng nhận diện (không phải thiết kế cuối): [kepcove-brand-board.png](kepcove-brand-board.png), [SVG](kepcove-brand-board.svg).

## 0. Quyết định tóm tắt

| Hạng mục | Đề xuất | Trạng thái |
|---|---|---|
| Tên app | **Kepcove** (đọc "KEP-kohv") | `[proposal]`, chờ legal/domain |
| Tên engine | **Factkeep** giữ nguyên cho open-source, CLI, MCP, fact layer | `[proposal]` |
| Kiến trúc | **Kepcove, built on Factkeep** (endorsed brand) | `[proposal]` |
| Category | **Agent-tended notebook** | `[proposal]` |
| Tagline chính | **Notes that keep their word.** | `[proposal]`, đã kiểm tra trùng sơ bộ |
| Product line | **The notebook that keeps itself current.** | `[proposal]` |
| Brand/campaign line | **A quiet cove for everything you want to keep.** | `[proposal]` |
| CTA | **Bring your notes. Bring your agent.** | `[proposal]` |
| Beachhead | Solo builders đã dùng agent hằng ngày, Mac + iPhone | `[assumption]` cần phỏng vấn |
| Cảm xúc mục tiêu | Calm confidence: biết cuốn sổ đang được giữ, không chỉ được lưu | `[proposal]` |
| Điều kiện trước launch | iOS TestFlight, capture/editor/import/offline, 20 phỏng vấn, 30-50 beta | `[proposal]` |

**Một câu:** Kepcove là cuốn sổ được agent chăm sóc: agent file, link và cập nhật, mỗi thay đổi có nguồn và chờ bạn duyệt, file vẫn thuộc về bạn.

## 1. Bối cảnh và ràng buộc

Chủ sản phẩm muốn một note app thế hệ mới cho người dùng Mac + iPhone, cạnh tranh Notion và Obsidian, rồi dùng agent power để chen vào thị phần của solo builders, AI adopters và teams. Đây là một hướng rõ ràng, nhưng nó va vào ba ràng buộc.

1. **Factkeep hiện không phải note app.** `[validated]` Vision ghi rõ "không phải notes editor"; README nói bản 0.2 là fact layer cho agent, tự build, chỉ dùng trên macOS. Desktop là cửa sổ Tauri mở web app; mobile mới ở lab, chưa có iOS, chưa offline, chưa có package. Mobile 1.0 được đề xuất là companion, không phải full editor. Vì vậy "note app Mac/iPhone" là một sản phẩm mới cần xây, không phải một rebrand.
2. **Tên Factkeep đã có xung đột.** `[researched]` Có sản phẩm FactKeep tại factkeep.io, "Verified knowledge infrastructure". Tên cũng nghe như database/compliance, không phải một cuốn sổ ấm áp cho người dùng Apple. Repo cũng ghi nhận rủi ro này.
3. **Category đã bão hòa tên và tính năng.** `[researched]` Notion Agents, Obsidian Connectors, Apple Notes Siri AI, Bear/Agenda MCP, Tana decision traces. Tên đẹp gần như đã có chủ: Kept, Cairn, Tended, Tendril, Memini, Flyleaf, Skein, Weft, Tarn, Carrel. Cạnh tranh bằng tên hoặc bằng "có AI" là không đủ.

**Kết luận:** giữ Factkeep làm tên engine/open-source, tạo một thương hiệu note app riêng. Đây là cách giữ tài sản kỹ thuật và cộng đồng developer, đồng thời có một cái tên ấm, ngắn, sở hữu được cho người dùng Mac/iPhone. Nếu chủ sản phẩm muốn một thương hiệu duy nhất, có thể đổi toàn bộ sang Kepcove sau, nhưng không nên làm ngay vì sẽ tốn kém và làm mất nhận diện open-source.

## 2. Vì sao cần tên mới, không chỉ đổi logo

Tên là hợp đồng đầu tiên với người dùng. "Factkeep" hứa một điều: giữ sự thật. Đó là một lời hứa đẹp cho engine, nhưng với người dùng Apple nó gợi một công cụ quản trị dữ liệu, không gợi một cuốn sổ họ muốn mở mỗi ngày. Thêm nữa, factkeep.io là một sản phẩm đang sống. Một tên mới cần làm ba việc:

- **Dễ nhớ và dễ nói** trong một câu giới thiệu, kể cả với người không quan tâm AI.
- **Khác biệt trong category** mà không cần giải thích "chúng tôi không phải Notion".
- **Sở hữu được**: domain, App Store, social, trademark, để không phải đổi tên lần nữa sau khi đã có người dùng.

Đổi tên không phải để che đi khoảng cách sản phẩm. Nếu app chưa có iOS, chưa có editor/import/offline đủ tốt, tên mới càng dễ bị dùng để chỉ trích. Tên phải đi cùng một sản phẩm đủ thật.

## 3. Chiến lược đặt tên

### 3.1 Tiêu chí

1. **Không sáo AI:** không AI, GPT, Agent, Copilot, Brain, Mind, Stack, Flow, Orbit, Neo, Spark, Genius.
2. **Không trùng category:** tránh Workspace, Notes, Memo, Brain, Memory, Second Brain, Wiki, Vault, Ledger, Archive ở dạng trần.
3. **Dễ phát âm và viết:** 2 âm tiết, 5-8 chữ, không dấu, không có cách đọc mơ hồ.
4. **Ấm, riêng tư, đáng tin:** cảm giác "được giữ", "được chăm sóc", không lạnh, không ồn.
5. **Apple-native feel:** ngắn, cụ thể, gần gũi; không giống SaaS B2B, không giống tên công cụ developer.
6. **Mở rộng được:** dùng được cho cá nhân, solo builder, AI adopter, team; không quá cute để mất tính chuyên nghiệp.
7. **Sở hữu được:** `.com` còn trống, ít xung đột phần mềm, có khả năng bảo hộ.
8. **Có chỗ cho câu chuyện:** gợi được keep/renew, care, trust, notes, hoặc agent mà không cần giải thích dài.

### 3.2 Quy ước đặt tên trong category

`[researched]` Các tên note app nổi bật chia thành 4 nhóm: từ cụ thể (Bear, Craft, Obsidian), từ trừu tượng/khái niệm (Notion, Reflect, Capacities, Anytype), tên người/địa danh (Tana, Roam), và tên coined ngắn (Tana). Điểm chung: không mô tả thẳng "notes", không dùng "AI", dễ nói, có cá tính. Notion/Obsidian/Bear/Craft đều là từ đời sống, không phải tên kỹ thuật. Xu hướng 2024-2026 là tên trừu tượng ngắn, nhưng các tên đẹp đã bị chiếm rất nhanh. Vì vậy một tên coined có gốc từ quen (keep, cove, nest) là hướng hợp lý.

### 3.3 Shortlist và điểm sơ bộ

Điểm 1-5, do naming-analyst chấm sơ bộ, không phải khảo sát người dùng. "Rủi ro" 5 = an toàn nhất; "Domain" 5 = `.com` và nhiều TLD trống; Handle ghi GitHub/X (404 = trống lúc kiểm tra). `[assumption]`

| Tên (phát âm) | Dễ nhớ | Phát âm/viết | Khác biệt | Mac/iPhone | Teams/agents | Rủi ro | Domain | Handle | Tổng /35 |
|---|---|---|---|---|---|---|---|---|---|
| **Kepcove** /KEP-kohv/ | 4 | 4 | 5 | 4 | 4 | 4 | 5 | 404/404 | **30** |
| **Kepren** /KEP-ren/ | 4 | 4 | 5 | 4 | 4 | 3 | 4 | 200/200 | **28** |
| **Kepnest** /KEP-nest/ | 4 | 5 | 3 | 4 | 4 | 3 | 5 | 200/200 | **28** |
| Loam /lohm/ | 4 | 4 | 5 | 5 | 3 | 4 | 1 | 200/404 | 26 |
| Lorvane /LOR-vane/ | 4 | 3 | 4 | 4 | 4 | 2 | 3 | 200/200 | 24 |
| Morrow /MOR-oh/ | 4 | 5 | 3 | 4 | 4 | 2 | 1 | 200/200 | 23 |
| Mallow /MAL-oh/ | 4 | 4 | 3 | 3 | 3 | 3 | 2 | 200/404 | 22 |
| Yarrow /YAR-oh/ | 3 | 3 | 4 | 3 | 3 | 4 | 2 | 200/404 | 22 |

**Đọc bảng:** cả 22 tên gốc đều đã bị đăng ký ở `.com` và `.app`; chỉ vài tên còn `.so`/`.co`. Nhóm sạch xung đột nhất nhưng hết domain chính gồm Loam, Yarrow, Mallow, Sedge, Keepsake, Bower, Morrow. Vì vậy họ "Kep-" mới là hướng có cả tên sạch và `.com`.

**Đã loại trực tiếp:** Kept (kept.do, kept.so, keptjournal, keptreminded, getkept.ae, App Store), Held (held.so, held.app, HeldWords), Cairn (Cairn.ink, Cairn App Store, cairn.so), Hearth (hearth.so, hearth.app, nhiều app), Tend (Tend Dental, Tend: Couples, Tended Collective), Rill (Rill Data, Rill Product Hunt), Mote (Mote Lock Screen Notes, Mote Read Aloud), Tarn (note app Tauri/Rust), Sedge (sedge.app storytelling), Trellis (Trellis Partners, Trellis HQ), Sorrel (Sorrel Language Journal, Plant Identifier), Mallow/Yarrow (chưa có app note trùng nhưng domain chính đã kín), Morrow (AI study planner, Morrow weather), Bower (Bower private space, npm Bower), Croft (Croft AI app host), Kedge (KEDGE Business School, Kedge apps), Berth (GPS/route planner, domain đang rao bán), Patina (patina.so shared context cho team + AI agent), Keepsake (nhiều app), Commonplace (commonplace.so, AI organization). Chi tiết từng tên trong [name-screening.md](../research/name-screening.md).

### 3.4 Vì sao Kepcove

**Tên:** Kepcove. **Đọc:** "KEP-kohv". **Gốc:** "kep" (từ keep, giữ) + "cove" (vịnh nhỏ, nơi tàu thuyền trú ẩn). `[proposal]`

- **Nghĩa:** một nơi kín gió để giữ những gì quan trọng. Notes và agent được "neo" ở đó. Cảm giác an toàn, tĩnh tại, riêng tư; không phải một workspace ồn ào.
- **Liên tưởng:** "a quiet cove for everything you know." Câu này vừa tả sản phẩm, vừa tạo được hình ảnh cho brand và film.
- **Khác biệt:** không app, web, công ty hay nhãn hiệu trùng; App Store chỉ có nhiễu âm (Kesha VPN, CityApp Kecskemét); GitHub/X trống; 7 TLD `.com/.app/.io/.ai/.so/.co/.md` đều trống lúc kiểm tra. Có một Flickr username `dave_kepcove`, không phải sản phẩm. `[researched]`
- **Mở rộng:** nghe được cho cá nhân (một cái cove yên tĩnh), solo builder (studio của một người), team (một nơi chung để giữ tri thức). Không quá cute như "nest", không quá kỹ thuật như "Kepren".
- **Thiếu sót:** nghĩa không hiển nhiên ngay với người mới; cần một câu giới thiệu và một hình ảnh. Không nên đặt tên app là "Kepcove Notes" hay "Kepcove AI"; tên trần là đủ.
- **Rủi ro:** cần luật sư tra cứu class 9/42; cần mua `kepcove.com` và các handle trước khi công bố; cần kiểm tra App Store Connect và trùng âm thanh với "Kep" khác.

**Phương án dự phòng:** **Kepren** (keep + renew; #2, hợp ý "giữ và làm mới", còn `.app/.io/.ai/.md/.co/.so` nhưng `.com` đã thuộc một đơn vị Tây Ban Nha từ 2021); **Kepnest** (#3, "nest" ấm và dễ viết nhưng trùng âm với KeepNest: Screenshot Organizer, `@KepNest` đã có người); **Kepfield** (fallback trung tính, sạch, ít ấm). Không chọn Kept, Cairn, Tended, Tendril, Memini, Tarn, Patina, Commonplace vì xung đột trực tiếp với app note/AI đang sống. Keprise bị loại vì có KEPRISE PHARMA (Ấn Độ) và Keprise Records; Lorvane vướng nhãn hiệu UK lớp 25 và brand noise.

**Những tên đã loại:** Kept (kept.do), Cairn (Cairn.ink và Cairn second brain), Tended (Tended LLC, symptom tracker), Tendril (notes app), Memini (AI memory/MCP), Patina (shared context cho team + AI agent), Commonplace (notes bằng tin nhắn), Flyleaf, Skein, Weft, Tarn, Carrel, Stoa, Endpaper (đều là app note/AI hoặc sản phẩm gần). Danh sách đầy đủ và nguồn trong [name-screening.md](../research/name-screening.md).

### 3.5 Việc cần làm trước khi công bố tên

1. **Trademark:** luật sư tra cứu USPTO, EUIPO, UKIPO, WIPO và Việt Nam (nếu nhắm thị trường Việt) cho class 9 (software) và 42 (SaaS); đánh giá khả năng đăng ký. Không tự kết luận chỉ vì web search không thấy.
2. **Domain:** mua `kepcove.com`; cân nhắc `kepcove.app`, `.md`; chuyển hướng về một domain chính. Đăng ký social handle @kepcove trên X, Instagram, LinkedIn, YouTube, GitHub, Product Hunt.
3. **App Store:** kiểm tra tên hiển thị, bundle ID, App Store Connect, trùng tên; tên hiển thị có thể là "Kepcove" và subtitle "Agent-tended notes".
4. **Company/legal:** nếu cần, đổi tên công ty hoặc giữ Factkeep làm pháp nhân; ghi rõ trong terms.
5. **Không công bố, không đổi tên repo, package, CLI ngay.** Chỉ đổi thương hiệu app; engine vẫn Factkeep.
6. **Ngân sách:** legal 1.500-5.000 USD (ước lượng thị trường, tùy quốc gia), domain 10-50 USD/năm, social handle miễn phí; đăng ký trademark có thể 250-1.000 USD mỗi class mỗi quốc gia. `[assumption]` kiểm tra báo giá thực tế.

## 4. Category và định vị

### 4.1 Category

**Agent-tended notebook.** `[proposal]` Với tệp kỹ thuật/GTM, dùng "agentic notebook"; với người dùng Apple phổ thông, dùng lợi ích "the notebook that keeps itself current" hoặc "notes that stay true". Không dùng "AI note app" vì đã mòn và gợi thêm một app AI nữa; không dùng "second brain" vì đã bị dùng quá nhiều; không dùng "workspace" vì thuộc Notion; không dùng "agentic meeting platform" vì thuộc Tana.

### 4.2 Positioning statement

> Cho solo builders và team nhỏ dùng AI hằng ngày, **Kepcove** là cuốn sổ được agent chăm sóc: agent file, link và cập nhật ghi chú, còn bạn duyệt điều quan trọng. Khác với Notion, Obsidian hay chat AI, mỗi thay đổi đều có nguồn, có lịch sử, và file vẫn thuộc về bạn.

### 4.3 Villain, hero, inciting event

- **Villain:** "the maintenance tax" (thuế bảo trì). Mỗi ghi chú đều cần được đọc lại, cập nhật, nối lại, kiểm tra. Càng nhiều agent viết, càng nhiều ghi chú mục và càng ít ai biết cái nào còn đúng. Đây là vấn đề chưa được đặt tên, không phải "thiếu app ghi chú".
- **Villain phụ:** "the trust gap" (khoảng trống tin cậy). AI viết rất nhanh, nhưng không nói nó dựa vào đâu, đã sửa gì, ai duyệt. Người dùng phải tự kiểm tra lại, hoặc tệ hơn là tin nhầm.
- **Hero:** solo builder, AI adopter, team nhỏ muốn nghĩ và làm, không muốn làm nhân viên bảo trì cho bộ não thứ hai.
- **Inciting event:** agent giờ viết được ghi chú, trả lời được câu hỏi, chạy được nhiều bước. Nhưng càng nhiều agent, càng nhiều nơi chứa "sự thật"; và càng khó biết cái nào đáng tin.
- **Wise advisor:** Kepcove, cuốn sổ được agent chăm sóc, với bằng chứng và sự phê duyệt.

### 4.4 Ba trụ định vị

1. **Agent làm việc, bạn quyết định.** Agent file, link, cập nhật, phát hiện cái cũ; không tự ý sửa điều quan trọng. Mặc định hỏi, có diff, có undo. `[proposal]`, dựa trên năng lực Factkeep đã có.
2. **Mỗi ghi chú có bằng chứng.** Nguồn, ngày, phiên bản, người duyệt; cái gì cũ thì tự nói là cũ. "Notes with receipts." `[proposal]`, dựa trên fact ledger của Factkeep.
3. **Dữ liệu vẫn của bạn.** File Markdown, thư mục của bạn, export được, agent nào cũng đọc qua MCP/CLI; không khóa vào một app hay một nhà cung cấp. `[proposal]`, dựa trên local-first của Factkeep; hiện chưa có mã hóa, cần nói rõ giới hạn.

### 4.5 Điều không phải Kepcove

- Không phải "Notion nhưng rẻ hơn": không phải workspace all-in-one.
- Không phải "Obsidian có thêm AI": không phải plugin/theme marketplace.
- Không phải "AI note taker" cho cuộc họp: meeting capture chỉ là đầu vào, không phải cửa chính.
- Không phải "second brain" thứ 12: không bán thêm một hệ thống để bạn phải bảo trì.
- Không phải "AI viết thay bạn": agent đề xuất, người duyệt.
- Không phải bản thay thế Apple Notes: là nơi đáng tin hơn cho những gì bạn cần nhớ, sống cạnh Apple Notes.

## 5. Brand platform

### 5.1 Purpose, mission, belief

- **Purpose:** giúp con người và agent cùng giữ một bản ghi trung thực, để tri thức không mục.
- **Mission:** biến ghi chú thành một cuốn sổ được chăm sóc, nơi agent làm việc nhà và con người giữ quyền quyết định.
- **Belief:** ghi chú không phải một cái hộp; nó là một cam kết. Một cuốn sổ tốt không chỉ lưu, nó biết cái gì còn đúng, cái gì đã đổi, và vì sao.
- **Promise:** "Your notes, kept and renewed." / "Bạn giữ ý nghĩa; agent giữ cuốn sổ."

### 5.2 Cảm xúc mục tiêu

**Calm confidence.** `[proposal]` Cụ thể: cảm giác nhẹ nhõm khi đóng laptop, biết rằng cuốn sổ đang được giữ, không chỉ được lưu. Giống như một phòng lưu trữ gọn gàng trong buổi sáng yên tĩnh, không phải một phòng điều khiển đầy đèn báo.

Đây là tiêu chí thiết kế: một màu neon, một animation giật, một thông báo "AI đang làm việc" kiểu khoa học viễn tưởng, hay một badge đỏ giục giã đều sai. Đúng là giấy ấm, mực rõ, một đường mảnh, một khoảng lặng.

### 5.3 Tính cách

**The trusted archivist** (người lưu trữ đáng tin). `[proposal]`

- **Điềm tĩnh:** không hét, không giục, không "revolutionary".
- **Chính xác:** nói con số, ngày, nguồn; không nói "có lẽ", "chắc là".
- **Kín đáo:** mặc định riêng tư; nói rõ cái gì rời máy.
- **Ấm áp:** quan tâm đến công việc của bạn, không phải quan tâm kiểu "trợ lý ảo" hay "bạn thân AI".
- **Có nguyên tắc:** không tự ý sửa điều quan trọng; không xóa; không giả vờ chắc chắn.

Không phải: guru năng suất, copilot hài hước, robot lạnh lùng, người bạn ảo, "second brain" hype.

### 5.4 Giọng nói

Ngắn, cụ thể, người với người. Dùng "bạn", "cuốn sổ của bạn", "ghi chú"; động từ: giữ, chăm, cập nhật, chỉ ra, duyệt, mở. Câu dưới 20 từ khi có thể. Không dùng exclamation, không dùng từ hype, không dùng từ kỹ thuật khi không cần.

- **Nên:** "Agent đề xuất. Bạn quyết định." / "Mỗi ghi chú có nguồn của nó." / "Cái gì cũ thì nó tự nói." / "File vẫn là của bạn." / "Ghi nhanh trên iPhone. Để agent lo phần còn lại trên Mac."
- **Không nên:** "Unleash your second brain." / "AI-powered productivity, reimagined." / "Your everything workspace." / "Let AI do the work for you." / "Never take notes again." / "Revolutionary." / "10x your knowledge."

### 5.5 Tagline và thông điệp

**Tagline chính:** **Notes that keep their word.** `[proposal]`
Vì sao: nói đúng lời hứa tin cậy (nguồn, lịch sử, phê duyệt), có chơi chữ nhẹ với "notes" và "keep", ngắn, không dùng chữ AI, dùng được làm H1 hoặc App Store subtitle. Báo cáo naming kiểm tra sơ bộ cụm chính xác không thấy kết quả trùng.

**Product line:** **The notebook that keeps itself current.** `[proposal]`
Vì sao: nói rõ lợi ích agent (giữ cuốn sổ luôn đúng), dùng làm subhead/landing; chưa kiểm tra trùng tuyệt đối, cần search trước khi in.

**Brand/campaign line:** **A quiet cove for everything you want to keep.** `[proposal]`
Vì sao: gắn tên (cove), nói riêng tư và tĩnh tại; hợp manifesto, launch film, trang chủ. Báo cáo naming kiểm tra sơ bộ không thấy cụm chính xác.

**CTA chính:** **Bring your notes. Bring your agent.** `[proposal]`
**CTA phụ:** "Start with one folder." / "Import your notes in a minute." (chỉ dùng khi importer đã có thật).

**Elevator pitch (30 giây):** "Kepcove is the notebook that keeps itself current. Point it at your notes, connect the agent you already use, and let it file, link, and update them. Every change shows its source and waits for your approval. Your files stay yours, on your Mac and iPhone. It's notes, tended."

**Boilerplate:** "Kepcove is an agent-tended notebook for Mac and iPhone, built on Factkeep, the open-source fact layer. It lets people and agents share notes with sources, history, and approval, while keeping files in formats people own." **Chỉ dùng sau khi app Mac/iPhone thực sự có; trước đó dùng "for Mac" hoặc "for Mac beta".**

### 5.6 Thông điệp theo phân khúc

| Phân khúc | Câu nói chính | Lý do mua | Bằng chứng cần có |
|---|---|---|---|
| Solo builders dùng agent | "Notes your agent can read, and you can trust." | Agent đọc được ngữ cảnh thật; không dán lại; giữ corrections; Mac-first | Import Obsidian/Apple Notes; Claude/ChatGPT/Cursor qua MCP; video 2 phút |
| AI adopters | "Bring your own AI. Give it your context. Keep the receipts." | AI nhớ ngữ cảnh; có nguồn; riêng tư; không khóa vào một app | So sánh với Claude/ChatGPT memory; chính sách dữ liệu; note private |
| Teams 2-50 | "Shared facts for people and agents. Approve what agents write." | Audit, phân quyền, duyệt, giảm phụ thuộc chat | Case study 5-seat pilot; audit log; migration từ Notion/Obsidian |

### 5.7 Xử lý phản đối

| Phản đối | Câu trả lời |
|---|---|
| "Tôi đã có Obsidian/Apple Notes." | "Bạn không cần bỏ nó. Kepcove đọc thư mục hoặc vault của bạn; agent làm phần bảo trì, bạn giữ file. Nếu bạn thích Obsidian, nó vẫn ở đó." (chỉ nói khi đã có importer/folder thật) |
| "ChatGPT đã nhớ rồi." | "ChatGPT nhớ trong chat của nó. Kepcove giữ ngữ cảnh trong ghi chú của bạn, có nguồn, cho nhiều agent đọc, và bạn mang đi được." |
| "AI viết sai thì sao?" | "Mặc định agent chỉ đề xuất. Bạn thấy nguồn, thấy thay đổi, duyệt hoặc từ chối. Mọi thứ có lịch sử." |
| "Tôi không muốn app thứ 6." | "Đúng. Kepcove không yêu cầu bạn chuyển cả đời sang đây. Nó trỏ vào thư mục bạn đã có, hoặc giúp bạn gom phần đang rải rác." |
| "Tôi không muốn trả subscription." | "Có bản local/open-source. Gói trả phí là cho sync, app Mac/iPhone và các tính năng team; không bán credit AI." (chỉ nói khi có giá thật) |
| "Có an toàn không?" | "Mặc định ưu tiên dữ liệu ở máy; nói rõ cái gì đi ra ngoài khi dùng agent; hiện chưa có mã hóa đầu cuối, chúng tôi sẽ nói rõ." (không hứa quá) |
| "Có phải wrapper web không?" | "Không. App Mac/iPhone cần native capture, offline và App Intents; nếu chưa làm được, chúng tôi chưa gọi là native." |

## 6. Hình ảnh thương hiệu (định hướng, chưa phải thiết kế cuối)

`[proposal]` Đây là brief cho creative direction; chưa chọn typeface, logo hay màu cuối cùng. Cần workshop với chủ sản phẩm trước khi làm asset.

### 6.1 Mood

**Warm archival.** Một cuốn sổ giấy tốt, một phòng lưu trữ yên tĩnh, một vịnh nhỏ lúc nước lặng. Không phải "AI futuristic": không gradient tím-xanh, không glowing neural network, không robot, không sparkle, không glassmorphism. Không phải "Notion clone": không trắng-xám vô tính. Không phải "Obsidian dark": không tím đen huyền bí.

### 6.2 Màu (gợi ý, cần kiểm tra tương phản)

- **Paper:** #F6F1E7 (nền ấm, thay cho trắng tinh)
- **Ink:** #1E2A2A (chữ chính, xanh đen)
- **Cove:** #2F5D62 (màu nhấn chính, xanh vịnh sâu)
- **Moss:** #7A8B6F (phụ, tăng trưởng/được chăm sóc)
- **Clay:** #C97C5D (cảnh báo nhẹ/điểm nhấn, không dùng đỏ gắt)
- **Mist:** #D9E2DD (nền phụ, trạng thái chờ)

Dark mode: ink nền #121A1A, paper chữ #EDE6D8, cove sáng hơn; không dùng neon. Mọi cặp màu phải đạt WCAG AA; kiểm tra bằng token, không bằng mắt.

### 6.3 Chữ

UI dùng SF Pro (native Apple, không cần tải font). Wordmark dùng một humanist serif ấm hoặc warm grotesk có cá tính, chọn trong creative direction; tránh Inter, Space Grotesk, Poppins, Montserrat vì đã thành mặc định AI startup. Nếu muốn "editorial", một serif kiểu sách tốt có thể làm wordmark, còn UI vẫn là SF Pro. Không dùng font giả Apple hay logo kiểu Apple.

### 6.4 Dấu hiệu

Hai hướng để creative direction thử:

1. **The Margin:** một đường dọc mảnh và một dấu chấm nhỏ, như ghi chú bên lề và nguồn của nó. Rất hợp với provenance, "receipts", lịch sử. App icon: nền paper, một nét mực mảnh tạo chữ K cách điệu, chấm nhỏ như nguồn.
2. **The Cove:** một cung mở ôm lấy một chấm, như vịnh nhỏ ôm lấy thứ được giữ. Mềm, ấm, dễ nhận. App icon: cung cove trên nền paper, chấm mực.

Khuyến nghị thử **The Margin** trước vì nó nói được cả ba trụ (notes, provenance, care), và tránh cliché "lá cây/sóng nước". Không dùng hình não, mạng nhện, robot, tia sáng.

### 6.5 Chuyển động và ảnh

Chuyển động chậm, không bounce, không elastic; trang "đáp xuống" như giấy; đường cove xuất hiện như thủy triều; tôn trọng reduced motion. Ảnh thật: bàn làm việc, giấy, bàn tay, Mac/iPhone trong ánh sáng thật; không stock ảnh người tươi cười đeo tai nghe. Phim 30 giây: iPhone ghi nhanh, Mac agent file/link/cập nhật, người duyệt, file vẫn ở thư mục. Kết: "Your folder of notes, looked after by agents." (câu hiện tại của Factkeep) hoặc tagline mới.

### 6.6 Fixed core và flexible range

- **Fixed core:** tên Kepcove, dấu hiệu The Margin, bảng màu paper/ink/cove, giọng điệu điềm tĩnh, khoảnh khắc duyệt, sự hiện diện của "receipts" (nguồn/lịch sử). Không được làm mất sự riêng tư, không được giả vờ chắc chắn.
- **Flexible:** chiến dịch theo mùa, minh họa, màu nhấn theo phân khúc (solo vs team), giọng hơi khác giữa consumer và technical, các template playbook. Một flex hợp lệ khi vẫn tạo được cảm giác calm confidence, kể cả khi đổi màu hoặc layout.

## 7. Kiến trúc thương hiệu và hệ thống tên

### 7.1 Kiến trúc

- **Kepcove:** app note cho Mac/iPhone; mặt tiền consumer/prosumer.
- **Factkeep:** engine/open-source/CLI/MCP/fact layer; mặt tiền developer và trust.
- **Endorsement:** "Kepcove, built on Factkeep." Dùng ở footer, trust page, docs, không cần ở hero. Trên App Store, tên app là Kepcove; mô tả có thể nói "Built on the open-source Factkeep fact layer."
- **Lý do:** giữ được cộng đồng open-source, không phá package/CLI đã phát hành, tạo được tên mới cho note app mà không phải đổi Factkeep. Nếu sau này chủ sản phẩm muốn một brand duy nhất, có thể gộp; nhưng đừng làm ngay.

### 7.2 Hệ thống từ

`[proposal]` Dùng ngôn ngữ của Factkeep đã có, nhưng đặt tên dễ hiểu cho người dùng note:

| Từ | Nghĩa | Ghi chú |
|---|---|---|
| **Tending** | hàng đợi thay đổi agent đề xuất, chờ người duyệt | Thay "review queue" trong marketing; UI có thể vẫn là "Review" |
| **Receipts** | nguồn, ngày, lịch sử, người duyệt của một note | Dùng trong marketing/GTM; UI có thể là "Source & history" |
| **Renew** | cập nhật một note/fact đã cũ | Không dùng "edit" khi nói về agent |
| **Tended note** | note có nguồn và phê duyệt còn hiệu lực | Chỉ số North Star: Weekly Tended Notes |
| **Handbook** | mô tả vai trò/giới hạn của một agent | Đã có trong Factkeep |
| **Playbook** | quy trình lặp lại cho agent | Đã có trong Factkeep |
| **Mandate** | loại thay đổi được duyệt trước, có giới hạn | Đã có trong Factkeep |
| **Cove** | không gian của một người/team trong Kepcove | Chỉ dùng như metaphor, không thay "space" trong docs kỹ thuật |

Không dùng "agent" như tính từ trang trí kiểu "agentic everything"; dùng khi nói về hành động cụ thể: agent file, agent link, agent đề xuất.

### 7.3 Tên tính năng/gói

- **Kepcove Free/Local:** file local, CLI/MCP, core notes.
- **Kepcove Pro:** sync Mac/iPhone, app, tending queue, receipts, playbooks.
- **Kepcove Teams:** shared cove, roles, audit, approval, admin.
- Tránh "Kepcove AI" (AI là tính năng, không phải brand); tránh "Kepcove Cloud" (cloud không phải điểm mạnh).

## 8. Rủi ro thương hiệu

| Rủi ro | Xác suất | Tác động | Giảm thiểu |
|---|---|---|---|
| Kepcove trùng trademark hoặc bị mua domain | Trung bình | Cao | Legal trước khi công bố; phương án Kepren (dùng `.app`), Kepnest (xử lý KeepNest), Kepfield; giữ tên nội bộ đến khi cleared |
| Tên coined không được nhớ | Trung bình | Trung bình | Một câu giới thiệu + một hình ảnh nhất quán; lặp lại "keep + cove"; test với 10 người trước khi in |
| Người dùng thấy "lại thêm một app AI" | Cao | Cao | Không dùng "AI" trong tên/tagline; chứng minh bằng demo "agent đề xuất, người duyệt" |
| Sản phẩm chưa đủ native, bị gọi là web wrapper | Cao nếu launch sớm | Cao | Không gọi native khi chưa có iOS/offline/App Intents; launch gate |
| Factkeep và Kepcove gây nhầm lẫn | Trung bình | Trung bình | Endorsement nhất quán; chỉ dùng Factkeep ở tầng engine/trust; không trộn logo |
| Apple ra tính năng tương tự | Trung bình | Cao | Tập trung vào fact-level trust, local file, agent-agnostic, đa ứng dụng; không bán "tóm tắt" |
| Mất niềm tin vì sự cố dữ liệu | Thấp-Trung bình | Rất cao | Minh bạch dữ liệu, local-first, approval, không train; nói rõ chưa có mã hóa |
| Tên bị hiểu là "Kep" (không rõ) | Trung bình | Thấp | Luôn có tagline/descriptor bên cạnh; phát âm trong video/landing |

## 9. Việc cần chủ sản phẩm quyết

1. Chọn **Kepcove** hay chờ legal/đề xuất khác; có chấp nhận kiến trúc "Kepcove app, Factkeep engine" không.
2. Có đồng ý định vị "agent-tended notebook" và câu chuyện "maintenance tax" không.
3. Có đồng ý beachhead "solo builders dùng agent hằng ngày" không, hay muốn AI adopters trước.
4. Có đồng ý không launch như note app Mac/iPhone cho đến khi có iOS + capture/editor/import/offline không.
5. Có đồng ý mức giá thử nghiệm (Pro 8-10 USD/tháng hoặc 79-99 USD/năm; Team 15-20 USD/seat) không.
6. Ai chịu trách nhiệm legal, domain, App Store; ngân sách bao nhiêu.

## 10. Bằng chứng và giới hạn

- `[researched]` Naming saturation: Kept.do, Cairn.ink, Tended, Tendril, Memini, Flyleaf, Skein, Weft, Tarn, Carrel; xem [name-screening.md](../research/name-screening.md).
- `[researched]` Notion Agents, Obsidian Connectors, Apple Notes Siri AI, Notion Fireworks; xem [market-research.md](../research/market-research.md).
- `[researched]` WTP: NBER 2,9%, ≤30 USD/tháng, retention 20-45%; Apple app benchmarks 30-100 USD/năm; team 15-20 USD/seat.
- `[researched]` Product truth: README, Vision, CHANGELOG 0.2, mobile release plan; Factkeep chưa phải note app, chưa có iOS.
- `[assumption]` Kepcove sẽ được người dùng nhớ và thích; cần test 10 người và luật sư.
- Chưa có phỏng vấn người dùng thật, chưa có khảo sát tên, chưa có thiết kế logo/visual cuối. Các màu, chữ, mark chỉ là định hướng.

## 11. Nguồn chính

- [Factkeep README](../../../../../README.md)
- [Factkeep Vision](../../../../../knowledge/Vision.md)
- [Factkeep CHANGELOG 0.2](../../../../../CHANGELOG.md)
- [Notion Pricing](https://www.notion.com/pricing)
- [Notion Agents, 19/10/2026](https://www.notion.com/blog/notion-ai-more-for-less)
- [Obsidian Connectors, 30/11/2026](https://forest.watch.impress.co.jp/docs/news/2160294.html)
- [State of Obsidian 2026](https://obsidian.md/2026/)
- [Apple Notes Siri AI, 15/12/2026](https://9to5mac.com/2026/12/15/apple-notes-adds-a-powerful-new-advantage-in-ios-27-3/)
- [NBER 35953](https://www.nber.org/papers/w35953)
- [Mem shutdown](https://get.mem.ai/blog/mem-is-shutting-down)
- [Kept.do](https://kept.do/)
- [Cairn.ink](https://cairn.ink/zh-Hant)
- [Tended trademark](https://furm.com/trademarks/tended-99730681)
- [Skein Notes](https://www.skeinnotes.app/blog)
- [Flyleaf Notes](https://apps.apple.com/us/app/flyleaf-notes/id6764307755)
