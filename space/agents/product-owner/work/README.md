# Bàn giao: nghiên cứu, định vị, thương hiệu và kế hoạch release cho Kepcove

**Ngày:** 01/01/2027. **Người làm:** product-owner agent và các nhánh research/writer. **Trạng thái:** đề xuất cho chủ sản phẩm, chưa duyệt, chưa công bố. Tên Kepcove cần luật sư xác nhận trước khi dùng ra bên ngoài.

**Baseline sản phẩm:** kế hoạch ban đầu đọc tag `v0.4.0` (31/12/2026), commit `cd56fbf7`; **cập nhật 01/01/2027 tối:** nhánh `release/0.5` đã đặt `0.5.0` (commit `afe48338`, chưa thấy tag `v0.5.0`) với Home, tour, Bring in notes, Create a space, starter pages, vault/models/profiles, self-update. I18n audit là snapshot `afe48338`; `release/0.5` hiện có thêm `03d4a5be` (starter page, film). Working tree 0.2 cũ không dùng làm baseline.

## Khuyến nghị hiện tại (Phương án B)

**Kepcove là open-source agent workspace cho human + agent teams, với khác biệt cốt lõi là fact ledger.** Không định vị là "open-source Notion Agent", "Notion clone", "chat room cho agent" hay "agent control plane". Tên **Factkeep bị rút khỏi bề mặt công khai** vì trùng FactKeep Limited/factkeep.io/factkeep.com/repo cùng ngách; **Kepcove là brand công khai duy nhất**, đổi repo/CLI/package sớm.

Đọc trước:

1. **[Decision memo v2](strategy/alternative-positioning-memo.md)** - một trang, các quyết định cần chốt.
2. **[Positioning + product + GTM](strategy/agent-workspace-positioning.md)** - định vị, ICP, roadmap, offer, kênh, 90 ngày, metrics.
3. **[Brand strategy mới](brand/brand-strategy-agent-workspace.md)** - tên, kiến trúc A', tagline, giọng, hình ảnh. Kèm **[concept board](brand/kepcove-agent-workspace-board.png)**.
4. **[Nghiên cứu thị trường tổng hợp](research/market-research.md)** - bối cảnh note app và người dùng; dùng cho phương án A và bối cảnh chung.

## Kế hoạch 0.5 → 1.0 (mới)

1. **[Release plan 0.5 → 1.0](strategy/release-plan-0.5-1.0.md)** - chi tiết từng version, theme, phạm vi, gate, launch, workstreams, rủi ro, quyết định owner. Kèm **[roadmap PNG](strategy/release-roadmap.png)** / [SVG](strategy/release-roadmap.svg).
2. **[Plan memo một trang](strategy/plan-0.5-1.0-memo.md)** - bản ngắn để chủ sản phẩm quyết.
3. **[Product & engineering plan](strategy/product-engineering-plan.md)** - kiến trúc, epics/stories/acceptance, API/CLI/MCP/data model, test, migration, estimate cho 0.6-0.9.
4. **[Localization plan EN + VI](strategy/localization-plan.md)** - audit 0.5.0, kiến trúc i18n, thích ứng UI/UX theo ngôn ngữ, lộ trình L0-L4, test, quyết định L-D1. Kèm **[localization memo một trang](strategy/localization-memo.md)**.
5. **[Brand book](brand/brand-book.md)** - câu chuyện, định vị, voice, visual identity, messaging guardrails, governance; tiếng Việt ở §5.4.
6. **[Brand rollout plan](brand/brand-rollout-plan.md)** - chuẩn bị 0.5, đổi tên công khai ở 0.6, migration repo/CLI/package, legal, checklist; localization ở §1.4.

## Bộ tài liệu marketing (mới)

