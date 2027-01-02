# Kepcove Brand Book

**Phiên bản:** v0.1 (draft) · **Ngày:** 01/01/2027
**Trạng thái:** `[proposal]` cho chủ sản phẩm và legal duyệt. Chưa phải nhận diện cuối, chưa công bố, không dùng làm tài liệu bán hàng trước khi duyệt.
**Baseline sản phẩm:** tag `v0.4.0` (31/12/2026). Mọi claim về sản phẩm trong tài liệu này đối chiếu `v0.4.0:README.md`, `v0.4.0:CHANGELOG.md`, `v0.4.0:docs/limits.md`. Phạm vi 0.6-0.9 chỉ là dự kiến, không phải đã ship.
**Người phê duyệt:** chủ sản phẩm (human owner). **Người giữ:** product-owner. **Legal:** bắt buộc rà soát trước khi dùng công khai, đặc biệt tên KEPCOVE và câu chuyện đổi tên.
**Liên quan:** [Brand strategy](brand-strategy-agent-workspace.md) · [Rollout plan](brand-rollout-plan.md) · [Release plan 0.5-1.0](../strategy/release-plan-0.5-1.0.md) · [Positioning](../strategy/agent-workspace-positioning.md) · [Decision memo v2](../strategy/alternative-positioning-memo.md) · [Naming fit](../research/name-fit-alternative.md) · [Concept board PNG](kepcove-agent-workspace-board.png) · [Concept board SVG](kepcove-agent-workspace-board.svg)

> **Cách đọc trạng thái:** `[validated]` = kiểm được từ product truth hoặc dữ liệu đã đo; `[researched]` = có nguồn bên ngoài, ngày truy cập ghi kèm; `[assumption]` = giả định cần kiểm chứng; `[proposal]` = đề xuất của product-owner, cần owner/legal duyệt; `[planned]` = dự kiến trong release plan, chưa ship. Không biến `[planned]` thành thì hiện tại trong copy.

## Đọc nhanh: những điều phải nhớ

| Điều | Nội dung |
|---|---|
| Tên | **Kepcove** (đọc làm việc: KEP-kohv; chưa test audio). Brand công khai duy nhất. |
| Descriptor | **Open-source agent workspace for human + agent teams.** |
| Tagline chính | **Facts your team and its agents can act on.** |
| CTA / tagline phụ | **Bring your agents. Keep the facts.** |
| Tagline thứ ba | **Agents do the work. The facts stay kept.** |
| Brand line | **Knowledge that keeps its word.** |
| Campaign hook | **Your second brain has a team.** (chỉ dùng nguyên câu, phải test, chưa dùng đại trà) |
| Dòng phụ / campaign line | **Where agent teams work. Under human watch.** (có sẵn trong README v0.4.0; dùng cạnh tagline chính, không thay tagline chính) |
| Cảm xúc mục tiêu | **Calm command**: điềm tĩnh, nắm được bản ghi, biết agent làm gì và mình vẫn quyết. |
| Nhân vật | **The trusted chief of staff + archivist.** |
| Khác biệt | **Fact ledger + receipts**: nguồn, ngày, lịch sử, stale, phê duyệt; dữ liệu trong file mở. |
| Không được nói | "Trả lời tốt hơn", "agent thông minh hơn", "10x", "AI-powered", "autopilot", "Notion clone", "second brain" trần, cloud/SSO/mã hóa/private spaces/ACL từng page như đang có. |

## 0. Cách dùng brand book

### 0.1 Ai đọc phần nào

| Vai trò | Đọc trước | Dùng để |
|---|---|---|
| Chủ sản phẩm | 1, 4, 7, 12, 13 | Duyệt định vị, câu chữ, asset, ngân sách, quyết định mở |
| Người viết nội dung / marketing | 4, 5, 6, 7, 10 | Viết web, launch, email, social, docs; đăng ký claim trước khi đăng |
| Designer / creative | 4, 8, 9, 11 | Làm wordmark, icon, web, ảnh, motion; kiểm accessibility |
| Engineer / product | 0, 7, 8.8, 8.10, 12 | Áp UI principles, token, copy trong sản phẩm; xác nhận claim theo version |
| Sales / đối tác | 1, 3, 7, 10 | Nói đúng, không hứa trước, xử lý phản đối |
| Legal | 7, 12, rollout plan §11 | Rà tên, câu chuyện đổi tên, so sánh đối thủ, privacy |
| Community / contributor | 6, 8.2, 12 | Dùng tên, logo, màu đúng; xin phép trước khi công bố |

### 0.2 Điều gì đã chốt, điều gì chưa

| Hạng mục | Trạng thái 01/01/2027 | Được dùng ngay? |
|---|---|---|
| Tên Kepcove, descriptor, tagline, CTA, brand line, campaign hook | `[proposal]` từ brand strategy; owner chưa duyệt chính thức; naming chưa được legal clearance | Không dùng công khai cho đến khi owner + legal duyệt |
| Kiến trúc A' (Kepcove only, rút Factkeep khỏi công khai) | `[proposal]`; rollout plan đề xuất | Nội bộ; 0.5 chuẩn bị, 0.6 chuyển công khai |
| Palette paper/ink/cove/moss/clay/mist | Có trên concept board 01/01/2027 | Dùng cho draft nội bộ và design brief; xem 8.2 về token mở rộng |
| Dấu hiệu symbol-only (không chữ cái), wordmark serif | **Hướng hiện tại 02/01/2027:** owner yêu cầu không chữ cái/letterform; đang khảo sát [10 symbol concepts](logo-concepts-symbols.md), chưa final. Bộ The Margin/chữ K cũ là tham chiếu lịch sử; wordmark là tài sản riêng, không nằm trong mark | Chỉ tham khảo/trình bày concept; không in, không phát hành như logo chính thức |
| Font chữ | Concept board dùng Georgia/Helvetica làm placeholder; chưa chọn font cuối | Chưa dùng làm font thương hiệu chính thức |
| Ảnh, phim, website, brand kit | Chưa có | Chưa có |
| Claim theo version | v0.4.0 và `release/0.5` (0.5.0) đã ship; 0.5.0 có Home/onboarding/vault/router/self-update; **i18n chưa có**; 0.6-0.9 dự kiến | Chỉ claim những gì release notes và tag xác nhận; xem [localization-plan](../strategy/localization-plan.md) cho EN+VI |

### 0.3 Tài liệu này không thay thế

- Không thay **release notes**, `docs/limits.md`, hay legal memo. Nếu brand book nói khác release notes, release notes thắng.
- Không phải **luật pháp**. Mọi mục legal cần luật sư.
- Không phải **thiết kế cuối**. Các thông số hình ảnh trong mục 8 là hướng và đề xuất để creative triển khai; chốt ở 0.5.

## 1. Brand at a glance

### 1.1 Hồ sơ

| Hạng mục | Nội dung | Nguồn / trạng thái |
|---|---|---|
| Tên | Kepcove | `[proposal]`; naming research 01/01/2027 |
| Nghĩa | keep + cove: giữ, và một nơi kín gió | `[assumption]` định vị |
| Cách đọc | KEP-kohv | `[assumption]`; cần test 10-15 người |
| Category | Open-source agent workspace cho human + agent teams | `[proposal]` |
| Khác biệt cốt lõi | Fact ledger + receipts: nguồn, as-of, lịch sử, stale, phê duyệt, mandate; file mở, self-host, agent nào cũng vào | `[validated]` từ v0.4.0 cho các phần đã có; xem 3.7 |
| Định vị một câu | The fact ledger for human + agent teams. | `[proposal]` |
| Tagline chính | Facts your team and its agents can act on. | `[proposal]`, đã kiểm tra trùng sơ bộ |
| CTA / tagline phụ | Bring your agents. Keep the facts. | `[proposal]` |
| Tagline thứ ba | Agents do the work. The facts stay kept. | `[proposal]` |
| Brand line | Knowledge that keeps its word. | `[proposal]` |
| Campaign hook | Your second brain has a team. | `[proposal]`, **cần test** |
| Dòng phụ / campaign line | Where agent teams work. Under human watch. | Có trong README v0.4.0; dùng làm dòng phụ, không thay tagline chính |
| Dòng giá trị | Open source. Own your data. Any agent welcome. | `[proposal]`; cần bằng chứng v0.4 |
| Cảm xúc mục tiêu | Calm command | `[proposal]` |
| Tính cách | The trusted chief of staff + archivist | `[proposal]` |
| Voice | Ngắn, chính xác, điềm tĩnh, có bằng chứng, thẳng thắn về giới hạn | `[proposal]` |
| Visual mood | Warm archival + ledger | `[proposal]` |
| Mark | Symbol-only, không chữ cái: 10 concept mới đang khảo sát; The Margin/chữ K cũ là tham chiếu lịch sử | Concept; chưa final; owner 02/01/2027 yêu cầu không chữ cái |
| Palette | Paper, Ink, Cove, Moss, Clay, Mist | Concept board; token mở rộng đề xuất ở 8.2 |
| License | MIT or Apache-2.0, at your choice | `[validated]` v0.4.0 README |
| Version hiện tại | v0.4.0, 31/12/2026 | `[validated]` |

### 1.2 Câu chuyện một câu

Kepcove là open-source agent workspace cho human + agent teams: agent nào cũng mang vào được, làm ra pages, tasks và file thật, còn mọi sự thật thì có nguồn, có lịch sử, và con người vẫn là người quyết điều gì được duyệt, trong những file của bạn.

### 1.3 Pitch 30 giây (tiếng Anh, dùng khi đã được duyệt)

Kepcove is an open-source agent workspace for human + agent teams. Bring the agents you already use. They work in the same place as you: they take a page, ask what they do not know, and hand in. You read what changed and say yes. Every fact keeps its source and history, and your files stay yours. Facts your team and its agents can act on.

**Lưu ý:** câu "Every fact keeps its source and history" phải đi kèm giới hạn ở 7.4: nguồn là link và quote được ghi lại, sản phẩm không tự kiểm chứng nguồn; và không phải mọi trang đều chờ duyệt. Bản 30 giây đầy đủ hơn cho launch nằm ở 10.2.

## 2. Câu chuyện thương hiệu

### 2.1 Villain: "the rented, unverified brain"

Nhân vật phản diện của Kepcove không phải AI, và cũng không phải một công ty cụ thể. Nó là một tình trạng: **bộ não đi thuê, không có biên lai**.

Agent bây giờ viết được báo cáo, cập nhật bảng, trả lời khách và lập kế hoạch. Nhưng tri thức mà nó dựa vào thường nằm trong một workspace đóng, trong một cửa sổ chat, hoặc trong một memory không có nguồn. Khi con số gốc đổi, bốn trang vẫn giữ giá cũ. Khi agent viết sai, không ai thấy nó dựa vào đâu. Khi rời công cụ, người dùng mang theo rất ít. Tình trạng đó có bốn triệu chứng:

- **Đi thuê:** bộ nhớ của đội nằm trong workspace của người khác, trả bằng credit hoặc thuê bao, mang đi khó.
- **Không nguồn:** câu trả lời hay, nhưng không biết lấy từ đâu, ngày nào, phiên bản nào.
- **Mất trí nhớ:** chat đóng lại là ngữ cảnh mất; agent sau phải hỏi lại, dán lại, sửa lại.
- **Không biên lai:** không biết ai duyệt, ai sửa, thay đổi nào đã xảy ra, có được phép không.

