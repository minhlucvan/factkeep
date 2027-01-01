# Decision memo: tên và hướng đi cho note app Mac + iPhone

> **Cập nhật 01/01/2027:** Đây là Phương án A (note app Mac/iPhone), **không còn là khuyến nghị chính**. Xem [Decision memo v2](alternative-positioning-memo.md) và [Positioning agent workspace](agent-workspace-positioning.md) cho hướng chính (open-source agent workspace + fact ledger). Nghiên cứu naming mới cũng thay thế kiến trúc "Kepcove + Factkeep engine" bằng A': Kepcove là brand công khai duy nhất, rút Factkeep.

**Ngày:** 31/12/2026. **Người nhận:** chủ sản phẩm Factkeep. **Người gửi:** product-owner. **Trạng thái:** đề xuất để quyết, chưa phải công bố.

## Kết luận trong một đoạn

Tôi đề xuất tách một thương hiệu note app mới, **Kepcove**, khỏi engine **Factkeep**: Kepcove là "agent-tended notebook" cho Mac + iPhone; Factkeep vẫn là open-source fact layer. Beachhead là **solo builder đã dùng agent hằng ngày**, mở rộng sang **AI adopters**, kiếm tiền từ **team 2-50**. Nhưng chưa nên launch như note app Mac/iPhone: Factkeep 0.2 chưa có iOS, chưa offline trên mobile, chưa có package, desktop chỉ là webview. 90 ngày tới phải là 20 phỏng vấn + private beta + hoàn thiện capture/import/tending, không phải chiến dịch đại chúng.

## Năm phát hiện quan trọng nhất

1. **Agent là table stakes, không phải moat.** Notion Agents chạy tới 24 giờ, có duyệt 3 mức, verified pages, MCP; Obsidian ra connector cho mọi agent; Apple Notes có Siri AI sửa note. `[researched]`
2. **Khoảng trống thật là tin cậy.** Chưa ai làm fact-level provenance cho cá nhân: nguồn, ngày, phiên bản, người duyệt, tự báo cái cũ. Đây đúng là tài sản Factkeep đã có. `[researched]`
3. **Người dùng cá nhân trả tiền rất hẹp.** Chỉ 2,9% người Mỹ trả AI, gần như tất cả ≤30 USD/tháng, retention 20-45%; app Apple-native chỉn chu bán 30-100 USD/năm; team trả 15-20 USD/seat. `[researched]`
4. **Tên đẹp đã bị chiếm.** Kept.do (app AI iPhone+Mac có notes/MCP), Cairn.ink (AI memory map), Tended (trademark class 42), Tendril (notes app), Memini (AI memory), Flyleaf, Skein, Weft, Tarn, Carrel. Không nên chọn tên có xung đột trực tiếp; Factkeep cũng trùng factkeep.io. `[researched]`
5. **Product truth chưa theo kịp định vị.** Factkeep 0.2 chưa phải notes editor; mobile mới ở lab; chưa build iOS; chưa offline; chưa có store account. Đây là rủi ro lớn nhất, lớn hơn tên. `[validated]`

## Đề xuất thương hiệu