- [Marketing plan](gtm/00-marketing-plan.md) - mục tiêu, ICP, thông điệp, offer, kênh, launch calendar, metrics, ngân sách giả định, rủi ro.
- [Website copy](gtm/01-website-copy.md) - homepage, pricing, about, FAQ, SEO copy.
- [Launch playbook](gtm/02-launch-playbook.md) - checklist từng release 0.6-1.0, Show HN/Product Hunt/Reddit/newsletter/agency.
- [Content & SEO](gtm/03-content-seo.md) - content pillars, bài viết, comparison pages, keyword clusters, lịch biên tập.
- [Sales playbook](gtm/04-sales-playbook.md) - team ICP, discovery, demo, pilot 3-5 seat, objections, pricing, case study, CRM/metrics.

## Logo & nhận diện (mới)

**Hướng hiện tại (02/01/2027): symbol-only, không chữ cái.** Owner yêu cầu làm lại concept không dùng chữ cái/letterform; không K, không monogram, không wordmark trong mark.

- **[10 symbol concepts + ý nghĩa](brand/logo-concepts-symbols.md)** - Margin Ledger, Cove Basin, Kept Lines, Cove Notch, Folded Page, Kept Place, Filed Seal, The Binding, The Nib, Receipt Stub; dạng, ý nghĩa, điểm mạnh/rủi ro, điểm, shortlist.
- **[Nghiên cứu symbol-only](brand/logo-research-symbols.md)** - vì sao không chữ cái, đánh đổi với wordmark, vùng hình ảnh đối thủ, tiêu chí chọn, rủi ro pháp lý của dấu hình học đơn giản (EUIPO), test.
- **[Contact sheet symbol](brand/logo-concepts-symbols/kepcove-symbol-concepts.png)** / [SVG](brand/logo-concepts-symbols/kepcove-symbol-concepts.svg) và [thư mục SVG/PNG](brand/logo-concepts-symbols/) - 10 concept + generator `_generate.py` + README.
- Brand book [§8.4](brand/brand-book.md) đã chuyển sang symbol-only; The Margin/chữ K là tham chiếu lịch sử; chưa concept nào được chốt. Brand rollout [cập nhật theo hướng mới](brand/brand-rollout-plan.md).

**Bộ letterform cũ (tham chiếu lịch sử, không còn là hướng đề xuất):** [logo-concepts.md](brand/logo-concepts.md) · [contact sheet](brand/logo-concepts/kepcove-logo-concepts.png) · [nghiên cứu logo ban đầu](brand/logo-research.md). Bộ này dùng chữ K/monogram và đã bị thay bằng bộ symbol-only ở trên.

## Bằng chứng gốc cho Phương án B

- [Bản tổng hợp nghiên cứu định vị thay thế](research/alternative-positioning.md)
- [Đối thủ open-source workspace](research/open-source-workspace.md)
- [Agent team platforms](research/agent-team-platforms.md)
- [Connectors, memory và second brain](research/connectors-memory-market.md)
- [GTM open-source workspace](research/oss-agent-workspace-gtm.md)
- [Đánh giá lại tên và kiến trúc thương hiệu](research/name-fit-alternative.md)

## Kết luận ngắn

