# Người dùng Mac + iPhone và cơ hội "agent-native notes"

**Ngày:** 31/12/2026. **Phương pháp:** hơn 40 truy vấn web, trang chính thức và thảo luận cộng đồng. Mọi đường dẫn truy cập 31/12/2026. `[researched]` = bằng chứng công khai có link; `[assumption]` = suy luận chưa kiểm chứng với người dùng Factkeep.

**Factkeep:** 0.2.0 (29/12/2026) là fact ledger/agent workspace mã nguồn mở, có web app và desktop macOS (Tauri); mobile còn ở lab, Android web-shell chưa phát hành, iOS chưa build. Vision ghi rõ "không phải notes editor". `[researched, repo]` Làm note app là quyết định mở rộng sản phẩm.

## 0. Tóm tắt

- Apple Notes là mặc định: miễn phí, trên [hơn 2,5 tỷ thiết bị Apple](https://www.apple.com/newsroom/2026/01/apple-reports-first-quarter-results/), mạnh ở ghi nhanh, Spotlight, chia sẻ, Apple Pencil; không có số người dùng chính thức. `[researched]`
- 2026 Apple thêm [xuất Markdown](https://support.apple.com/guide/iphone/export-or-print-notes-iphdf551cfa2/ios), [Shortcuts actions](https://support.apple.com/en-gb/149045), [Siri AI tạo/sửa/xóa note, thư mục, tag](https://9to5mac.com/2026/12/15/apple-notes-adds-a-powerful-new-advantage-in-ios-27-3/), Apple Intelligence viết/tóm tắt. `[researched]` "AI tóm tắt" không còn là lợi thế bền. `[assumption]`
- Agent access bị hàng hóa hóa: [Agenda](https://agenda.com/ai-agents/), [Notion](https://www.notion.com/releases/2025-08-19), [Granola](https://www.granola.ai/), [Fathom](https://www.fathom.ai/features/mcp-server) có MCP; [Craft](https://www.craft.do/assistant) chạy on-device; [Bear](https://community.bear.app/t/siri-integration/19861) có Siri AI; cộng đồng có MCP cho [Apple Notes](https://pypi.org/project/apple-mcp-notes/). `[researched]` Khác biệt còn lại là tin cậy, phê duyệt, nguồn gốc. `[assumption]`
- Giá prosumer 40-100 USD/năm; AI họp 14-20 USD/người/tháng. `[researched]`
- Cơ hội: Mac-first, phê duyệt và lịch sử, file mở; không thay Apple Notes ở ghi nhanh. `[assumption]`

## 1. Người dùng ghi chú thế nào

Apple Notes có sẵn, miễn phí, sync iCloud, Quick Note, tags, Smart Folders, khóa note, ghi và chuyển giọng nói thành văn bản, widget, chia sẻ, cộng tác. `[researched]` Notes xem được qua [iCloud.com trên trình duyệt](https://www.macobserver.com/tips/how-to-access-your-apple-notes-on-android/), kể cả Android. Quick Note, Share Sheet, menu bar, widget, [Handoff, Continuity, Sidecar](https://support.apple.com/en-au/guide/mac-help/mchl1d734309/mac), Voice Memos và [Apple Watch](https://support.apple.com/en-kz/guide/watch/apdc6fb0a03f/watchos) là bề mặt quen thuộc. `[researched]`

Năm 2026 Notes có [xuất Markdown](https://support.apple.com/guide/iphone/export-or-print-notes-iphdf551cfa2/ios); Shortcuts có Create Note/Append Text; iOS 27 thêm [sao chép Markdown, link tới section, vẽ trên Mac](https://tech.yahoo.com/ai/apple-intelligence/articles/4-features-supercharge-notes-ios-130004897.html). `[researched]` Với iOS 27.3, Siri AI tạo, sửa, xóa note, thư mục, tag; khóa/mở khóa bằng Face ID/Touch ID. `[researched]` [Apple Intelligence](https://www.apple.com/hk/en/newsroom/2025/11/apple-intelligence-expands-to-new-languages-including-traditional-chinese/) có Writing Tools, Summarize, Image Wand trong Notes và Image Playground, on-device hoặc Private Cloud Compute; [hỗ trợ tiếng Việt](https://support.apple.com/en-ca/121115); Siri AI sẽ sớm có tiếng Việt, hiện chưa có ở EU, cần thiết bị hỗ trợ. `[researched]`

| Kỳ vọng "native" | Mức | Bằng chứng |
| --- | --- | --- |
| Nhanh, offline, sync Mac/iPhone | Table stakes | [Notion offline từ 19/08/2025](https://www.notion.com/releases/2025-08-19); Bear dùng iCloud, Agenda dùng iCloud/Dropbox `[researched]` |
| Capture, Spotlight, Shortcuts/Siri, menu bar, widget | Table stakes đang lên | [Notes guide](https://support.apple.com/en-kz/guide/notes/toc/4.11); [HIG Share Extension](https://developer.apple.com/design/human-interface-guidelines/activity-views); [Core Spotlight](https://developer.apple.com/documentation/corespotlight); [Siri AI mở App Intents](https://developer.apple.com/news/?id=gdk2umrf) `[researched]` |
| Voice, Apple Watch, AI on-device | Lợi thế | [Notes trên Watch tạo note](https://support.apple.com/en-kz/guide/watch/apdc6fb0a03f/watchos); Granola có Watch; [Craft Assistant on-device](https://www.craft.do/assistant) `[researched]` |
| Phê duyệt, lịch sử, nguồn, agent trên Mac | Khác biệt | [Agenda MCP chỉ chạy trên Mac](https://agenda.com/ai-agents/); Factkeep có ledger `[researched + assumption]` |

Kết luận: table stakes là nhanh, offline, sync, capture, Spotlight, Shortcuts/App Intents. Lợi thế thật: hiểu nhiều nguồn, ghi có phê duyệt, giữ lịch sử, chỉ ra cái gì cũ, chạy tự do trên Mac.

## 2. Các app nổi bật

Bảng: dữ liệu chính thức; mạnh/yếu và cảm giác là đánh giá `[assumption]`.

| Sản phẩm | Định vị, giá (12/2026) | Nền tảng | Mạnh / Yếu | Cảm giác |
| --- | --- | --- | --- | --- |
| [Apple Notes](https://support.apple.com/en-kz/guide/notes/toc/4.11) | Mặc định, free | Mac/iPhone/iPad/Watch/web | Capture, Spotlight, Siri AI; yếu backlink/graph, batch export | Tiện, tin cậy |
| [Bear](https://bear.app/faq/features-and-price-of-bear-pro/) | Markdown; 3,99 USD/tháng, 39,99 USD/năm | Mac/iPhone/iPad/Watch/web | Viết, tag, iCloud, Siri AI; Apple-only, không workspace nhóm | Ấm, writerly |
| [Craft](https://support.craft.do/en/account-and-subscription/subscription-plans/plans-and-pricing) | Tài liệu; ~10 USD/tháng hoặc 96 USD/năm | Mac/iPhone/iPad/web | Native, AI on-device, team space; quick note yếu, giá cao | Tinh tế, cao cấp |
| [Obsidian](https://obsidian.md/pricing) | Vault local, free; Sync 4 USD/người/tháng | Mac/Win/Linux/iPhone/Android | Backlink, plugin, sở hữu; dốc học, Electron, iOS chậm | Chuyên sâu, mở |
| [Notion](https://www.notion.com/pricing) | Workspace; Plus 10, Business 20 USD/ghế/tháng | Web/Mac/Win/iPhone/Android | Database, cộng tác, agent, MCP; nặng, mobile chậm, offline muộn | Doanh nghiệp |
| [Agenda](https://apps.apple.com/us/app/agenda-notes-meets-calendar/id1287445660) | Notes+calendar; free, Premium khoảng 49,99 USD/năm hoặc 229 USD trọn đời | Mac/iPhone/iPad/Watch | Timeline, MCP Mac, đẹp; ngách hẹp | Indie, điềm tĩnh |
| [Ulysses](https://ulysses.app/en/pricing/) | Viết; 5,99 USD/tháng, 39,99 USD/năm | Mac/iPad/iPhone/web | Viết, iCloud, Family Sharing; không phải kho tri thức | Văn chương |
| [Things](https://apps.apple.com/us/app/things-3/id904237743) (Cultured Code) | Việc; Mac 49,99, iPhone 9,99, iPad 19,99 USD | Mac/iPhone/iPad/Watch/Vision | Native, sync free, [Mac App of the Year 2026](https://www.apple.com/newsroom/2026/12/apple-reveals-the-winners-of-the-2026-app-store-awards/); không phải ghi chú | Chuẩn native |
| [GoodNotes](https://support.goodnotes.com/hc/en-us/articles/13808767840015-Compare-Goodnotes-Plans-and-Features) | Ghi tay/PDF; Essential 11,99, Pro 35,99 USD/năm, AI Pass 10 USD/tháng | iPad/Mac/iPhone/Win/Android | Viết tay, PDF, AI họp; không phải quản lý tri thức, Pro không Family Sharing | Sinh viên |
| [Gemini Notebook](https://notebook.google/plans) (NotebookLM) | Nghiên cứu có nguồn; free, bản cao trong Google AI | Web/iOS/Android | Dẫn nguồn, tóm tắt, audio; không native Apple, không quản lý file | Google AI |
| [Granola](https://www.granola.ai/) | AI notepad họp; free, [Business 14 USD/người/tháng](https://docs.granola.ai/help-center/managing-your-account/subscriptions-and-billing) | macOS/Win/iOS/Android/Watch | Không bot, riêng tư, MCP, Watch; họp là chính | Calm, Mac-first |
| [Fathom](https://www.fathom.ai/pricing) | Ghi chú họp; free, Premium 20 USD/tháng, Team 15 USD/người/tháng | Web/Mac/iOS/bot | Tóm tắt, CRM, MCP; bot feel | Sales utility |

**Mac so với iPhone.** Apple Notes ngang bằng; Quick Note lợi thế Mac, Apple Pencil và scan nghiêng iPad/iPhone. `[researched]` Người dùng [Bear](https://www.reddit.com/r/bearapp/comments/1cgvwp7/will_i_miss_apple_notes/) nói Notes thắng capture, Apple Pencil, Spotlight; Bear thắng viết dài và tổ chức. `[researched]` Obsidian mạnh desktop, yếu iPhone: iCloud chờ 10 đến 15 giây; [Sync](https://www.reddit.com/r/ObsidianMD/comments/18oufgn/fyi_if_obsidian_on_ios_is_slow_try_sync/) nhanh hơn nhưng tốn tiền. `[researched]` Notion desktop được khen, mobile [khoảng 6/10](https://www.softwareadvice.com/project-management/notion-profile/), bị chê là fiddly. `[researched]` Agenda, Things, Ulysses, Granola Apple-first; Agenda MCP chỉ Mac. `[researched]`

## 3. Điểm đau và trigger

- **Dữ liệu rải rác.** Apple Notes cho ghi nhanh, scan, [note gia đình](https://www.reddit.com/r/bearapp/comments/1dzdigw/what_do_you_use_apple_notes_for/); Bear hoặc Obsidian cho viết dài. Một người kể "Bear.app = everything else". `[researched]` Không nơi nào biết cái gì đúng. `[assumption]`
- **Apple Notes yếu liên kết.** Chỉ thêm link thủ công; [không backlink, graph hay database](https://mefmobile.org/apple-notes-can-link-notes-together-heres-how-to-use-the-feature/). `[researched]`
- **Notion nặng, offline muộn.** Offline từ [19/08/2025](https://www.notion.com/releases/2025-08-19); database vẫn [chậm khi offline](https://community.latenode.com/t/notion-just-released-offline-functionality-whats-everyone-thinking/39156/9); mobile bị chê. `[researched]`
- **Obsidian dốc học, sync trả tiền.** [G2](https://learn.g2.com/obsidian-vs-notion) nói learning curve dốc; Sync 4 USD/tháng; iCloud với vault phụ chưa lý tưởng. `[researched]`
- **Tin cậy, riêng tư.** [Khảo sát 1.000 người](https://softwarefinder.com/resources/ai-note-taking-tools): 19 phần trăm dùng AI ghi chú họp; lo chính xác/mất sắc thái 48 phần trăm, riêng tư 46 phần trăm, an toàn 42 phần trăm. `[researched]` [Vụ kiện Otter](https://www.gpb.org/news/2025/08/18/class-action-suit-claims-otter-ai-secretly-records-private-work-conversations) cáo buộc ghi âm và chia sẻ để cải thiện AI mà không báo đủ. `[researched]`
- **Nhập liệu iPhone.** Apple Notes [nhanh hơn Obsidian mobile](https://news.ycombinator.com/item?id=34067363); Notion mobile "fiddly". `[researched]`
- **Export, sở hữu.** Hacker News: [chuyển sang Obsidian](https://news.ycombinator.com/item?id=43934145) vì không backup được Apple Notes; note khóa trả trang trắng; [batch export yếu](https://www.reddit.com/r/bearapp/comments/1i4zhtw/bear_vs_upnote_vs_other_alternatives/). `[researched]`
- **Gia đình, nhóm nhỏ.** Notes dùng chung gia đình; GoodNotes Pro [không Family Sharing](https://support.goodnotes.com/hc/en-us/articles/13808767840015-Compare-Goodnotes-Plans-and-Features); nhóm nhỏ cần quyền và lịch sử duyệt. `[researched + assumption]`

**Trigger:** Apple ra tính năng free đủ tốt `[researched + assumption]`; [Bear tăng giá khách mới từ 24/11/2026](https://blog.bear.app/2026/11/bear-web-is-almost-here-and-bear-pro-is-getting-a-new-price/) `[researched]`; sự cố riêng tư hoặc công ty cấm ghi họp `[researched + assumption]`; đổi Mac/iPhone `[assumption]`; agent workflow thật qua MCP `[researched]`; backup/export hỏng `[researched]`.

## 4. Cơ hội "agent-native notes" trên Apple stack

- **Agent hiểu ngữ cảnh Mac/iPhone.** [Siri AI mở App Intents cho mọi app](https://developer.apple.com/news/?id=gdk2umrf) từ 03/11/2026: ngữ cảnh cá nhân, màn hình, Spotlight semantic index, "skills". `[researched]` [Foundation Models](https://developer.apple.com/videos/play/wwdc2026/241/) cho app dùng on-device, PCC hoặc model ngoài. `[researched]` Factkeep nên phơi hành động qua [App Intents](https://developer.apple.com/documentation/appintents) và MCP. `[assumption]`
- **Phê duyệt.** [Agenda MCP](https://agenda.com/ai-agents/) đọc, viết, di chuyển note; xóa vào thùng rác, note khóa bị chặn; dữ liệu tới nhà cung cấp model. `[researched]` Chưa thấy app phổ thông nào trong khảo sát lấy đề xuất, diff, duyệt, hoàn tác, nguồn làm lõi; Factkeep có ledger và phê duyệt. `[researched + assumption]`
- **Local, riêng tư, offline.** [Craft](https://www.craft.do/assistant) chạy on-device, không train, có công tắc tắt; 46 phần trăm lo riêng tư. `[researched]` Factkeep có file của bạn; agent chờ mạng sẽ thua Apple Notes. `[assumption]`

**So với Apple Intelligence và app khác.** Apple Intelligence giúp viết, tóm tắt, tạo ảnh, điều khiển note nhưng không biết sự thật công ty, không giữ nguồn, không chạy agent. `[assumption]` [Gemini Notebook](https://notebook.google/app) mạnh dẫn nguồn nhưng cloud; Granola, Fathom là silo. `[researched + assumption]` Khoảng trắng là **lớp sự thật và phê duyệt xuyên ứng dụng**. `[assumption]`

| Rủi ro | Bằng chứng | Hàm ý |
| --- | --- | --- |
| Apple hấp thụ | Siri AI sửa note, thư mục, tag; [Markdown](https://support.apple.com/guide/iphone/export-or-print-notes-iphdf551cfa2/ios) và [Shortcuts](https://support.apple.com/en-gb/149045) có sẵn `[researched]` | Bán sự thật, nguồn, duyệt, không bán "Siri cho note" |
| App Review | [4.2](https://developer.apple.com/app-store/review/guidelines/) từ chối app mỏng/UI kiểu website; [5.1.2(i)](https://developer.apple.com/forums/thread/815842) yêu cầu giải thích dữ liệu gửi AI bên thứ ba và xin phép `[researched]` | Native thật, data flow rõ |
| Riêng tư, quyền | Privacy label, quyền tự động hóa macOS; [EU chưa có Siri AI](https://developer.apple.com/news/?id=gdk2umrf) `[researched]` | On-device mặc định; nói rõ cái gì rời máy |
| iCloud, Family, App Store | Subscription ngoài Apple [có thể không chia sẻ được](https://support.apple.com/en-my/108107); [30 phần trăm chuẩn, 15 phần trăm Small Business, 15 phần trăm sau năm đầu](https://developer.apple.com/app-store/small-business-program/); [PCC miễn phí](https://developer.apple.com/app-store/small-business-program/) cho SMB dưới 2 triệu lượt tải `[researched]` | Thiết kế sync iCloud/family từ đầu; bán trực tiếp trên Mac; tính chi phí AI |
| Sandbox, agent trên iOS | [Agenda MCP chỉ Mac](https://agenda.com/ai-agents/); Siri AI App Intents mới ở preview, nộp App Store xuân 2027; iOS không cho tiến trình nền chạy mãi `[researched + assumption]` | Agent chạy trên Mac/server; iPhone là capture/duyệt |

## 5. Dữ liệu thị trường

**Quy mô.** [Một báo cáo](https://www.researchandmarkets.com/reports/5790688/note-taking-app-market-report) ước thị trường note app 11,02 tỷ USD (2025) lên 13,3 tỷ USD (2026); [báo cáo khác](https://www.giiresearch.com/report/ires2157667-note-taking-app-market-global-forecast.html) ước 1,95 tỷ USD lên 2,22 tỷ USD. `[researched]` Chênh hơn 5 lần. [AI note-taking](https://marketpublishers.com/report/other-ict-n-software/global-ai-note-taking-software-market-gir.html) ước 3,59 tỷ USD (2025) lên 8,74 tỷ USD (2032). `[researched]`

**Cầu và vốn.** [Notion](https://www.inc.com/rebecca-deczynski/notions-ivan-zhao-takes-pride-in-his-product-and-is-betting-11-billion-that-good-design-matters/91428211) hơn 100 triệu người dùng, hơn 750 triệu USD ARR, 66 phần trăm từ AI, định giá 11 tỷ USD; [MCP từ 2025](https://www.notion.com/releases/2025-08-19). `[researched]` [Granola](https://stockanalysis.com/private/granola/) định giá 1,5 tỷ USD sau Series C 125 triệu USD (3/2026). `[researched]` Obsidian CEO ước khoảng [5 đến 10 triệu](https://www.taskade.com/blog/obsidian-history) người dùng (7/2025). `[researched]`

**Apple Notes bao nhiêu người dùng?** Không có số chính thức. [Brandwave](https://gobrandwave.com/demand/global-en/compare/apple-notes-vs-evernote) đo tìm kiếm thương hiệu 11/2026: Apple Notes 90.500 lượt, 2,3 phần trăm tổng tìm kiếm note app, thấp hơn Evernote 201.000; được nhắc trong 3/5 câu trả lời AI. `[researched]` [Blog 2026](https://voxbooster.com/blog/note-taking-app-statistics-2026/) nêu 350 triệu MAU nhưng không dẫn báo cáo gốc, nên không dùng.

**Trả tiền.** Giá app prosumer 40 đến 100 USD/năm; AI họp 10 đến 20 USD/người/tháng. `[researched]` Setapp trên [700 người dùng Mac Mỹ](https://setapp.com/app-reviews/app-monetisation-strategies): 66 phần trăm lấy ít nhất một phần app ngoài Mac App Store; 76 phần trăm người mua ngoài chi hơn 10 USD/tháng; [trung bình 139 USD/năm](https://setapp.com/app-reviews/setapp-vs-buying-apps-individually). `[researched, có thể thiên vị]`

**App Store.** [Hơn 1,4 nghìn tỷ USD billings và sales 2025](https://www.apple.com/newsroom/2026/06/app-store-ecosystem-reaches-1-point-4-trillion-usd-as-developers-thrive-globally/); hơn 90 phần trăm không trả hoa hồng. `[researched]` [Hoa hồng 30 phần trăm chuẩn, 15 phần trăm Small Business dưới 1 triệu USD, 15 phần trăm sau năm đầu](https://support.patreon.com/hc/en-gb/articles/27991664769677-How-iOS-in-app-purchases-work-on-Patreon). `[researched]` [Apple Intelligence](https://developer.apple.com/news/?id=gdk2umrf) có hạn mức ngày; "expanded access" có thể thu phí. `[researched]`

**Khoảng trống.** Không có dữ liệu tin cậy về doanh thu từng app, chuyển đổi trả phí hay thị phần; các số như 350 triệu MAU, Obsidian 25 triệu USD là ước lượng chưa kiểm chứng, đừng dùng định giá. `[researched]`

## 6. Positioning và branding

**5 điều phải làm để được tin là native**

1. **Nhanh, offline, file mở.** Mở tức thì, ghi khi không mạng, file trong thư mục, xuất Markdown; Notion và Obsidian bị chê đúng ở đây. `[researched]`
2. **Capture mọi nơi.** Menu bar, shortcut, Quick Note, Share Sheet, widget, voice, Watch; nhanh bằng Apple Notes. `[researched + assumption]`
3. **Sống trong hệ điều hành.** App Intents, Shortcuts, Siri AI, Spotlight, widget, Handoff, Sidecar, menu bar; web wrapper hay Electron không đủ. `[researched]`
4. **Riêng tư kiểm chứng.** On-device mặc định, nói rõ dữ liệu nào rời máy, không train, khóa/mã hóa, agent sửa phải duyệt, có lịch sử; 46 phần trăm lo riêng tư. `[researched]`
5. **Tay nghề, đồng bộ.** Giao diện, typography, bàn phím, accessibility, Dark Mode, sync; Things/Craft/Bear chuẩn, Notion mobile 6/10. `[researched]`

**3 điều không nên nói**

- **Không "Apple-like", "thay thế Apple Notes", ám chỉ Apple chứng thực.** Rủi ro thương hiệu và App Review. `[assumption]`
- **Không hứa AI tự động làm hết hay giấu nơi dữ liệu đi.** 48/46 phần trăm lo chính xác và riêng tư; 5.1.2(i) từng bị từ chối. `[researched]`
- **Không gọi native nếu là web wrapper; không hứa tính năng chưa ship.** Factkeep chưa có iOS; 4.2 từ chối app "repackaged website". `[researched + repo]`

**Kể chuyện "Apple-like" mà không bắt chước Apple.** Apple kể cụ thể, ngắn, lấy con người làm trung tâm, lấy riêng tư làm tính năng, ví dụ Quick Note [tạo note từ bất kỳ app hay website](https://support.apple.com/en-kz/guide/notes/apdf028f7034/4.11/mac/15.0). `[researched]` Công thức: **một khoảnh khắc thật, một việc agent làm, một lần bạn duyệt, một bằng chứng file còn nguyên.** Phim 30 giây: iPhone nói ghi chú; Mac agent thấy giá đổi, đề xuất sửa ba trang, gắn nhãn cũ; bạn duyệt; file vẫn đó, có lịch sử. Kết: "Your folder of notes, looked after by agents." `[assumption]`

Giọng **điềm tĩnh, chính xác, hơi khô**; hình ảnh là sản phẩm thật, ít hiệu ứng; tránh "second brain", "revolutionary", "all-in-one". Câu thử: "Ghi chú biết cái gì đã đổi và vì sao." "Dữ liệu ở lại trong thư mục của bạn." `[assumption]`

**Chốt:** (1) note app hay lớp capture/trust; (2) Mac-first hay iPhone-first; (3) thay hay cạnh Apple Notes/Obsidian; (4) giá, kênh bán; (5) ngôn ngữ, thị trường đầu. `[assumption]`

## 7. Kiểm chứng và giả định

| Đã kiểm chứng `[researched]` | Còn là giả định `[assumption]` |
| --- | --- |
| Apple Notes free, đủ capture, Markdown, Shortcuts, Siri AI; thiếu backlink/graph | Người dùng Mac/iPhone sẽ trả tiền cho lớp phê duyệt và lịch sử, không chỉ cho AI |
| Siri AI App Intents từ 03/11/2026; Foundation Models mở, PCC, model ngoài | Nỗi đau "sự thật cũ" đủ lớn để đổi thói quen; agent sửa note trực tiếp là nhu cầu thật |
| Giá các app đối thủ; MCP ở Agenda, Notion, Granola, Fathom | Mức 40-100 USD/năm hoặc 10-20 USD/người/tháng; MCP cộng đồng cho Apple Notes đủ ổn định |
| Khảo sát 1.000 người: 19 phần trăm dùng AI note; lo ngại 48/46/42 phần trăm | Riêng tư/on-device là yếu tố mua chính hay chỉ là điều kiện |
| App Store 15/30 phần trăm; 66 phần trăm mua ngoài Mac App Store; Notion 100 triệu người dùng, 750 triệu USD ARR; Granola 1,5 tỷ USD | Kênh Mac App Store hay direct/Setapp phù hợp hơn; thị trường không bị Apple hấp thụ trước khi Factkeep kịp |

**Câu hỏi phỏng vấn người dùng Mac/iPhone**

1. Hôm qua ghi note gì, ở đâu, máy nào? Lần cuối không tìm hoặc không tin note?
2. Điều gì giữ bạn ở Apple Notes? Lần đổi app gần nhất vì sao?
3. Bạn cho AI làm gì với note? Việc gì không bao giờ?
4. Agent sửa 10 note: muốn xem gì trước khi duyệt? Việc gì tự động?
5. Dữ liệu phải ở lại máy? Gửi model nào chấp nhận được?
6. Mac/iPhone lệch nhau thì xử lý sao? Ghi nhanh trên iPhone bằng cách nào?
7. Bạn trả bao nhiêu; thích một lần hay subscription?
8. Điều gì khiến app trông native? Nhóm nhỏ: ai duyệt agent, cần audit gì?

**Cách đọc:** phần 1-5: bằng chứng; 6: đề xuất cần duyệt; 7: kế hoạch kiểm chứng. Không xác nhận Factkeep đã có iOS, agent trên iPhone hay tích hợp Apple Notes. `[researched, repo]`