- **Kepcove** (đọc "KEP-kohv"): keep + cove, một vịnh nhỏ được che chở. `.com/.app/.io/.ai/.so/.co/.md` trống theo kiểm tra 31/12/2026; không app/web/nhãn hiệu trùng; GitHub/X trống. Cần luật sư tra cứu trademark và mua domain ngay.
- **Dự phòng:** Kepren (keep + renew; #2, dùng `.app` nếu cần vì `.com` đã thuộc đơn vị Tây Ban Nha), Kepnest (#3, trùng âm KeepNest: Screenshot Organizer), Kepfield (fallback). Không chọn Kept, Cairn, Tended, Tendril, Memini vì trùng app đang sống.
- **Category:** agent-tended notebook.
- **Tagline:** "Notes that keep their word."
- **Product line:** "The notebook that keeps itself current."
- **Brand/campaign line:** "A quiet cove for everything you want to keep."
- **CTA:** "Bring your notes. Bring your agent."
- **Kiến trúc:** Kepcove app, Factkeep engine; "Kepcove, built on Factkeep." Không đổi tên repo/CLI/package ngay.
- **Cảm xúc:** calm confidence, như một phòng lưu trữ gọn gàng trong buổi sáng yên tĩnh; không phải AI futuristic.

## Chiến lược phân khúc

- **Beachhead:** solo builder đã dùng agent hằng ngày: Mac + iPhone, trả tiền ChatGPT/Claude, dùng Claude Code/Codex/Cursor, notes trong Apple Notes + Obsidian/Notion, đau vì phải dán lại ngữ cảnh. Không nhắm mọi solo builder.
- **Expansion:** AI adopters knowledge worker, khi onboarding không cần terminal và iOS capture đủ tốt.
- **Monetization:** team 2-50, bán pilot 3-5 seat, cần audit/approval/permissions; không bán enterprise khi chưa có SSO/compliance.
- **Agent power:** sản phẩm là vòng lặp Capture -> Agent đề xuất -> Người duyệt -> Receipt -> Tái sử dụng; GTM là open-source + MCP + agent-led onboarding + thư viện playbook + nội dung kỹ thuật thật.

## Giá thử nghiệm

| Gói | Giá | Ghi chú |
|---|---|---|
| Open/Local | 0 USD | Self-host, file local, CLI/MCP |
| Pro | 8-10 USD/tháng hoặc 79-99 USD/năm | App Mac/iPhone, sync, tending, receipts; BYO agent/model |
| Teams | 15-20 USD/người/tháng | Shared cove, roles, audit, admin; pilot |

Không bán credit AI; không lifetime cho gói có AI. Đây là giả định để test, chưa phải giá chốt.

## Quyết định cần chủ sản phẩm chốt ngay

1. **Tên:** Kepcove hay chờ legal/đề xuất khác; có đồng ý kiến trúc "Kepcove app, Factkeep engine" không.
2. **ICP:** solo builder dùng agent trước, hay AI adopters trước.
3. **Launch gate:** có đồng ý không gọi là note app Mac/iPhone cho đến khi có iOS + capture/editor/import/offline không.
4. **Phạm vi beta:** Mac-first hay chờ iOS; có làm importer Apple Notes không.
5. **Ngân sách và người phụ trách:** legal/domain, 20 phỏng vấn, landing waitlist, nội dung, design partner.
6. **Thị trường đầu tiên:** global English hay Việt Nam trước.

## 30 ngày tới

- **Tuần 1:** chốt tên/legal/domain; viết landing "Bring your notes. Bring your agent."; tuyển 20 người phỏng vấn (12 solo builder dùng agent, 5 AI adopter, 3 team nhỏ).
- **Tuần 2:** phỏng vấn; test câu chuyện "maintenance tax" và "agent-tended"; ghi lại ngôn ngữ thật; chọn 10 design partners.
- **Tuần 3:** chốt scope beta; bắt đầu importer/tending/onboarding; 3 bài nội dung đầu tiên.
- **Tuần 4:** review tín hiệu; nếu <10/20 người xác nhận nỗi đau hoặc <5 người đồng ý thử beta, dừng lại sửa định vị/ICP trước khi xây thêm.

## Điều có thể làm thay đổi khuyến nghị

- 20 phỏng vấn cho thấy nỗi đau "notes mục/agent không đáng tin" không đủ mạnh, hoặc người dùng chỉ muốn Apple Notes/Obsidian miễn phí.
- Beta 30 người có activation <15% hoặc không ai trả sau 60 ngày.
- Legal không cho dùng Kepcove và không có phương án dự phòng.
- iOS không khả thi trong 6-12 tháng; khi đó chỉ nên làm companion/agent trust layer, không phải note app.
- Notion/Obsidian/Apple ra tính năng fact-level trust trước khi sản phẩm kịp.

## Tài liệu liên quan

- [Nghiên cứu thị trường](../research/market-research.md)
- [Sàng lọc tên](../research/name-screening.md)
- [Brand strategy](../brand/name-and-brand-strategy.md)
- [Agent-power GTM](agent-power-gtm.md)
- [Founder brief](founder-brief.md)