- **Tên:** Kepcove (keep + cove; đọc "KEP-kohv"). `.com/.app/.dev/.io/.org` trống theo kiểm tra 01/01/2027; GitHub/X trống; chưa thấy nhãn hiệu trùng. Legal vẫn phải tra.
- **Kiến trúc A':** Kepcove là brand công khai duy nhất cho open-source workspace, CLI/package, docs và cloud; Factkeep chỉ còn codename nội bộ tạm thời; đổi repo/CLI/package khỏi Factkeep.
- **Category descriptor:** "Open-source agent workspace for human + agent teams."
- **Tagline:** "Facts your team and its agents can act on." **CTA:** "Bring your agents. Keep the facts." **Brand line:** "Knowledge that keeps its word."
- **Định vị một câu:** "The fact ledger for human + agent teams."
- **Beachhead:** solo builder/AI adopter đã dùng agent hằng ngày. Expansion: AI adopters knowledge worker. Monetization: team 2-50. Design partner: AI automation agency/consultant.
- **Khác biệt:** fact ledger cấp claim + nguồn/as-of/lịch sử/stale + approval/mandate + task/playbook/locks + own files + agent nào cũng vào. Không đấu Paperclip ở control plane, Notion/AppFlowy/Qotion ở docs/database, Alook/Synapse ở chat room.
- **Offer thử nghiệm:** Open-source self-host free; Teams/Enterprise self-host support $20-25/user/tháng (năm) từ 0.8; Cloud/Pro $12-15/user/tháng chỉ là giả thuyết có điều kiện (Vision hiện nói không phải hosted service; chỉ bán sau khi owner sửa Vision + ship ở 0.9+); không markup token.
- **North Star:** Weekly Verified Outputs (WVO) - pages/tasks/reports do agent tạo, có nguồn và được người duyệt/tuần.
- **Trạng thái sản phẩm (v0.4.0):** đã có fact ledger với nguồn/lịch sử/as-of/stale; pages/kinds/properties; views (bảng, board, lịch, chart, personal views); trusted HTML; spaces as code; agents as pages, marketplace, runner/DeepAgent, custom harness cho admin; tasks/plans/playbooks; approvals/mandates; roles/keys; MCP/CLI; vault Markdown/Git, SQLite, server; Office/PDF; Mac desktop app. **Chưa có:** connectors tự động (`add-sources` 0/26, còn mở 26), built-in agent team đầy đủ (`offer-built-in-agents` 7/16, còn mở 9), package manager, hosted cloud, SSO/OIDC, mã hóa, private spaces/desks, Postgres/S3. (Quy ước task: `xong/tổng`.) Vì vậy 0.6 là private beta, 0.7 public beta, không phải launch "Notion Agent" ngay.
- **Lộ trình đã điền:** 0.5.0 trên `release/0.5` (Home/onboarding/vault/router/self-update; 04/01/2027; chưa có i18n) → 0.6 Trusted sources & first agents (18/01; L0 i18n nền) → 0.7 Agent teams at work (01/02; L1 tiếng Việt beta hành trình lõi nếu đạt) → 0.8 Apps, plugins & collaboration (15/02 hoặc 22/02; L2 full EN+VI UI/docs T1/website nếu đủ người) → 0.9 Security, scale & enterprise + tree/rights/search (01/04; L3 nội dung đa ngôn ngữ/team/agent/docs T2/RTL readiness) → 1.0 Stable (L4 parity/ổn định). **Ba điểm gãy:** 0.8 cần 3 tuần hoặc 7-8 makers; 1.0 Gate Roadmap "2 store + 5 plugin do người khác viết pass 6 tháng" không khớp 31/07/2027 → giữ gate thì GA Q1/2028, muốn GA 31/07/2027 thì owner phải định nghĩa lại gate; i18n cần 1 maker + 1 biên tập Việt, ước lượng ~39-67 pw, không có người thì dời/cắt, không gọi full. Gate thắng ngày; cloud phải chờ quyết định Vision của owner.
- **Đa ngôn ngữ (mới):** English vẫn là mặc định/fallback; **tiếng Việt (`vi-VN`) là ngôn ngữ đầu tiên được hỗ trợ đầy đủ**. UI theo người dùng, nội dung theo tác giả; **không tự động dịch fact/quote/nguồn**; bản dịch là dẫn xuất có nguồn, có nhãn, stale theo bản gốc. "Full multilingual" = EN+VI đầy đủ + nền tảng thêm ngôn ngữ thứ ba không sửa UI; chưa ship ngôn ngữ thứ ba/RTL thật trước 1.0. Chi tiết: [localization-plan.md](strategy/localization-plan.md).

## Phương án A (note app Mac/iPhone) - phase 2/surface

