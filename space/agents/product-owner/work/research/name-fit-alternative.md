# Đánh giá lại tên và kiến trúc thương hiệu cho định vị agent workspace (task-9)

**Ngày:** 01/01/2027 · **Người làm:** naming-analyst · **Trạng thái:** báo cáo nghiên cứu, không phải tư vấn pháp lý. `[researched]` = đã kiểm tra; `[assumption]` = đánh giá; `[not checked]` = chưa kiểm tra. Dùng lại [name-screening.md](name-screening.md) (31/12/2026), kiểm tra lại ngày 01/01/2027.


## 0. Kết luận

- `[researched]` **Factkeep không nên là brand chính.** Nó trùng công ty Anh **Factkeep Limited** (16223670, thành lập 03/02/2025) và site sống **factkeep.io** của FactKeep, sản phẩm AI cho archive với lời hứa trùng: "Verified knowledge infrastructure", "Facts, kept. That is the promise", "capture claims, check trusted sources, store as a living record", câu trả lời "traceable" [1][2]. Trên GitHub còn **RandomCodeSpace/factkeep** cùng ngách "shared memory for AI coding agents" [4][8]; `factkeep.com` đã có chủ từ 2007 [3].
- `[assumption]` **Kepcove vẫn dùng được nhưng phải reposition.** Nó sạch legal/domain, ấm, riêng tư, dễ nói và là tài sản thương hiệu duy nhất đáng giữ. Nhưng "cove" gợi nơi nhỏ, khép kín; không tự nói open-source, team hay agent. Giữ câu chuyện "quiet notes cho Mac/iPhone" thì hụt hơi với teams/agents.
- `[assumption]` **Khuyến nghị: Phương án A cải tiến (A').** Kepcove là brand sản phẩm open-source (workspace cho human + agent teams; app Mac/iPhone sau này là product line); Factkeep chỉ còn là tên engine/crate **nội bộ**, không dùng công khai, không "built on Factkeep". Đổi repo, CLI, package khỏi Factkeep khi còn sớm. B bị loại; C là fallback nếu legal chặn Kepcove hoặc test cho thấy Kepcove không gánh được teams/agents.
- `[assumption]` Descriptor: **"Open-source agent workspace for human + agent teams."** Tagline chính: **"Facts your team and its agents can act on."** Tagline phụ: **"Bring your agents. Keep the facts."** Tagline khác: **"Agents do the work. The facts stay kept."**

## 1. Bối cảnh và tiêu chí

`[assumption]` Định vị mới: open-source agent workspace / "open-source Notion Agent" cho human + agent teams (own data, connectors, agent nào cũng vào, agent tạo pages/tasks/output thật; solo builders, AI adopters, teams). Tiêu chí tên: đáng tin với open-source; gánh được human + agent, solo + team; sở hữu được; không "Notion clone"; không sáo AI; nối với fact provenance.

## 2. Factkeep có nên là brand chính không?

`[researched]` factkeep.io là sản phẩm sống của FactKeep: "Verified knowledge infrastructure", "Facts, kept. That is the promise"; site nói "captures claims, checks them against trusted sources and stores them as a living record"; câu trả lời archive chỉ rõ nguồn; khách hàng gồm các tạp chí và Shakespeare [1]. FACTKEEP do Deep Dive Data Technologies Limited vận hành; footer: Registered in England and Wales 16223670, 1a Grove Road, Stratford-upon-Avon [1]. Endole/Companies House: **Factkeep Limited** (no 16223670), active, thành lập 03/02/2025, PSC Deep Dive [2]. factkeep.io đăng ký 03/05/2025 [8]; factkeep.com đã có chủ từ 2007 [3]. `[assumption]` Cùng tên, cùng ngành, cùng lời hứa "facts kept/traceable/living record", cùng thị trường Anh/EU: rủi ro nhầm brand, SEO, TM/passing off. `[not checked]` Chưa tra UKIPO/EUIPO/USPTO/IP Việt Nam; nhưng công ty Anh trùng tên đang bán sản phẩm cùng loại đủ rủi ro để tránh Factkeep khi chưa có luật sư.

`[researched]` Repo công khai: `minhlucvan/factkeep` ("A fact layer for AI agents, in Rust, over any storage", Apache-2.0, 25/12/2026, 0 sao) [8]. GitHub còn **RandomCodeSpace/factkeep** (MIT, 26/12/2026): "Shared memory for AI coding agents: one Rust server, one SQLite file, MCP over HTTPS"; agent không thể âm thầm thay fact, bản cũ vẫn còn [4][8]. `[assumption]` Không xác minh được quan hệ với chủ sản phẩm; phải coi là dự án khác. Với người dùng GitHub, "factkeep" đã là tên của đúng kiểu shared memory cho AI agent, nên kể cả chỉ làm engine/open-source brand cũng gây nhầm. factkeep.org/.dev/.app/.co còn trống nhưng không cứu được tên trùng [8].

`[assumption]` Đổi tên lúc này rẻ: 0 sao, chưa package [8]. **Không dùng Factkeep làm brand chính, không dùng công khai làm engine brand, không "built on Factkeep".** Chỉ giữ làm codename nội bộ nếu legal đồng ý; tốt hơn đổi repo/CLI/package sang Kepcove hoặc tên mới (C) và archive repo cũ.

## 3. Kepcove còn phù hợp không?

`[researched]` Theo task-3 và kiểm tra lại 01/01/2027: `kepcove.com`, `.app`, `.dev`, `.io`, `.org` còn trống; GitHub `kepcove` và X `@kepcove` đều 404; App Store/web không có sản phẩm trùng; không thấy nhãn hiệu KEPCOVE [10].

`[assumption]` **Hợp:** 2 âm tiết, dễ đọc, dễ viết; "keep" nối tài sản tin cậy/giữ sự thật; "cove" là nơi kín gió, an toàn, riêng tư, khác Notion (văn phòng) và Obsidian (học thuật); chữ K khác biệt; không sáo AI; mở rộng được thành "Kepcove for Teams", "Kepcove Open Source", "Kepcove for Mac". Open-source không cần tên mô tả (Notion, Obsidian, Bear, AppFlowy, AFFiNE, Anytype); tín hiệu nằm ở descriptor, license, GitHub, self-host, MCP.

`[assumption]` **Chưa hợp:** brand cũ được thiết kế cho "agent-tended notebook" cá nhân trên Mac/iPhone: quiet, riêng tư, một người, một cuốn sổ. "Cove" là vịnh nhỏ, khép kín; gợi nơi ẩn náu chứ không gợi workspace nhiều người, agent tạo output, đội nhóm. Developer/team có thể nghe "Kepcove" như app ghi chú/journal consumer hoặc thương hiệu boutique, không phải dự án open-source để star, self-host hay contribute. `[not checked]` Chưa test người dùng; cần 10-15 người. **Kết luận:** Kepcove còn phù hợp **nếu** trở thành **brand sản phẩm open-source**, với descriptor mới và bằng chứng open-source ngay từ ngày đầu. Nếu vẫn định nghĩa là "note app yên tĩnh cho Mac/iPhone" thì không phù hợp. "Notes that keep their word." chỉ nên dùng cho bề mặt ghi chú/consumer.

## 4. So sánh 3 kiến trúc thương hiệu

| Tiêu chí | A) Kepcove sản phẩm + Factkeep engine | B) Factkeep là open-source product brand, Kepcove consumer app sau | C) Tên mới |
|---|---|---|---|
| Open-source credibility | Có, nếu repo/license/CLI/docs dưới Kepcove; Factkeep không xuất hiện công khai | Repo/CLI sẵn; nhưng trùng công ty Anh và repo khác | Cao nếu chọn đúng tên dev/team; cần làm mới cộng đồng |
| Fit human + agent teams | Trung bình cao: tên ấm/riêng tư; descriptor/visual phải bù chất open-source/team/agent | Tốt về nghĩa "fact", nhưng "fact" hẹp hơn workspace; chưa nói teams/output | Cao nếu tên được thiết kế cho workspace/team/agent |
| Legal/domain | Tốt: Kepcove trống 5 TLD, sạch xung đột; Factkeep engine phải đổi tên công khai | Xấu: Factkeep Limited, factkeep.io, factkeep.com, repo RandomCodeSpace/factkeep | Có thể sạch nếu sàng lọc kỹ; tốn thời gian/tiền |
| Đánh giá | **Khuyến nghị (A')** | **Loại** | **Fallback có điều kiện** |

`[assumption]` **A' khác A:** không quảng bá "Factkeep engine"; Factkeep bị rút khỏi mọi bề mặt công khai (README, CLI, package, website). Repo `minhlucvan/factkeep` nên đổi tên sang org Kepcove; nếu giữ để lưu history thì archive và ghi rõ ngừng dùng. "Kepcove, built on Factkeep" chỉ dùng nội bộ. **Vì sao không chọn C ngay:** C tránh được cả hai vết trùng và hợp open-source/team/agent, nhưng đổi tên lần nữa làm mất thời gian, brand board và đà; chỉ dùng nếu legal chặn hoặc test cho thấy Kepcove không gánh được teams/agents.

## 5. "Open-source Notion Agent" và backlash clone

`[researched]` "Open source Notion" là làn đã đông: Hacker News có 403 bài khớp; AppFlowy 304 điểm (2021), Anytype 414 điểm (2023), "open-source Confluence and Notion alternative" 551 điểm (2024), Docmost "open-source Notion Clone" 64 điểm (2024) [5]. "Notion clone" được dùng cả để giới thiệu lẫn để chê; có nhà phát triển nói "we are not trying to be a Notion clone/alternative" [5]. Các dự án lớn đã rời ngôn ngữ này: AppFlowy là "Self-Hosted AI Workspace for Enterprise Teams"; AFFiNE là "Open-Source Knowledge Base Software"; Anytype là "A safe haven for digital collaboration"; Huly là "Everything App for your teams"; Notion đã có "Notion Agents: Meet your 24/7 AI team" [6]. "Open-source Notion Agent" vì vậy vừa là cái bóng đối thủ lớn, vừa là lời hứa feature parity khó giữ.

`[researched]` Làn "open-source agent workspace" mới hơn nhưng đã có nhiều dự án nhỏ: Tale, Runspace, Paperclip (MIT, self-hosted, "vs Notion agents") [5][7]. Trên HN chủ yếu là Show HN 1-3 điểm (2026), chưa breakout; chưa ai chiếm định vị, nhưng nhu cầu cũng chưa được chứng minh. `[assumption]` Cơ hội nằm ở fact-level trust + output thật, không nằm ở nhãn "open-source Notion Agent". **Khuyến nghị dùng từ:** "open-source Notion Agent" hoặc "Notion Agent alternative" chỉ dùng cho trang so sánh, SEO, câu trả lời "khác gì Notion"; không dùng trong tên sản phẩm, logo, tagline, tiêu đề chính. Hero nên nói kết quả: đội người + agent cùng làm ra pages/tasks/output từ một lớp sự thật có nguồn; Notion xuất hiện ở trang đối chiếu. Không gọi mình là "clone"; nói "open-source alternative" và nêu khác biệt: own data, agent-agnostic, any agent, provenance/approval. `[not checked]` Dùng nhãn hiệu Notion trong so sánh cần luật sư xem xét; không ngụ ý Notion tài trợ hay chứng thực.

## 6. Descriptor và tagline cho định vị mới

| Câu | Vai trò | Lý do |
|---|---|---|
| **"Open-source agent workspace for human + agent teams."** | Category descriptor | Nói thẳng open-source, workspace, cả người lẫn agent, cả team; không "AI" sáo, không "clone" |
| **"Facts your team and its agents can act on."** | Tagline chính | Facts đáng tin để hành động; "team and its agents" khớp ICP; "facts" nối fact layer |
| **"Bring your agents. Keep the facts."** | Tagline phụ, CTA/brand line | Agent-agnostic, mời mọi agent; "keep" nối Kepcove; ngắn, nhịp, dễ nhớ; phù hợp landing/launch |
| **"Agents do the work. The facts stay kept."** | Tagline thứ ba | Nói được cả output thật và provenance/không mất sự thật; đối lập "AI notes" chỉ tóm tắt |

Dòng tính năng: "Open source. Own your data. Any agent welcome." `[assumption]` **Vì sao chọn:** lead bằng kết quả (facts/team/agents), không bằng công nghệ; giữ chất ấm của Kepcove nhưng mở cho team/agent; tránh "Notion clone". "Notes that keep their word." chỉ dùng cho bề mặt ghi chú/consumer.

`[researched]` Kiểm tra trùng sơ bộ 01/01/2027: tìm kiếm cụm chính xác cho ba tagline, descriptor và dòng tính năng không thấy kết quả trùng khớp; kết quả trả về là trang về agent memory, Taskade, Microsoft Foundry [9]. `[not checked]` Không phải tra cứu nhãn hiệu, không loại trừ slogan đã dùng trong quảng cáo/app; "facts", "agent workspace" là từ phổ biến nên khó bảo hộ độc quyền. Cần kiểm tra thêm App Store và Product Hunt trước khi in.

## 7. Rủi ro và giảm thiểu

| Rủi ro | Mức | Giảm thiểu |
|---|---|---|
| Factkeep vs Factkeep Limited / factkeep.io | Cao | Bỏ Factkeep khỏi mọi bề mặt công khai; đổi repo/CLI/package; luật sư tra UKIPO/EUIPO/USPTO/IP Việt Nam và passing off; không dùng "built on Factkeep" |
| Factkeep vs RandomCodeSpace/factkeep và repo khác | Trung bình cao | Không dùng "factkeep" làm org/repo/package; chuyển sang Kepcove |
| Kepcove nghe consumer, khó hút team/dev | Trung bình | Descriptor open-source/agent/team; visual bớt "quiet notebook", thêm self-host, MCP, connectors, output thật; test 10-15 người; fail thì kích hoạt C |
| "Open-source Notion Agent" bị coi là clone | Cao | Không dùng trong tên/hero; chỉ trang so sánh; nói rõ khác biệt fact-level; không hứa feature parity |
| Làn open-source agent workspace đông, ồn | Trung bình | Demo pages/tasks/output, provenance, approval; design partners; không chỉ nói "open source + AI" |
| Domain/handle, nhãn hiệu Kepcove | Thấp/chưa rõ | Đăng ký `.com` + `.dev` + `.io`; giữ X/GitHub; luật sư tra lớp 9/42/35/41; nếu xung đột, chuyển C |

## 8. Bước legal/domain và decision gate

1. `[assumption]` **Đổi nhận diện công khai ngay:** repo `minhlucvan/factkeep` (0 sao, chưa package) sang `kepcove` hoặc org Kepcove; đổi CLI/package/README; archive repo cũ; xoá Factkeep khỏi hero, docs, slide, email.
2. `[researched]` Đăng ký `kepcove.com`, `.dev`, `.io`, `.app`, `.org` (còn trống 01/01/2027), X `@kepcove`, GitHub org `kepcove`; kiểm tra lại tại registrar trước khi mua; chụp màn hình xác nhận.
3. `[assumption]` **Luật sư:** tra KEPCOVE USPTO/EUIPO/UKIPO/IP Việt Nam lớp 9, 42, cân nhắc 35/41; tra tên công ty; tra Factkeep Limited và factkeep.io nếu định dùng Factkeep dù chỉ là engine; rà cách dùng "Notion" trong trang so sánh; nộp đơn nhãn hiệu Kepcove nếu sạch. Kiểm tra App Store Connect, Google Play, Product Hunt, npm/PyPI/crates, LinkedIn; đặt tên app/bundle ID.
4. `[assumption]` **Test định vị với 10-15 người** (solo builder dùng agent, AI adopter, team lead): xem tên + descriptor + demo; hỏi "đây là gì, cho ai, vì sao khác Notion/Obsidian"; so sánh với "Open-source Notion Agent"; đo mức hiểu và thiện chí thử.
5. `[assumption]` **Decision gate:** đi A' nếu Kepcove qua legal và test định vị; đi C nếu legal chặn hoặc đa số vẫn đọc Kepcove là app ghi chú cá nhân/không gánh được team/agent; không quay lại B (Factkeep) dù legal có cho dùng, vì xung đột thương hiệu và cộng đồng vẫn còn.

## 9. Giới hạn

`[not checked]` Chưa tra đầy đủ USPTO/EUIPO/WIPO/UKIPO/IP Việt Nam; không có ý kiến luật sư; chưa xác minh Factkeep Limited có nhãn hiệu đăng ký hay không; quan hệ giữa RandomCodeSpace/factkeep và chủ sản phẩm chưa rõ. Điểm HN không phải khảo sát thị trường; chưa phỏng vấn người dùng; mọi nhận định "Kepcove hợp/không hợp" là `[assumption]`. Dữ liệu đúng tại 01/01/2027; không phải tư vấn pháp lý.

## Nguồn

[1] FactKeep: https://www.factkeep.io/ ; https://www.factkeep.io/our-promise/ ; https://www.factkeep.io/our-platform/ ; https://www.factkeep.io/contact/ ; https://www.factkeep.io/privacy-policy/ . Truy cập 01/01/2027.

[2] Factkeep Limited: https://find-and-update.company-information.service.gov.uk/search/companies?q=FACTKEEP ; https://open.endole.co.uk/insight/company/16223670-factkeep-limited ; https://tracxn.com/d/companies/factkeep/__026VeSLvpdtL2ePRwy9-iIQFpTbA84YYmac4392aJLk ; https://premium.stratford-herald.com/news/ai-is-here-to-stay-it-has-significantly-changed-our-busin-9483497/ ; https://www.deepdivedatatech.com/our-products/. Truy cập 01/01/2027.

[3] factkeep.com: https://factkeep.com/ ; https://rdap.verisign.com/com/v1/domain/factkeep.com. Truy cập 01/01/2027.

[4] GitHub: https://github.com/RandomCodeSpace/factkeep ; https://api.github.com/repos/RandomCodeSpace/factkeep ; https://github.com/minhlucvan/factkeep ; https://api.github.com/repos/minhlucvan/factkeep ; https://api.github.com/search/repositories?q=factkeep. Truy cập 01/01/2027.

[5] Hacker News qua Algolia: https://hn.algolia.com/api/v1/search?query=open%20source%20Notion&tags=story ; https://hn.algolia.com/api/v1/search?query=Notion%20alternative&tags=story ; https://hn.algolia.com/api/v1/search?query=open%20source%20agent%20workspace&tags=story ; thread https://news.ycombinator.com/item?id=40832146 , https://news.ycombinator.com/item?id=29234805 , https://news.ycombinator.com/item?id=36799548 , https://news.ycombinator.com/item?id=41044520 , https://news.ycombinator.com/item?id=44049231 . Truy cập 01/01/2027.

[6] Trang chính thức: https://appflowy.com ; https://affine.pro ; https://anytype.io ; https://huly.io ; https://www.notion.com/product/agents ; https://www.notion.com/blog/notion-ai-more-for-less . Truy cập 01/01/2027.

[7] Paperclip https://paperclip.ing/vs/notion-agents/ ; Tale https://agentspace.cc/tool/tale ; Runspace https://pypi.org/project/runspace/0.2.15/ ; toolindex https://toolindex.net/blog/open-source-notion-alternatives-2026 ; Show HN https://news.ycombinator.com/item?id=47118118 , https://news.ycombinator.com/item?id=50764436 , https://news.ycombinator.com/item?id=48678218 . Truy cập 01/01/2027.

[8] Repo và domain: https://github.com/minhlucvan/factkeep ; https://api.github.com/repos/minhlucvan/factkeep ; RDAP/WHOIS factkeep.org, .dev, .app, .co, .so, factkeep.io; truy cập 01/01/2027.

[9] Kiểm tra trùng tagline: tìm kiếm cụm chính xác ngày 01/01/2027, ví dụ https://www.google.com/search?q=%22Facts+your+team+and+its+agents+can+act+on%22 , https://www.google.com/search?q=%22Bring+your+agents.+Keep+the+facts.%22 , https://www.google.com/search?q=%22Agents+do+the+work.+The+facts+stay+kept.%22 , https://www.google.com/search?q=%22Open-source+agent+workspace+for+human+%2B+agent+teams%22 , https://www.google.com/search?q=%22Open+source.+Own+your+data.+Any+agent+welcome.%22 . Không thấy cụm trùng khớp; không phải tra cứu nhãn hiệu.

[10] Kepcove: dùng lại [name-screening.md](name-screening.md) (31/12/2026), kiểm tra lại 01/01/2027: RDAP/WHOIS kepcove.com, .app, .dev, .io, .org; https://github.com/kepcove ; https://api.fxtwitter.com/kepcove . Truy cập 01/01/2027.
