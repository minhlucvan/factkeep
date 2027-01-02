# Founder brief (working draft)

> **Cập nhật 01/01/2027:** Tài liệu này là bối cảnh nền cho cả hai phương án. Khuyến nghị chính hiện tại là [Phương án B](alternative-positioning-memo.md): open-source agent workspace + fact ledger, brand Kepcove, rút Factkeep khỏi bề mặt công khai. Phương án A (note app Mac/iPhone) là phase 2/surface.

Ngày: 31/12/2026
Trạng thái: bản nháp của product-owner, chưa được chủ sản phẩm duyệt.
Cách đọc: `[validated]` = có bằng chứng từ repo/sản phẩm đã ship hoặc nguồn công khai; `[researched]` = bằng chứng thị trường công khai, chưa phải phỏng vấn người dùng; `[assumption]` = giả định cần kiểm chứng.

## 1. Tài sản mạnh nhất

**Factkeep đã có một trust layer cho tri thức do agent tạo ra, và nó chạy thật.** `[validated]`

Cụ thể, bản 0.2 có: fact ledger với lịch sử và phiên bản, nguồn và trích dẫn, phát hiện fact stale, duyệt/từ chối, phân quyền theo không gian và agent, CLI, MCP server, store bằng Markdown/Git hoặc SQLite, server cho team, web app và một app macOS. README mô tả các bài kiểm tra nội bộ về khả năng chịu lỗi và cô lập không gian. Đây là phần khó sao chép và là lý do một note app mới có thể khác biệt.

Điều tài sản này **chưa** có: người dùng thật, một app Mac/iPhone đã ship, một bài kiểm chứng rằng người dùng note app muốn trả tiền cho trust layer này. `[validated]` từ repo: bản 0.2 vẫn là bản early, tự build, chỉ dùng trên macOS, chưa có package, chưa có iOS build, mobile mới là lab.

## 2. Sản phẩm hiện tại, nói bằng một câu

Hiện tại: **Factkeep là một lớp sự thật (fact layer) cho agent: trỏ vào thư mục notes hoặc Obsidian vault, agent đề xuất, con người duyệt, mọi thứ giữ nguồn và lịch sử.** `[validated]` từ README và knowledge/Vision.

Đề xuất đang nghiên cứu: **một note app thế hệ mới cho Mac + iPhone, nơi agent chăm sóc ghi chú và con người duyệt điều quan trọng.** `[assumption]` đây là hướng chủ sản phẩm muốn khám phá, chưa phải sản phẩm đã ship.

Khoảng cách không nhỏ. Repo tự nói Factkeep không phải notes editor, không phải chat app, không phải dịch vụ hosted, không tự gọi model. App macOS hiện là một cửa sổ Tauri mở web app; mobile 1.0 được đề xuất là "native companion" để xem/duyệt/ghi chú nhanh, không phải full editor, không offline, chưa có iOS. `[validated]` từ desktop/, mobile/README.md và docs/research/mobile/release-1.0-plan.md.

## 3. Khách hàng mục tiêu (đề xuất)

- **Beachhead:** solo builders đã dùng AI hằng ngày (indie hacker, freelancer, consultant, creator, one-person studio), dùng Mac + iPhone, đang ghi chú rải rác giữa Apple Notes, Notion, Obsidian và chat AI. `[assumption]`
- **Expansion:** AI adopters là knowledge worker (consultant, researcher, operator, founder) dùng ChatGPT/Claude hằng ngày, muốn AI nhớ ngữ cảnh của mình và muốn kiểm soát những gì AI viết. `[assumption]`
- **Monetization/team:** team nhỏ 2-50 người (agency, studio, startup, research team) đang dùng Notion hoặc Obsidian, cần một shared memory có trách nhiệm giải trình khi cả người và agent cùng làm việc. `[assumption]`

Không phải khách hàng ban đầu: doanh nghiệp lớn, đội IT cần SSO/compliance ngay, người dùng chỉ muốn editor đơn giản thay Apple Notes, người không dùng AI. `[assumption]`

## 4. Họ dùng gì hôm nay và vì sao có thể đổi