`[researched]` Bối cảnh 2026 cho thấy đây là nút thắt thật, không phải nỗi lo tự nghĩ ra: khảo sát EY với 1.754 lãnh đạo cho thấy 99% tổ chức từng gặp sự cố hoặc near miss với agent trong 12 tháng, chỉ 6% có chuỗi monitor/detect/recover, và 55% xếp độ tin cậy vào ba rào cản hàng đầu ([EY qua Yonhap](https://en.yna.co.kr/view/RPR20261204000600353)). Một bài IEEE 2026 ghi nhận multi-agent thất bại 40-60% trên task thực tế ([IEEE](https://ieeexplore.ieee.org/document/11666599)). Mem đóng cửa ngày 15/01/2027, cho thấy bộ nhớ đi thuê có thể biến mất ([Mem](https://get.mem.ai/blog/mem-is-shutting-down)). Và 1/5 người dùng Obsidian đã dùng vault làm agent memory ([State of Obsidian 2026](https://obsidian.md/2026/)).

**Quy tắc kể chuyện:** villain là tình trạng mất kiểm soát, không phải "AI", không phải đối thủ cụ thể, không phải người dùng. Không hù dọa, không nói "nếu không dùng Kepcove bạn sẽ thất bại". Chỉ nói: công việc agent đã đủ thật để cần một bản ghi đáng tin.

### 2.2 Hero: người vẫn giữ tên mình trên kết quả

Hero là người đọc, không phải Kepcove. Đó là solo builder đã dùng agent mỗi ngày, team lead của một studio nhỏ, người vận hành nghiên cứu, hoặc agency phải giao cho khách một kết quả có thể kiểm tra. Họ không chống AI. Họ đã trả tiền cho agent. Họ chỉ muốn agent làm việc thật mà không phải thuê lại bộ nhớ của mình.

Hero muốn nói: **"Tôi muốn agent làm việc. Tôi muốn biết cái gì đúng, ai đã duyệt, và nó nằm ở đâu."**

Kepcove là **wise advisor** trong câu chuyện: người trông coi hồ sơ và biên lai, không phải người hùng. Vì vậy copy không mở đầu bằng "Kepcove is the best...". Copy mở đầu bằng công việc và cái giá của việc không có bản ghi.

### 2.3 Sự kiện khởi phát: từ "agent làm được gì" sang "giữ cái gì, tin ai"

Năm 2026, agent team đã làm được việc thật: Notion cho agent chạy 24h, Paperclip dựng org chart cho đội agent, Claude Agent Teams, các sản phẩm như Qotion và Busabase cho agent ghi pages ([tổng hợp trong research](../research/agent-team-platforms.md)). Nút thắt chuyển từ năng lực sang **tin cậy, sở hữu và trách nhiệm**.

`[validated]` Kepcove v0.4.0 đã có phần nền quan trọng: fact ledger có nguồn, lịch sử, as-of, stale; pages, kinds, views; tasks, plans, playbooks; approvals, mandates; agents, runners, marketplace; MCP, CLI; file mở. Đây là lý do câu chuyện "fact ledger" không phải ghép cho kịp xu hướng.

`[assumption]` Nhưng câu chuyện chỉ đứng được khi 0.6-0.9 chứng minh tiếp: nguồn tự động có bằng chứng, agent team làm việc thật, apps/plugins an toàn, tin cậy và quy mô. Vì vậy brand không được kể trước các phần đó.

### 2.4 Món quà: một bản ghi có thể kiểm tra

Món quà của Kepcove không phải "câu trả lời thông minh hơn". Nó là **một bản ghi có thể kiểm tra**: sự thật có nguồn, có ngày, có lịch sử; công việc có người làm và người duyệt; file nằm ở nơi bạn kiểm soát.

Cụ thể, theo v0.4.0:

- **Fact ledger:** mỗi fact có nguồn, ngày ghi nhận, lịch sử phiên bản; sửa là thêm phiên bản mới, không ghi đè; có as-of và stale cho những gì dựa trên fact đã đổi (`v0.4.0:README.md`, `v0.4.0:docs/limits.md`).
- **Phê duyệt:** người đọc đúng phiên bản mình thấy và nói yes; agent trên server chỉ được đề xuất; mandate cho phép trước một số loại thay đổi có giới hạn, và thứ mandate chấp nhận không bao giờ được gọi là "approved".
- **Công việc:** giao một trang cho agent, trả lời câu hỏi, nhận kết quả; có plan trước; tasks, playbooks, runs; người ký kết quả.
- **Sở hữu:** MIT hoặc Apache-2.0; Markdown/Git/SQLite; self-host; export; Mac app; file Office xem và đánh dấu thay đổi.
- **Dấu vết:** trang của agent, handbook, journal; trusted HTML chỉ chạy sau khi người tin đúng phiên bản; view chỉ cho mình; spaces as code.

**Món quà không phải:** máy phán đúng, dịch vụ fact-check tự động, công ty tự vận hành, "set it and forget it", hay model thông minh hơn. Ghi nguồn không có nghĩa là nguồn đúng; phê duyệt không có nghĩa là không thể sai. Sản phẩm giữ **biên lai**, không bán **sự chắc chắn tuyệt đối**.

**Phép thử món quà:** một tính năng chỉ nên được kể trong brand nếu nó làm một fact dễ kiểm tra hơn, một bàn giao rõ hơn, hoặc quyền sở hữu rõ hơn. Nếu không, đó là tính năng, không phải câu chuyện.

### 2.5 Tên Kepcove

**Kepcove = keep + cove.** "Keep" là giữ, "cove" là một vịnh nhỏ kín gió. Hình ảnh làm việc: một nơi yên tĩnh để giữ những gì đáng giữ. Đó là lý do câu chuyện dùng chữ "kept", "keeps", "receipts", "ledger", "margin". Không vẽ sóng, hải đăng, thuyền hay con cua; "cove" là chất cảm giác, không phải minh họa du lịch.

`[assumption]` Tên này không tự nói "open-source", "team" hay "agent". Vì vậy descriptor phải luôn đi kèm lần xuất hiện đầu tiên, và website phải chứng minh bằng GitHub, license, self-host, MCP, CLI, docs. Nếu thiếu bằng chứng đó, Kepcove dễ bị đọc thành app ghi chú cá nhân. Đây là rủi ro trung bình trong [naming research](../research/name-fit-alternative.md), cần test 10-15 người ở 0.5.

**Vì sao không dùng Factkeep (nội bộ):** `[researched]` có **FactKeep Limited** (Anh, company no 16223670, thành lập tháng 02/2025; Companies House ghi 03/02/2025), website **factkeep.io** đang sống với lời hứa gần trùng ("Verified knowledge infrastructure", "Facts, kept"), **factkeep.com** đã có chủ từ 2007, và **RandomCodeSpace/factkeep** cùng ngách. Repo hiện tại mới 0 sao, chưa có package, chưa có người dùng thật theo kiểm tra 01/01/2027, nên đổi tên bây giờ rẻ hơn nhiều. Chi tiết ở [name-fit-alternative.md](../research/name-fit-alternative.md).

**Đối ngoại:** không kể câu chuyện pháp lý này. Câu giải thích công khai phải do legal duyệt; gợi ý ở rollout plan §4.6. Không nêu tên FactKeep Limited hay các sản phẩm trùng nếu chưa được legal cho phép. Không nói "built on Factkeep". Không nói "Factkeep" trong tagline, hero, README, CLI, package, email, slide.

`[proposal]` Kepcove là tên 2 âm tiết, dễ đọc, dễ viết, không sáo AI; các domain `.com/.app/.dev/.io/.org`, GitHub `kepcove`, X `@kepcove` được ghi nhận còn trống ngày 01/01/2027. `[not checked]` Chưa tra nhãn hiệu chính thức; chưa mua domain; chưa test người dùng. Nếu legal chặn hoặc test thất bại, kích hoạt tên mới C theo quyết định owner, không quay lại Factkeep.

### 2.6 Các dạng kể chuyện (bản tiếng Anh để dùng công khai)

**Một câu:** Kepcove is an open-source agent workspace where people and their agents work from one fact ledger, and every fact keeps its source and history.

**15 giây:** Bring your agents. Keep the facts. Kepcove is an open-source agent workspace for human + agent teams.

**30 giây:** Kepcove is an open-source agent workspace for human + agent teams. Bring the agents you already use. They work in the same place as you: they take a page, ask what they do not know, and hand in. You read what changed and say yes. Every fact keeps its source and history. Your files stay yours.

**60 giây:** Agents can now do real work. The hard part is knowing what still holds, who approved it, and where it lives. Kepcove is an open-source agent workspace for human + agent teams. It keeps a shared fact ledger: each fact has a source, a date and a history; a correction adds a version instead of overwriting one; what rests on a changed fact can say it is out of date. Bring the agents you already use. They can take pages, write, hand in, and ask when something is missing. People read what changed and say yes. Your files stay in Markdown, Git or SQLite, and Kepcove stays yours to run. Facts your team and its agents can act on.

**Lưu ý:** các đoạn trên chỉ mô tả v0.4.0. Khi 0.6-0.9 ship thêm, chỉ bổ sung câu về tính năng đã được release notes và tag xác nhận. Không dùng "better answers", "smarter agents" hay "autonomous".

### 2.7 Nội bộ và công khai

| Câu chuyện | Nội bộ | Công khai |
|---|---|---|
| Vì sao đổi tên | Có thể nói Factkeep, FactKeep Limited, factkeep.io, rủi ro legal | Chỉ câu đã được legal duyệt; không nêu tên bên thứ ba nếu chưa được phép |
| Rủi ro sản phẩm | Nêu thẳng: connectors, built-in agents, cloud, SSO, mã hóa, private spaces, quyền riêng theo trang/người chưa ship | Nêu giới hạn bằng ngôn ngữ rõ, có link `docs/limits.md`; không nói giảm |
| Triết lý | "Agents propose; people approve"; "a record that can be checked" | Cùng ý, bằng câu ngắn, có bằng chứng |
| Cạnh tranh | So sánh trong research; biết điểm yếu của mình | Chỉ so sánh trung thực, có ngày, có legal review; không dìm |
| Tương lai | 0.6-0.9 là dự kiến; gate thắng ngày | Chỉ nói "đang xây", "dự kiến", không hứa ngày; không gọi là đã có |

## 3. Định vị

### 3.1 Category và descriptor

- **Descriptor chính thức:** **Open-source agent workspace for human + agent teams.**
- **Cách dùng:** lần đầu nhắc tên, viết "Kepcove, the open-source agent workspace for human + agent teams" hoặc đặt descriptor ngay dưới wordmark. Sau đó có thể dùng "agent workspace" như danh từ chung khi ngữ cảnh đã rõ.
- **Category ngắn:** "agent workspace with a fact ledger" hoặc "fact ledger for human + agent teams".
- **Không dùng làm nhãn chính:** "AI workspace", "agentic workspace", "AI operating system", "open-source Notion Agent", "open-source Notion alternative", "Notion clone", "second brain" trần.
- **Chỉ dùng cho SEO/trang so sánh:** "open-source Notion Agent alternative", "self-hosted AI workspace", "agent team workspace", "second brain for human + agent teams". Các cụm này cần legal review; không đặt trong hero, tên sản phẩm, logo hay tagline.

`[assumption]` "Open-source agent workspace" đang bị nhiều sản phẩm dùng, nên descriptor không đủ để khác biệt. Khác biệt phải đến từ **fact ledger + receipts + human approval + own files**, được chứng minh bằng demo và docs, không chỉ bằng chữ.

### 3.2 Positioning statement

**Bản tiếng Anh để dùng trong brief/website (chỉ khi đã duyệt):**

> For solo builders and small teams who want agents to do real work, **Kepcove** is the open-source agent workspace where people and their agents share one fact ledger: sources come in, agents turn them into pages, tasks and real outputs, and every fact keeps its source and history. People stay the ones who approve. Unlike Notion Agents, open-source Notion clones, chat-first agent tools and agent control planes, your data stays in open files that you can run and carry.

**Bản tiếng Việt nội bộ:**

> Cho solo builders và team nhỏ muốn agent làm việc thật, **Kepcove** là open-source agent workspace nơi con người và agent team dùng chung một fact ledger: nguồn mang dữ liệu cần thiết vào, agent tạo pages/tasks/output thật, mọi fact có nguồn và lịch sử, và con người vẫn là người phê duyệt. Khác với Notion Agent, các bản open-source Notion clone, chat-first agent tools hay agent control plane, dữ liệu nằm trong file mở mà bạn chạy được và mang đi được.

**Một câu:** **The fact ledger for human + agent teams.** `[proposal]` Đây là câu định vị ngắn nhất; phải đi cùng descriptor khi gặp người mới.

**Lưu ý:** câu gốc trong [brand strategy](brand-strategy-agent-workspace.md) nói "mọi sự thật đều có nguồn, mọi thay đổi đều được duyệt". Bản công khai ở trên tránh tuyệt đối hóa vì: (1) sản phẩm không tự kiểm chứng nguồn; (2) mandate có thể chấp nhận trước một số thay đổi; (3) một số trang agent viết không chờ duyệt. Xem 7.4.

### 3.3 Bốn trụ

| Trụ | Lời hứa | Đã có gì ở v0.4.0 `[validated]` | Chưa có / cần chứng minh |
|---|---|---|---|
| **Own the knowledge** | Tri thức nằm trong file của bạn; self-host; mang đi được | MIT/Apache-2.0; Markdown/Git/SQLite; server self-host; export file; Mac app; folder in step | Hosted cloud (quyết định owner, Vision hiện nói không); encryption at rest (dự kiến 0.9); Postgres/S3 (dự kiến 0.9, chỉ nếu có named user + owner duyệt); sao lưu/khôi phục cần hướng dẫn rõ |
| **Any agent, scoped access** | Mang agent bạn đã dùng; quyền có giới hạn; người duyệt | MCP, CLI, key theo agent; agent trên server chỉ đề xuất, không duyệt; role read/work/approve/manage, agent tối đa work; scope/lock; agent page | OAuth cho remote agent; "mọi agent" theo nghĩa mọi app chưa có; scopes không phải tường bảo mật; private spaces/quyền theo space chưa có; không có ACL từng page cho từng cá nhân |
| **Put agents to work** | Agent làm việc thật: nhận trang, hỏi, lên kế hoạch, làm, bàn giao | Tasks/plans/playbooks; handover; agent handbook; runner/DeepAgent trên Mac; marketplace có sẵn đồ của chương trình | Connectors tự động (0.6 dự kiến folder/RSS); built-in researcher/writer/builder (0.6-0.7 dự kiến); "agent team" hoàn chỉnh chưa được chứng minh; DeepAgent chưa được chứng minh với harness/model thật |
| **Keep the receipts** | Mỗi fact có nguồn, ngày, lịch sử; thay đổi có dấu vết; người duyệt | Source, as-of, history, stale; approval; mandate; trusted HTML; view riêng; spaces as code | Không tự kiểm chứng nguồn; không soát quote với nguồn; không tự sửa stale; không xóa fact; không mã hóa |

**Quy tắc:** mỗi bài marketing nên chạm ít nhất hai trụ, và trụ nào cũng phải có bằng chứng nhìn thấy được trong demo hoặc docs. Không dùng trụ "Put agents to work" như thể connectors và built-in agents đã có trước 0.6/0.7.

### 3.4 Điều Kepcove không phải

- Không phải **Notion clone** hay database/Airtable (Qotion, AppFlowy, AFFiNE, Baserow, NocoDB).
- Không phải **chat room** cho agent (Alook, Synapse).
- Không phải **agent control plane** hay org chart (Paperclip, AgentTeams).
- Không phải **agent framework** (CrewAI, LangGraph, AutoGen).
- Không phải **meeting notetaker** (Granola, Fathom, Otter).
- Không phải **"AI employee" platform**, **"autopilot"**, hay công ty tự vận hành.
- Không phải **"second brain" trần**: second brain là use case, không phải category; chỉ campaign hook được dùng cụm này.
- Không phải **note app tiêu dùng Mac/iPhone** trong giai đoạn 0.5-1.0; đó là phase 2/surface nếu sau này có người dùng và doanh thu.
- Không phải **enterprise-only**: self-host cho solo và team nhỏ là mặt tiền; enterprise là 0.9.

**Bổ trợ, không đối đầu:** "Run your agent team in Paperclip, Claude Code, Codex or Cursor. Keep what it learns in Kepcove." Có thể nói khi thật sự có bằng chứng tích hợp ở 0.7-0.8. Không nói "thay thế" các công cụ đó.

### 3.5 Khung cạnh tranh (chỉ dùng cho brief nội bộ và trang so sánh có legal review)

| Nhóm | Ví dụ trong research | Họ mạnh ở | Kepcove không đấu ở | Câu nói trung thực |
|---|---|---|---|---|
| Agent trong workspace | Notion Agents, Notion MCP | Workspace đầy đủ, phân phối, hệ sinh thái | Database, template, editor, credit model | "Notion Agent mạnh trong Notion. Kepcove là open-source, file của bạn, agent nào cũng dùng, và có fact ledger." Chỉ nói khi đã kiểm chứng lại thông tin Notion tại ngày đăng |
| Open-source Notion alternative | AppFlowy, AFFiNE, Qotion, Busabase | Docs/database/apps, cộng đồng lớn | Feature parity, template store | "Họ mạnh docs/database. Kepcove không phải Notion clone; nó là fact ledger + agent work." |
| Agent control plane | Paperclip, AgentTeams | Org chart, quản trị đội agent, task, budget | Quản trị org, chạy agent như một công ty | "Paperclip quản lý đội agent. Kepcove giữ tri thức và biên lai. Bạn có thể dùng cả hai." |
| Chat room / shared room | Alook, Synapse | Giao tiếp human-agent, room, schedule | Chat, kênh, gọi thoại | "Họ cho bạn nơi trao đổi. Kepcove giữ bản ghi bền và có nguồn." |
| Claim/knowledge ledger cá nhân | Palimpsest | Claim relations, nguồn, anchor, approval gate | Team/task/playbook, self-host | "Palimpsest gần ở claim ledger cá nhân. Kepcove thêm team work, task/playbook và file mở." |
| Framework / orchestration | CrewAI, LangGraph, OpenAI Agents SDK | Lập trình multi-agent | Runtime framework | "Kepcove là workspace và bản ghi, không phải framework; agent nào cũng mang vào qua MCP/CLI." |

**Quy tắc so sánh:** chỉ dùng thông tin có nguồn, ngày; không dùng từ "clone", "tệ", "kém"; không ngụ ý đối thủ tài trợ hay chứng thực; dùng "Notion" phải qua legal review; cập nhật trang so sánh mỗi quý hoặc khi đối thủ ra bản mới.

### 3.6 Người dùng và thông điệp

| Phân khúc | Họ là ai | Nỗi đau chính | Câu nói chính | Bằng chứng cần có | Thời điểm nói |
|---|---|---|---|---|---|
| **Beachhead: solo builder / AI adopter** | Indie hacker, freelancer, consultant, creator; dùng Claude Code/Codex/Cursor; notes trong Obsidian/Notion/Apple Notes | Context rải rác; phải dán lại; agent sửa sai; không tin memory; sợ lock-in | **Bring your agents. Keep the facts.** | Demo source → agent → output → approve; MCP/CLI thật; file mở; receipts | 0.6 private beta trở đi |
| **AI adopter knowledge worker** | Consultant, researcher, operator, founder, marketer | AI không nhớ; không tin output; privacy; thêm silo | **Your second brain has a team.** (sau test) hoặc **Facts your team and its agents can act on.** | So sánh với memory của ChatGPT/Claude; chính sách dữ liệu; importer | 0.6-0.7, khi onboarding đủ dễ |
| **Team 2-50** | Agency, studio, startup, research/ops | Tri thức chung thiếu trách nhiệm; agent khó kiểm soát; audit/permission; turnover | **Facts your team and its agents can act on.** | Shared fact ledger; task/approval; audit; pilot 3-5 seat; case study | 0.7 public beta - 0.8 team beta; không bán gói enterprise trước khi có audit/SSO tương ứng |
| **Design partner: agency / consultant** | AI automation agency, Notion/Obsidian consultant, Mac/iOS studio | Cần deliverable có kiểm chứng cho khách; nền tảng self-host | **Deliver agent work your clients can verify.** (chỉ khi có bằng chứng) | Self-host; audit; case study; template cho client; hỗ trợ triển khai | 0.6-0.8; mời thủ công, không đại chúng |

**Không nhắm:** team muốn thay Notion toàn diện; enterprise cần SSO/compliance ngay ở 0.6; người không dùng agent; người chỉ muốn editor đơn giản.

**Ranh giới ICP (nội bộ):** đã dùng agent hằng ngày + có ít nhất 20 note/tài liệu thật + đau vì phải dán lại hoặc sửa output + sẵn sàng thử beta và cho feedback. `[assumption]` Cần phỏng vấn 10-15 người để xác nhận; xem rollout plan §16.

### 3.7 Nấc bằng chứng và ranh giới version

**Đã ship ở v0.4.0 (31/12/2026), được claim:**

- Fact ledger: nguồn, as-of, lịch sử, stale; sửa bằng phiên bản mới; không ghi đè; không xóa fact.
- Pages/kinds/views: props, kinds, rules, computed values/checks; views; view only for me ("Only for me", "Yours"); trusted HTML với điều kiện rõ.
- Spaces as code; agents có page/handbook/skills/journal; messages; bring back; marketplace có sẵn đồ của chương trình; runners/DeepAgent trên Mac; custom harness cho admin.
- Tasks/plans/playbooks; approvals; mandates; keys/roles; MCP/CLI; folder in step; copies.
- File Office/PDF/CSV/text/HTML xem trong app; agent sửa một phần Excel/Word/PowerPoint; app Mac; release tải về hoặc build.
- License MIT hoặc Apache-2.0; docs và limits công khai.

**Chưa có ở v0.4.0, không được claim như đang có:**

- Connectors tự động theo nguồn (RSS, Git, REST, Claude sessions). "Folder in step" là tính năng khác, đã có.
- Hosted cloud; SSO/OIDC; SAML/SCIM; encryption at rest; E2E/client-side; private spaces; quyền riêng theo trang/người (ACL từng page); audit export; Postgres/S3; SOC2 hay chứng nhận bảo mật.
- Package manager/one-command install; built-in researcher/writer/builder đầy đủ; apps/actions; scripts in a box; share plugins; search/index/tree hoàn chỉnh.
- Agent thật chạy trọn vẹn Start với nhiều agent; DeepAgent với harness/model thật chưa được chứng minh; Linux/Windows/Safari/Firefox/phone/screen reader chưa được thử.
- Mọi thứ khác trong `v0.4.0:docs/limits.md`.

**Dự kiến 0.5-1.0 (theo [release plan](../strategy/release-plan-0.5-1.0.md), chưa ship, không hứa ngày):**

| Version | Ngày dự kiến | Theme | Claim có thể xuất hiện sau khi release notes xác nhận | Giới hạn cần nói kèm |
|---|---|---|---|---|
| 0.5 | 04/01/2027 (release/0.5 đã 0.5.0 từ 01/01; chưa tag) | Home & first day, vault/router, self-update, hardening | Home, tour, Bring in notes, Create a space, starter pages, vault/models/profiles, self-update; **chưa có i18n** | Không public launch; chưa thấy brand switch; private beta từ 0.6 |
| 0.6 | 18/01/2027 | Trusted sources & first agents | Folder/RSS source, quote-check, stale khi nguồn đổi; agent admin/researcher chạy thật; custom harness; second secret; marketplace finish; brand Kepcove; **L0 i18n nền (P1, không claim tiếng Việt)** | Private beta; self-host; chưa có cloud/SSO/mã hóa/private spaces; nói rõ giới hạn connector; chưa gọi Vietnamese supported |
| 0.7 | 01/02/2027 | Agent teams at work | Writer/builder; plan-before-work; talk-to-agents-anywhere; team kits; playbooks; mandates; real agent E2E; **tiếng Việt beta hành trình lõi (L1, nếu đạt gate)** | Public beta; chưa GA; không hứa autonomous; chưa apps/scripts/SSO/cloud; tiếng Việt ghi nhãn beta; màn hình ngoài lõi có thể còn tiếng Anh |
| 0.8 | 15/02/2027 (hoặc 22/02 nếu cần 3 tuần; D8 chưa chốt) | Apps, plugins & collaboration | Scripts in a box; apps/actions; share plugins; Git/Claude/REST sources; measure/cost; audit/cost; **full EN+VI UI/CLI/lỗi/docs T1/website (L2 nếu đủ người)** | Team beta; bắt đầu thu tiền theo quyết định owner/giá; tree/rights/search/index dời sang 0.9; chưa SSO/encryption/private spaces; nếu L2 chưa đạt thì vẫn ghi beta/English, không gọi full |
| 0.9 | 01/04/2027 | Security, scale & enterprise | Tree/rights/search/index (keep-one-tree, describe-one-interface, save-the-index, find-and-explore; sửa hai door admin); SSO/OIDC (mặc định OIDC); private spaces + chia sẻ page vào space + desk (quyền cấp theo space, không ACL từng page cho từng cá nhân); encryption at rest cho server folder và backup; audit export; Postgres/S3 chỉ nếu có named user + owner duyệt; cloud/enterprise nếu owner duyệt; **L3 nội dung đa ngôn ngữ/team/agent/docs T2/RTL readiness** | RC; gate 0.9 không gồm 2 store + 5 plugin bên thứ ba (đó là gate 1.0); 0.9 RC không phụ thuộc Postgres/S3/cloud; SAML/SCIM chỉ nếu khách trả tiền + owner duyệt; E2E/client-side sau 1.0 trừ khi owner duyệt riêng; cloud chỉ khi Vision được sửa và có bản chạy; không claim SOC2 nếu chưa có; không claim full multilingual nếu L3 chưa đạt |
| 1.0 | Theo D11 (chưa chốt): Gate-first (đề xuất) Q1/2028, mốc tham chiếu 31/01/2028; 31/07/2027 chỉ khi owner định nghĩa lại gate | Stable | Hợp đồng store/plugin ổn định; migration; docs; hỗ trợ; bằng chứng ecosystem 6 tháng; **L4 i18n parity/ổn định**; GA | Gate Roadmap v0.4: 2 store + 5 plugin do người khác viết pass suites 6 tháng; nếu Date-first, owner phải định nghĩa lại gate (vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) và ghi vào Roadmap/CHANGELOG; 31/07/2027 là Thứ Bảy; không hạ gate âm thầm; EN/VI parity + adding-language test nếu claim full multilingual |

**Ba điểm gãy chưa chốt (01/01/2027 tối):** (1) **D8 (capacity 0.8):** 0.8 chỉ còn scripts/apps/plugins + Git/Claude/REST sources + measure/cost + audit/cost; tree/rights/search/index dời sang 0.9; 0.8 giữ 15/02 nếu đủ 7-8 makers hoặc cắt P0, nếu không là 22/02/2027; (2) **D11 (gate 1.0 vs ngày):** Roadmap v0.4 đòi 2 store + 5 plugin do người khác viết pass suite 6 tháng, không thể đồng thời với GA 31/07/2027. Release plan đề xuất **Gate-first**: giữ gate, 0.9 RC 01/04/2027 là bản ổn định, GA Q1/2028 (mốc tham chiếu 31/01/2028). Nếu owner muốn GA 31/07/2027, phải chủ động định nghĩa lại gate (vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) và ghi rõ vào Roadmap/CHANGELOG; không điều chỉnh lịch âm thầm; (3) **L-D1 (đa ngôn ngữ EN + VI):** audit `release/0.5` chưa có hạ tầng i18n; đề xuất L0 nền 0.6 (P1, không chặn gate), L1 tiếng Việt beta 0.7, L2 full EN+VI 0.8 (hoặc 0.9), L3 nội dung đa ngôn ngữ 0.9, L4 ổn định 1.0; cần 1 maker i18n + 1 biên tập tiếng Việt native; không đủ người thì dời/cắt, không gọi full. Chi tiết ở [release plan §2.1/§3.7](../strategy/release-plan-0.5-1.0.md), [product engineering plan](../strategy/product-engineering-plan.md) (D8, D11, L-D1) và [localization-plan.md](../strategy/localization-plan.md). Brand book/rollout cập nhật đồng bộ khi owner quyết.

**Quy tắc vàng:** release notes + tag + `cargo xtask verify` trước, copy sau. Nếu một tính năng trượt, campaign trượt theo; không nới claim để kịp ngày. Chi tiết claim register và gate ở [rollout plan](brand-rollout-plan.md).

### 3.8 Ngôn ngữ tìm kiếm (SEO) và giới hạn

- **Từ khóa chính:** "open-source agent workspace", "agent workspace with a fact ledger", "self-hosted AI workspace", "agent team workspace", "open-source Notion Agent alternative", "fact ledger for agents".
- **Từ khóa so sánh:** chỉ ở trang so sánh/SEO title, không ở hero: "Notion Agent alternative", "Paperclip alternative", "Obsidian for agents", "second brain for human + agent teams". Cần legal review với "Notion".
- **Không dùng:** "AI-powered", "autonomous", "AI employee", "agentic everything", "Notion clone", "the everything workspace", "10x".
- **Cấu trúc title gợi ý:** "Kepcove: open-source agent workspace with a fact ledger". Không nhồi "Notion" vào brand title.

## 4. Tính cách và cảm xúc mục tiêu

### 4.1 Cảm xúc mục tiêu: Calm command

**Calm command** là cảm giác điềm tĩnh khi biết mình đang cầm lái: bản ghi đang được giữ, agent đang làm việc, cái gì đang chờ mình, và dữ liệu vẫn thuộc về mình. Đây là `[proposal]` của brand strategy, chưa test người dùng.

Cảm giác này có bốn phần:

1. **Chắc về bản ghi:** tôi biết fact này dựa vào đâu, ngày nào, phiên bản nào.
2. **Thấy công việc:** tôi biết agent nào đang làm gì, cái gì đã bàn giao, cái gì còn thiếu.
3. **Rõ ranh giới:** tôi biết cái gì chờ tôi quyết, cái gì đã được phép trước, cái gì rời máy.
4. **Sở hữu:** tôi biết dữ liệu nằm ở đâu, chạy được ở đâu, mang đi thế nào.

**Không phải:** hào hứng với AI, sợ bỏ lỡ, áp lực năng suất, thú vị kiểu trò chơi, cảm giác "AI giỏi hơn tôi", hay cảm giác bị quản lý.

**Phép thử thiết kế:** đưa một asset cho người đang bận việc. Nếu họ thấy "à, tôi thấy nó giữ cái gì và tôi quyết cái gì", đạt. Nếu họ thấy "thêm một công cụ AI đang bán phép màu", trượt. Nếu họ thấy "công cụ này đang quản lý mình", trượt nặng hơn.

**Cách đo ở 0.5:** test 10-15 người (solo builder, AI adopter, team lead) với tên + descriptor + demo; hỏi cảm giác bằng từ của họ, không đưa đáp án. Ghi lại: họ thấy gì, cho ai, khác gì Notion/Obsidian, có muốn thử không. Chưa có baseline; đây là lần đo đầu.

### 4.2 Tính cách: The trusted chief of staff + archivist

Kepcove là người trưởng văn phòng đáng tin cậy gặp người lưu trữ cẩn thận: không hét, không quên, không tự quyết thay bạn, nhớ nguồn của mọi thứ, và nói thẳng khi hồ sơ chưa đủ.

| Nét | Biểu hiện | Nghe như | Không bao giờ | Thể hiện trong thiết kế/UI |
|---|---|---|---|---|
| **Điềm tĩnh** | Không hét, không thúc, không tạo FOMO | "Here is what changed, and what waits for you." | "Act now!", "Don't miss out", "Revolutionary" | Nền giấy ấm, nhịp chậm, không neon, không bounce |
| **Chính xác** | Nói nguồn, ngày, phiên bản, ai duyệt; không "có lẽ" | "Source: the supplier page, recorded 12 December 2026." | "Probably", "trust us", "AI knows" | Bảng rõ, nhãn cụ thể, không giấu chi tiết sau menu |
| **Kín đáo** | Tôn trọng ranh giới; nói rõ ai đọc được và cái gì rời máy | "Here is what leaves your computer, and what does not." | "Totally private", "we never see your data" (khi chưa đúng) | Nói rõ luồng dữ liệu; cảnh báo trusted HTML; không dark pattern |
| **Ấm áp** | Quan tâm đến công việc của người dùng, không phải "bạn thân AI" | "You have three things waiting. Take your time." | "Hey buddy!", "I'm so excited to help!" | Chữ người, câu vừa đủ; không mascot, không emoji trang trí |
| **Có nguyên tắc** | Agent chỉ đề xuất; người duyệt; không tự nhận đúng | "Only people approve." | "Autonomous", "set and forget", "AI employee" | Duyệt là bước rõ ràng; "Yes/No/Later" không giấu; trạng thái chờ/Mist |
| **Minh bạch open-source** | Nói giới hạn, cho xem mã, cho tự chạy, không sợ bị kiểm tra | "Read the limits. Read the code. Run it yourself." | "Proprietary magic", "bank-grade", "enterprise-ready" (khi chưa có) | License, repo, docs, limits, evals được đặt ngang hàng với bán hàng |

**Không phải:** hype man, butler, guru, cảnh sát, hay mascot. Không dùng giọng "chúng tôi thông minh, bạn may mắn có chúng tôi".

### 4.3 Nếu Kepcove là một người

- **Khi bắt đầu dự án:** hỏi "điều gì phải đúng?", ghi lại, không cắt lời, không tự thêm mục tiêu.
- **Khi agent viết sai:** mở nguồn ra, nói "nguồn này đổi ngày 12/12, nên trang này có thể đã cũ", không nói "chắc chắn đúng".
- **Khi được hỏi về bảo mật:** nói cái đã có, cái chưa có, cái gì rời máy. Không nói "an toàn tuyệt đối".
- **Khi ai nhắc tới đối thủ:** tôn trọng, nói khác biệt bằng bằng chứng, đề xuất dùng cùng nếu hợp. Không dìm.
- **Khi nhận dữ liệu riêng:** hỏi cái gì cần ở lại, cái gì sẽ đi ra ngoài, ai đọc được.
- **Khi thành công:** chỉ vào người và đội đã làm, vào nguồn và người duyệt. Không tự khen.

### 4.4 Big Three

| Cảm giác | Nghĩa | Quyết định gì |
|---|---|---|
| **Calm** | Chậm, rõ, không giật, không hét | Chọn màu giấy, nhịp chữ, motion ngắn, ít đường viền, không gamification |
| **Exact** | Cụ thể, có nguồn, có ngày, có phiên bản | Bắt buộc nguồn khi nói số; nhãn rõ; không từ mơ hồ; UI hiển thị dấu vết |
| **Candid** | Nói giới hạn, nói cái gì chưa có, không giả vờ | Luôn có mục "What it does not do"; cảnh báo dữ liệu; không claim trước |

**Ấm áp** là nền, không phải nét tranh giành: giọng thân thiện, không lạnh lùng kiểu enterprise, không cường điệu kiểu startup.

## 5. Giọng nói và tone

### 5.1 Nguyên tắc giọng

1. **Bắt đầu từ công việc của người đọc, không từ sản phẩm.** "Your agent wrote five pages. Here is what still needs you." Không "Kepcove is an amazing platform that..."
2. **Ngắn, cụ thể, người với người.** Một ý một câu; câu dưới 20 từ khi có thể; đoạn dưới 4 dòng trên web.
3. **Nói bằng bằng chứng, không bằng tính từ.** Thay "powerful" bằng "each fact keeps its source, date and history"; thay "secure" bằng điều cụ thể đã làm và chưa làm.
4. **Điềm tĩnh.** Không dấu chấm than, không viết hoa cả câu, không từ giục giã, không "revolutionary", "cutting-edge", "game-changing".
5. **Thẳng thắn về giới hạn.** Luôn có câu "What it does not do yet" và link `docs/limits.md`. Nói rõ cái gì rời máy, cái gì chưa mã hóa, ai đọc được.
6. **Tôn trọng người đọc.** Không nói "dễ thôi", "chỉ cần", "ai cũng làm được". Giải thích thuật ngữ lần đầu; không giấu sau "nền tảng thông minh".
7. **"You" và "your team"; "we" khi nhận trách nhiệm hoặc giải thích lựa chọn.** Không dùng "chúng tôi vui mừng thông báo".
8. **Agent không phải nhân viên.** Agent có page, handbook, task, key, giới hạn. Không gọi "AI employee", "digital worker", "autonomous teammate". "Agent team" là cách nói về nhiều agent phối hợp theo task/playbook; "human + agent teams" là descriptor.
9. **Một nguồn sự thật cho câu chữ.** Tagline, descriptor, CTA viết đúng chính tả và dấu câu trong mục 1; không tự biến tấu.

### 5.2 Cơ chế viết

- **Dấu câu:** không em dash; dùng dấu hai chấm, dấu phẩy, ngoặc đơn. Không lạm dụng chấm phẩy. Dấu chấm cuối tagline và CTA: giữ đúng như bản gốc ("Facts your team and its agents can act on.").
- **Heading:** viết hoa chữ đầu câu (sentence case), trừ eyebrow viết hoa toàn bộ và ngắn. Không Title Case kiểu Mỹ cho mọi heading.
- **Số:** viết số Ả Rập; kèm nguồn/ngày nếu là số liệu; không làm tròn gây hiểu sai; tiền tệ ghi rõ đơn vị; phần trăm ghi rõ mẫu số khi cần.
- **Ngày:** công khai tiếng Anh dùng "31 December 2026" (docs đang dùng lối này); ngày trong release notes dùng ISO nếu tiện. Không viết "31/12" cho khán giả quốc tế.
- **Phiên bản:** "v0.4.0" khi nói bản phát hành; "0.4" khi nói tính năng của dòng đó; không nói "version 0.4.0" lẫn "v4".
- **Viết tắt:** MCP, CLI, SQLite, HTTPS, HTML giữ nguyên; lần đầu có thể giải thích ngắn.
- **Contractions:** "you're", "it's", "we're" dùng vừa phải ở social, email, launch; ít hơn ở docs, security, legal.
- **Emoji:** không dùng trong brand copy, website, docs, release notes, UI. Không dùng emoji thay icon. Community có thể dùng khi trả lời tự nhiên, không nhân danh brand.
- **Hashtag:** tối đa 2, liên quan trực tiếp (ví dụ #opensource #agents); không nhồi #AI #Automation #FutureOfWork. Không hashtag trong subject email.
- **CTA:** dùng động từ cụ thể. "Bring your agents. Keep the facts." nguyên câu khi làm tagline/CTA lớn. Nút: "Read the docs", "View on GitHub", "Download for Mac", "Join the beta" (chỉ khi có beta thật), "See the limits". Không "Get started" nếu chưa có onboarding xong, không "Try free" nếu chưa có sản phẩm dùng được.
- **Không tiêu đề dạng câu hỏi tu từ** ("Ready to transform your workflow?"). Được phép câu hỏi thật trong FAQ và docs.
- **Không so sánh với "đối thủ X" trong tiêu đề chính** trừ trang so sánh có legal review.

### 5.3 Tone theo ngữ cảnh

| Ngữ cảnh | Tone | Nên | Tránh | Ví dụ |
|---|---|---|---|---|
| Hero website | Điềm tĩnh, tự tin, cụ thể | Descriptor + tagline + một câu giá trị + CTA | "AI-powered", "unleash", "all-in-one" | "Facts your team and its agents can act on." |
| Landing section | Rõ lợi ích, có bằng chứng | Một tính năng, một kết quả, một giới hạn nếu cần | Liệt kê 20 feature không có ưu tiên | "A correction adds a version. Nothing is overwritten." |
| Docs | Trực tiếp, hướng dẫn, kiên nhẫn | "Type this", "You will see", link tới limits | Hài hước, mơ hồ, ẩn bước | "Run `kepcove server new team` and open the link." (tên lệnh sau 0.6) |
| Release notes | Chính xác, không giấu | Cái mới, cái sửa, cái giới hạn, cách nâng cấp | Hứa tương lai, từ "revolutionary" | "Views now let you keep a copy only for yourself." |
| UI (nút, nhãn, lỗi) | Ngắn, rõ, nói việc tiếp theo | "What changed?" "Say yes to this version." | Đùa, mơ hồ, lỗi kỹ thuật trần | "This page changed since you said yes. Read the new version." (mẫu đề xuất) |
| Email | Cá nhân, lịch sự, một mục đích | Lý do viết, một việc cần làm, cách trả lời | Dài dòng, bán hàng nhiều lần, giả "Re:" | "We are opening a small beta. Here is what it includes." |
| Social (X/LinkedIn) | Người, cụ thể, không quảng cáo lộ liễu | Một ý, một bằng chứng, một câu hỏi thật | Clickbait, "10x", thread không có nội dung | "Agents can do the work. The receipts are the hard part." |
| Support | Kiên nhẫn, chịu trách nhiệm, không đổ lỗi | Xác nhận vấn đề, bước tiếp theo, thời hạn thật | "Bạn đã làm sai", hứa không có căn cứ | "I can reproduce this. Here is what we will do next." |
| Security / data | Rõ, không giảm nhẹ, có dẫn chứng | Cái gì bảo vệ, cái gì chưa, cách giảm rủi ro | "An toàn tuyệt đối", "bank-grade", "không ai đọc được" | "Everyone in a space can read all of its pages in 0.4." |
| Legal / privacy | Chuẩn xác, dễ đọc nhất có thể | Định nghĩa, phạm vi, ngày hiệu lực | Mơ hồ có lợi cho mình | Dùng legal review; không tự viết |
| Phản hồi công khai | Bình tĩnh, ghi nhận, cụ thể | Cảm ơn, xác nhận điều đúng, sửa điều sai, hẹn mốc | Tranh cãi, mỉa mai, xóa bình luận trái chiều | "You are right that we do not have SSO yet. Here is what 0.4 supports today." |

### 5.4 Tiếng Việt và bản địa hóa

- **Chính sách ngôn ngữ (cập nhật 01/01/2027 tối):** tiếng Anh tiếp tục là mặc định và fallback toàn cầu; **tiếng Việt (`vi-VN`) là ngôn ngữ đầu tiên được hỗ trợ đầy đủ**. Website: English ở root, tiếng Việt ở `/vi/`; UI/docs theo người dùng, nội dung gốc theo tác giả. Chi tiết, lộ trình và quyết định owner: [localization-plan.md](../strategy/localization-plan.md).
- **Nguyên tắc:** giữ tên Kepcove, command/key/field/route/brand; không dịch identifier. Không tự động dịch fact/quote/nguồn; bản dịch là dẫn xuất có nguồn, có nhãn và stale theo bản gốc. Bản dịch không được thêm claim hoặc làm mềm giới hạn.
- **Xưng hô và giọng:** mặc định "bạn" (người đọc) và "chúng tôi" (Kepcove); không trộn "tôi"; không tự đoán "anh/chị"; giữ giọng điềm tĩnh, ngắn, nói việc tiếp theo; giữ đủ dấu tiếng Việt, không viết tắt dấu.
- **Thuật ngữ:** dùng [Phụ lục C](#phụ-lục-c-đối-chiếu-thuật-ngữ-anh---việt-nhanh) và bảng glossary trong [localization-plan.md](../strategy/localization-plan.md) §5.1; "agent" giữ nguyên; "fact" là "sự thật có nguồn" hoặc giữ `fact` sau lần giải thích; "receipt" là "biên lai"/"bằng chứng"; "approval" là "phê duyệt"; "mandate" là "ủy quyền có giới hạn"; "space" là "không gian"; phân biệt `vault` (kho ghi chú/Markdown store) với `Vault` bí mật (két an toàn). Không dịch "fact ledger" thành "sổ cái" trần.
- **Tagline/CTA tiếng Việt (bản nháp `[proposal]`, chưa chốt; giữ English master; test 10-15 người trước khi dùng):** primary "Sự thật để đội của bạn và agent hành động."; CTA "Mang agent của bạn. Giữ sự thật."; brand line "Tri thức biết giữ lời."; descriptor "Không gian làm việc agent mã nguồn mở cho đội người + agent."; campaign hook "Bộ não thứ hai của bạn đã có đội." (chỉ sau test); dòng phụ "Nơi đội agent làm việc. Dưới sự quan sát của con người." Không dùng "não thứ hai" trần, "AI đột phá", "tự động hóa toàn diện", "nhân viên AI".
- **UI/UX tiếng Việt:** kiểm font/line-height/tracking cho dấu chồng; không cắt dấu; dự phòng text expansion ~30% và test 320-1440 px/200% zoom; `lang="vi"`/`dir`; `bạn`/`chúng tôi`; ngày `dd/mm/yyyy` hoặc `31 tháng 12 năm 2026` cho công khai (không trộn với English `31 December 2026`); số/tiền theo `vi-VN`; IME Telex/VNI; screen reader; nút/label không giả định độ dài tiếng Anh. Không đặt chữ cần dịch trong ảnh; alt/aria cũng dịch.
- **Agent/nội dung:** agent trả lời theo ngôn ngữ người yêu cầu; starter pages/tour/handbook/skill tiếng Việt theo locale khi tạo space; space cũ không tự dịch; quote gốc giữ nguyên. Plan/playbook tiếng Việt cần bảng ngôn ngữ và nhãn dòng riêng; chưa hỗ trợ thì nói rõ, không claim.
- **Không dùng** "não thứ hai" trần, "AI đột phá", "tự động hóa toàn diện", "nhân viên AI"; không claim "đã xác minh"/"mã hóa"/"riêng tư" mạnh hơn bản tiếng Anh.

### 5.5 Viết lại: dở thành tốt

| Dở (không dùng) | Tốt (dùng) | Lý do |
|---|---|---|
| "Unleash your AI workforce and 10x your productivity." | "Bring your agents. Keep the facts." | Bỏ hype, bỏ số không nguồn, nói đúng việc |
| "AI-powered knowledge OS for the autonomous company." | "An open-source agent workspace for human + agent teams." | Đúng category, không hứa công ty tự vận hành |
| "Never lose a fact again." | "A correction adds a version. Nothing is overwritten." | Cụ thể, kiểm được |
| "Your AI team works while you sleep." | "Agents can take the work. You decide what counts." | Không hứa autonomy; giữ người duyệt |
| "Enterprise-grade security, bank-level encryption." | "No encryption in 0.4. Everyone in a space can read its pages. Use a separate space for what is private." | Thật, có thể kiểm; không claim khi chưa có |
| "The open-source Notion clone." | "Not a Notion clone. A fact ledger for the work your agents do." | Không tự nhận clone, không dùng tên đối thủ làm nhãn |
| "Every change waits for your yes." | "Agents propose. People approve. A mandate can accept limited changes ahead of time; those are never called approved." | Chính xác với mandate và luồng duyệt |
| "It just works." | "Bring the agents you use. Point Kepcove at a folder; an agent suggests what comes in, and you say yes." | Cụ thể, đúng v0.4 |
| "Your second brain, now with AI." | "Your second brain has a team." (chỉ campaign hook, sau test) | Hook có chủ ngữ, không dùng "second brain" trần |
| "Trusted by teams at Acme, Globex." | "Open source. Your files. A public list of limits." | Không bịa khách hàng; dùng bằng chứng thật hiện có |

## 6. Lexicon: từ dùng, từ tránh, cách viết tên

### 6.1 Từ cốt lõi

| Từ | Nghĩa | Dùng ở đâu | Đừng nhầm với |
|---|---|---|---|
| **fact** | Một khẳng định được ghi lại, có nguồn, ngày ghi nhận, lịch sử phiên bản | Docs, UI, marketing | "truth", "verified claim", "fact-checked fact" |
| **fact ledger** | Tập hợp fact và quan hệ của chúng trong một space; sổ ghi sự thật có nguồn | Định vị, category, website | Sổ cái kế toán, blockchain, "database" thuần |
| **receipt(s)** | Nguồn, ngày, lịch sử, người duyệt để kiểm tra một fact hoặc thay đổi | Marketing, brand line, launch | "Bằng chứng tuyệt đối", "chứng nhận đúng"; không phải nhãn UI chính thức nếu chưa kiểm tra |
| **source** | Link, quote, tài liệu mà fact dựa vào, được ghi lại | Docs, UI, marketing | "Đã được kiểm chứng độc lập"; sản phẩm không tự mở link hay soát quote |
| **as-of** | Góc nhìn tại một ngày: điều đã được ghi nhận hoặc công khai tính đến ngày đó | Docs, views, marketing kỹ thuật | "Real-time", "mới nhất ngay lúc này" |
| **history / version** | Mỗi lần sửa là một phiên bản mới; không ghi đè | Docs, UI, marketing | "Edit history" kiểu Google Docs; "undo" |
| **stale / out of date** | Điều gì đó dựa trên fact đã đổi; trang nói nó đã cũ | Docs, UI, marketing | "Tự động sửa", "tự cập nhật"; sản phẩm chỉ báo, không tự sửa |
| **approval / yes** | Một người đọc đúng phiên bản và đồng ý; agent không duyệt được | Docs, UI, marketing | "Agent approved", "đúng sự thật"; phê duyệt không bảo đảm nội dung đúng |
| **mandate** | Một loại thay đổi được người duyệt trước, có kiểm tra, giới hạn, thời hạn; tạm dừng và thu hồi được | Docs, UI, marketing | "Auto-approve mọi thứ"; thứ mandate chấp nhận không gọi là approved |
| **space** | Nơi người và agent làm việc; v0.4 mọi thành viên trong space đọc được mọi trang | Docs, UI | "Private workspace", "vùng riêng tư"; muốn riêng thì tách space |
| **page** | Đơn vị nội dung trong space; có lịch sử, bình luận, quyền, view | Docs, UI | "Note" khi nói về sản phẩm; "document" khi nói chung |
| **kind** | Loại trang với thuộc tính, rule, check | Docs, UI | "Template", "schema" (khi nói với người dùng) |
| **view** | Bảng, số, biểu đồ đọc từ pages, tôn trọng quyền người xem | Docs, UI | "Dashboard" (ẩn sau menu), "report" tĩnh |
| **trusted HTML** | HTML/JS chạy sau khi một người tin đúng phiên bản; có cảnh báo rõ | Docs, UI, security | "Sandbox tuyệt đối", "chạy mọi thứ"; không có action trong 0.4 |
| **spaces as code** | Kinds, rules, views, mandates nằm trong file, hand in cho người duyệt | Docs, marketing kỹ thuật | "Infrastructure as code" nói chung; không chạy code trên server |
| **agent** | Thành viên có page, handbook, key, giới hạn; trên server chỉ đề xuất | Docs, UI, marketing | "AI employee", "autopilot", "digital worker" |
| **agent team / team of agents** | Nhiều agent nhận task, phối hợp qua task/playbook/lock/handoff | Docs, marketing khi đã có bằng chứng | "Autonomous company"; "agent team" không thay "human + agent teams" |
| **human + agent teams** | Cụm descriptor: người và agent cùng làm trong một workspace | Descriptor, website, pitch | "Human-in-the-loop" (quá kỹ thuật, hàm ý chỉ kiểm tra sau) |
| **handbook** | Page mô tả vai trò, giới hạn của một agent; đổi phải chờ duyệt | Docs, UI | "System prompt", "job description" |
| **playbook / run** | Quy trình lặp lại gồm các bước; một lần chạy là run; người ký | Docs, UI | "Workflow" trần, "automation" |
| **Today** | Trang trong app cho việc đang chờ bạn | UI, docs | "Inbox" (dùng cho agent), "dashboard" |
| **Only for me / Yours** | View cá nhân, không ai khác thấy; HTML của bản cá nhân dùng view for-all | UI, docs | "Private page"; nhắc rõ đây là view cá nhân, không phải mô hình private spaces hay ACL từng page cho từng cá nhân dự kiến 0.9 |
| **Run it / Stop / Take it back** | Chạy script đã tin; dừng trên màn hình; thu hồi tin | UI, docs, trusted HTML | "Sandbox", "ban" |
| **runner / DeepAgent** | Tiến trình chạy script/agent theo bundle; DeepAgent chạy trên Mac, có giới hạn, đọc đi DeepSeek | Docs, UI, security | "Tự host nên không gửi gì đi"; "chạy 24/7 an toàn" |
| **marketplace** | Chỗ có agent/plugin đi kèm chương trình, hoặc thêm từ thư mục của bạn | Docs, UI | "Chợ ứng dụng công khai"; v0.4 không tải gì từ internet |
| **source tray / quote-check** | Tính năng nguồn dự kiến 0.6; chưa có ở v0.4 | Chỉ docs/launch khi đã ship | Không dùng trước 0.6; không nói "connector" như đã có |

**Lưu ý về nhãn UI:** brand strategy có nhắc "Source & history" và "Review" như gợi ý. Trong v0.4.0 chưa xác nhận "Source & history" là nhãn UI chính thức. Khi viết marketing, mô tả bằng "sources, history and approvals" hoặc "receipts"; khi viết hướng dẫn UI, dùng đúng nhãn đang có trong app. Không bịa nhãn UI.

### 6.2 Từ tránh và từ thay thế

| Tránh | Vì sao | Dùng |
|---|---|---|
| AI-powered, AI-driven, AI-first | Sáo, không nói được gì | "agent workspace", "agents you bring" |
| Autonomous, autopilot, set and forget | Trái nguyên tắc người duyệt; hứa quá mức | "Agents can take the work. People approve." |
| AI employee, digital worker, virtual teammate | Biến agent thành nhân viên; tạo kỳ vọng sai | "agent", "agent team", "members" |
| Second brain (trần) | Use case, không phải category; dễ thành buzzword | Chỉ dùng nguyên câu "Your second brain has a team." sau test |
| Notion clone, open-source Notion Agent (nhãn chính) | Tự đặt mình vào bóng đối thủ; hứa feature parity | "open-source agent workspace with a fact ledger"; "open-source Notion Agent alternative" chỉ ở SEO/so sánh |
| Knowledge OS, everything workspace, workspace of the future | Vô nghĩa, giống mọi sản phẩm | Descriptor + lợi ích cụ thể |
| Better answers, smarter agents, 10x, supercharge | Claim không đo được; trái guardrail | "Facts your team and its agents can act on."; bằng chứng về nguồn/lịch sử/duyệt |
| Verified truth, guaranteed facts, fact-checked | Hàm ý sản phẩm tự kiểm chứng; không đúng | "facts with sources and history"; "approved by a person"; "receipts" |
| Enterprise-grade, bank-level, military-grade | Không có chứng nhận; phóng đại | Nêu đúng tính năng và giới hạn; "self-host"; "you run it" |
| Encrypted, end-to-end encrypted, SSO, SOC2, compliant | Chưa có ở v0.4; chỉ nói sau khi ship/chứng nhận | "No encryption in 0.4". 0.9 dự kiến OIDC là mặc định; SAML/SCIM chỉ nếu khách trả tiền + owner duyệt; encryption at rest mặc định cho server folder và backup; E2E/client-side sau 1.0 trừ khi owner duyệt riêng. Chỉ nói khi owner duyệt công bố |
| Real-time, sync everything, works with every app | Chưa có; gây hiểu nhầm | "folder in step"; "MCP and CLI"; "connectors planned for 0.6+ (only when shipped)" |
| Seamless, effortless, magic, just works | AI tell, không kiểm được | Mô tả bước cụ thể người dùng làm |
| Unleash, revolution, disrupt | Hype, không phù hợp calm command | Động từ cụ thể: bring, keep, read, run, approve |
| Trusted by, customers love, thousands of teams | Chưa có khách hàng/case study thật | "Open source. Your files. Public limits."; dùng bằng chứng thật khi có |

### 6.3 Quy tắc viết tên

- **Kepcove:** một chữ, K hoa, còn lại thường. Không "KepCove", "Kep Cove", "KEPCOVE" (trừ toàn bộ chữ in trong asset đặc biệt), không "the Kepcove". Sở hữu: "Kepcove's". Không thêm "™" cho đến khi có hướng dẫn legal; không dùng "®" khi chưa đăng ký.
- **CLI/package/repo/domain:** chữ thường `kepcove`; `github.com/kepcove`; `kepcove.com`; `kepcove.dev`; lệnh `kepcove` (từ 0.6).
- **Tên tính năng:** dùng đúng nhãn UI khi nói về UI (ví dụ "Only for me", "Run it", "Take it back", "Today"). Khi nói chung, viết thường: trusted HTML, views, spaces as code, fact ledger.
- **Danh từ ghép:** "open-source agent workspace" (có gạch nối khi đứng trước danh từ), "open source" khi đứng một mình; "self-hosted" khi là tính từ, "self-host" khi là động từ/danh từ; "human + agent teams" giữ dấu cách quanh dấu cộng trong descriptor.
- **Viết hoa heading:** sentence case; eyebrow được viết hoa toàn bộ và ngắn, không quá 5-7 từ.
- **Tên người và công ty trong demo:** Fernhill, Ana, Tom là hư cấu. Luôn ghi "Fernhill is invented" hoặc tương đương khi dùng ảnh/GIF/script. Không dùng tên khách hàng thật, số điện thoại, địa chỉ, hay đường dẫn thư mục nhà (theo `AGENTS.md`).
- **Tên đối thủ:** viết đúng thương hiệu của họ; chỉ trong ngữ cảnh so sánh, có nguồn và ngày; không dùng làm tên sản phẩm của mình.

### 6.4 Tên gói / sản phẩm (chưa chốt)

| Tên | Trạng thái | Ghi chú |
|---|---|---|
| **Kepcove** (open-source, self-host) | `[validated]` license MIT/Apache; tên `[proposal]` | Dùng cho repo, CLI, docs, sản phẩm |
| **Kepcove for Mac** | Định hướng | App Mac v0.4 có sẵn; cần thống nhất cách gọi khi phát hành |
| **Kepcove Cloud / Pro** | `[assumption]` chưa duyệt | Vision hiện nói "not a hosted service"; cần owner quyết và sửa Vision trước khi nói công khai |
| **Kepcove Teams** | `[assumption]` chưa duyệt | Không dùng tên gói/giá trên website trước khi owner chốt |
| **Kepcove Enterprise** | `[assumption]` chưa duyệt | Chỉ dùng khi có SSO/audit/hỗ trợ tương ứng đã ship và owner duyệt |
| **Kepcove AI** | Không dùng | AI là tính năng, không phải brand |
| **Kepcove Notion** | Không dùng | Không đưa tên đối thủ vào tên sản phẩm |

**Quy tắc:** không công bố tên gói, giá, hay cloud trước quyết định owner. Giá thử nghiệm trong research ($12-15/$20-25) là giả thuyết, không phải giá đã chốt; không đưa lên website khi chưa duyệt.

### 6.5 Tên cũ Factkeep

- **Nội bộ:** Factkeep chỉ còn là codename lịch sử trong tài liệu nội bộ, migration runbook, repo archive và alias kỹ thuật. Không dùng trong tên sản phẩm, package, CLI, website, README, docs hiện hành, email, slide, demo, hay câu chuyện bán hàng.
- **Không "built on Factkeep":** cấm tuyệt đối trong mọi bản công khai, kể cả trang Trust, footer, App Store, press kit, email. Nếu cần nói về engine, nói về Kepcove và kiến trúc của nó.
- **Trang migration:** một trang riêng, tên trung tính, không link từ nav chính, `noindex`; chỉ nêu tên cũ một lần trong ngữ cảnh "trước 0.6", có ngày, có hướng dẫn chuyển. Legal duyệt câu chữ.
- **Archive repo:** giữ lịch sử và release cũ ở chế độ đọc; banner chuyển sang Kepcove; không dùng Factkeep cho bản phát hành mới. Chính sách chữ trong CHANGELOG cũ do owner/legal quyết (xem rollout plan §9 và D14).

### 6.6 Tên agent

- `admin` là agent đi kèm trong v0.4 (DeepAgent trên Mac, có thể dùng harness khác cho admin nếu plugin xin và người duyệt). `researcher`, `writer`, `builder` là agent dự kiến 0.6-0.7, chưa ship đủ; không nói như đã có.
- Tên agent là **vai trò**, viết thường: "the admin agent", "a researcher agent". Không đặt tên người thật cho agent đi kèm; không gọi "nhân viên".
- Trong demo, tên người và agent là hư cấu; ghi rõ. Agent do người dùng đặt tên có thể là bất kỳ tên nào; không dùng tên đó làm chứng thực.

## 7. Messaging guardrails

### 7.1 Quy tắc vàng

1. **Version trước, câu sau.** Chỉ claim tính năng đã có trong release notes + tag + kiểm chứng. Ghi version lên mọi asset trước khi đăng: "Claims checked against v0.4.0, 01/01/2027" hoặc version tương ứng.
2. **Có nguồn hoặc không nói.** Số liệu, tên khách hàng, kết quả, trích dẫn đều phải có nguồn thật, ngày, phạm vi. Không bịa, không làm tròn có lợi, không ghép số từ test khác.
3. **Không hứa tốt hơn.** Không "trả lời tốt hơn", "agent thông minh hơn", "chính xác hơn", "10x". Bán bằng nguồn, lịch sử, phê duyệt, sở hữu, tiết kiệm ngữ cảnh khi có số đo.
4. **Người duyệt luôn hiện diện.** Không hứa autonomy, công ty không người, "set and forget". Nói rõ cái gì chờ người, cái gì mandate cho phép trước.
5. **Giới hạn là một phần của thương hiệu.** Mỗi trang sản phẩm có link tới limits; mỗi launch có mục "What it does not do yet". Không giấu, không nói giảm.
6. **Không nói xấu đối thủ.** So sánh trung thực, có nguồn, có ngày; không dùng tên đối thủ trong hero/tên/tagline; "Notion" cần legal review.
7. **Không dùng bằng chứng giả.** Không logo khách hàng, không testimonial bịa, không "trusted by", không case study khi chưa có. Fernhill là hư cấu, phải ghi rõ.
8. **Một tên công khai.** Kepcove. Không "built on Factkeep"; không để lọt tên cũ trong copy, ảnh, metadata, email, alt text.
9. **Khi nghi ngờ: dừng và hỏi.** Product-owner giữ claim register; legal cho tên, so sánh, privacy, security; owner duyệt công bố.

### 7.2 Ma trận an toàn claim

| Chủ đề | Được nói (kèm điều kiện) | Không được nói | Ghi chú |
|---|---|---|---|
| **Fact ledger** | "Every fact keeps its source, date and history." "A correction adds a version. Nothing is overwritten." (v0.4) | "Mọi sự thật đều được kiểm chứng", "verified truth", "fact-checked", "sản phẩm tự kiểm tra nguồn" | Nguồn là link/quote được ghi; `docs/limits.md`: không mở link, không soát quote với nguồn |
| **Nguồn** | "Facts rest on sources; sources stay in the record." "You can tell where a number came from, on which day, and who approved it." (khi đúng luồng) | "Nguồn nào cũng đúng", "tự động xác minh", "chống hallucination" | Quote-check là dự kiến 0.6, không phải v0.4; không nói trước |
| **Stale** | "What rests on a changed fact says it is out of date." "It tells you; you decide." | "Mọi trang cũ đều được phát hiện", "tự động sửa", "luôn cập nhật" | v0.4 biết stale cho pages agent làm trong task có nguồn; không biết mọi ghi chú chỉ link nhau; không tự sửa |
| **Phê duyệt** | "Agents propose. People approve." "Only a person can say yes to a version." "A mandate can accept limited changes ahead of time; those are never called approved." | "Mọi thay đổi đều chờ bạn", "agent tự duyệt được", "mọi thứ đều cần yes" | Có trang agent viết không chờ yes; mandate chấp nhận trước; nói rõ nếu cần chính xác |
| **Agent** | "Bring the agents you already use, over MCP or CLI." "An agent with a key can propose; it cannot approve." | "Mọi AI agent tự động vào", "mọi app đều kết nối", "agent tự chủ" | OAuth cho remote agent chưa có; trên server tên tác giả đến từ key; không có server thì không có bằng chứng danh tính |
| **Sở hữu dữ liệu** | "Your files stay yours." "Markdown, Git, SQLite. Run it yourself. Export." "MIT or Apache-2.0." | "Mã hóa đầu cuối", "không ai đọc được", "hoàn toàn riêng tư", "xóa được fact" | Không mã hóa; mọi thành viên space đọc được mọi trang; không xóa fact (đánh dấu `wrong`); old versions vẫn đọc được |
| **Riêng tư** | "Everyone in a space can read all of its pages in 0.4. Use another space for what is private." | "Private page", "page-level privacy", "ACL từng page cho từng người", "chỉ bạn thấy" (trừ view Only for me, nói rõ) | 0.4 chưa có private spaces. 0.9 dự kiến private spaces + chia sẻ page vào space + desk; quyền cấp theo space, không có ACL từng page cho từng cá nhân. Không mô tả thành "mỗi người có quyền riêng trên từng page" |
| **Cloud** | "Kepcove is self-hostable. Run the server yourself." | "Hosted cloud", "Kepcove Cloud", "không cần tự vận hành" | v0.4 không có hosted; Vision hiện nói "not a hosted service"; cloud là quyết định owner; không marketing trước |
| **Bảo mật** | Nêu đúng: key, role, scopes, approvals, backup; nói rõ v0.4 chưa mã hóa, chưa SSO, chưa audit export | "Enterprise-grade", "bank-level", "SOC2", "HIPAA", "GDPR compliant", "E2E mặc định", "SAML mặc định", "an toàn tuyệt đối" | 0.9 dự kiến OIDC (mặc định), encryption at rest cho server folder + backup (mặc định), audit export; SAML/SCIM chỉ nếu khách trả tiền + owner duyệt; E2E/client-side sau 1.0 trừ khi owner duyệt riêng; chứng nhận chỉ nói khi có; security review bắt buộc |
| **Trusted HTML** | "HTML and JavaScript run only after a person trusts that exact version." Kèm cảnh báo `may_reach`, frame address, Stop/Take it back, giới hạn 0.4 | "Sandbox tuyệt đối", "an toàn 100%", "chạy mọi script", "action trên space" | v0.4 không có `factkeep.do`; script đọc rows theo quyền người xem; có thể gửi dữ liệu qua địa chỉ frame; chưa thử Firefox/Safari/phone/screen reader |
| **Mac app** | "A Mac app for Apple silicon and Intel." "Not signed by Apple; macOS may block it until you allow it." "No auto-update yet." | "Cài là chạy", "tự cập nhật", "native mọi nơi" | v0.4: không ký Apple, không auto-update, không mở server của team khác; chỉ macOS |
| **DeepAgent / runner** | "Runs on a Mac you choose; off until you turn it on; behind a wall, with limits." "What it reads goes to DeepSeek; each piece of work costs money there." | "Chạy 24/7 an toàn", "dữ liệu không rời máy", "thay thế nhân viên", "đã được chứng minh toàn bộ" | v0.4: harness/model thật chưa được chứng minh; một số test Stop/limits chạy một lần; chỉ Mac; nói rõ giới hạn |
| **Views / Only for me** | "A view only for you stays on your desk; nobody else sees it." | "Private page", "riêng tư hoàn toàn" | Bản cá nhân không giữ HTML; HTML dùng view for-all; nói rõ nếu nói sâu |
| **Office files** | "View Word, PowerPoint, PDF and Excel in the app; an agent can change cells or parts; each change is marked." | "Sửa Excel/Word ngay trong app", "giữ nguyên định dạng mọi thứ", "PDF sửa được" | v0.4: không sửa Office trong browser; PDF không sửa được; Word/PowerPoint chỉ hiện words, không hiện layout |
| **Tìm kiếm** | "Search finds words in Excel, Word, PowerPoint and text." | "Tìm được mọi thứ", "tìm trong PDF" | v0.4 không tìm chữ trong PDF; file rất dài chỉ biết một phần |
| **Connectors** | "Folder in step is available in 0.4." Chỉ nói RSS/Git/REST/Claude sessions khi release tương ứng xác nhận | "Kết nối mọi nguồn", "tự động lấy dữ liệu từ RSS/Git/Claude" ở v0.4 | 0.6 dự kiến folder/RSS; 0.8 dự kiến Git/Claude/REST; chưa ship |
| **Built-in agents** | "Admin runs behind a wall on a Mac, if you turn it on." Chỉ nói researcher/writer/builder khi 0.6/0.7 xác nhận | "Đội agent có sẵn đầy đủ", "thuê agent có sẵn" | 0.6 dự kiến admin/researcher; 0.7 writer/builder; giới hạn runner Mac |
| **Package / cài đặt** | "Download from releases or build with Rust." (v0.4) | "One-command install", "cài trong 1 phút" trước khi có package | v0.4 chưa có package manager; 0.6 dự kiến installer/package; chỉ nói khi ship |
| **Giá / gói** | "Open source. Self-host." Nêu giá chỉ khi owner duyệt | Giá, gói Cloud/Pro/Teams, "free forever", "rẻ hơn X" | Giá trong research là giả thuyết; chưa có quyết định |
| **Kết quả đo** | Nêu đúng tên test, ngày, cách làm, kết quả, giới hạn; dẫn link | "Trả lời tốt hơn", "chính xác hơn", "10x", "tiết kiệm 56% token" không kèm bối cảnh | Xem 7.5; số đo là scripts thay agent, công ty hư cấu; không dùng ở hero |
| **Khách hàng / case study** | Chỉ khi có khách thật, đồng ý, số đo thật, ngày, version | Logo khách hàng chưa xin phép, quote bịa, "trusted by", case study ghép | Chưa có khách hàng thật tại 01/01/2027; Fernhill là hư cấu |
| **Open source** | "MIT or Apache-2.0, at your choice." "Code on GitHub." | "Open-core", "mã nguồn mở nhưng..." (nếu chưa có mô hình), "miễn phí mãi mãi" | License kiểm ở v0.4; nếu sau này có gói trả phí, phải nói rõ phần nào mở |
| **Đối thủ** | Câu so sánh có nguồn, ngày, trung thực | "Notion clone", "tốt hơn Paperclip", "thay thế hoàn toàn", "đối thủ lỗi thời" | Trang so sánh cần legal; cập nhật định kỳ |

### 7.3 Claim register: mỗi câu công khai có hồ sơ

Mọi claim dùng ở website, launch, social, email, sales deck, docs bán hàng phải có dòng trong **claim register** (mẫu và quy trình ở [rollout plan](brand-rollout-plan.md) §15.4). Tối thiểu các trường:

- **Claim:** câu hoặc ý được nói.
- **Version:** bản đã ship (ví dụ v0.4.0) và ngày kiểm.
- **Bằng chứng:** file trong repo/tag, link docs, test/eval, hoặc câu trong release notes.
- **Giới hạn đi kèm:** câu bắt buộc phải có (ví dụ "Everyone in a space can read all its pages").
- **Trạng thái:** `[validated]`, `[planned]` (không được đăng), `[retired]`.
- **Người duyệt:** product-owner + owner; legal nếu thuộc diện legal.
- **Ngày duyệt / ngày hết hạn rà soát:** claim quá hạn thì không đăng.

Không dùng brand book như giấy phép claim. Brand book nói nguyên tắc; release notes và claim register nói cái được nói.

### 7.4 Nói về giới hạn, dữ liệu và bảo mật (mẫu câu đã đối chiếu v0.4.0)

Dùng các câu này làm nguồn cho trang Security/Data/FAQ; giữ đúng ý, không làm nhẹ đi:

- "Everyone in a space can read all of it, also each agent with a key. Use another space for what is private." (`v0.4.0:README.md`)
- "There is no encryption. The rights on your files are the only protection." (`v0.4.0:docs/limits.md`)
- "No wall inside a store. Everyone in a space can read all of its pages." (`v0.4.0:docs/limits.md`)
- "The web app was used only in Chromium on macOS. Nobody has tried it with a screen reader, in Safari or Firefox, on a real phone, or behind a real proxy with TLS." (tóm tắt từ `v0.4.0:docs/limits.md`; giữ đúng các giới hạn, không nói "đã hỗ trợ mọi trình duyệt")
- "A page's or view's HTML scripts run only after a person trusts that exact version... It can still make its own frame go to another address, with what it reads in the address; browsers do not stop that, and the question says so." (`v0.4.0:README.md`)
- "What a DeepAgent reads goes to the model of DeepSeek, and each piece of work costs money there. Do not use it in a space with pages that must not leave your company." (`v0.4.0:README.md`)
- "The marketplace has only what comes with the program. It fetches nothing from the internet, takes a folder of your own, and runs nothing before your yes." (`v0.4.0:README.md`)
- "No proof of who wrote without a server. On a server, the name comes from the key." (`v0.4.0:docs/limits.md`)

**Cách viết:** "Here is what it does. Here is what it does not do yet. Here is what leaves your computer. Here is how to stay safe." Không chôn giới hạn ở chân trang; đặt cạnh lợi ích.

### 7.5 Số liệu đánh giá: được dùng thế nào

`v0.4.0:README.md` và `knowledge/Vision.md` có các con số đã công bố:

- Trong một bài kiểm tra, nhóm agent dùng server đúng 389/400, so với 399/400 khi dùng chung thư mục Git, nhưng dùng ít token hơn 56%.
- Bài thứ hai: 85,6 điểm so với 97,8/100.
- Server không mất việc trong 24.279 task khi chương trình bị giết; 1.632 tấn công từ space này sang space khác không lộ và không đổi gì; chạy ngày 28/12/2026, với script thay agent.
- Một bài hand-over: 12 job đạt 136/144 điểm; một bảng vẫn ghi sai ngày.

**Quy tắc sử dụng:**

- Chỉ dùng trong bài kỹ thuật/phương pháp, không dùng ở hero, không dùng làm cam kết chất lượng, không dùng để nói "trả lời tốt hơn".
- Luôn nêu bối cảnh: công ty hư cấu Fernhill, script thay agent, ngày, bài test, link; nói rõ kết quả không cho thấy câu trả lời tốt hơn.
- "Ít token hơn 56%" chỉ đúng cho bài test đó, với cách đo đó; không nói thành "tiết kiệm 56% chi phí" hay "rẻ hơn một nửa" chung chung.
- Không ghép số từ các bài test khác nhau. Không nói "389/400" như tỷ lệ thành công của sản phẩm.
- Nếu số liệu được cập nhật bởi release sau, dẫn version mới và nguồn mới; claim cũ phải ghi ngày.

### 7.6 Đối thủ, "Notion" và câu nói tiêu cực

- Chỉ so sánh khi có nghiên cứu cập nhật, có ngày; ghi rõ nguồn; không dùng thông tin cũ hoặc tin đồn.
- Không dùng "Notion" trong tên sản phẩm, logo, tagline, hero, tên gói; chỉ trong trang so sánh, bài SEO, câu trả lời "khác gì Notion". Cần legal review; không ngụ ý Notion tài trợ, chứng thực hay hợp tác.
- Không nói "Notion clone", "Notion alternative" trong hero; "alternative" chỉ ở SEO/so sánh và phải nói rõ khác biệt fact-level.
- Có thể nói "dùng cùng": Paperclip, Claude Code, Codex, Cursor, Obsidian. Chỉ nói khi đã kiểm chứng tích hợp ở version tương ứng; "Obsidian" v0.4 chỉ ở mức "vault là thư mục Markdown; chưa thử với Obsidian đang mở" (limits).
- Không dìm đối thủ, không nói họ "lỗi thời", "không an toàn", "chỉ là...". Nói cái mình làm và cái họ làm tốt.

### 7.7 Khách hàng, testimonial, case study

- Tính đến 01/01/2027 **chưa có khách hàng thật, case study hay testimonial nào được ghi nhận** trong product truth/research. Không tạo ra cái nào.
- **Fernhill** là công ty hư cấu trong demo/README; mọi ảnh, GIF, video, bài viết dùng Fernhill phải ghi rõ "Fernhill is invented" hoặc câu tương đương.
- Khi có design partner/khách thật:
  - Xin phép bằng văn bản cho tên, logo, vai trò, công ty, nội dung, kênh đăng.
  - Dùng đúng lời họ nói; không cắt ghép làm đổi nghĩa; không thêm số liệu họ không cung cấp.
  - Ghi ngày, version, phạm vi; nói rõ đây là một trải nghiệm, không phải cam kết chung.
  - Không đổi "design partner" thành "customer" nếu họ chưa trả tiền hoặc chưa đồng ý.
  - Không dùng logo khách hàng trên website như "trusted by" khi chưa có số lượng/ngữ cảnh trung thực.
- Không dùng testimonial do AI viết, không mua review, không nhờ người quen viết hộ.

### 7.8 Công ty, đội ngũ, nhà đầu tư

Không nói quy mô đội, số nhà đầu tư, doanh thu, người dùng, hay "chúng tôi là công ty X" nếu owner chưa duyệt và chưa có dữ liệu. Không dùng "we are a small team of..." như điểm bán hàng nếu chưa xác nhận. Khi cần, nói bằng "we" về trách nhiệm và lựa chọn sản phẩm.

### 7.9 Enterprise và compliance

- Không dùng "enterprise-ready", "SOC2", "ISO 27001", "HIPAA", "GDPR compliant", "DPA available" khi chưa có chứng nhận/tài liệu thật và legal duyệt.
- Không nói "SSO", "SAML", "SCIM", "audit export", "encryption at rest", "E2E", "data residency" trước khi release tương ứng ship và được kiểm chứng. Khi 0.9 ship: mặc định là OIDC và encryption at rest (server folder + backup); SAML/SCIM chỉ nếu khách trả tiền + owner duyệt; E2E/client-side sau 1.0 trừ khi owner duyệt riêng.
- Có thể nói "self-host" và "your files" ngay từ 0.4, kèm giới hạn không mã hóa và mọi thành viên space đọc được.
- Trang Security/Trust phải có ngày, version, phạm vi, và người liên hệ báo lỗ hổng (SECURITY.md). Khi có sự cố, dùng quy trình ở rollout plan §14, không tự đăng câu chưa duyệt.

### 7.10 Bằng chứng thay cho social proof

Khi chưa có khách hàng, bằng chứng của Kepcove là: mã nguồn mở (license), repo công khai, docs đầy đủ, `docs/limits.md` viết thật, evals công khai, demo chạy thật với Fernhill, kiến trúc rõ. Đây là lý do brand có thể tự tin mà không cần logo khách hàng. Đừng giả vờ có social proof.

### 7.11 Khi nghi ngờ

1. Dừng đăng.
2. Kiểm version + nguồn + giới hạn.
3. Nếu là tên/so sánh/privacy/security: chuyển legal.
4. Nếu là câu chữ: product-owner cập nhật claim register.
5. Owner duyệt trước khi công bố, theo nguyên tắc "agents propose; people approve" và `AGENTS.md` (không push/publish nếu chưa có lời owner).

## 8. Nhận diện hình ảnh

> **Trạng thái:** đây là hướng thiết kế dựa trên concept board ngày 01/01/2027, chưa phải nhận diện cuối. Mọi thông số ghi `[proposal]` cần creative direction, owner và legal chốt ở 0.5. Không phát hành logo, font, favicon hay ảnh nào từ mục này trước khi qua asset production checklist và legal clearance.
>
> **Cập nhật 02/01/2027 — owner yêu cầu không chữ cái:** mark hiện tại là **symbol-only** (không K, không monogram, không letterform); bộ [10 symbol concepts](logo-concepts-symbols.md) đang khảo sát, chưa chốt. Wordmark "Kepcove" là tài sản riêng, không nằm trong mark. **Mọi mô tả The Margin/chữ K trong mục 8 là tham chiếu lịch sử**, không phải hướng sản xuất. Xem lại §8.4 trước khi dùng bất kỳ file nào.

### 8.0 Cách dùng concept board

**File:** [kepcove-agent-workspace-board.png](kepcove-agent-workspace-board.png) · [kepcove-agent-workspace-board.svg](kepcove-agent-workspace-board.svg). Kích thước 1600 × 1000. Ngày 01/01/2027. Footer trên board ghi rõ: "Not final identity. Requires legal clearance and creative direction."

![Kepcove concept board 01/01/2027: wordmark, tagline, The Margin icon direction and core palette](kepcove-agent-workspace-board.png)

**Được lấy từ board:**

1. **Creative direction:** warm archival + ledger. Giấy ấm, mực rõ, đường kẻ, chấm nguồn, khoảng lặng.
2. **Sáu màu lõi:** Paper, Ink, Cove, Moss, Clay, Mist; vai trò và tỉ lệ tương đối (Paper trội, Ink cho chữ, Cove nhấn, Moss/Clay điểm, Mist nền phụ).
3. **Ý tưởng The Margin (tham chiếu lịch sử):** một đường lề mảnh và một chấm nguồn màu Clay; icon chữ K dựng từ đường lề và hai nhánh, có chấm nguồn. **Từ 02/01/2027, chữ K không còn trong mark; xem [10 symbol concepts](logo-concepts-symbols.md) và §8.4.**
4. **Cặp chữ:** serif ấm cho wordmark/brand line + sans sạch cho descriptor, tagline và UI. Không dùng serif cho toàn bộ UI.
5. **Nhịp trình bày:** nhiều khoảng trắng, eyebrow viết hoa, hairline ngăn, chip Mist, chữ căn trái; không nhồi.

**Không được lấy từ board như thông số cuối:**

- **Font Georgia và Helvetica là placeholder.** Board dùng font hệ thống để trình bày ý tưởng, không phải font thương hiệu đã chọn. Không xuất wordmark cuối bằng Georgia nếu chưa có quyết định và license.
- **Tỉ lệ và toạ độ của wordmark/icon** (xem 8.4) là minh họa trên board, cần hiệu chỉnh quang học ở kích thước nhỏ và trên nền tối.
- **Eyebrow màu Moss và nhãn màu Clay trên Paper** không đạt WCAG AA cho chữ nhỏ (Moss 3,24:1; Clay 2,86:1). Bản production dùng Cove hoặc Ink cho chữ nhỏ; Moss/Clay chỉ cho hình, chữ lớn hoặc nền có chữ Ink.
- **Bố cục một cột của board** là một layout mẫu, không phải hệ thống layout duy nhất. Không copy nguyên board làm website hero.
- **Board không phải logo file, không phải press asset, không đưa lên trang chủ, không in merchandise, không đưa vào brand kit công khai.** Board dùng trong brief, họp nội bộ, feedback thiết kế.

**Board cũ:** `kepcove-brand-board.png/.svg` (00:11 ngày 01/01/2027, định vị agent-tended notebook) đã bị thay thế bởi board hiện tại. Không dùng board cũ, không trộn hai hướng. Board cũ giữ làm lịch sử.

### 8.1 Mood và ý tưởng thị giác

**Warm archival + ledger.** Một phòng lưu trữ yên tĩnh, một cuốn sổ tốt, một bảng đối chiếu có dòng kẻ, một ghi chú bên lề có chấm nguồn. Cảm giác "được giữ", không phải "được giải trí".

**Không phải:**

- "AI futuristic": không gradient tím-xanh, không neural network, không robot, không sparkle, không glassmorphism, không ánh sáng neon.
- "Notion clone": không trắng-xám vô tính, không giao diện SaaS mặc định.
- "Obsidian dark": không tím đen huyền bí, không neon trên nền đen.
- "AI startup 2026 mặc định": beige + serif + một màu jewel cũng đang thành công thức. Điểm khác biệt của Kepcove phải nằm ở **hệ ledger**: lề, dòng sổ, chấm nguồn, đường kẻ, biên lai, dấu duyệt. Nếu bỏ hệ đó, chúng ta chỉ còn "warm editorial AI" giống người khác.

**Năm cue thị giác để giữ:**

| Cue | Chất liệu/thao tác | Vai trò |
|---|---|---|
| **Paper** | Giấy ngà ấm, hơi có hạt, không giả cũ; nền không trắng tinh | Nền chính; mang cảm giác tài liệu được giữ |
| **Ink** | Xanh đen đậm, in sắc; serif khỏe cho tiêu đề, sans sạch cho chữ nhỏ | Chữ, wordmark, icon tile |
| **Margin rule** | Đường dọc mảnh như lề vở, ngắn, đứng cạnh tiêu đề; một đường, không trang trí khắp nơi | Dấu hiệu ledger; mở đầu hero/section đặc biệt |
| **Source dot** | Một chấm Clay nhỏ, đặt trên/dưới đường lề hoặc cạnh nguồn; không nhiều hơn một chấm trong một cụm | Nguồn và dấu vết; không dùng như confetti hay trạng thái duy nhất |
| **Approval seal** | Dấu "đã duyệt" điềm tĩnh: nét tròn/khung mảnh, màu Moss hoặc Ink, có chữ; không phải dấu đỏ, không phải huy hiệu game | Khoảnh khắc người nói yes trong minh họa/motion; là biểu tượng phụ, không thay logo |

**Bố cục:** nhiều khoảng trắng; lưới 12 cột; nội dung rộng tối đa khoảng 1120-1200px trên web; lề trang 24-80px; dòng chữ 60-75 ký tự; ưu tiên căn trái; không căn đều hai bên; không nhồi nhiều card. Đường kẻ chỉ xuất hiện khi có nghĩa (phân cách, ledger, nối nguồn), không kẻ mọi thứ.

**Bán kính góc `[proposal]`:** chip dạng viên thuốc; card 12px; input 8px; icon tile khoảng 22-24% cạnh; không bo tròn mọi thứ, không bóng đổ nặng, không viền kính. Đường lề **không** được biến thành thanh màu bên trái của mọi card (đó là AI-slop trang trí, không phải dấu hiệu). Dùng nó như device có chủ đích ở lockup, hero, section mở đầu, biểu tượng nguồn.

### 8.2 Màu

#### 8.2.1 Token sáng (lõi từ concept board)

| Token | Hex | Vai trò | Dùng | Tương phản đã tính |
|---|---|---|---|---|
| **Paper** | `#F6F1E7` | Nền chính | Background trang, mặt giấy, vùng nội dung | Ink trên Paper 13,14:1; Cove trên Paper 6,52:1; Slate trên Paper 5,29:1 |
| **Ink** | `#1E2A2A` | Chữ chính, dấu hiệu | Body, tiêu đề, wordmark, icon tile | Paper trên Ink 13,14:1; Mist trên Ink 11,18:1; Clay trên Ink 4,60:1 |
| **Cove** | `#2F5D62` | Nhấn chính | Link, nút nền Cove với chữ Paper, eyebrow chữ nhỏ, nhấn tiêu đề | Paper trên Cove 6,52:1; Cove trên Paper 6,52:1; Cove trên Mist 5,54:1 |
| **Moss** | `#7A8B6F` | Nhấn phụ, "được chăm sóc/đạt" | Hình, biểu đồ, chữ lớn, nền badge có chữ Ink; không dùng chữ nhỏ trên Paper | Moss trên Paper 3,24:1 (chỉ đạt AA chữ lớn); Ink trên Moss 4,05:1; Paper trên Moss 3,24:1 |
| **Clay** | `#C97C5D` | Chấm nguồn, chú ý nhẹ, điểm ấm | Source dot, nền badge có chữ Ink, hình; không dùng làm chữ nhỏ trên Paper | Clay trên Paper 2,86:1 (không đạt AA chữ); Ink trên Clay 4,60:1; Clay trên Ink 4,60:1 |
| **Mist** | `#D9E2DD` | Nền phụ, chờ, chip | Chip, nền trạng thái chờ, đường kẻ trang trí, vùng tĩnh | Ink trên Mist 11,18:1; Cove trên Mist 5,54:1; Slate trên Mist 4,50:1 |

#### 8.2.2 Token mở rộng `[proposal]` (không có trên board; đề xuất cho production)

| Token | Hex | Vai trò | Tương phản đã tính |
|---|---|---|---|
| **Slate** | `#5B6663` | Chữ phụ, caption trên Paper/Mist | Paper 5,29:1; Mist 4,50:1 |
| **Border strong** | `#6E7F7A` | Viền input, đường phân cách có nghĩa, viền focus phụ | Paper 3,75:1 (đạt non-text 3:1) |
| **Cove dark** | `#23494D` | Nền nút/nhấn khi cần đậm hơn | Paper trên Cove dark 8,75:1 |
| **Focus** | `#2F5D62` | Vòng focus trên nền sáng, dày 2px, offset 2px | Paper 6,52:1 |

#### 8.2.3 Token tối `[proposal]`

| Token | Hex | Vai trò | Tương phản đã tính |
|---|---|---|---|
| **Night** | `#121A1A` | Nền chính | Moon trên Night 14,23:1 |
| **Surface** | `#1A2626` | Nền card/panel | Moon trên Surface 12,53:1; Muted trên Surface 7,21:1 |
| **Moon** | `#EDE6D8` | Chữ chính | Night 14,23:1; Surface 12,53:1 |
| **Muted** | `#A8B3AE` | Chữ phụ | Night 8,18:1; Surface 7,21:1 |
| **Cove light** | `#6FA8A8` | Nhấn, link, focus, nút chính (chữ Night) | Night 6,60:1; Surface 5,81:1; Night trên Cove light 6,60:1 |
| **Moss light** | `#9DB08F` | "Đạt/chăm sóc" trên nền tối | Night 7,61:1 |
| **Clay light** | `#E0A084` | Chấm nguồn, chú ý trên nền tối | Night 8,02:1 |
| **Border** | `#5E736E` | Viền/đường có nghĩa trên nền tối | Night 3,49:1; Surface 3,08:1 (đạt non-text 3:1) |

**Nút/CTA:** nền sáng dùng Cove + chữ Paper (6,52:1); nền tối dùng Cove light + chữ Night (6,60:1), hoặc Cove + chữ Moon (5,91:1) nếu cần tiết chế. Không dùng Clay làm nền chữ Paper; nếu badge Clay, dùng chữ Ink (4,60:1).

#### 8.2.4 Quy tắc dùng màu

- **Tỉ lệ:** Paper khoảng 60-70%, Ink 20-25%, Cove 5-10%, Moss/Clay/Mist mỗi màu dưới 5%. Đây là hướng, không phải công thức cứng.
- **Phẳng:** không gradient, không glow, không glass, không neon, không bóng đổ màu. Nền giấy có thể có hạt rất nhẹ; không giả giấy cũ, không vết ố.
- **Một chấm nguồn:** mỗi cụm thiết kế tối đa một chấm Clay làm dấu nguồn. Không rắc chấm trang trí.
- **Không dùng màu làm tín hiệu duy nhất:** trạng thái chờ/đạt/cũ phải có chữ hoặc icon kèm. Clay trên Paper không đủ tương phản cho tín hiệu quan trọng; nếu cần tín hiệu, dùng nhãn + nền Mist/Clay có chữ Ink hoặc icon đậm.
- **Màu chữ nhỏ:** trên Paper chỉ dùng Ink, Cove, Slate. Không dùng Moss/Clay cho chữ nhỏ. Trong concept board, eyebrow Moss và nhãn Clay là lỗi tương phản sẽ sửa ở bản production.
- **Dark mode:** không dùng đen tuyệt đối `#000000` hay trắng tuyệt đối `#FFFFFF`; không tím; không neon; giữ sắc xanh rêu ấm. Không đảo màu logo máy móc; xem 8.9.
- **Biểu đồ:** dùng Cove, Ink, Slate, Moss; phân biệt bằng hình dạng/nhãn, không chỉ màu; bảng số liệu kèm nguồn; trục và đơn vị rõ.
- **Đo lại trước khi ship:** các tỉ lệ trên tính theo công thức WCAG 2.x ngày 01/01/2027 từ các hex trong concept board và token đề xuất. Khi đổi hex, pha màu, thêm opacity hoặc đặt trên ảnh, phải đo lại bằng công cụ; không ước lượng bằng mắt.

Mã token tham chiếu `[proposal]`, engineer/design chốt tên trước khi đưa vào code:

```css
:root {
  --kc-paper: #F6F1E7;
  --kc-ink: #1E2A2A;
  --kc-cove: #2F5D62;
  --kc-moss: #7A8B6F;
  --kc-clay: #C97C5D;
  --kc-mist: #D9E2DD;
  --kc-slate: #5B6663;
  --kc-border-strong: #6E7F7A;
  --kc-focus: #2F5D62;
}
[data-theme="dark"] {
  --kc-bg: #121A1A;
  --kc-surface: #1A2626;
  --kc-text: #EDE6D8;
  --kc-muted: #A8B3AE;
  --kc-accent: #6FA8A8;
  --kc-moss: #9DB08F;
  --kc-clay: #E0A084;
  --kc-border-strong: #5E736E;
  --kc-focus: #6FA8A8;
}
```

Không khẳng định app v0.4 đang dùng đúng bộ token này; app có CSS riêng và cần được audit, chuyển đổi có kế hoạch.

### 8.3 Chữ

#### 8.3.1 Vai trò

| Vai trò | Đặc điểm | Ứng viên / hiện trạng | Quy tắc |
|---|---|---|---|
| **Wordmark & display** | Serif ấm, humanist/editorial, có cá tính, chữ K khỏe, không giống Apple, không Didone lạnh | Concept board dùng Georgia (placeholder). Đề xuất creative direction thử: Source Serif 4, Newsreader, Literata, Spectral, EB Garamond; chưa chọn | Dùng cho wordmark, brand line, tiêu đề hero, pull quote, tiêu đề bài dài. Không dùng cho nút, nhãn, body nhỏ. Phải kiểm license cho logo/web/print và bộ dấu tiếng Việt cho bản tiếng Việt |
| **UI / body / docs** | Sans trung tính, ấm, dễ đọc, không "AI startup mặc định" | Apple: SF Pro; fallback hệ thống. Nếu cần font web nhất quán: cân nhắc Source Sans 3, IBM Plex Sans; chưa chọn | Tránh Inter, Space Grotesk, Poppins, Montserrat làm font chính. Không bắt chước giao diện Apple. Font web nên self-host, kiểm license, `font-display: swap` |
| **Mono** | Chỉ cho code, CLI, token, số liệu kỹ thuật | SF Mono / ui-monospace, Menlo, Consolas, monospace | Không dùng mono làm trang trí hay "tech vibe" cho tiêu đề |

**Tuyệt đối không:** dùng Georgia/Helvetica của concept board làm font cuối mà không có quyết định; dùng quá ba họ chữ trong một hệ; dùng font không có license thương mại; pha font giả Apple; dùng chữ nghiêng làm mặc định cho nhấn mạnh (dùng từ ngữ hoặc weight).

#### 8.3.2 Thang chữ web `[proposal]`

| Token | Cỡ / line-height | Tracking | Dùng |
|---|---|---|---|
| Display | 72 / 76px | -0.02em | Hero lớn, campaign key visual; serif |
| H1 | 56 / 60px | -0.015em | Tiêu đề trang chính; serif |
| H2 | 40 / 44px | -0.01em | Section; serif hoặc sans tùy ngữ cảnh |
| H3 | 28 / 34px | 0 | Section phụ; sans 600 hoặc serif |
| H4 | 22 / 28px | 0 | Card/feature; sans 600 |
| Lead | 20 / 32px | 0 | Đoạn mở đầu; sans 400 |
| Body | 17 / 28px | 0 | Nội dung chính; sans 400 |
| Small | 14 / 22px | 0 | Caption, chú thích; sans 400 |
| Eyebrow | 12 / 16px | 0.08em, uppercase | Nhãn ngắn phía trên tiêu đề; tối đa 5-7 từ |

- Dòng dài 60-75 ký tự; không căn đều; đoạn cách nhau 1em; heading có khoảng trên lớn hơn dưới.
- Sentence case cho heading; uppercase chỉ cho eyebrow ngắn và nhãn cực ngắn.
- Weight: serif 400/500; sans 400/500/600; tránh 700+ trừ nhấn rất nhỏ; không dùng chữ siêu mảnh cho body.
- Số trong bảng dùng tabular numerals nếu font hỗ trợ; đơn vị và nguồn đặt rõ.
- Có thể dùng chữ số cũ/đẹp ở display nếu được kiểm; mặc định ưu tiên đọc được.

### 8.4 Dấu hiệu: symbol-only (không chữ cái) và hệ logo

#### 8.4.1 Định hướng hiện tại (02/01/2027)

**Chủ sản phẩm yêu cầu làm lại concept không dùng chữ cái/letterform.** Mark hiện tại là **symbol-only**: một dấu hiệu hình ảnh, không K, không monogram, không chữ cách điệu, không âm bản tạo thành chữ. Wordmark "Kepcove" là **tài sản typography riêng**, không nằm trong mark; lockup là bước sau. Chưa có logo/wordmark/lockup cuối.

**Ý tưởng cốt lõi vẫn là "dấu vết trên bản ghi":** đường lề, dòng sổ, chấm nguồn Clay, con dấu duyệt, biên lai, nếp gấp, dải giữ chỗ. Bỏ chữ K không có nghĩa là bỏ hệ ledger; đó là thứ phân biệt Kepcove với một "warm editorial AI" chung chung. Không thay bằng não, robot, mạng nhện, tia sáng, sóng, lá cây hay hải đăng; không dùng checkmark "verified", ổ khóa hay chữ C trong vòng tròn.

**Bộ đang khảo sát:** [10 symbol concepts](logo-concepts-symbols.md) + [contact sheet](logo-concepts-symbols/kepcove-symbol-concepts.png). Shortlist test: 01 Margin Ledger, 04 Cove Notch, 02 Cove Basin; icon alternatives: 03 Kept Lines, 06 Kept Place. Nghiên cứu: [logo-research-symbols.md](logo-research-symbols.md). Đây là concept art, chưa chốt concept nào.

**Bộ letterform cũ (The Margin chữ K, 10 concept 02/01/2027):** giữ làm **tham chiếu lịch sử**; không còn là hướng đề xuất. Không dùng K/monogram trong mark mới. Xem [logo-concepts.md](logo-concepts.md) và [logo-concepts/](logo-concepts/). Concept board 01/01/2027 và mục 8.4.2 dưới đây là tài liệu lịch sử, không phải bản production.

#### 8.4.2 Tham chiếu lịch sử từ concept board (không dùng làm mark hiện tại)

Board 1600 × 1000 ngày 01/01/2027 ghi lại hướng ban đầu: chữ K dựng từ đường lề và hai nhánh, wordmark serif, chấm nguồn. Board và các toạ độ dưới đây **chỉ để hiểu lịch sử**; không dùng để sản xuất mark mới, không cắt chữ K ra dùng lại.

Trên board 1600 × 1000:

- The Margin ngang: đường dọc `x=150`, `y=150..300`, stroke 2,5 Ink; chấm `cx=150`, `cy=138`, `r=6` Clay.
- Wordmark: chữ "Kepcove" bắt đầu `x=200`, baseline `y=270`, cỡ 146, serif, tracking -4, Ink.
- Tagline dưới: `x=206`, `y=330`, cỡ 29, sans, Cove.
- Icon: tile 190 × 190, bo góc 44, nền Ink; thân K từ `x=1266`, `y=193..270`, stroke 4, Paper; chấm `cx=1266`, `cy=179`, `r=9`, Clay; hai nhánh từ `(1266,233)` tới `(1326,190)` và `(1326,270)`, stroke 4, Mist, đầu tròn.

Các số này để hiểu lịch sử và tỉ lệ trên board cũ; **không dùng làm thông số production cho mark hiện tại**. Mark hiện tại là symbol-only; xem §8.4.1 và [10 symbol concepts](logo-concepts-symbols.md).

#### 8.4.3 Hệ symbol-only: nguyên tắc và biến thể (đề xuất)

**DNA của mark hiện tại:** một mark = một ý; một chấm nguồn Clay; Paper/Mist cho bản ghi/trang; tile Ink; **không chữ, không letterform**. Mark phải sống ở 16-32 px; favicon/app icon dùng bản giản lược riêng. Không chấp nhận chữ "i" vô tình do chấm trên đỉnh nét dọc, chữ "C" âm bản, hay chữ "V" đọc thành chữ cái.

| Biến thể `[proposal]` | Cấu tạo | Dùng |
|---|---|---|
| **Primary lockup (tương lai)** | Symbol + wordmark "Kepcove" (wordmark chưa chốt; không nằm trong mark) | Hero website, launch key visual, press, trang mở đầu |
| **Compact horizontal** | Symbol + wordmark, không tagline | Nav, docs header, README, email header, GitHub social preview |
| **Icon** | Tile Ink + symbol, không chữ | App icon, avatar, favicon ≥ 32px, merch nội bộ |
| **Favicon** | Bản giản lược 16/32 (tăng nét/chấm) | Tab, bookmark, app nhỏ; kiểm nền sáng/tối |
| **Seal / emblem** | Symbol trong vòng, không checkmark (đề xuất 07 Filed Seal) | Approval/archive, watermark; không thay logo chính |
| **Feature icon** | 05 Folded Page, 06 Kept Place, 10 Receipt Stub | Pages, bookmark/read later, receipts/evidence |
| **Margin device** | Đường lề + chấm (đề xuất 01) | Đánh dấu section/source, hình minh họa; không thay logo |
| **Mono / reversed** | Một màu Ink hoặc Paper/Mist; chấm còn nhận ra bằng vị trí/tương phản | In một màu, stamp, tài liệu đen trắng; nếu có màu, giữ Clay cho chấm |
| **Dark surface** | Tile Paper/Mist với mark Ink, hoặc tile Ink viền Mist | Nền tối; không đặt tile Ink trực tiếp lên Night vì tương phản thấp |

**Khoảng trống & kích thước tối thiểu `[proposal]`** (chốt ở identity spec; chưa phải thông số cuối):

- Clear space quanh lockup = 2 × đường kính chấm nguồn; quanh icon = 12,5% cạnh tile.
- Wordmark ngang (khi có lockup): tối thiểu 120px rộng trên màn hình, 24mm khi in.
- Icon: 16px dùng bản favicon giản lược (tăng nét, tăng chấm), 24px cho UI, 32px trở lên dùng bản đầy đủ; không nhỏ hơn 16px.
- Margin device: không dùng dưới 32px chiều cao.
- Không đặt logo lên ảnh phức tạp nếu không có panel Paper/Ink đặc; không dùng logo làm hoa văn nền.

#### 8.4.4 Những điều không làm với logo

- **Không dùng chữ cái/letterform trong mark:** không K, không monogram, không chữ cách điệu, không chữ viết tắt; không đưa wordmark "Kepcove" vào trong tile.
- Không dùng lại The Margin chữ K, bộ letterform cũ, concept board cũ hay cắt chữ K ra làm mark mới.
- Không xoay, kéo giãn, nghiêng, viền, đổ bóng, gradient, glow, 3D, hay thêm hiệu ứng.
- Không đổi màu chấm nguồn sang màu khác trong phiên bản có màu; không bỏ chấm; không dời chấm; không thêm chấm thứ hai.
- Không đặt tagline/chữ vào trong icon; không dùng nhãn chữ trên contact sheet làm lockup; không dùng file concept còn nguyên trang làm logo.
- Không dùng logo trên nền ảnh rối, không dùng làm avatar cá nhân không liên quan, không ngụ ý đối tác nếu chưa xin phép.
- Không dùng đường lề như thanh màu bên trái của mọi card/section; đó là trang trí, không phải dấu hiệu.
- Không chọn 09 nếu bị đọc thành lá/giọt; không chọn 08 nếu bị đọc thành chain/paperclip; không dùng 07 để ngụ ý "verified" khi chưa duyệt.
- Không phát hành app icon/favicon/OG/press asset trước khi owner duyệt hướng, test và legal clearance.

#### 8.4.5 File

- **Hiện có:** concept art SVG/PNG trong [logo-concepts-symbols/](logo-concepts-symbols/); mỗi file là trang trình bày (mark + nhãn + palette). Chưa phải file production.
- **Khi sản xuất (sau khi chốt):** SVG master (tách mark khỏi nhãn; nếu có wordmark thì convert outline), PNG @1x/@2x/@3x, PDF/EPS cho in, ICO/ICNS cho app/favicon, ảnh OG, avatar; mỗi bản có light/dark nếu cần. Wordmark và mark là hai asset riêng, có thể ghép trong lockup.
- Tên file theo quy ước ở 12.4; không đặt "final" trong tên; không đặt "factkeep" trong tên file công khai.
- Logo SVG có `<title>`/`<desc>` hoặc `aria-hidden` khi trang trí; khi là link trang chủ, alt "Kepcove"; không dùng alt "chữ K".

### 8.5 Iconography

- **Style:** nét mảnh 1,5-2px trên lưới 24px, đầu và góc bo tròn nhẹ; hình học nhưng ấm; tối giản chi tiết; không nhiều màu; không đổ bóng. Icon mang tính "sổ/nguồn/duyệt" hơn là "công nghệ tương lai".
- **Màu:** mặc định Ink hoặc chữ hiện tại; nền tối dùng Moon/Muted; nhấn bằng Cove; chấm nguồn Clay chỉ khi icon nói về nguồn/provenance.
- **Bộ icon gợi ý:** page, kind, view, source, history, approval (check/seal), mandate, task, plan, playbook, agent, handbook, space, search, lock, external, warning, stop, take back, plugin. Vẽ theo cùng lưới; không trộn icon nét với icon đặc từ bộ khác.
- **Agent:** dùng biểu tượng trừu tượng (trang/người cách điệu) hoặc avatar do người dùng đặt; không dùng robot, não, chatbot mặt cười làm biểu tượng mặc định.
- **App icon:** theo hướng symbol-only đang khảo sát (shortlist 01/04/02): tile Ink bo góc, symbol Paper/Mist, chấm Clay; **không dùng chữ K**. Kiểm ở 16/32/64/128/256/512/1024; ở 16/32 cần bản tối giản. Không tự làm khung giả macOS; nộp theo hướng dẫn nền tảng; chưa có bản cuối.
- **Favicon:** 16×16 và 32×32 dùng bản giản lược của symbol, nền Paper hoặc Ink; kiểm trên tab sáng/tối; không dùng wordmark đầy đủ ở favicon.
- **Không dùng emoji làm icon sản phẩm/brand**, không dùng icon trang trí lặp lại, không dùng icon không có alt/aria phù hợp.

### 8.6 Chuyển động

**Nguyên tắc:** chậm, chắc, có mục đích; trang "đáp xuống" như giấy; đường ledger vẽ ra; chấm nguồn xuất hiện; không bounce, không elastic, không lò xo, không confetti, không hiệu ứng giật.

**Token chuyển động `[proposal]`:**

| Token | Thời gian | Easing | Dùng |
|---|---|---|---|
| Fast | 120ms | cubic-bezier(0.2, 0.8, 0.2, 1) | Hover, focus, nhấn nút |
| Base | 200ms | cubic-bezier(0.2, 0.8, 0.2, 1) | Mở panel, dropdown, chuyển trạng thái nhỏ |
| Slow | 320ms | cubic-bezier(0.2, 0.8, 0.2, 1) | Sheet, page settle, thay đổi lớn; không quá 400ms |
| Ledger draw | 400-600ms | ease-out | Chỉ cho minh họa/hero; không dùng cho UI điều hướng |
| Approval | 200-280ms | ease-out | Chấm/dấu duyệt xuất hiện một lần; không lặp, không nhấp nháy |

- Page settle: dịch chuyển 4-8px + opacity, không bay từ xa; không rung.
- Không tự động phát video có tiếng; không autoplay film không có nút tắt; không animation lặp vô hạn gây phân tâm.
- Loading: skeleton Mist nhẹ hoặc trạng thái chữ rõ; không thanh tiến trình giả; không che latency.
- **Reduced motion:** tôn trọng `prefers-reduced-motion: reduce`; bỏ dịch chuyển/scale, dùng opacity ≤100ms hoặc hiện ngay; với ảnh/GIF dùng poster tĩnh (README v0.4 đã có `<picture>` với `prefers-reduced-motion` và bản dark/light; giữ thực hành này). Motion không được là cách duy nhất truyền thông tin.
- **Film/demo:** dùng UI thật, thao tác thật, không cắt ghép làm nhanh giả; có caption/transcript; ghi "Fernhill is invented"; có bản tĩnh cho reduced motion; không dùng nhạc/giọng quá kịch tính; không hiển thị số liệu chưa công bố. 0.7 mới làm phim public; trước đó chỉ demo nội bộ/beta.
- Chưa audit motion của app v0.4; đây là tiêu chuẩn cho 0.5-0.9, engineer/design xác nhận khi áp.

### 8.7 Ảnh và minh họa

#### 8.7.1 Ảnh

- **Hướng:** documentary warmth. Bàn làm việc thật, giấy, sổ, bàn tay đang ghi chú, Mac/terminal/code, ánh sáng tự nhiên; tông ấm, bão hòa thấp, tương phản vừa; cảm giác yên tĩnh, có người thật đang làm việc.
- **Có thể dùng:** ảnh sản phẩm thật (Fernhill) sáng/tối; ảnh chụp màn hình app với dữ liệu hư cấu; ảnh bàn tay viết bên lề/đọc biên lai; ảnh chi tiết giấy, ledger, hộp hồ sơ.
- **Không dùng:** stock người cười đeo tai nghe, bắt tay, nhóm người nhảy mừng, robot hình người, não phát sáng, mạng nhện, văn phòng tương lai, ảnh AI giả người/testimonial, ảnh có logo/khách hàng thật khi chưa xin phép, biển/đường chân trời/ngọn hải đăng (literal "cove") trừ khi được creative biến tấu tinh tế và không sáo.
- **Quyền riêng tư:** không dùng tên khách hàng thật, số điện thoại, số tiền thật, đường dẫn thư mục nhà; che/mờ dữ liệu nhạy cảm; tránh phản chiếu màn hình; dùng dữ liệu Fernhill. Có release cho người mẫu/địa điểm nếu dùng người thật.
- **Ảnh sản phẩm:** chụp/export từ bản thật; ghi version; không vẽ lại UI để trông giống hơn; đánh dấu "Fernhill is invented"; không hiển thị tính năng chưa ship.
- **Xử lý:** giữ màu giấy ấm; không filter nặng; không đen trắng trừ khi là tài liệu lưu trữ; không viền tròn ảnh kiểu card mọi nơi.

**Shot list gợi ý cho 0.6-0.7 (chưa chụp):**

1. Bàn gỗ sáng với sổ, giấy và laptop; ánh sáng cửa sổ; một bàn tay đang viết bên lề.
2. Màn hình Mac mở Today với một mục đang chờ duyệt (UI thật, dữ liệu Fernhill).
3. Cận cảnh dòng kẻ/trang giấy có ghi chú nguồn, một chấm Clay.
4. Người ngồi trước máy, agent đang chạy (ảnh từ sau/vai, không lộ dữ liệu).
5. Nhóm 2-3 người quanh bàn, một người chỉ vào màn hình đang duyệt; không bắt tay, không cười diễn.
6. Chi tiết file Office/bảng tính đang được đánh dấu thay đổi (UI thật).
7. Hộp lưu trữ/hồ sơ giấy như ẩn dụ "giữ"; không dùng như ảnh sản phẩm.

#### 8.7.2 Minh họa

- **Hướng:** "ledger diagram": nét mảnh, đường kẻ, lưới ô, đường lề, chấm nguồn, dấu duyệt; có thể dùng màu Cove/Moss/Clay; phong cách editorial, không hoạt hình.
- **Nội dung:** luồng nguồn → fact → page → người duyệt → output; vòng đời version; stale; task handoff; quyền/ranh giới; luồng dữ liệu (cái gì ở lại, cái gì đi ra). Đây là nơi thể hiện "receipts" rõ nhất.
- **Không dùng:** robot, não, neural network, mũi tên phát sáng, 3D blob, gradient mesh, nhân vật mascot, biểu đồ trang trí không số liệu.
- **Trung thực:** biểu đồ phải có nguồn/dữ liệu thật hoặc ghi "illustrative"; không vẽ biểu đồ tăng trưởng giả; không trộn dữ liệu Fernhill với dữ liệu thật.
- **Accessibility:** mọi sơ đồ có mô tả bằng chữ hoặc bảng thay thế; màu kèm nhãn; alt text nói điều sơ đồ chứng minh, không chỉ "diagram".

### 8.8 UI principles

Đây là tiêu chuẩn để review app, website, docs, email. v0.4 đã có nhiều chất liệu phù hợp (Today, Yes/No/Later, Only for me, Run it, Stop, Take it back, agent pages, source/history), nhưng chưa có audit toàn bộ theo bộ tiêu chuẩn này; không claim app đã đạt hết.

1. **Biên lai ở ngay trong phòng.** Nguồn, ngày, lịch sử, người duyệt phải nhìn thấy ở nơi fact/trang đang đứng, không giấu sau menu hay tab phụ. Người đọc phải trả lời được "cái này dựa vào đâu?" mà không rời trang.
2. **Người nói yes là sự kiện chính.** Trang duyệt cho thấy: đang có gì, sẽ thành gì, vì sao, ảnh hưởng trang nào. Nút Yes/No/Later rõ; không pre-check, không đếm ngược, không mặc định đồng ý.
3. **Điềm tĩnh mặc định.** Nền giấy, chữ mực, một màu nhấn; không dashboard rực rỡ, không badge đỏ giục giã, không gamification, không confetti khi duyệt. Thông tin quan trọng được ưu tiên bằng khoảng trắng và thứ tự, không bằng màu mè.
4. **Cho thấy ranh giới.** Cái gì rời máy, cái gì script đọc được, cái gì space này đọc được, cái gì chưa mã hóa: viết bằng lời thường, đặt cạnh hành động, không chôn ở chân trang. Cảnh báo trusted HTML phải trung thực và dễ hiểu.
5. **Open-source là bằng chứng, không phải nhãn.** License, repo, docs, self-host, MCP, CLI, limits xuất hiện ngay trên website/docs với link thật; không dán sticker "open source" lên trang trí.
6. **Giấy, không phải dashboard.** Today là mặt bàn giấy: việc gì đang chờ, vì sao, ai làm. Con số có nguồn, bảng đọc được, không nhồi chỉ số không hành động được.
7. **Mỗi trạng thái rỗng/lỗi dạy một bước tiếp theo.** Lỗi nói cái gì sai và làm gì tiếp; không mã lỗi trần; không đổ lỗi người dùng. Empty state gợi việc nhỏ, cụ thể.
8. **Bàn phím trước, có thể truy cập.** `?` hiện phím tắt tại chỗ (v0.4); focus nhìn thấy; thứ tự tab hợp lý; không bẫy focus; tôn trọng reduced motion. Khi chưa test screen reader, không nói "accessible"; nói đang hướng tới WCAG 2.2 AA.
9. **Agent là đồng nghiệp, không phải mascot.** Agent có page, handbook, journal, giới hạn; hiển thị việc đang làm và cái đang chờ. Không dùng avatar hoa mỹ thay chức năng; không gọi agent là "nhân viên"; không để agent trông như người thật.
10. **Trạng thái trung thực, chi phí rõ.** Draft/chờ duyệt/đã duyệt/bị từ chối/cũ/thu hồi/"Yours" phải phân biệt được bằng chữ, không chỉ màu. Chi phí model/token và dữ liệu gửi đi phải nói rõ trước khi bật; không có "credit casino", không giấu phí.

**Checklist review một màn hình:**

- Người dùng thấy nguồn/lịch sử/người duyệt ở đâu?
- Hành động chính là gì, có rõ "yes" hay "no" không?
- Có gì chờ, có gì tự động, có gì không? Có nói rõ không?
- Lỗi/empty state có nói bước tiếp theo không?
- Dùng được bằng bàn phím, focus thấy được, reduced motion ổn không?
- Tương phản đạt không? Có mù màu/không nhìn màu vẫn hiểu không?
- Có câu chữ nào trong UI vượt quá sự thật của version không?
- Có dữ liệu thật/khách hàng thật nào lọt vào ảnh không?

**Nguyên tắc cuối:** website phải trông như sản phẩm, không phải một vũ trụ khác. Dùng UI thật, ảnh thật, giới hạn thật. Nếu website hứa nhiều hơn app, brand mất trước cả khi sản phẩm sai.

### 8.9 Dark mode

- **Nguyên tắc:** nền xanh rêu than, không đen tuyệt đối; chữ Moon ấm; Cove light làm nhấn; Moss/Clay light cho trạng thái; không neon, không tím, không glass. Dark mode là một chế độ của cùng thương hiệu, không phải "Obsidian dark".
- Token theo bảng 8.2.3; nút dùng Cove light + Night hoặc Cove + Moon; link/focus Cove light; border #5E736E (≥3:1 trên Night/Surface).
- Logo: trên nền tối dùng tile Paper hoặc tile Ink có viền Mist; wordmark Paper/Moon; chấm nguồn Clay light; không đảo màu thành xanh neon. Không đặt tile Ink trần trên Night nếu tương phản thấp.
- Ảnh/GIF: giữ bộ đôi dark/light như README v0.4; dùng `<picture>` với `prefers-color-scheme`; nếu không có bản dark, đặt ảnh trên panel Paper/Ink có kiểm soát.
- Biểu đồ/Office/HTML nhúng: kiểm riêng ở dark; không tự động đảo màu file của người dùng.
- Kiểm tra: contrast lại từng cặp, ảnh chụp màn hình cả hai theme, trạng thái chờ/duyệt/cũ, focus ring, placeholder, lỗi. Dark mode không được làm giảm tương phản dưới ngưỡng AA.
- v0.4 README có hình dark/light; app cần audit dark mode trước khi brand tuyên bố "hỗ trợ dark mode đầy đủ".

### 8.10 Accessibility

**Mục tiêu:** website, docs, tài liệu, email, video và asset marketing hướng tới WCAG 2.2 AA. Đây là tiêu chuẩn brand, không phải tuyên bố sản phẩm đã đạt. v0.4 chưa được thử với screen reader, Safari, Firefox, điện thoại thật; ghi rõ giới hạn (xem `v0.4.0:docs/limits.md`).

**Quy tắc bắt buộc:**

- **Tương phản:** dùng bảng ở 8.2; không đặt Moss/Clay làm chữ nhỏ trên Paper; không dùng Clay làm chữ trên Paper; không dùng màu duy nhất để báo trạng thái. Văn bản thường đạt 4,5:1; chữ lớn đạt 3:1; thành phần UI/đồ họa có nghĩa đạt 3:1.
- **Không chỉ dựa vào màu:** trạng thái chờ/đạt/cũ/Yours/thu hồi có nhãn chữ + icon; biểu đồ có nhãn/hình dạng; link có gạch chân hoặc tương phản đủ và không chỉ dựa vào màu.
- **Bàn phím:** mọi chức năng dùng được bằng bàn phím; focus ring 2px Cove/Cove light, offset 2px, tương phản ≥3:1; không bẫy focus; skip link; thứ tự tab theo thị giác; `Esc` đóng hợp lý; `?` mở phím tắt.
- **Chữ:** body tối thiểu 16-17px trên web; line-height ≥1,5; phóng to 200% không mất nội dung; không ảnh chứa văn bản quan trọng (nếu có, phải có alt/mô tả); không viết hoa toàn bộ đoạn dài.
- **Ảnh và media:** alt cho ảnh có nội dung; `alt=""`/`aria-hidden` cho trang trí; ảnh chụp UI mô tả điều quan trọng; biểu đồ có bảng/mô tả; video có caption và transcript; không autoplay có tiếng; poster tĩnh; có nút pause.
- **Chuyển động:** `prefers-reduced-motion`; không nhấp nháy quá 3 lần/giây; không animation chỉ để trang trí; không motion là cách duy nhất truyền tin.
- **Biểu mẫu và lỗi:** label thật (không chỉ placeholder); lỗi nêu vấn đề và cách sửa; không dùng màu đỏ làm tín hiệu duy nhất; thông báo lỗi gần trường; có hướng dẫn.
- **Ngôn ngữ:** câu ngắn, giải thích thuật ngữ lần đầu; tránh "dễ thôi"; tiếng Anh đơn giản; bản tiếng Việt giữ dấu đầy đủ, xưng "bạn"/"chúng tôi" nhất quán.
- **Touch/mobile:** mục tiêu chạm tối thiểu 24px (WCAG 2.2 AA); khuyến nghị 44px cho nút chính; khoảng cách đủ; không hover-only.
- **Link:** nội dung link tự mô tả, không "click here"; mở tab mới được báo nếu có; link ngoài có dấu hiệu.
- **Video/launch:** caption, transcript, mô tả âm thanh nếu cần; không nhạc nền át lời; không nội dung nhấp nháy.
- **Font/tiếng Việt:** kiểm bộ dấu cho bản tiếng Việt; không dùng font thiếu glyph; chữ trên ảnh phải đủ lớn và tương phản.

**Kiểm thử trước khi tuyên bố:**

1. Tính contrast bằng công cụ cho mọi cặp màu thực tế (kể cả opacity, ảnh nền).
2. Đi bàn phím toàn bộ trang/flow; chụp focus ring.
3. Kiểm 200% zoom, 320px width (reflow).
4. Kiểm reduced motion, dark mode, high contrast nếu có.
5. Chạy công cụ tự động (axe/Lighthouse) và sửa; tự động không thay thế kiểm tay.
6. Test với VoiceOver/NVDA trước khi nói "screen-reader friendly"; test Safari/Firefox/điện thoại trước khi nói "hỗ trợ mọi trình duyệt".
7. Ghi kết quả, ngày, version, người kiểm vào claim register; nếu chưa test, ghi "chưa test".

**Không được nói** cho đến khi có bằng chứng: "accessible", "WCAG 2.2 AA compliant", "screen-reader friendly", "hỗ trợ mọi trình duyệt/thiết bị". Có thể nói: "We are building toward WCAG 2.2 AA. Here is what we have tested and what we have not."

### 8.11 Design QA trước khi xuất asset

- [ ] Đúng creative direction (warm archival + ledger), không rơi vào AI futuristic/Notion clone/Obsidian dark.
- [ ] Dùng đúng logo/wordmark/font đã duyệt; không dùng board làm asset; không dùng Georgia/Helvetica nếu chưa chốt.
- [ ] Màu đúng token; đo contrast cho mọi cặp chữ/nền; không dùng Moss/Clay làm chữ nhỏ trên Paper.
- [ ] Có light/dark nếu asset sống trên nền tối; icon/logo hiển thị đúng.
- [ ] Type scale, lề, khoảng trắng, dòng chữ 60-75 ký tự; không nhồi.
- [ ] Motion đúng token, không bounce, reduced motion; video có caption/transcript/poster.
- [ ] Accessibility: alt text, contrast, focus, bàn phím, không màu đơn thuần, không autoplay có tiếng.
- [ ] Copy: no Factkeep; không "AI-powered/autopilot/second brain" trần; có version stamp; giới hạn đi kèm; không claim trước.
- [ ] Pháp lý: tên/logo đã clearance; câu chuyện đổi tên đã duyệt; so sánh Notion đã duyệt; ảnh/người mẫu/nhạc có quyền.
- [ ] Tên file theo quy ước; lưu nguồn; phiên bản; người duyệt.

## 9. Do / Don't

| Chủ đề | Nên | Không nên |
|---|---|---|
| Tên | "Kepcove"; "Kepcove, the open-source agent workspace for human + agent teams" lần đầu | "KepCove", "Kep Cove", "the Kepcove", "built on Factkeep", "Kepcove Notion" |
| Category | Bắt đầu bằng descriptor hoặc công việc; nói "agent workspace with a fact ledger" | "AI-powered workspace", "everything app", "Notion clone", "second brain" trần |
| Claim | Gắn version, nguồn, ngày; nói rõ cái chưa có | "Trả lời tốt hơn", "agent thông minh hơn", "10x", "tự động hoàn toàn", "đã mã hóa" khi chưa có |
| Phê duyệt | "Agents propose. People approve." Nói rõ mandate và giới hạn | "Mọi thay đổi đều chờ bạn" (không đúng với mọi luồng), "autonomous" |
| Giới hạn | Đặt cạnh lợi ích, link `docs/limits.md`, nói rõ cái gì rời máy | Chôn ở chân trang, nói giảm, "an toàn tuyệt đối" |
| Số liệu | Nêu test, ngày, cách làm, giới hạn; nói rõ không chứng minh câu trả lời tốt hơn | Biến 389/400 thành "chính xác hơn"; ghép số; số không nguồn |
| Khách hàng | Dùng bằng chứng open-source, evals, demo Fernhill có ghi chú | Logo/testimonial/case study bịa; "trusted by" khi chưa có |
| Visual | Giấy ấm, mực rõ, hệ ledger (lề, dòng sổ, chấm nguồn), khoảng trắng, đường kẻ có nghĩa | Gradient tím-xanh, robot, não, sparkle, glass, neon, chấm trang trí khắp nơi |
| Logo | Dùng bản đã duyệt, đúng clear space, light/dark đúng | Tự vẽ, tự đổi màu chấm, dùng concept board làm logo, xoay/kéo/đổ bóng |
| Typography | Serif cho display/brand line; sans cho UI/body; sentence case | Georgia làm font cuối khi chưa chốt; Inter/Poppins/Space Grotesk làm font chính; toàn bộ chữ in hoa |
| UI | Receipts hiện diện; trạng thái rõ bằng chữ + icon; duyệt là sự kiện chính | Giấu nguồn sau menu; gamification; badge đỏ giục; màu là tín hiệu duy nhất |
| Social | Người, cụ thể, một ý, một bằng chứng; khai báo mình là người làm | Clickbait, "10x", thread rỗng, mua upvote, không theo luật self-promo |
| Đối thủ | So sánh trung thực, có nguồn, có ngày, legal review | Dìm hàng, "clone", "lỗi thời", dùng tên đối thủ trong hero/tên/tagline |
| Tên cũ | Chỉ trong migration/alias/archive có kiểm soát | Lọt vào README, website, CLI, package, email, slide, metadata, alt text |

## 10. Ví dụ copy

> **Quy tắc cho mọi ví dụ dưới đây:** nội dung tiếng Anh là bản nháp để dùng công khai; tiếng Việt là chỉ dẫn. Mỗi bản phải có version stamp trước khi đăng. Các tính năng 0.6-0.9 trong ví dụ chỉ được đăng sau khi release notes + tag xác nhận. Không ví dụ nào là cam kết ngày. Không có khách hàng, số liệu hay case study thật nào trong các ví dụ.

### 10.1 Website

#### 10.1.1 Homepage baseline cho 0.6 (chỉ dùng claim v0.4.0; an toàn nếu 0.6 chỉ đổi tên và hardening)

**Meta title:** Kepcove: open-source agent workspace with a fact ledger
**Meta description:** Bring your agents. Keep the facts. Kepcove is an open-source agent workspace for human + agent teams, with sources, history and human approval for the facts they work from.

**Nav:** Product · Docs · GitHub · Limits · Join the beta (chỉ hiện khi beta thật sự mở)

**Hero**

> Eyebrow: OPEN-SOURCE AGENT WORKSPACE FOR HUMAN + AGENT TEAMS
>
> H1: **Facts your team and its agents can act on.**
>
> Lead: Kepcove is a workspace where you and the agents you already use work from the same fact ledger. Agents take the work, ask what they are missing, and hand in. You read what changed and say yes. Every fact keeps its source and history. Your files stay yours.
>
> CTA chính: **Bring your agents. Keep the facts.** (nút: Join the private beta / Get the beta invite)
> CTA phụ: Read the docs · View on GitHub
>
> Dòng phụ: **Where agent teams work. Under human watch.** (dùng như dòng phụ dưới hero hoặc trong ảnh mở đầu; không thay tagline chính)

**Proof strip:** Open source (MIT or Apache-2.0) · Your files in Markdown, Git or SQLite · Bring agents over MCP or the CLI · Sources, history and human approval

**Section 1: A fact ledger, not a chat log.**

Every fact keeps its source, the day it was recorded and its history. A correction adds a version; nothing is overwritten. When something a page rests on changes, the page can say it is out of date. You see what it rests on, and you decide.

*Footnote (bắt buộc hoặc link):* Kepcove knows this for pages an agent made in a task with named sources. It does not yet know every note that only links to another. [What it does not do yet]

**Section 2: Bring your agents. Keep the facts.**

Use the agents you already run, such as Claude Code, over MCP or on the command line. On a server, an agent can propose and take work; it cannot approve. A person reads the version and says yes. A mandate can accept limited changes ahead of time; what a mandate accepts is never called approved.

**Section 3: Work is a page.**

Write what you want on a page and hand it over. Agents ask what is missing, write, and hand in. Ask for a plan first: nothing starts until you say yes. Playbooks run the work that comes again, and a person signs the result.

**Section 4: Your files stay yours.**

Kepcove is open source under MIT or Apache-2.0. Keep facts in Markdown, Git or SQLite. Run the server yourself. Write facts out as Markdown, CSV or JSON. On a Mac, open the app and skip the terminal; the server is inside.

*Footnote:* The Mac app is not signed by Apple yet, so macOS may block it until you allow it in System Settings. It does not update itself yet.

**Section 5: See what is going on.**

Views show numbers, tables and charts from your pages, always as you may read them. Keep a view just for yourself with Only for me. HTML and JavaScript run only after a person trusts that exact version; you can stop them and take trust back.

**Section 6: Built in the open.**

Read the code. Read the docs. Read what it does not do yet. We publish our limits and our tests, and we claim no benefit we have not measured.

**Honest limits block (không được bỏ khi đăng):**

Kepcove 0.4 is early. It runs on macOS, and its web app has been used in Chromium on macOS. Everyone in a space can read all of its pages. There is no encryption. It does not yet host a cloud or offer SSO. [Read the limits before you rely on it.]

*Giới hạn connectors phải cập nhật theo 0.6: nếu 0.6 chưa ship folder/RSS, thêm "It does not yet connect sources on its own"; nếu đã ship, dùng "Connectors are limited to folder and RSS in 0.6; Git, Claude sessions and REST come later." Không để câu cũ mâu thuẫn với section 0.6 Sources.*

**Closing CTA:**

> **Bring your agents. Keep the facts.**
> Join the private beta · View on GitHub

**Footer:** Kepcove is open source under MIT or Apache-2.0. Fernhill is invented. Privacy · Terms · Security · Limits · GitHub.

*Version stamp cho 0.6:* "Claims checked against v0.4.0 and v0.6.0 release notes, [date]." Chỉ thêm v0.6 nếu release ghi nhận.

#### 10.1.2 Bổ sung 0.6, CHỈ sau khi release notes xác nhận

**Section: Sources that arrive with their receipts.**

Point Kepcove at a folder or an RSS feed. Sources come in as items with quotes; an agent turns them into facts, and a person approves what counts. When a source item changes, what rests on it can say it is out of date.

*Footnote:* Quote-check covers the sources and reader that are supported in 0.6. Read the limits for what is not covered.

**Section: Agents that are ready to work.**

Choose the admin and researcher agents that come with Kepcove. Give each a handbook, a key and limits. Both wait for your yes. The admin agent works behind a wall on a Mac; what it reads goes to DeepSeek, and each piece of work costs money there.

*Chỉ dùng nếu 0.6 thật sự ship admin/researcher và các điều kiện trên; nếu không, bỏ toàn bộ section.*

#### 10.1.3 Bổ sung 0.7-0.9, mỗi mục chỉ sau release tương ứng

- **0.7 (public beta):** "A team, not a chatbot." / "Where agent teams work. Under human watch." Kể writer, builder, plan-before-work, talk to agents from anywhere, playbooks, mandates. Chỉ khi real agent E2E đạt gate 0.7. Hook "Your second brain has a team." chỉ dùng nếu test đạt.
- **0.8 (team beta, 15/02 hoặc 22/02):** "Turn knowledge into tools." Kể scripts in a box, apps/actions, share plugins, Git/Claude/REST sources, measure/cost, audit/cost. Chỉ khi đã ship và được kiểm. Không kể tree/rights/search/index (dời 0.9).
- **0.9 (RC):** "Trust it with the important stuff." Kể tree/rights/search/index, OIDC (mặc định), private spaces + chia sẻ page vào space + desk (quyền cấp theo space, không ACL từng page cho từng cá nhân), encryption at rest cho server folder và backup, audit export; Postgres/S3 chỉ nếu có named user + owner duyệt; cloud/enterprise chỉ nếu owner duyệt và Vision được sửa. SAML/SCIM chỉ nếu khách trả tiền + owner duyệt; E2E/client-side sau 1.0 trừ khi owner duyệt riêng. Gate 0.9 không gồm 2 store + 5 plugin bên thứ ba; 0.9 RC không phụ thuộc Postgres/S3/cloud. Không nói SOC2.
- **1.0 (GA):** "Stable enough to build on." / "Facts your team and its agents can act on." Chỉ khi gate 1.0 đạt. Ngày GA theo quyết định D11: **Gate-first (đề xuất) Q1/2028, mốc tham chiếu 31/01/2028** nếu giữ Roadmap gate; **31/07/2027** chỉ khi owner chủ động định nghĩa lại gate (vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) và ghi rõ. Không coi 31/07 là ngày cố định.

### 10.2 Launch post (Show HN, cho 0.7 public beta)

*Chỉ đăng sau khi gate 0.7 đạt và owner duyệt. Version stamp: v0.7.x. Sửa các tính năng theo release notes thật.*

**Title:** Show HN: Kepcove - an open-source agent workspace with a fact ledger

**Body:**

Hi HN. We are building Kepcove, an open-source workspace for people and their agents. It is not a chat app and it is not a Notion clone. The part we care about is the record: what is true, where it came from, and who said yes.

Most agent work today disappears into a chat window or a closed workspace. When a source changes, pages built on it do not know. When an agent writes something wrong, you cannot see what it rested on. And if you leave the tool, your team's memory does not come with you.

Kepcove keeps a fact ledger. Each fact has a source, a recorded date and a history. A correction adds a version instead of overwriting one. Pages and tasks rest on exact versions, and what rests on a changed fact can say it is out of date. Agents take work, ask what they are missing and hand in. On a server, an agent can propose, not approve. A person reads the exact version and says yes.

In 0.7 you can bring sources from a folder or an RSS feed, use the admin and researcher agents or bring your own, ask for a plan before work starts, run playbooks and give a mandate for limited changes. In this beta, bring the agents you already run, such as Claude Code, over MCP or the CLI.

What it does not do yet:

- No hosted cloud. Run the server yourself.
- No SSO. No encryption. No private spaces yet: everyone in a space can read all of its pages.
- Connectors are limited to folder and RSS. Git, Claude sessions and REST are not in 0.7.
- The Mac app is not signed by Apple and does not update itself.
- It has been used only on macOS, and the web app only in Chromium on macOS. We have not tested screen readers, Safari, Firefox, Windows or Linux.
- It does not verify sources for you. It records the source and quote; it does not open the link or check that the quote is there.

We publish our limits and our evaluations, including the evaluations where we did not beat a plain Git folder on answers. We are not claiming better answers. We are claiming a record you can inspect, with a person in charge of what counts.

Try it on the invented company Fernhill, then point it at your own folder. The repo, docs, limits and evaluation reports are here: [links]. Feedback welcome in the comments.

*Quy tắc Show HN: đọc luật HN trước; khai báo mình là người làm; không nhờ vote; trả lời bình luận trong ngày; không đăng khi demo chưa chạy thật; không đăng nếu 0.7 chưa đạt gate; dùng tài khoản founder thật, không tài khoản ẩn danh.*

### 10.3 X (Twitter)

*Mỗi post dưới 280 ký tự; kiểm lại khi đăng. Không mua quảng cáo, không nhờ retweet. Chỉ đăng sau khi owner duyệt và version tương ứng đã ship.*

**Single (0.6 switch, private beta):**

> Kepcove is now in private beta. An open-source agent workspace for human + agent teams. Bring the agents you already use. Keep the facts: sources, history and a human yes. Where agent teams work. Under human watch. [link]

**Single (0.7 public beta):**

> Bring your agents. Keep the facts. Kepcove is in public beta: an open-source agent workspace where people and their agents work from one fact ledger, and people stay the ones who approve. [link]

**Thread (0.7, dùng cho public beta; hook chỉ dùng sau test):**

1. Your second brain has a team. Kepcove is an open-source agent workspace for human + agent teams: sources come in, pages and tasks go out, and every fact keeps its source and history.
2. Agents do the work. The facts stay kept. A correction adds a version, not an overwrite. When something a page rests on changes, the page can say it is out of date.
3. On a server, an agent can propose and take work. It cannot approve. A person reads the exact version and says yes. A mandate can accept limited changes ahead of time; those are never called approved.
4. Your files stay yours: Markdown, Git or SQLite. Run the server yourself. Open source under MIT or Apache-2.0.
5. Where agent teams work. Under human watch. Kepcove is in public beta. Try it on an invented company, then bring your own agents: [link]
6. What it does not do yet: no hosted cloud, no SSO, no encryption, no private spaces. Everyone in a space can read its pages. Connectors cover folder and RSS only. We publish the full limits: [link]

*Nếu test 0.5 không đạt với hook "Your second brain has a team.", thay post 1 bằng: "Agents do the work. The facts stay kept. Kepcove is an open-source agent workspace for human + agent teams."*

**Single campaign line (dùng khi đã test):**

> Your second brain has a team. It also has receipts. Kepcove is an open-source agent workspace for human + agent teams. [link]

### 10.4 LinkedIn

*Dùng cho founder/team, không giả khách hàng, không dùng "I'm thrilled".*

> Most agent work still ends in a chat window.
>
> The report is written. The number is copied into five pages. Then the source changes, and four pages stay wrong. Nobody can say who approved what.
>
> We built Kepcove for that gap. It is an open-source agent workspace for human + agent teams. You bring the agents you already use. They work from the same fact ledger as your team: each fact keeps its source and history, a correction adds a version, and a person still says yes to the version that counts.
>
> Your files stay in Markdown, Git or SQLite. You can run it yourself.
>
> Kepcove is in public beta. It is early, and we publish what it does not do yet: no hosted cloud, no SSO, no encryption, no private spaces. We would rather show you the limits than promise a shortcut.
>
> Bring your agents. Keep the facts.
>
> [link] #opensource #agents

*Version stamp v0.7.x; thay "public beta" nếu chưa đạt gate; không đăng "most agent work" như số liệu khảo sát, đây là quan sát định tính.*

### 10.5 Email

#### 10.5.1 Email mời private beta sau 0.6

**Subject:** Kepcove: a private beta for human + agent teams
**Preheader:** Sources with receipts, first agents, and a fact ledger you own.

> Hi [First name],
>
> You are invited to the private beta of Kepcove, an open-source agent workspace for human + agent teams.
>
> Kepcove keeps a fact ledger: every fact has a source, a recorded date and a history. Agents take the work, ask what is missing and hand in. You read the exact version and say yes. Your files stay in Markdown, Git or SQLite, and you can run the server yourself.
>
> In this beta you can [chỉ liệt kê tính năng 0.6 đã ship, ví dụ: bring sources from a folder or an RSS feed; use the admin and researcher agents]. The limits are on this page: [link]. No hosted cloud, no SSO, no encryption, no private spaces yet; everyone in a space can read all of its pages.
>
> If you would like to try it: [invite link]. A 20-minute call afterward would help us more than a quick "looks good".
>
> Bring your agents. Keep the facts.
>
> [Name], Kepcove
> [Unsubscribe link, postal address if required]

*Chỉ gửi cho người đã đồng ý nhận hoặc design partner đã liên hệ trước; không mua list; không dùng "Re:" giả; có unsubscribe và địa chỉ theo luật; legal review nếu gửi hàng loạt.*

#### 10.5.2 Email công bố public beta 0.7

**Subject:** Kepcove is in public beta
**Preheader:** A team, not a chatbot. Bring your agents. Keep the facts.

> Hi [First name],
>
> Kepcove is now in public beta. It is an open-source agent workspace where people and their agents work from one fact ledger.
>
> What is new in 0.7: [chỉ liệt kê tính năng đã ship, ví dụ writer and builder agents, plan first, playbooks, mandates, talk to agents from anywhere]. What stays: agents propose, people approve; files stay yours; every fact keeps its source and history.
>
> What it does not do yet: no hosted cloud, no SSO, no encryption, no private spaces. Connectors cover folder and RSS. Read the limits: [link].
>
> Try it on Fernhill, an invented company: [link]. If you run agents on real work, tell us what broke: [feedback link].
>
> Bring your agents. Keep the facts.
>
> [Name], Kepcove
> [Unsubscribe]

*Không gửi nếu gate 0.7 chưa đạt hoặc tính năng chưa ship. Không hứa "better answers".*

### 10.6 Microcopy trong sản phẩm (đề xuất; phải đối chiếu UI và docs thật)

Các câu dưới đây là mẫu để design/engineer tham chiếu; không phải cam kết nhãn UI đã ship.

**Duyệt một thay đổi:**

- Tiêu đề: "Two prices on this page would change."
- Thân: "You are reading the exact version you would approve. It rests on the supplier page recorded 12 December 2026."
- Nút: **Yes** · **No, and say why** · **Later**
- Ghi chú: không dùng "Approve" mơ hồ khi người dùng cần biết đang duyệt cái gì; cho thấy trang/giá trị thay đổi; không có đếm ngược hay mặc định đồng ý.

**Trang đã cũ:**

- "This page rests on a fact that changed on 12 December 2026. It may be out of date."
- Hành động: "Look at what changed" · "Ask an agent to update it" (nếu có luồng task)
- Không nói "This page is wrong" hay "We fixed it"; sản phẩm không tự sửa.

**Lỗi lưu khi trang đã đổi:**

- "That change did not save because someone changed this page while you were editing. Your text is still here. Reload, then paste it back."
- Nguyên tắc: nói cái gì sai + cái gì còn an toàn + việc tiếp theo; không đổ lỗi.

**Trạng thái rỗng Today:**

- "Nothing waits for you. When an agent hands in a change, it will appear here."
- Không dùng "You're all caught up!" kiểu game; không emoji.

**Trusted HTML (rút từ docs/limits; cần đối chiếu câu chữ thật):**

- "A script runs only after a person trusts this exact version. It can send what it reads by making this frame go to another address; browsers do not stop that. Never type a password in it."
- Nút: **Run it for me** · **Run it for everybody** (nếu được duyệt) · **Stop** · **Take it back**
- Không nói "This is safe"; nói rõ nó đọc gì, gọi đâu, có thể gửi đi đâu.

**DeepAgent / runner:**

- "This agent runs on a Mac behind a wall. What it reads goes to DeepSeek, and each piece of work costs money there. Do not use it in a space with pages that must not leave your company."
- Không nói "private by default" hay "never leaves your Mac".

**Agent không thể duyệt:**

- "Agents can propose changes. Only a person can approve them."
- Khi mandate chấp nhận: "Accepted by mandate. This is not an approval." (theo đúng nguyên tắc sản phẩm; câu chữ cần đối chiếu UI/docs)

### 10.7 Trang so sánh (ví dụ Notion Agents; cần legal review)

**Title:** Kepcove and Notion Agents: two different places for the record
**Intro:** Both can put an agent to work in a workspace. The difference is where the record lives and who can inspect it. Here is an honest comparison as of [date], based on Notion's public pages and Kepcove v0.7.x. [Legal review từng câu; cập nhật khi Notion thay đổi.]

- **What Notion Agents do well:** they live inside Notion's workspace and databases, with Notion's distribution and ecosystem. If your team already runs on Notion and wants agents there, that is a strong fit.
- **Where Kepcove differs:** open source under MIT or Apache-2.0; facts keep their source, date and history; a correction adds a version instead of overwriting; a person approves the version that counts; files stay in Markdown, Git or SQLite; you can run the server yourself; agents come in over MCP or CLI.
- **What Kepcove does not do:** it is not a Notion replacement. It does not aim for database or template parity, and 0.7 has no hosted cloud, SSO, encryption or private spaces. Choose Notion if you need Notion's full workspace today.
- **What you can try:** run Kepcove on the invented company Fernhill and compare the same job. [link]

*Không nói Notion "bị khóa", "không an toàn", "chỉ là..."; không dùng nhãn Notion trong logo/tagline; cần legal xem xét cách dùng nhãn hiệu so sánh. Cập nhật lại khi Notion ra bản mới.*

### 10.8 Thông báo đổi tên công khai (0.6, cần legal duyệt)

*Bản nháp; không nêu tên cũ nếu legal không muốn; không nhắc FactKeep Limited hay factkeep.io.*

> **Kepcove is the new name of this project.**
>
> From 18 January 2027, the repository, the command line program, the packages and the docs are called Kepcove. The product is the same: bring the agents you already use, work from one shared fact ledger, and let people approve what counts.
>
> We chose a name that belongs to this project alone, so people do not confuse it with other products and organizations. The old repository is archived and old links redirect to the new one. If you installed an earlier version, the migration guide explains what to do with your settings, command and data: [link].
>
> Every fact keeps its source and history. Your files stay yours. Bring your agents. Keep the facts.

*Ghi chú legal: câu "belongs to this project alone" và việc có nêu tên cũ hay không phải được duyệt trước. Không nói xấu FactKeep Limited/factkeep.io; không dùng "former name" trong hero/README; chỉ trong trang migration và thông báo đã duyệt.*

### 10.9 Quy tắc kênh

- **Hacker News:** đọc luật; tài khoản thật của founder; khai báo mình làm sản phẩm; không nhờ vote; trả lời bình luận; chỉ Show HN khi bản dùng được và gate đạt; không dùng tiêu đề giật gân.
- **Product Hunt:** đọc luật; không mua upvote, không đổi quà lấy vote; chuẩn bị gallery/description đúng; trả lời comment; chỉ launch 0.7 nếu gate đạt; sản phẩm phải dùng được ngay.
- **Reddit:** đọc luật từng sub; tham gia trước, chia sẻ hữu ích; khai báo affiliation; không crosspost spam; không giả người dùng.
- **LinkedIn/X:** giọng người, không "I'm humbled"; một ý, một bằng chứng; trả lời câu hỏi thật; không mua follow/engagement.
- **Newsletter/podcast/YouTube:** chỉ nhận lời khi có demo thật; nói rõ version; không hứa "better answers"; gửi trước tài liệu limits để họ hỏi đúng.
- **Email:** chỉ gửi người đã đồng ý/liên hệ; unsubscribe; địa chỉ; không mua list; không personalization giả; legal review.

## 11. Asset checklist (tóm tắt; checklist sản xuất chi tiết ở rollout §10)

**Hiện có tại 01/01/2027:**

- [x] Brand strategy, positioning, naming research, release plan.
- [x] Concept board PNG/SVG 01/01/2027 ([file](kepcove-agent-workspace-board.png)), dùng nội bộ.
- [x] Palette lõi và hướng ledger trên board (The Margin/chữ K là tham chiếu lịch sử; mark hiện tại symbol-only).
- [x] README v0.4.0 có ảnh/GIF demo, có dòng "Where agent teams work. Under human watch." dùng làm dòng phụ.
- [ ] Chưa có wordmark/icon/typography/ảnh/website/brand kit cuối. Board cũ `kepcove-brand-board` không dùng.

| Nhóm | Asset | Cần cho | Trạng thái | Ghi chú |
|---|---|---|---|---|
| **Identity lõi** | Wordmark final (SVG, mono, reversed) | 0.5/0.6 | Chưa có | Từ board + creative direction; license font; outline; test nhỏ |
| **Identity lõi** | Icon app + favicon + avatar | 0.5/0.6 | Concept | Tile K + chấm; bản 16/32 giản lược; ICNS/ICO |
| **Identity lõi** | Lockups: primary, compact, stacked, reversed, mono | 0.5/0.6 | Chưa có | Theo 8.4 |
| **Identity lõi** | Design tokens CSS/JSON light+dark + tài liệu | 0.5/0.6 | Đề xuất ở 8.2 | Engineer/design chốt tên; test contrast |
| **Identity lõi** | Font license + font web self-host | 0.5/0.6 | Chưa có | Chốt serif/sans; kiểm license, bộ dấu tiếng Việt cho bản VI |
| **Identity lõi** | Brand book v0.2 (sau duyệt) | 0.5 | Draft v0.1 | Cập nhật quyết định owner/legal/test |
| **Web/docs** | Homepage copy + ảnh/GIF sản phẩm thật | 0.6 | Chưa có | Dùng UI Fernhill, có light/dark, caption, alt |
| **Web/docs** | OG image 1200×630, GitHub social preview 1280×640 | 0.6 | Chưa có | Chữ lớn, logo rõ, dark/light |
| **Web/docs** | Docs header, README hero, favicon, 404 | 0.6 | Chưa có | README dùng ảnh/GIF thật; giữ reduced-motion |
| **Web/docs** | Email template (switch, beta, launch) | 0.5/0.6 | Chưa có | Text + HTML; dark; unsubscribe |
| **Web/docs** | Trang Security/Data/Limits | 0.6-0.9 | Chưa có | Mẫu câu 7.4; version, ngày, contact |
| **Web/docs** | Trang migration (noindex) | 0.6 | Chưa có | Legal duyệt; tên cũ tối thiểu |
| **Web/docs** | Social avatars, X banner, LinkedIn banner | 0.5/0.6 | Chưa có | Theo kích thước nền tảng; cùng hệ |
| **Launch/campaign** | Demo 90 giây (0.7) + walkthrough 3 phút | 0.7 | Chưa có | UI thật, caption/transcript, Fernhill invented, bản tĩnh |
| **Launch/campaign** | Launch post, thread, LinkedIn, email, Product Hunt gallery | 0.7 | Draft trong brand book | Chỉ dùng claim đã ship; owner duyệt |
| **Launch/campaign** | Comparison page graphics (Notion, Paperclip, Qotion, Busabase, Alook, AppFlowy, Palimpsest) | 0.7-0.8 | Chưa có | Legal review; nguồn, ngày; không dìm |
| **Launch/campaign** | Case study template + consent form | 0.7-0.8 | Chưa có | Chỉ khi có khách thật; không bịa |
| **Team/enterprise** | One-pager PDF, slide template | 0.8-0.9 | Chưa có | Dùng bằng chứng đã ship |
| **Team/enterprise** | Pricing page (khi owner duyệt) | 0.8 | Chưa có | Không đăng trước; không credit casino |
| **Team/enterprise** | Security/trust page chi tiết, data flow diagram, DPA/privacy | 0.9 | Chưa có | Legal + security; không claim SOC2 |
| **Team/enterprise** | Partner/agency kit, plugin badge "Works with Kepcove" | 0.8-0.9 | Chưa có | Quy ước dùng logo; xin phép |
| **1.0** | Press kit, brand asset library, community kit | 1.0 | Chưa có | Sau audit; brand book v1.0 |
| **1.0** | Accessibility statement + báo cáo test | 1.0 | Chưa có | Chỉ nói điều đã test |

**Không sản xuất:** ảnh stock đắt tiền trước khi có thông điệp; merchandise; mascot; video CGI; logo 3D; template Notion/Obsidian trước khi có tích hợp thật; "As seen on" badge khi chưa có.

## 12. Quản trị thương hiệu

### 12.1 Vai trò và quyền quyết định

Nguyên tắc gốc của dự án: **agents propose; people approve.** Không ai tự công bố thương hiệu, không ai tự push/publish nếu chưa có lời owner (`AGENTS.md`).

| Vai trò | Trách nhiệm | Quyền | Không làm |
|---|---|---|---|
| **Chủ sản phẩm (human owner)** | Người phê duyệt cuối: định vị, tên, tagline, logo/nhận diện, câu chuyện đổi tên, ngân sách, giá, cloud, công bố, legal filing | Quyết định cuối; có thể giao việc; duyệt công khai; bổ nhiệm người phát ngôn | Không bị vượt qua bởi agent; không tự nhận "đã test người dùng" nếu chưa test |
| **Product-owner** | Giữ brand book, claim register, rollout plan; điều phối test, copy, legal review, gate; cập nhật tài liệu | Đề xuất; chấp thuận thay đổi trình bày trong khuôn khổ đã duyệt; từ chối claim thiếu bằng chứng | Không tự duyệt tên/logo/công bố; không tự công bố; không sửa product code/docs |
| **Brand designer / creative** | Hệ thị giác, asset, QA accessibility, kho asset, thiết kế concept | Đề xuất; từ chối asset sai hệ; giữ bản gốc | Không phát hành trước legal/owner; không tự đổi tên/chiến lược |
| **Engineer / lead** | Hiện thực hóa repo, CLI, package, UI, token, docs kỹ thuật; xác nhận product truth trong release notes | Xác nhận cái gì đã ship/verify; từ chối claim sai sự thật sản phẩm | Không tự viết claim marketing; không đổi dữ liệu người dùng vì lý do thương hiệu |
| **Marketing writer / GTM** | Copy kênh, website, email, social, sales deck trong ranh giới claim đã duyệt | Đề xuất copy; đăng ký claim; hỏi khi nghi ngờ | Không tạo claim mới; không tự đăng khi chưa duyệt; không bịa số/khách hàng |
| **Legal counsel** | Clearance KEPCOVE, câu chuyện đổi tên, so sánh Notion, privacy/terms, security claim, license | Tư vấn; cảnh báo rủi ro; yêu cầu sửa/dừng | Không thay owner quyết định kinh doanh; không phải người duyệt cuối |
| **Checker / release manager** | Xác nhận gate, version stamp, link, rollback, accessibility test | Go/no-go đề xuất; chặn phát hành nếu gate chưa đạt | Không duyệt thay owner |
| **Community / contributor** | Dùng brand đúng guideline; báo lỗi; xin phép khi dùng logo | Đóng góp, phản hồi | Không phát ngôn nhân danh Kepcove; không tạo tài khoản/handle chính thức |

### 12.2 Ma trận phê duyệt

Ký hiệu: **R** người đề xuất, **A** người duyệt cuối, **C** người được hỏi, **I** người được thông báo.

| Hạng mục | Owner | Product-owner | Design | Engineer | Legal | Ghi chú |
|---|---|---|---|---|---|---|
| Tên, descriptor, tagline, brand line | **A** | R | C | I | C | Owner + legal trước công khai |
| Định vị, ICP, câu chuyện | **A** | R | C | I | C | Không đổi giữa campaign nếu chưa review |
| Claim mới / sửa claim | **A** | R/C | I | C | C (nếu security/comparison) | Phải có dòng claim register + version |
| Logo, wordmark, icon, palette, font | **A** | R | R | C | C (nếu liên quan trademark) | Qua creative direction; kiểm contrast/license |
| Website copy và asset | **A** | R | C | C | C (privacy/comparison) | Version stamp; link limits |
| Social post, email, launch | **A** | R | C | C | C (nếu claim nhạy cảm) | Không đăng khi chưa duyệt |
| Thông báo đổi tên / archive repo | **A** | R | I | C | **C bắt buộc** | Câu chữ được legal duyệt |
| Trang so sánh đối thủ, dùng "Notion" | **A** | R | C | I | **C bắt buộc** | Nguồn, ngày; tránh dìm hàng |
| Security / privacy / enterprise claim | **A** | R | C | R | **C bắt buộc** | Chỉ sau khi ship + kiểm chứng |
| Case study, testimonial, logo khách | **A** | R | C | I | C | Có consent + số liệu thật |
| Giá, gói, cloud | **A** | R | C | C | C | Chưa chốt; Vision phải sửa nếu cloud |
| Brand book / guideline | **A** | R (giữ) | C | C | C | Version + changelog |
| Sự cố thương hiệu / câu trả lời công khai | **A** | R | C | C | **C bắt buộc** | Không tự trả lời, không xóa bình luận trái chiều |

**Thực tế:** owner có thể ủy quyền cho người phát ngôn/designated publisher, nhưng vẫn giữ trách nhiệm cuối. Mọi công bố cần có lời owner; không suy diễn từ việc "đã được duyệt kế hoạch".

### 12.3 Claim register và vòng đời claim

- Mọi claim công khai có một dòng trong claim register. File gợi ý: `work/brand/claim-register.md` hoặc bảng trong rollout; product-owner giữ.
- Quy trình: đề xuất → kiểm product truth/version → kiểm legal (nếu cần) → owner duyệt → ghi register → đăng → rà soát.
- Claim hết hạn khi release mới thay đổi, khi đối thủ/nguồn thay đổi, khi có sự cố, hoặc quá ngày rà soát. Claim hết hạn không được đăng lại nếu chưa cập nhật.
- Mọi asset có version stamp: "Claims checked against vX.Y.Z on [date]". Không có version stamp thì không đăng.
- Claim register tối thiểu: xem rollout plan §15.4.

### 12.4 Versioning

**Brand book:**

- `v0.x`: draft, trước khi owner/legal duyệt và trước public switch.
- `v0.2` (mục tiêu 04/01/2027): sau quyết định owner, legal sơ bộ, creative direction, test 10-15.
- `v0.3` (mục tiêu 18/01/2027): sau public switch, cập nhật final identity, claim 0.6, bài học.
- `v0.4` (0.7-0.9): bổ sung campaign, enterprise, security, claim theo release.
- `v1.0`: GA consolidation; audit toàn bộ; brand book và asset library chính thức. Thời điểm theo quyết định D11: Q1/2028 nếu Gate-first (đề xuất); 31/07/2027 nếu Date-first với gate được định nghĩa lại.

**Quy tắc tăng version:**

- **Major (x.0):** đổi tên, định vị/category, tagline chính, logo/mark, kiến trúc thương hiệu, hoặc thay đổi lớn khác. Cần owner + legal, cập nhật rollout.
- **Minor (0.x):** thêm quy tắc/asset/claim mới, mở rộng hệ; không phá core.
- **Patch:** sửa chính tả, link, ví dụ; không đổi nghĩa.

**Asset:** version theo identity spec; khi đổi màu/logo/hình phải tăng version và thay ở mọi nền tảng. Board concept có ngày; board cũ không tái sử dụng.

**Changelog mẫu:**

| Version | Ngày | Người | Thay đổi | Trạng thái |
|---|---|---|---|---|
| v0.1 | 01/01/2027 | product-owner | Bản draft đầu: câu chuyện, định vị, voice, lexicon, guardrail, visual direction, governance; dựa trên v0.4.0; ghi nhận dòng phụ README v0.4.0 và concept board 01/01/2027 | Draft, chưa duyệt |
| v0.2 | dự kiến 04/01/2027 | product-owner + owner | Chốt A'/legal/domain, visual direction, test; cập nhật guardrail | Chờ owner |
| v0.3 | dự kiến 18/01/2027 | product-owner + design | Final identity; claim 0.6; kết quả switch | Chờ owner |
| v1.0 | theo D11: Q1/2028 (Gate-first, đề xuất) hoặc 31/07/2027 (Date-first, phải định nghĩa lại gate) | product-owner + owner | Bản GA; audit; asset library | Chờ owner |

### 12.5 Quy ước đặt tên file

**Nguyên tắc:** chữ thường; gạch nối; không dấu; không khoảng trắng; không "final"; không "new"; không "v2 mới nhất"; không đặt tên cũ Factkeep cho asset công khai; không đặt ngày cho asset evergreen; ngày chỉ dùng cho campaign/khảo sát.

**Mẫu:**

```text
kepcove_<loại>_<biến thể>_<nền-theme>_<kích thước>_v<major>.<minor>.<ext>
kepcove_campaign_<tên>_<asset>_<kích thước>_v<version>_<yyyy-mm-dd>.<ext>
```

**Ví dụ:**

- `kepcove_logo_horizontal_light_v1.0.svg`
- `kepcove_logo_horizontal_dark_v1.0.svg`
- `kepcove_logo_compact_mono_v1.0.svg`
- `kepcove_icon_paper_1024_v1.0.png`
- `kepcove_favicon_ink_32_v1.0.ico`
- `kepcove_og_home_light_1200x630_v1.0.png`
- `kepcove_og_home_dark_1200x630_v1.0.png`
- `kepcove_github_social_preview_1280x640_v1.0.png`
- `kepcove_campaign_teams_kv_1600x900_v0.9_2027-02-01.png`
- `kepcove_email_beta_600_v1.0.html`
- `kepcove_tokens_light_v0.2.json`

**Thư mục:**

- Bản nháp trong `work/brand/` (khu vực product-owner).
- Kho asset cuối: owner/design quyết định vị trí và quyền truy cập; phải có source, export, license, consent. Chưa có kho cuối tại 01/01/2027.
- Bản editable (`.fig`, `.ai`, `.afdesign`, `.svg` gốc) để riêng thư mục `_src`; bản phát hành chỉ chứa export.
- Tên file nội bộ có thể dùng `internal_` nhưng không xuất hiện trong asset công khai.
- Không đưa thông tin bí mật, khóa, đường dẫn nhà, tên khách hàng vào tên file hoặc metadata.

### 12.6 Kho asset, license và consent

- Mỗi asset phải có: file nguồn, file export, phiên bản, ngày, người làm, người duyệt, license/nguồn, giấy phép ảnh/người mẫu/nhạc nếu có, consent của khách nếu có.
- Font: lưu license, phạm vi dùng (web, app, logo, print), số seat, ngày hết hạn nếu có. Không dùng font lậu.
- Ảnh: lưu nguồn, nhiếp ảnh gia, model release, property release, quyền dùng thương mại; không dùng ảnh AI có người mà không ghi rõ; không dùng ảnh khách hàng nếu chưa xin phép.
- Icon: lưu bộ gốc và license; không trộn bộ icon có giấy phép khác nhau nếu không được phép.
- Nhạc/phim: license cho kênh (web, social, paid) và thời hạn; lưu caption/transcript.
- Xóa/lưu trữ: không xóa file gốc khi đã phát hành; đánh dấu superseded, chuyển vào `archive/`, giữ theo chính sách của owner/legal.

### 12.7 Nhịp rà soát

- **Trước mỗi release:** claim register đối chiếu release notes + tag; version stamp; limits link; old-name grep; legal (nếu có claim mới); accessibility; asset hiện hành.
- **Trước mỗi campaign:** brief, claim, asset, kênh, người trả lời, bình luận; owner duyệt.
- **Hàng quý:** rà soát lexicon, bảng so sánh, câu chuyện, link; cập nhật research khi đối thủ thay đổi; kiểm domain/social/trademark watch.
- **Sau sự cố:** cập nhật claim/checklist/lexicon; ghi học được; đào tạo lại người viết.
- **Trước 1.0:** audit toàn bộ bề mặt; đo lại brand health; chốt brand book v1.0.
- **Hàng năm:** gia hạn domain/nhãn hiệu; kiểm license font/ảnh; rà soát chiến lược.

### 12.8 Quy trình xử lý sự cố thương hiệu

**Loại sự cố:** claim vượt sự thật; tên cũ lọt lên bề mặt công khai; logo/màu sai; người khác dùng logo sai; phát ngôn sai về bảo mật/dữ liệu; khiếu nại pháp lý; tài khoản giả mạo; khủng hoảng truyền thông.

**Các bước:**

1. **Dừng và ghi nhận:** dừng đăng/bài đăng liên quan; ghi thời gian, nguồn, nội dung, người phát hiện.
2. **Đánh giá:** product-owner phân loại; legal nếu có yếu tố pháp lý, so sánh, bảo mật, tên cũ; owner quyết hướng.
3. **Sửa:** gỡ/sửa nội dung; đăng đính chính rõ ràng nếu công khai (không xóa âm thầm); liên hệ nền tảng nếu giả mạo.
4. **Ghi lại:** cập nhật claim register, checklist, brand book; lưu bằng chứng.
5. **Phòng ngừa:** nguyên nhân gốc; cập nhật quy trình; thông báo nội bộ.

**Nguyên tắc khi trả lời:** bình tĩnh, không tranh cãi, không đổ lỗi, không nói xấu đối thủ, không đoán nguyên nhân bảo mật. Dùng câu đã được duyệt: "Thank you for pointing this out. You are right that [fact]. Here is what is true today and what we are changing." Nếu là bảo mật: theo `SECURITY.md` và kế hoạch sự cố, không công bố chi tiết trước khi owner/legal/security đồng ý.

**Không làm:** xóa bình luận trái chiều chỉ vì trái chiều; sửa lịch sử mà không nói; đăng lời xin lỗi không có hành động; hứa ngày chưa chốt.

### 12.9 Đề xuất thay đổi và quyền xuất bản

- Mọi thay đổi thương hiệu (kể cả nhỏ) gửi product-owner theo mẫu: nội dung, lý do, bằng chứng/version, asset bị ảnh hưởng, deadline, người duyệt. Product-owner cập nhật brand book/claim register và xin owner duyệt.
- Không ai tự đổi logo/màu/font/tagline trên kênh chính. Không dùng ảnh chế, logo tự vẽ, bản board cũ.
- Quyền xuất bản: owner và người được owner chỉ định; bật 2FA cho domain, GitHub org, X, LinkedIn, email, registrar; dùng password manager; không dùng chung tài khoản; không đưa khóa vào repo/tài liệu.
- Không push/publish/release/PR nếu chưa có lời owner (`AGENTS.md`). Ngay cả khi nội dung đã được duyệt, lần đăng đầu tiên cần owner xác nhận trong ngày (hoặc chỉ định publisher).

### 12.10 Lưu trữ hồ sơ

Giữ: brand book theo version; claim register; quyết định owner; legal memo/clearance; domain/handle receipts; license font/ảnh/nhạc; consent; test người dùng (ẩn danh, có đồng ý); kết quả accessibility; bản đã phát hành và ngày. Thời hạn lưu theo chính sách owner/legal. Không lưu dữ liệu cá nhân nhạy cảm hoặc secret trong repo.

## 13. Những gì chưa phải final và các quyết định mở

### 13.1 Chưa phải final

| Hạng mục | Hiện trạng | Cần chốt | Ảnh hưởng nếu chưa chốt |
|---|---|---|---|
| Tên KEPCOVE | Đã sàng lọc sơ bộ; chưa legal clearance | Legal + owner | Không được công khai; phải dùng tên C |
| Câu chuyện đổi tên công khai | Draft ở 10.8 | Legal + owner | Không thông báo 0.6 |
| Wordmark và symbol-only (không chữ cái) | Định hướng trên concept board; 10 symbol concepts đang khảo sát, chưa chốt | Designer + owner + legal | Không có logo/asset phát hành |
| Typography | Georgia/Helvetica placeholder; danh sách ứng viên | Designer + license + owner | Không có brand font chuẩn; không in |
| Palette mở rộng, token ngữ nghĩa | 6 màu lõi + token đề xuất | Design + engineer | App/website có thể lệch hệ |
| Tagline, CTA, brand line, hook | `[proposal]`; hook chưa test | Owner + test 10-15 | Không dùng hook đại trà; có thể đổi câu |
| Case study/testimonial | Chưa có khách hàng thật | Không được bịa; chờ khách thật | Dùng bằng chứng open-source/demo thay thế |
| Bộ ảnh, phim launch | Chưa có | Ngân sách/creative | 0.7 chỉ dùng UI thật/GIF |
| Website, docs mới | Chưa có | Design + engineer + owner | Namesake switch không hoàn tất |
| Copy so sánh Notion | Chưa có | Legal + research | Không đăng trang so sánh |
| Giá, tên gói, cloud | Giả thuyết; cloud cần sửa Vision | Owner | Không đăng pricing/cloud |
| 0.6-0.9 claims | `[planned]` | Release notes từng bản | Không dùng trước |
| Mô hình privacy 0.9 | `[planned]`: private spaces + chia sẻ page vào space + desk; quyền cấp space; encryption at rest; OIDC; SAML/SCIM chỉ nếu khách trả + owner; E2E sau 1.0 trừ khi owner duyệt | Owner + engineer + legal | Không mô tả sai thành ACL từng page/người; không hứa E2E/SAML mặc định |
| Đo lường brand health | Chưa có baseline | Test 0.5; sau 0.7; trước 1.0 | Không biết tên/định vị có hiểu đúng |
| Ngày GA và gate 1.0 (D11) | Chưa chốt | Gate-first (đề xuất): giữ Roadmap gate 2 store + 5 plugin bên thứ ba pass 6 tháng; 0.9 RC 01/04/2027 là bản ổn định; GA Q1/2028 (mốc 31/01/2028). Date-first: GA 31/07/2027, phải định nghĩa lại gate (vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) và ghi vào Roadmap/CHANGELOG | Không có ngày GA tin cậy; marketing/campaign 1.0 sẽ sai; nếu cố 31/07 mà không định nghĩa lại gate là hạ gate âm thầm |
| Scope 0.8 và ngày 15/02 vs 22/02 (D8) | Chưa chốt | 0.8 chỉ còn scripts/apps/plugins + Git/Claude/REST sources + measure/cost + audit/cost; tree/rights/search/index dời 0.9; 15/02 nếu đủ 7-8 makers hoặc cắt P0, nếu không 22/02 | Asset/campaign 0.8 sai; không kể tree/search ở 0.8 |

### 13.2 Quyết định owner cần đưa ra (chi tiết ở rollout §15)

1. **A':** Kepcove là brand công khai duy nhất; rút Factkeep khỏi công khai; đổi repo/CLI/package; alias tạm; archive repo cũ. (Trước 0.5/0.6)
2. **Legal và ngân sách:** luật sư, clearance KEPCOVE, xử lý xung đột FactKeep, nộp nhãn hiệu, ngân sách; fallback tên C nếu chặn.
3. **Domain/handle:** mua `kepcove.com/.dev/.io/.app/.org`, tổ chức GitHub `kepcove`, `@kepcove` và các handle liên quan.
4. **Creative direction và nhận diện:** chốt warm archival + ledger; symbol-only (không chữ cái); font; wordmark; icon; ngân sách design/ảnh/phim.
5. **Cloud/hosted:** Vision hiện nói "not a hosted service". Có sửa Vision để làm Kepcove Cloud không? Nếu không, 0.9 là managed self-host/deployment/support; không marketing cloud. Quyết định trước 0.7 (01/02/2027) theo plan memo.
6. **Privacy/enterprise 0.9:** xác nhận private spaces + share page vào space + desk (quyền cấp space, không ACL từng page cho từng cá nhân); encryption at rest mặc định cho server folder + backup; E2E/client-side sau 1.0 trừ khi owner duyệt riêng; SSO mặc định OIDC, SAML/SCIM chỉ nếu khách trả tiền + owner duyệt.
7. **Giá/gói:** tên gói, giá, thời điểm đăng, có cloud hay không; không đăng trước quyết định.
8. **Kênh và ngày:** Show HN/Product Hunt ở 0.7 (nếu gate đạt); **D11:** Gate-first (đề xuất) Q1/2028 hay Date-first 31/07/2027 (phải định nghĩa lại gate); 31/07 là Thứ Bảy nếu chọn Date-first; ngân sách launch.
9. **Campaign hook:** "Your second brain has a team." có đạt test không; nếu không, dùng phương án thay.
10. **Câu chuyện đổi tên:** phê duyệt câu chữ legal; có nêu tên cũ hay không; chính sách CHANGELOG/archive/migration.
11. **Chính sách legacy name:** alias `factkeep` một release hay lâu hơn; tên cũ trong migration/archive; removal ở 1.0; xử lý `FACTKEEP_*`, `.factkeep.toml`, `dev.factkeep.desktop`.
12. **Case study/testimonial/metrics:** chính sách công bố, consent, số liệu; không bịa.
13. **Ngân sách và người:** design/GTM/legal/security audit; dựa trên giả định 1 owner + 1 lead + 5-7 makers + checker + 1-2 GTM/design trong release plan.
14. **Đo lường và tiêu chí test:** duyệt kế hoạch test 10-15 người, câu hỏi, ngưỡng hiểu đúng; công bố hay không công bố kết quả.
15. **Thị trường/ngôn ngữ:** đã có định hướng EN + VI (EN default, VI first-class); còn chốt timing beta/full, người/ngân sách, bản dịch nội dung, ngôn ngữ thứ ba/RTL, giá/pháp lý Việt Nam; xem L-D1 trong localization plan.
16. **Accessibility:** phạm vi audit, ngân sách, thời điểm công bố; không claim trước khi test.
17. **D8 (capacity 0.8):** chốt 0.8 ngày 15/02 hay 22/02; cắt P0 hay bổ sung 7-8 makers; xác nhận tree/rights/search/index dời 0.9.
18. **D11 (gate 1.0 vs ngày):** chốt Gate-first (Q1/2028; 0.9 RC 01/04/2027 là bản ổn định) hay Date-first (31/07/2027; định nghĩa lại gate và ghi vào Roadmap/CHANGELOG); ảnh hưởng campaign GA, asset, ngân sách, case study.

### 13.3 Cái đã đủ chắc để dùng nội bộ

- Tên hướng Kepcove, descriptor, tagline, CTA, brand line, câu chuyện, bốn trụ, voice, lexicon, guardrail claim, ma trận an toàn, hướng thị giác (màu lõi, The Margin, mood), cách dùng board.
- **Đủ để:** viết draft nội bộ, brief design, làm landing nháp, test với 10-15 người, chuẩn bị rename rehearsal, đào tạo người viết.
- **Không đủ để:** phát hành công khai, in ấn, đổi repo/CLI/package, đăng ký nhãn hiệu, tuyển dụng, cam kết ngày, hứa tính năng, dùng làm tài liệu bán hàng trước khi owner/legal duyệt. Những việc đó thuộc rollout và gate tương ứng.

## Phụ lục A. Nguồn, bản đồ sự thật và giới hạn

### A.1 Product truth (bắt buộc đối chiếu)

Tất cả đọc từ tag `v0.4.0` (31/12/2026), không dùng working tree 0.2:

- `v0.4.0:README.md`: định vị hiện hành, "Where agent teams work. Under human watch.", tính năng 0.4, "What it does not do", license, Fernhill invented.
- `v0.4.0:CHANGELOG.md`: 0.4.0, 0.3.0, 0.2.0, 0.1.0 và những gì thực sự thay đổi.
- `v0.4.0:docs/limits.md`: toàn bộ giới hạn và điều chưa thử; là nguồn cho mọi câu "chưa có".
- `v0.4.0:docs/desktop.md`: app Mac, bundle ID `dev.factkeep.desktop`, dữ liệu ở `Library/Application Support/dev.factkeep.desktop`, không ký Apple, không auto-update.
- `v0.4.0:docs/agent-team.md`, `v0.4.0:docs/people.md`, `v0.4.0:docs/agents-that-run.md`, `v0.4.0:docs/deepagent.md`: agent, key, task, runner.
- `v0.4.0:docs/views.md`, `v0.4.0:docs/trusted-html.md`, `v0.4.0:docs/space-code.md`: views, Only for me, trusted HTML, spaces as code.
- `v0.4.0:docs/commands.md`, `v0.4.0:docs/server.md`, `v0.4.0:docs/backup.md`: CLI, server, cấu hình, backup.
- `v0.4.0:knowledge/Vision.md`: "not a hosted service" (cho đến khi owner sửa); `knowledge/Roadmap.md`; `knowledge/Quality.md` nếu cần.
- `v0.4.0:.claude-plugin/marketplace.json`, `packages/claude-code/.mcp.json`, `deploy/`, `desktop/Info.plist`, `desktop/tauri.conf.json`, `Cargo.toml`, `crates/*/Cargo.toml`: định danh kỹ thuật cho migration.

### A.2 Tài liệu chiến lược và brand trong workspace

- [Brand strategy: Kepcove cho open-source agent workspace](brand-strategy-agent-workspace.md) (01/01/2027, đề xuất).
- [Positioning + product + GTM](../strategy/agent-workspace-positioning.md) (01/01/2027, đề xuất).
- [Decision memo v2](../strategy/alternative-positioning-memo.md) (01/01/2027, đề xuất).
- [Release plan 0.5-1.0](../strategy/release-plan-0.5-1.0.md) (01/01/2027, đề xuất; cập nhật 0.5-1.0, gate, scope; §2.1 D8/D11, §3.4-3.6).
- [Product & engineering plan](../strategy/product-engineering-plan.md) (01/01/2027, đề xuất; D8 capacity 0.8, D11 gate 1.0).
- [Plan memo 0.5-1.0](../strategy/plan-0.5-1.0-memo.md) (01/01/2027).
- [Naming fit alternative](../research/name-fit-alternative.md) (01/01/2027, nghiên cứu, không phải tư vấn pháp lý).
- [OSS agent workspace GTM](../research/oss-agent-workspace-gtm.md), [agent team platforms](../research/agent-team-platforms.md), [connectors/memory market](../research/connectors-memory-market.md), [open-source workspace](../research/open-source-workspace.md).
- [Rollout plan](brand-rollout-plan.md) (file đi kèm; ngày 0.5-1.0, migration, legal, asset, rủi ro, quyết định).
- [Marketing plan 0.6-1.0](../gtm/00-marketing-plan.md) (đã hoàn tất 01/01/2027; đối chiếu campaign/asset).
- Concept board: [PNG](kepcove-agent-workspace-board.png), [SVG](kepcove-agent-workspace-board.svg) (01/01/2027). Board cũ: `kepcove-brand-board.png/.svg` (đã bị thay thế).

### A.3 Nguồn bên ngoài (truy cập 01/01/2027; dùng lại từ brand strategy/research)

- FactKeep: https://www.factkeep.io/ ; https://www.factkeep.io/our-promise/
- Factkeep Limited (Companies House 16223670): https://find-and-update.company-information.service.gov.uk/company/16223670
- factkeep.com: https://factkeep.com/
- RandomCodeSpace/factkeep: https://github.com/RandomCodeSpace/factkeep
- EY Trust in Agentic AI (qua Yonhap): https://en.yna.co.kr/view/RPR20261204000600353
- IEEE multi-agent failure: https://ieeexplore.ieee.org/document/11666599
- Mem shutdown: https://get.mem.ai/blog/mem-is-shutting-down
- State of Obsidian 2026: https://obsidian.md/2026/
- Notion pricing/agents: https://www.notion.com/pricing ; https://www.notion.com/blog/notion-ai-more-for-less
- Paperclip: https://paperclip.app/product/open-source/ ; https://github.com/paperclipai/paperclip
- Qotion: https://github.com/fastestdevalive/qotion ; Alook: https://github.com/alookai/alook ; Synapse: https://github.com/zai-org/Synapse ; Busabase: https://github.com/busabase/busabase ; AgentTeams: https://github.com/agentscope-ai/AgentTeams ; Palimpsest: https://github.com/itsskofficial/palimpsest
- AppFlowy: https://appflowy.com/ ; AFFiNE: https://affine.pro/ ; Anytype: https://anytype.io/

### A.4 Giới hạn của tài liệu

- **Legal:** không phải tư vấn pháp lý; chưa có legal clearance cho KEPCOVE; chưa nộp nhãn hiệu; chưa tra đầy đủ USPTO/EUIPO/UKIPO/IP Việt Nam. Không dùng công khai trước khi có ý kiến legal và owner duyệt.
- **Người dùng:** chưa có phỏng vấn người dùng thật, chưa có baseline brand, chưa có khách hàng/case study doanh thu. Mọi phản ứng thương hiệu là `[assumption]`.
- **Thị trường:** số liệu đối thủ là snapshot 01/01/2027 trong research; có thể thay đổi; cập nhật trước khi so sánh.
- **Thiết kế:** chưa có nhận diện cuối; board là concept; contrast đã tính nhưng cần đo lại khi đổi màu/opacity/ảnh.
- **Sản phẩm:** claim chỉ đúng cho v0.4.0 trừ khi ghi version khác; 0.6-0.9 là dự kiến từ release plan, có thể đổi; gate thắng ngày. D8 (scope/ngày 0.8) và D11 (gate 1.0, GA Q1/2028 hay 31/07/2027) chưa chốt tại 01/01/2027.
- **Ngày:** 0.5-0.9 theo release plan; 0.8 có thể 22/02; 1.0 chưa cố định (D11): Gate-first Q1/2028 (mốc 31/01/2028) hoặc Date-first 31/07/2027 (Thứ Bảy) nếu owner định nghĩa lại gate. Ngày công bố có thể khác ngày gate.
- **Accessibility:** chưa kiểm screen reader/Safari/Firefox/điện thoại; không claim đạt WCAG.
- **Kênh:** luật của Hacker News, Product Hunt, Reddit, X, LinkedIn, email thay đổi; đọc lại trước khi đăng.

## Phụ lục B. Quick card một trang

**Câu chuyện:** Agent làm được việc thật. Cái khó là biết cái gì còn đúng, ai duyệt, dữ liệu ở đâu. Kepcove giữ biên lai: nguồn, ngày, lịch sử, phê duyệt, file của bạn.

**Thứ tự thông điệp:**

1. Descriptor: Open-source agent workspace for human + agent teams.
2. Tagline: Facts your team and its agents can act on.
3. CTA: Bring your agents. Keep the facts.
4. Dòng phụ/campaign: Where agent teams work. Under human watch. (từ README v0.4.0)
5. Brand line: Knowledge that keeps its word.
6. Campaign hook: Your second brain has a team. (chỉ sau test)
7. Bằng chứng: fact ledger, receipts, human approval, open files, license MIT/Apache, self-host, MCP/CLI.

**Giọng:** ngắn, cụ thể, điềm tĩnh, người với người, có nguồn, nói giới hạn. Không chấm than, không hype, không "AI-powered". Không gọi agent là nhân viên.

**Không bao giờ:** trả lời tốt hơn; agent thông minh hơn; 10x; autonomous; autopilot; Notion clone; second brain trần; cloud/SSO/mã hóa/private spaces như đang có; khách hàng bịa; số không nguồn; Factkeep trong copy công khai; "built on Factkeep".

**Hình ảnh:** Paper #F6F1E7 · Ink #1E2A2A · Cove #2F5D62 · Moss #7A8B6F · Clay #C97C5D · Mist #D9E2DD. Nền giấy, mực rõ, một chấm nguồn Clay, đường lề mảnh, serif cho brand line, sans cho UI, nhiều khoảng trắng. Không gradient/neon/robot/não/glass.

**Trước khi đăng:** version stamp; claim register; limits link; legal nếu tên/so sánh/privacy/security; owner duyệt. Nghi ngờ thì dừng.

**Liên hệ:** product-owner giữ brand book/claim register; owner là người duyệt; legal bắt buộc cho tên, đổi tên, Notion, privacy/security.

## Phụ lục C. Đối chiếu thuật ngữ Anh - Việt nhanh

| Tiếng Anh (dùng công khai) | Tiếng Việt nội bộ | Ghi chú |
|---|---|---|
| open-source agent workspace | không gian làm việc agent mã nguồn mở | Descriptor giữ tiếng Anh khi công khai |
| human + agent teams | đội người + agent | Không dịch thành "đội AI" |
| fact ledger | sổ sự thật có nguồn | Không dùng "sổ cái" trần |
| receipts | biên lai / bằng chứng kiểm tra | Từ marketing; UI có nguồn/lịch sử/duyệt |
| source | nguồn | Link/quote được ghi lại; không phải "đã xác minh" |
| as-of | tính đến ngày | Không phải "real-time" |
| stale / out of date | đã cũ | Sản phẩm báo, không tự sửa |
| approval / yes | phê duyệt / đồng ý | Chỉ người duyệt; mandate không gọi là approved |
| mandate | ủy quyền có giới hạn | Có check, hạn, tạm dừng, thu hồi |
| space | không gian | v0.4 mọi thành viên đọc được mọi trang |
| private spaces | không gian riêng | Dự kiến 0.9; quyền cấp space; không ACL từng page/người |
| desk | bàn riêng | Dự kiến 0.9: page/view trên desk, chia sẻ vào space |
| agent team / team of agents | đội agent | Không phải "autonomous company" |
| handbook | sổ tay agent | Đổi phải chờ duyệt |
| playbook / run | kịch bản / lần chạy | Người ký kết quả |
| trusted HTML | HTML được tin | Chạy sau khi người tin đúng version; có cảnh báo |
| runner / DeepAgent | trình chạy / DeepAgent | Mac; đọc đi DeepSeek; có chi phí |
| Only for me / Yours | Chỉ cho tôi / Của bạn | View cá nhân; không phải private space |
| Today | Hôm nay | Trang việc đang chờ |
| open source | mã nguồn mở | MIT hoặc Apache-2.0 |

*Hết Kepcove Brand Book v0.1. Mọi thay đổi cần người duyệt và version mới.*