Các tài liệu cũ vẫn giữ để tham khảo; chúng **không còn là khuyến nghị chính**:

- [Decision memo cũ](strategy/decision-memo.md)
- [Brand strategy cũ](brand/name-and-brand-strategy.md) - định vị agent-tended notebook, "Notes that keep their word."
- [Agent-power GTM cũ](strategy/agent-power-gtm.md)
- [Founder brief](strategy/founder-brief.md)
- [Nghiên cứu thị trường ban đầu](research/market-research.md)
- [Sàng lọc tên ban đầu](research/name-screening.md)

Lý do A không còn là chính: product gap lớn (iOS, editor, offline, sync, App Store), WTP prosumer thấp, cạnh tranh Notion/Obsidian/Apple Notes/Bear/Craft, và không tận dụng được tài sản fact ledger + agent team. A vẫn có thể là client ghi chú/capture Mac/iPhone sau khi B có người dùng và doanh thu.

## Việc cần chủ sản phẩm chốt

1. Chuyển định vị chính sang **B (open-source agent workspace + fact ledger)**; A thành phase 2/surface?
2. Chốt **A'**: Kepcove là brand công khai duy nhất; rút Factkeep; đổi repo/CLI/package?
3. Chốt ICP beachhead, design partner, 90-day beta scope.
4. Chốt ngân sách/người cho legal, connectors, hosting, GTM; thị trường đầu tiên (global English hay Việt Nam).
5. Chốt offer thử nghiệm (open-source free; Teams self-host support $20-25/seat; Pro/Cloud $12-15 chỉ nếu duyệt cloud; không credit).
6. **D8 (capacity 0.8):** cấp 5-7 makers; 0.8 15/02 nếu đủ 7-8 makers hoặc cắt P0, nếu không là 22/02; tree/rights/search/index dời 0.9.
7. **D11 (gate 1.0 vs ngày):** giữ Roadmap gate "2 store + 5 plugin do người khác viết pass 6 tháng" → GA Q1/2028 (đề xuất); hay muốn GA 31/07/2027 → owner phải định nghĩa lại gate và ghi rõ.
8. **L-D1 (đa ngôn ngữ):** chốt scope full (UI/CLI/lỗi/docs T1/T2/website/legal; `knowledge/` nội bộ giữ English), L1 beta 0.7 hay đợi 0.8, L2 0.8 hay 0.9, cấp 1 maker i18n + 1 biên tập Việt, bản dịch nội dung 0.9 hay sau 1.0, ngôn ngữ thứ ba/RTL, giá/pháp lý Việt Nam, tagline/font. Xem [localization-plan.md](strategy/localization-plan.md) §12.

## Giới hạn

- Chưa có phỏng vấn người dùng thật; mọi WTP, kênh, giá và thứ tự phân khúc là giả định cần kiểm chứng.
- Chưa tra cứu trademark chính thức; báo cáo tên chỉ là sàng lọc sơ bộ.
- Chưa có dữ liệu nội bộ về người dùng, retention hay doanh thu.
- Một số nguồn thị trường là nguồn thứ cấp hoặc số tự công bố; báo cáo gốc ghi rõ.
- Chưa có thiết kế logo/visual cuối; concept board là định hướng.
- Chưa có thay đổi code/repo/CLI/package nào được thực hiện bởi product-owner; mọi đề xuất đổi tên cần chủ sản phẩm và engineer duyệt.
- Chưa có usability test/khảo sát người dùng Việt cho bản địa hóa; chưa có bản dịch, biên tập native, legal Việt Nam, hay kiểm chứng IME/screen reader tiếng Việt; kế hoạch i18n chỉ là đề xuất, ước lượng là `[assumption]`. Repo đã đi tiếp lên `release/0.5` (0.5.0) sau khi các tài liệu đầu được viết; brand/marketing cũ cần rà baseline 0.5.