- **Notion:** mạnh về workspace, database, template, collaboration, network effect; yếu ở offline, tốc độ, cảm giác nặng và AI bị khóa trong Notion. `[researched]` chờ đối chiếu nguồn trong research/competitor-landscape.md.
- **Obsidian:** mạnh về local Markdown, plugin, privacy, ownership; yếu ở dốc học, sync phải trả tiền, agent/AI rời rạc và thiếu lớp duyệt/trust. `[researched]`
- **Apple Notes:** mặc định, miễn phí, native, nhanh trên Mac/iPhone; yếu về liên kết, cấu trúc, agent, khả năng mang dữ liệu đi. `[researched]`
- **ChatGPT/Claude:** mạnh về hội thoại và tạo nội dung; yếu ở việc biến hiểu biết thành một bộ nhớ bền, có nguồn, có phiên bản, dùng được giữa nhiều agent. `[assumption]`, sẽ kiểm chứng bằng phỏng vấn.
- **Các app AI notes mới (Granola, Fathom, Tana, Capacities, Reflect...):** mạnh ở capture/meeting/networked thought; chưa giải quyết trọn vẹn "notes stay true" và "agent nào cũng dùng được". `[assumption]`

## 5. Stage và traction

- Bản 0.2.0 ngày 29/12/2026; bản 0.1.0 ngày 28/12/2026. `[validated]` từ CHANGELOG.
- Chưa có package, người dùng phải tự build; dùng thực tế mới chỉ trên macOS, web app mới chỉ Chromium. `[validated]` từ README.
- Chưa có real agent chạy trọn vẹn Start; mới có chương trình đóng vai agent. `[validated]` từ README.
- Chưa có iOS build (không có Xcode), chưa có store account, chưa có HTTPS staging công khai. `[validated]` từ mobile release plan.
- **Số người dùng thật, số người trả tiền, retention, NPS: chưa có dữ liệu.** `[validated]` là chưa có, không phải ước lượng.

## 6. Giả định cần kiểm chứng trước khi đặt cược lớn

1. Người dùng Mac/iPhone có đau đủ để chuyển khỏi Apple Notes/Notion/Obsidian, không chỉ thấy "hay". `[assumption]`
2. "Agent chăm sóc ghi chú, tôi duyệt" là value proposition rõ và đáng trả tiền, không phải một feature phụ. `[assumption]`
3. Solo builders là beachhead đủ nhanh và đủ trả tiền; hay AI adopters mới là beachhead đúng. `[assumption]`
4. Teams sẵn sàng trả cho trust/audit layer thay vì chỉ dùng Notion. `[assumption]`
5. Tên mới có thể được bảo hộ và sở hữu được domain/app handle. `[assumption]`; đề xuất **Kepcove** (top 1), Kepren (top 2), Kepnest (top 3), còn chờ luật sư.
6. Có thể đưa ra app Mac/iPhone đủ native (capture, editor, sync, offline) trong vòng 6-12 tháng mà không phá vỡ hướng "agent workspace" hiện tại. `[assumption]`

## 7. Đề xuất kiến trúc thương hiệu để owner quyết

**Đề xuất A (khuyến nghị):** Factkeep ở lại là tên của engine/open-source/trust layer; note app consumer nhận tên mới, ví dụ "Kepren, built on Factkeep". Giữ được tài sản kỹ thuật và cộng đồng developer, đồng thời tạo một thương hiệu note app ấm, dễ nhớ, không đụng factkeep.io hay kept.do.

**Đề xuất B:** đổi toàn bộ sản phẩm sang tên mới, Factkeep chỉ còn trong lịch sử/git. Đơn giản về thương hiệu nhưng tốn kém, rủi ro mất nhận diện open-source, và trái với Vision hiện tại nếu sản phẩm vẫn là agent workspace.

**Đề xuất C:** giữ Factkeep và định vị nó thành note app. Không khuyến nghị: tên đang bị trùng factkeep.io, nghe như database/compliance, và product truth hiện chưa phải notes editor.

## 8. Những người cần phê duyệt

- Chủ sản phẩm: chọn hướng định vị, tên, kiến trúc thương hiệu, ICP beachhead, ngân sách và thời điểm launch.
- Luật sư trademark: tra cứu và sở hữu tên trước khi công bố.
- Engineer: xác nhận khả thi và chi phí cho các tính năng note app Mac/iPhone còn thiếu.
- Người dùng thật: phỏng vấn trước khi tin vào bất kỳ giả định nào ở mục 6.
