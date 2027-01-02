# Kepcove Brand Rollout Plan 0.5 → 1.0

**Phiên bản:** v0.1 (draft) · **Ngày:** 01/01/2027
**Trạng thái:** `[proposal]` cho chủ sản phẩm và legal duyệt. Chưa phải kế hoạch đã chốt, chưa công bố.
**Baseline sản phẩm:** tag `v0.4.0` (31/12/2026), đọc bằng `git show v0.4.0:...`; không dùng working tree 0.2 làm baseline. **Cập nhật 01/01/2027 tối:** `release/0.5` đã đặt `0.5.0` (Home/onboarding/vault/router/self-update; chưa có i18n, chưa thấy brand switch). Brand rollout giữ mốc 0.5 cho brand prep; nếu 0.5 không kịp prep, nén vào đầu 0.6 trước switch.
**Phạm vi:** từ chuẩn bị 0.5 tới GA 1.0. Tài liệu này đề xuất cách làm thương hiệu; không sửa product code, không thay release notes, không phải tư vấn pháp lý.
**Người duyệt:** chủ sản phẩm (human owner). **Người giữ:** product-owner. **Legal:** bắt buộc cho tên, đổi tên, so sánh đối thủ, privacy/security.
**Liên quan:** [Brand book](brand-book.md) · [Localization plan](../strategy/localization-plan.md) · [Release plan 0.5-1.0](../strategy/release-plan-0.5-1.0.md) · [Plan memo 0.5-1.0](../strategy/plan-0.5-1.0-memo.md) · [Brand strategy](brand-strategy-agent-workspace.md) · [Positioning](../strategy/agent-workspace-positioning.md) · [Decision memo v2](../strategy/alternative-positioning-memo.md) · [Naming research](../research/name-fit-alternative.md) · [Concept board](kepcove-agent-workspace-board.png)
**Nguyên tắc gốc:** **gate thắng ngày**; không claim trước khi ship; không phá dữ liệu người dùng; **agents propose, people approve**; không push/publish/release nếu chưa có lời owner (`AGENTS.md`).

> **Cập nhật 02/01/2027 — owner yêu cầu không chữ cái:** mark hiện tại là **symbol-only** (không K, không monogram, không letterform); [10 symbol concepts](logo-concepts-symbols.md) đang khảo sát, chưa chốt; wordmark là tài sản riêng, không nằm trong mark. Các mục The Margin/chữ K/icon chữ K dưới đây là **tham chiếu lịch sử**; khi triển khai P0, dùng symbol-only đã được owner duyệt. Xem [brand book](brand-book.md) §8.4.

> **Tóm tắt một câu:** 0.5 chuẩn bị kín (legal/domain, nhận diện, rename rehearsal, internal comms), 0.6 chuyển công khai sang Kepcove, 0.7-0.9 campaign theo từng release đã ship, 1.0 dọn dẹp và GA. Không có bề mặt công khai nào mang Kepcove trước khi legal và owner duyệt.

## 0. Tóm tắt điều hành

### 0.1 Điểm xuất phát (01/01/2027)

- `[validated]` Sản phẩm đang ở **v0.4.0**, tag 31/12/2026: fact ledger, pages/kinds/views, trusted HTML, spaces as code, agents, marketplace, runners/DeepAgent, Mac app, Office files, tasks/plans/playbooks, approvals/mandates, MCP/CLI. Chưa có: connectors tự động, hosted cloud, SSO, encryption, private spaces/quyền riêng theo trang; danh sách đầy đủ ở `v0.4.0:docs/limits.md`.
- `[researched]` **Factkeep không dùng công khai được:** trùng FactKeep Limited (Anh, company 16223670), factkeep.io đang sống với lời hứa gần trùng, factkeep.com đã có chủ từ 2007, RandomCodeSpace/factkeep cùng ngách. Repo hiện tại mới 0 sao, chưa package, chưa người dùng thật theo kiểm tra 01/01/2027 (xem [naming research](../research/name-fit-alternative.md)).
- `[researched]` **Kepcove sạch sơ bộ:** `.com/.app/.dev/.io/.org` trống, GitHub `kepcove`, X `@kepcove` trống, chưa thấy sản phẩm/nhãn hiệu trùng tại 01/01/2027. Chưa phải legal clearance; phải kiểm lại khi mua và trước khi công bố.
- `[assumption]` **Đổi bây giờ rẻ hơn nhiều** so với sau khi có package, người dùng, case study. Đây là cửa sổ 01-18/01/2027.
- **Chưa có gì:** legal clearance, domain/handle đã mua, nhận diện cuối (wordmark/icon/font), website, bộ ảnh/phim, brand kit, khách hàng, case study, baseline đo thương hiệu.
- **Ràng buộc thời gian:** 0.5 ngày 04/01/2027, chỉ 3 ngày sau 01/01. 0.6 ngày 18/01/2027, còn 17 ngày. `release/0.5` đã đặt 0.5.0 (01/01) với Home/onboarding/vault/router/self-update; **chưa thấy brand prep/rename trên nhánh**. Vì vậy 0.5 không public launch; brand prep còn thiếu phải xác nhận và nén vào đầu 0.6 trước switch; 0.6 cần legal/identity/rename rehearsal chạy song song ngay từ 01/01.
- **Quyết định mới cần khớp (theo product plan 01/01/2027):** 0.9 privacy là private spaces + chia sẻ page vào space + desk, quyền cấp theo space, không ACL từng page cho từng cá nhân; SSO mặc định OIDC, SAML/SCIM chỉ nếu khách trả tiền + owner duyệt; encryption mặc định at rest cho server folder và backup, E2E/client-side sau 1.0 trừ khi owner duyệt riêng. Mọi copy 0.9 phải theo đúng các điểm này.
- **Hai điểm gãy chưa chốt (product engineering 01/01/2027, release plan §2.1):**
  - **D8 (capacity 0.8):** 0.8 chỉ còn scripts/apps/plugins + Git/Claude/REST sources + measure/cost + audit/cost; tree/rights/search/index (`keep-one-tree`, `describe-one-interface`, `save-the-index`, `find-and-explore`) dời sang 0.9. 0.8 giữ 15/02/2027 nếu đủ 7-8 makers hoặc cắt P0; nếu không là **22/02/2027**.
  - **D11 (gate 1.0 vs ngày):** Roadmap v0.4 đòi **2 store + 5 plugin do người khác viết pass suites 6 tháng**, không thể đồng thời với GA 31/07/2027. Release plan đề xuất **Gate-first**: giữ gate, 0.9 RC 01/04/2027 là bản ổn định, **GA Q1/2028 (mốc tham chiếu 31/01/2028)**. Nếu owner muốn GA 31/07/2027, phải **chủ động định nghĩa lại gate** (vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) và ghi rõ vào Roadmap/CHANGELOG. **Chưa chốt; 31/07 không phải ngày cố định.**

### 0.2 Định nghĩa thành công

Không dùng số bịa. Thành công của rollout được đo bằng:

1. Legal clearance cho KEPCOVE hoặc quyết định fallback tên C có văn bản; không công khai tên chưa được duyệt.
2. Domain, GitHub org, handle, email, package namespace chính đã mua/giữ, có 2FA, có biên nhận.
3. Rename rehearsal đạt trên bản copy: build, verify, cài, nâng cấp vault/SQLite/desktop, alias, env, docs links; không mất dữ liệu; rollback đã thử.
4. 0.6 public switch đúng ngày nếu gate đạt: mọi bề mặt công khai là Kepcove; Factkeep chỉ còn trong alias kỹ thuật/trang migration/archive có kiểm soát; không "built on Factkeep".
5. Mỗi release 0.6-1.0 có **release claim sheet** và **claim register** cập nhật; không claim nào vượt version; mọi asset có version stamp.
6. Campaign 0.7 (public beta), 0.8 (team beta), 0.9 (RC/enterprise), 1.0 (GA) chỉ chạy khi gate sản phẩm và gate pháp lý tương ứng đạt; không launch sớm để kịp ngày. 0.9 RC không phụ thuộc Postgres/S3/cloud; ecosystem 2 store + 5 plugin bên thứ ba là gate 1.0 (D11).
7. Test hiểu biết 10-15 người ở 0.5; kết quả và câu hỏi được lưu; nếu Kepcove bị hiểu sai là app ghi chú cá nhân thì sửa định vị/tên theo decision gate.
8. Brand book v1.0, asset library, press kit, accessibility statement, chính sách legacy name và quy trình sự cố có trước GA.
9. Không có khách hàng, số liệu, case study, testimonial bịa; Fernhill luôn ghi là hư cấu.
10. Không có sự cố mất dữ liệu hoặc công bố sai claim nghiêm trọng; nếu có, xử lý theo §14 trong 24 giờ.

### 0.3 Nguyên tắc điều hành

1. **Gate thắng ngày.** Ngày là mục tiêu, gate là sự thật. Trượt gate thì dời ngày hoặc cắt scope; không hạ gate, không nới claim, không gộp release để kịp ngày. 1.0 chỉ công bố khi gate 1.0 đạt. D11 chưa chốt: không coi 31/07/2027 là ngày cố định; Gate-first (đề xuất) là GA Q1/2028.
2. **Legal trước công khai.** Không dùng KEPCOVE trên bề mặt công khai trước khi có ý kiến legal và owner duyệt. Domain/handle mua sớm nhưng im lặng. Không nói về FactKeep Limited/factkeep.io công khai nếu legal chưa duyệt.
3. **Một tên duy nhất.** Kepcove. Factkeep rút khỏi mọi bề mặt công khai; alias kỹ thuật và trang migration là ngoại lệ có kiểm soát, không phải brand. Không "built on Factkeep", không dual-brand, không "Kepcove, formerly known as..." trong hero.
4. **Claim theo version.** Release notes + tag + `cargo xtask verify` trước, copy sau. Không dùng thì tương lai cho tính năng chưa ship. Mỗi asset có version stamp và dòng trong claim register. Brand book không phải giấy phép claim.
5. **Quiet prep, loud proof.** Không teaser mập mờ trước 0.6; không rò rỉ tên/domain. Sau 0.6, cường độ campaign đi theo bằng chứng sản phẩm (0.7 public beta, 0.8 team beta, 0.9 enterprise, 1.0 GA).
6. **Dữ liệu người dùng bất khả xâm phạm.** Đổi tên không đổi store format ở 0.6; backup trước; không migrate âm thầm kiểu phá hủy; đọc được dữ liệu cũ; test rollback; không chạy hai bản trên cùng store.
7. **Owner duyệt từng công bố.** Không push/publish/release/PR khi chưa có lời owner. Người được chỉ định xuất bản vẫn cần owner xác nhận cho lần đầu của mỗi đợt.
8. **Không bịa.** Không số, khách hàng, case study, testimonial, "trusted by", bằng chứng giả. Fernhill is invented. Trích dẫn nguồn, ngày, phạm vi.

### 0.4 Việc bắt đầu ngay trong 48 giờ

| Việc | Người làm | Hạn | Đầu ra |
|---|---|---|---|
| Chốt A' và ủy quyền legal/domain | Owner | 01-02/01 | Quyết định ghi vào decision log; ngân sách; người liên hệ legal |
| Liên hệ luật sư, mở yêu cầu tra KEPCOVE và FactKeep | Owner | 01-02/01 | Email/counsel engagement; lịch trả kết quả sơ bộ trước 04/01, ý kiến trước 15/01 |
| Mua domain và giữ handle | Owner/lead | 01-03/01 | `kepcove.com` (chính), `.dev`, `.io`, `.app`, `.org`; GitHub org `kepcove`; X/LinkedIn/email; 2FA; biên nhận |
| Review concept board, chốt creative direction | Owner + design | 02/01 | Quyết định warm archival + ledger; brief sản xuất P0 asset |
| Rename rehearsal trên nhánh/copy | Engineer | 02-04/01 | Danh sách thay đổi, alias, mapping dữ liệu, kết quả test, runbook |
| Claim register v0 + brand book v0.1 + rollout v0.1 | Product-owner | 01-02/01 | Hai file này; dòng claim đầu cho v0.4 |
| Thông báo nội bộ, đóng băng asset Factkeep mới | Product-owner | 02/01 | Message House nội bộ; danh sách người cần biết; không đăng công khai |
| Tuyển/đặt lịch test 10-15 người | Product-owner | 02-05/01 | Danh sách mời; script test; lịch 0.5-0.6 |

## 1. Timeline và các gate

### 1.1 Bảng tổng quan

| Version | Ngày dự kiến | Theme sản phẩm (theo release plan) | Việc thương hiệu | Campaign / công khai | Gate thương hiệu chính | Nếu trượt |
|---|---|---|---|---|---|---|
| **0.5** | 04/01/2027 (Thứ Hai; release/0.5 đã 0.5.0 từ 01/01) | Home & first day, vault/router, self-update, hardening; brand prep còn lại | Chuẩn bị kín: legal/domain, creative direction, P0 identity, rename rehearsal, internal comms; **chưa thấy brand prep trên nhánh, cần xác nhận**; không đổi công khai | **Không launch.** Chưa có bề mặt Kepcove công khai. 0.5 low-key dưới tên cũ; **chưa có i18n** | G0.5: legal/domain khởi động; rehearsal/identity/internal comms sẵn sàng trước 0.6 switch (nếu chưa, nén vào đầu 0.6) | 0.6 public switch trượt; không vội |
| **0.6** | 18/01/2027 (Thứ Hai) | Trusted sources & first agents | **Chuyển công khai sang Kepcove**: repo/CLI/package/desktop/docs/site; archive repo cũ; migration | **Private beta** 20-30 người. Không Show HN/PH đại chúng. Thông báo đổi tên + mời beta | G-legal + G-identity + G-rename + G-product-0.6 + G-comms; 0.6 feature chỉ claim nếu ship | Nếu legal/rename trượt: dời switch, không công bố Kepcove. Nếu feature trượt: switch vẫn đi với claim v0.4, bỏ section feature chưa ship |
| **0.7** | 01/02/2027 (Thứ Hai) | Agent teams at work | Public beta; campaign đầu tiên; bằng chứng agent thật | **Public beta**: Show HN/Product Hunt/Reddit/LinkedIn/X/email nếu gate đạt; hook "Your second brain has a team." sau test | G0.7: 20-30 beta active; >=40% activation; >=20% W4; 5 team pilot; real agent E2E; Quality 8/10; no P0 | Dời public beta/campaign; tiếp tục private beta; không gọi GA |
| **0.8** | 15/02/2027 (hoặc 22/02 nếu cần 3 tuần; D8 chưa chốt) | Apps, plugins & collaboration | **Team beta**: bắt đầu thu tiền nếu owner duyệt; pricing/packaging; partner/agency; case study thật; **không có tree/rights/search/index** (dời 0.9) | Campaign team/agency; founder-led sales; content; không ads rộng | G0.8: 10+ trả/cam kết; 5 team pilot; apps/scripts an toàn; 3 case study; Git/Claude/REST sources; no P0 | Dời bán/team beta; giữ pilot; không đăng giá khi chưa đủ điều kiện; nếu thiếu makers/3 tuần thì 22/02 |
| **0.9** | 01/04/2027 (Thứ Năm) | Security, scale & enterprise | Tin cậy & quy mô; RC; security/trust campaign; enterprise; tree/rights/search/index | Campaign "Knowledge that keeps its word." / "Trust it with the important stuff."; enterprise pilot; cloud chỉ nếu owner/Vision | G0.9: security audit 0 high/critical; tree/rights/search/index pass suite + hai door admin đã sửa; private spaces/desks, encryption at rest, OIDC SSO, audit export verified; backup/restore/migration/upgrade tested; 0 P0; Quality 8/10; docs/support. **Không gồm 2 store + 5 plugin; không phụ thuộc Postgres/S3/cloud** | Dời RC/GA; không claim enterprise/security trước khi test; không claim tree/search trước khi ship |
| **1.0** | **D11 chưa chốt:** Gate-first (đề xuất) Q1/2028, mốc tham chiếu 31/01/2028; 31/07/2027 (Thứ Bảy) chỉ khi owner định nghĩa lại gate | Stable | Consolidation: audit toàn bộ bề mặt, brand book v1.0, asset library, press kit, a11y statement; alias/legacy cleanup; GA | GA announcement; case study thật; community; founder-led/press theo owner duyệt | G1.0 theo Roadmap v0.4: **2 store + 5 plugin do người khác viết pass suites 6 tháng**; security audit; docs/support/migration; Quality 8/10; no P0; owner sign-off. Nếu Date-first: gate được định nghĩa lại (vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) và ghi rõ | **GA dời** cho đến khi gate đạt; không vì ngày mà bỏ gate; không hạ gate âm thầm |

**Lưu ý ngày:** 0.5-0.8 rơi Thứ Hai; 0.9 Thứ Năm. **0.8 có thể là 22/02/2027** nếu cần 3 tuần hoặc thiếu 7-8 makers (D8). **1.0 không còn là ngày cố định (D11):** Gate-first (đề xuất) là GA Q1/2028, mốc tham chiếu 31/01/2028; 0.9 RC 01/04/2027 là bản ổn định cho người dùng. Date-first 31/07/2027 chỉ hợp lệ nếu owner chủ động định nghĩa lại gate (vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) và ghi vào Roadmap/CHANGELOG; 31/07 là Thứ Bảy nên nếu chọn phải có đội trực cuối tuần hoặc chọn ngày công bố 29/07 hay 02/08. Brand book, website, deck, sales không được ghi 31/07 như ngày chốt trước khi owner quyết D11.

### 1.2 "Gate thắng ngày" nghĩa là gì

- **Ngày dự kiến** là mục tiêu của release plan. Có thể đổi nếu owner quyết, nhưng gate không đổi.
- **Gate** là điều kiện tối thiểu để được phát hành/công bố. Danh sách gate lấy từ [release plan](../strategy/release-plan-0.5-1.0.md), thêm gate thương hiệu trong tài liệu này.
- **Ngày công bố** có thể sau ngày release (ví dụ nếu owner chọn Date-first GA 31/07/2027, ngày đó rơi Thứ Bảy). Không công bố trước khi gate đạt.
- **Không có chuyện "kịp ngày bằng cách bỏ gate":** không nới an toàn, không bỏ test, không claim trước, không gọi beta là GA, không gọi "bảo mật" khi chưa kiểm.
- **Cắt scope là hợp lệ; hạ chuẩn là không.** Có thể bỏ một section khỏi website, hoãn một campaign, giữ tính năng sau feature flag, nhưng không nói quá cái đã ship.

### 1.3 Cây quyết định khi trượt

| Tình huống | Hành động | Người quyết |
|---|---|---|
| Legal chưa có ý kiến trước 15/01/2027 | Dời 0.6 public switch; không công khai Kepcove; giữ private prep; nếu legal chặn hẳn thì kích hoạt fallback tên C | Owner + legal |
| Legal chặn KEPCOVE | Dừng in/đăng; chuyển tên C theo naming research mới; brand book/rollout cập nhật v0.2; 0.6 dời tương ứng | Owner + legal + product-owner |
| Domain/handle bị mua trước | Kiểm tra lại; dùng TLD khác tạm? Không; dừng switch, đàm phán hoặc fallback tên C; không dùng domain gần giống gây nhầm | Owner + legal |
| Creative/identity chưa xong trước 15/01 | Dời public switch; không dùng logo tạm xấu/không đồng bộ; 0.5-0.6 tiếp tục nội bộ | Owner + design |
| Rename rehearsal vỡ dữ liệu/CLI | Không switch; sửa migration, test lại; nếu không kịp, dời 0.6; 0.5 hardening vẫn phát hành low-key dưới tên cũ | Engineer + owner |
| 0.6 feature (connector/agent) trượt | Rename vẫn đi nếu G-legal/identity/rename/comms đạt; bỏ section feature 0.6 chưa ship; private beta có thể dời hoặc chỉ mở cho v0.4 ability | Product-owner + owner |
| 0.7 public beta gate trượt | Không Show HN/PH, không gọi public beta; kéo dài private beta; campaign lùi; không nới activation | Product-owner + owner |
| 0.8 team beta/doanh thu gate trượt | Dời bán; giữ pilot không thu tiền hoặc thu theo thỏa thuận rõ; không đăng pricing trước khi owner chốt | Owner |
| 0.8 capacity/scope (D8): không đủ 7-8 makers hoặc cần 3 tuần | 0.8 chuyển 22/02/2027 hoặc cắt P0; tree/rights/search/index dời 0.9; không kể tree/search ở 0.8 | Owner + lead |
| 0.9 security gate trượt | Không RC, không enterprise claim; GA dời theo (Gate-first hoặc ngày mới); không claim trước khi test | Owner + lead + security |
| 0.9 cloud bị owner từ chối (hoặc Vision giữ "not hosted") | Không campaign cloud; 0.9 chỉ self-host/managed self-host; mọi copy cloud bỏ; Vision không sửa thì không nói hosted | Owner |
| 1.0 gate trượt (theo Roadmap: 2 store + 5 plugin bên thứ ba pass 6 tháng) | GA dời; dùng thời gian cho 6 tháng tương thích, audit, docs; không cố định 31/07 bằng cách bỏ gate. Nếu chọn Gate-first: GA Q1/2028 (mốc 31/01/2028) | Owner |
| D11 chưa chốt trước khi làm campaign/asset GA | Không đăng ngày GA, không đặt cọc báo chí/sự kiện; chỉ chuẩn bị asset dùng lại được; owner quyết D11 trước 0.8 | Owner |
| 0.9 cloud bị owner từ chối (hoặc Vision giữ "not hosted") | Không campaign cloud; 0.9 chỉ self-host/managed self-host; mọi copy cloud bỏ; Vision không sửa thì không nói hosted | Owner |
| Sự cố bảo mật/dữ liệu trong lúc campaign | Dừng campaign ngay; theo §14 và `SECURITY.md`; công bố trung thực sau khi xác minh; không đoán, không giấu | Owner + legal + engineer |
| Tên/tagline bị test hiểu sai nặng | Dùng phương án chữ khác đã duyệt tạm; nếu Kepcove bị hiểu là app ghi chú cá nhân hoặc legal chặn, kích hoạt C; không ép tiếp bằng thêm chữ | Owner + product-owner |

### 1.4 Localization (EN + VI) trong brand rollout

- **Chính sách:** tiếng Anh là mặc định/fallback toàn cầu; **tiếng Việt (`vi-VN`) là ngôn ngữ đầu tiên được hỗ trợ đầy đủ**. Website English ở root, tiếng Việt ở `/vi/`; docs/người dùng theo ngôn ngữ người đọc; nội dung gốc theo tác giả. Chi tiết và lộ trình L0-L4: [localization-plan.md](../strategy/localization-plan.md).
- **Theo release:** 0.7 L1 tiếng Việt beta cho hành trình lõi (nếu đạt gate; nhãn beta); 0.8 L2 full EN+VI UI/CLI/lỗi/docs T1/website `/vi/`; 0.9 L3 nội dung đa ngôn ngữ/team/agent/docs T2/RTL readiness; 1.0 L4 parity/ổn định. **Không claim tiếng Việt/full trước gate.**
- **Brand/website:** tagline/CTA/descriptor tiếng Việt là bản nháp trong brand book §5.4, phải test 10-15 người và owner duyệt; giữ English master; không dịch Kepcove, tên lệnh/key/field; không đặt chữ tiếng Anh trong ảnh nếu có bản `/vi/`; website/campaign tiếng Việt cần biên tập native + legal cho pricing/security/comparison.
- **Pháp lý/giá:** terms/privacy/DPA/security claims tiếng Việt cần counsel trước khi đăng; giá USD hay VND, thanh toán, hoá đơn, hỗ trợ là quyết định owner (L-D1). Không dịch máy rồi đăng.
- **Người/ngân sách:** cần 1 maker i18n + 1 biên tập tiếng Việt native từ 0.6; brand rollout cần thêm thời gian/ngân sách cho bản `/vi/`, legal, asset; nếu không có, dời L1/L2 hoặc chỉ làm English, không gọi full.
- **Quyết định owner:** L-D1 trong [localization-plan.md](../strategy/localization-plan.md) §12 (scope, timing, người, content translation, next languages/RTL, pricing/legal, tagline Việt, font). Không nhầm với D15 "alias/legacy kỹ thuật" hiện có trong bảng brand rollout §15.

## 2. Baseline và ranh giới claim

### 2.1 v0.4.0 đã ship: được claim (đối chiếu `v0.4.0:README.md`, `v0.4.0:CHANGELOG.md`, `v0.4.0:docs/limits.md`)

| Nhóm | Đã có `[validated]` | Claim an toàn | Giới hạn bắt buộc đi kèm |
|---|---|---|---|
| **Fact ledger** | Fact có nguồn, ngày ghi nhận, as-of, lịch sử, stale; sửa bằng phiên bản mới; không ghi đè; không xóa fact | "Every fact keeps its source, date and history." "A correction adds a version; nothing is overwritten." | Không tự kiểm chứng nguồn; nguồn là link/quote được ghi; không xóa fact (đánh dấu wrong); old versions vẫn đọc được |
| **Stale** | Pages agent làm trong task có nguồn được biết khi fact đổi; stale nói ra | "When something a page rests on changes, the page can say it is out of date." | Không biết mọi note chỉ link nhau; không tự sửa; "tells you, you decide" |
| **Pages/kinds/views** | Pages, props, kinds, rules, computed values/checks; views; view only for me; board/card/table/chart... | "Pages, kinds and views. A view only for you stays on your desk." | View cá nhân không giữ HTML riêng; dùng view for-all theo version; app chỉ Chromium trên macOS đã thử |
| **Trusted HTML** | HTML/JS chạy sau khi người tin đúng version; frame tách; đọc rows theo quyền người xem; Stop/Take it back; `may_reach` | "HTML and JavaScript run only after a person trusts that exact version." | Không có action; có thể gửi dữ liệu qua địa chỉ frame; không thử Firefox/Safari/phone/screen reader; không "sandbox tuyệt đối" |
| **Spaces as code** | Kinds, rules, views, mandates thành file; `space get/check/try/hand-in`; người yes; agent không yes | "A space can be written as files and handed in for a person's yes." | Folder chạy không code; không chứa pages/tasks; hand-in không đổi task/plan; app chưa hiện playbook từ file |
| **Agents** | Agent pages, handbook, skills, messages, bring back; agent icon/cover/program; runner/DeepAgent trên Mac; marketplace có sẵn đồ của chương trình; custom harness cho admin | "Bring your agents. On a server, an agent can propose; it cannot approve." "Admin runs behind a wall on a Mac, if you turn it on." | DeepAgent: Mac only; off until on; harness/model thật chưa được chứng minh; reads go to DeepSeek, costs money; `admin` only; `researcher/writer/builder` chưa ship đủ |
| **Marketplace** | Agents/plugins đi kèm; thêm từ folder của mình; không tải từ internet; chạy sau khi duyệt; tối đa 200 file | "The marketplace has only what comes with the program. It fetches nothing from the internet." | Không có public directory, update, count; custom bundle cần người duyệt; no sandbox tuyệt đối |
| **Tasks/plans/playbooks** | Hand over page; plan first; steps; tasks/playbooks; người ký; plan yes không thay page yes | "Write what you want on a page and hand it over." "Ask for a plan first: nothing starts until you say yes." | Plan cap 100 steps; page vẫn cần yes riêng; "whether a plan is needed" là câu trong handbook, không phải rule server; some pages don't wait |
| **Approvals/mandates** | Người yes đúng version; agent chỉ propose trên server; mandate có checks, hạn, tạm dừng, thu hồi; thứ mandate nhận không gọi approved | "Only people approve." "A mandate can accept limited changes ahead of time; those are never called approved." | Mandate có scope; không thay trust HTML; "mọi thay đổi đều chờ yes" là sai; pages agent viết dưới task có thể không chờ |
| **Own files/stores** | Markdown/Git, SQLite, server, folder in step, copies; MIT/Apache-2.0; Mac app; Office xem/sửa một phần | "Your files stay yours. Markdown, Git or SQLite. Run the server yourself." "Open source under MIT or Apache-2.0." | Không mã hóa; mọi thành viên space đọc được mọi trang; folder in step một số limit; Office không sửa trong browser; PDF không sửa |
| **Mac app** | App Apple silicon/Intel; server bên trong; tải từ releases hoặc build | "On a Mac, open the app and skip the terminal." | Không ký Apple; macOS chặn đến khi allow; không auto-update; không mở server của team khác; chỉ macOS |
| **MCP/CLI** | MCP server, CLI commands; Claude Code package/skill; HTTP API | "Bring agents over MCP or the CLI." | OAuth cho remote agent chưa có; agent chỉ đọc PDF/ảnh qua CLI, không qua MCP; search không tìm chữ trong PDF |
| **Folder in step** | Giữ folder notes và pages của server đồng bộ; người duyệt nội dung vào; key ở lại folder | "Keep a folder of notes in step with a server." | Không phải connector tự động theo nguồn; không rewrite links trong Markdown; user cần update server trước |
**Tóm tắt dùng được cho 0.6 baseline:** fact ledger + pages/views + agents + tasks/plans/playbooks + approvals/mandates + own files + MCP/CLI + Mac app + trusted HTML + spaces as code + folder in step. Tất cả đều kèm giới hạn ở trên và trong `docs/limits.md`.

### 2.2 v0.4.0 chưa có: không được claim như đang có

- **Connectors tự động theo nguồn:** RSS, Git, REST, Claude sessions. (Folder in step là tính năng khác, đã có.)
- **Built-in agents đầy đủ:** researcher/writer/builder chưa ship đủ; admin/DeepAgent có nhưng giới hạn Mac và chưa được chứng minh toàn bộ.
- **Hosted cloud**, multi-tenant, managed hosting.
- **SSO/OIDC/SAML/SCIM**, audit export.
- **Encryption at rest / E2E**, key management, compliance/SOC2.
- **Private spaces / page-level privacy / ACL từng page cho từng người.** v0.4: mọi thành viên space đọc được mọi trang; muốn riêng thì tách space.
- **Postgres/S3**; **apps/actions**, **scripts in a box**, **share plugins**, **search/index/tree hoàn chỉnh**, **audit/cost dashboard**.
- **Package manager / one-command install**; **agent thật chạy hết Start với nhiều agent**; **Linux/Windows/Safari/Firefox/phone/screen reader**; **PDF search**; **sửa Office trong browser**; **xóa fact**.
- Bất kỳ điều gì khác trong `v0.4.0:docs/limits.md`.

### 2.3 Dự kiến 0.6-0.9: chỉ claim khi release tương ứng xác nhận

Scope dưới đây lấy từ [release plan 0.5-1.0](../strategy/release-plan-0.5-1.0.md) ngày 01/01/2027 và các điểm chốt mới. Đây là **dự kiến**, không phải lời hứa; có thể đổi. Trước mỗi campaign, product-owner và engineer phải đối chiếu release notes, tag, verify và cập nhật claim register. Nếu scope đổi, tài liệu này chỉnh theo; không dùng bảng này thay release notes.

| Version | Scope sản phẩm dự kiến `[planned]` | Claim thương hiệu được phép sau khi ship | Không được nói / giới hạn |
|---|---|---|---|
| **0.5** | Hardening: fix/perf Windows/Linux/macOS, verify, một số fix bảo mật nhỏ; không thêm feature người dùng; brand prep nội bộ | Không có claim thương hiệu mới; "ổn định hơn" khi có release notes | Không gọi 0.5 là bản rebrand công khai; không dùng "Kepcove" công khai |
| **0.6** | Folder + RSS source; tray/round/bookmark; reader; quote-check; source item/version/hash; stale khi item đổi/mất; raw content không vào store; source key/audit; agent admin + researcher; custom harness cho admin; second secret; marketplace finish; package/installer; **đổi tên Kepcove**; private beta 20-30 | "Sources come in with their receipts: folder and RSS, quotes checked, stale when a source changes." "Admin and researcher agents, ready to work behind limits." "Kepcove is the new name of this project." | Chưa có writer/builder đầy đủ, Git/Claude/REST sources, apps/scripts, share plugins, cloud, SSO, encryption, private spaces, page-level privacy. Không nói "tự động suy ra mọi thứ" hay "quote-check chắc chắn đúng". Không gọi public beta/GA |
| **0.7** | Writer/builder; plan-before-work; talk-to-agents-anywhere; team kits; run playbooks; accept-by-mandate; real agent E2E; public beta 20-30 beta active; 5 team pilot | "A team, not a chatbot." "Write the goal on a page. Agents plan, ask, do and hand in. You approve." "Agents do the work. The facts stay kept." | Chưa apps/actions, scripts box, share plugins, Git/Claude/REST sources, SSO, cloud, encryption, private spaces. Không hứa "autonomous company"; không nói "trả lời tốt hơn"; không gọi GA |
| **0.8** | Scripts in a box; apps/actions; share plugins; Git/Claude/REST sources; measure/cost; audit/cost; team beta; bắt đầu thu tiền nếu owner duyệt; 5 team pilot; 3 case study. **Không gồm tree/rights/search/index (dời 0.9).** Ngày 15/02 hoặc 22/02 theo D8 | "Turn knowledge into tools." "Any agent welcome. Only people approve." "Bring your agents. Keep the facts." (bổ sung bằng chứng team/pilot) | Chưa tree/rights/search/index; chưa SSO/SAML/SCIM; chưa encryption at rest/E2E; chưa private spaces/page-level privacy; chưa app store payments; không claim enterprise-ready; pricing theo quyết định owner |
| **0.9** | Tree/rights/search/index (`keep-one-tree`, `describe-one-interface`, `save-the-index`, `find-and-explore`; sửa hai door admin); SSO/OIDC (mặc định); SAML/SCIM chỉ nếu khách trả tiền + owner duyệt; private spaces + chia sẻ page vào space + desk; quyền cấp theo space, không ACL từng page cho từng cá nhân; encryption at rest cho server folder và backup (mặc định); E2E/client-side sau 1.0 trừ khi owner duyệt riêng; audit export; Postgres/S3 chỉ nếu có named user + owner duyệt; cloud/enterprise tùy quyết định owner; security audit 0 high/critical; RC. **Gate 0.9 không gồm 2 store + 5 plugin bên thứ ba; RC không phụ thuộc Postgres/S3/cloud** | "Private spaces and space-level permissions. A personal desk. Share a page into a space when you choose." "Sign in with OIDC." "Encryption at rest for the server folder and backups." "Audit export." "A single tree of pages, with search that respects the tree." "Postgres and S3 stores." (chỉ sau khi kiểm chứng và có named user/owner duyệt) | Không nói "page-level privacy" theo nghĩa mỗi người có ACL riêng trên từng page; không nói "E2E", "end-to-end encrypted", "SAML mặc định", "SCIM mặc định", "SOC2", "HIPAA", "GDPR compliant"; không nói Postgres/S3/cloud là điều kiện RC; cloud chỉ khi Vision được sửa và có bản chạy; không claim "zero knowledge" |
| **1.0** | Store/plugin contract ổn định; migration; docs/support; theo Roadmap v0.4: **2 store + 5 plugin do người khác viết pass suites 6 tháng**; security audit; Quality 8/10; no P0; GA. **Ngày theo D11:** Gate-first (đề xuất) Q1/2028, mốc 31/01/2028; Date-first 31/07/2027 chỉ khi định nghĩa lại gate (vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) | "Stable enough to build on." "Facts your team and its agents can act on." Bằng chứng 6 tháng, audit, docs, case study thật | Chỉ khi gate 1.0 đạt; không hứa tính năng ngoài scope; không gọi "Notion đầy đủ"; không mobile full app nếu chưa có; không ghi 31/07 là ngày chốt khi D11 chưa quyết |

### 2.4 Quy trình claim cho từng release

Trước mỗi release/campaign, lập **release claim sheet** (một trang) với các cột:

| Trường | Nội dung |
|---|---|
| Version / ngày | vX.Y.Z, ngày release thật |
| Tính năng đã ship | Danh sách từ release notes + tag + verify; có link |
| Bằng chứng | Test/journey/release note/link; người xác nhận (engineer/checker) |
| Claim được phép | Câu tiếng Anh đã duyệt; tối đa 1-3 câu mỗi tính năng |
| Giới hạn bắt buộc | Câu phải đi kèm; link limits |
| Không được nói | Các câu cấm liên quan |
| Asset/kênh | Web, launch, social, email, sales; người viết |
| Người duyệt | Product-owner + owner; legal nếu cần |
| Ngày rà soát | Hết hạn khi release/campaign mới hoặc khi nguồn đổi |

Chỉ khi claim sheet được owner duyệt thì câu chữ mới vào claim register và được đăng. Nếu release trượt tính năng, claim sheet cập nhật trước khi đăng; không đăng bản nháp.

### 2.5 Ví dụ ranh giới an toàn

| Chủ đề | An toàn (0.6, nếu ship) | Không an toàn |
|---|---|---|
| Nguồn | "Folder and RSS sources come in with quotes; an agent proposes facts and a person approves them." | "Kepcove connects all your tools and keeps everything true." |
| Quote-check | "Kepcove checks the quote against the source item for supported readers; it tells you when the item changes." | "Kepcove verifies every fact and catches hallucinations." |
| Built-in agents | "Admin and researcher agents come ready to work, with handbooks and limits." | "Hire a full AI team that runs itself." |
| 0.9 privacy | "Private spaces with space-level permissions and a personal desk. Share a page into a space when you choose." | "Page-level privacy with per-user ACLs." |
| 0.9 SSO | "Sign in with OIDC." | "We support SAML/SCIM out of the box." |
| 0.9 encryption | "Encryption at rest for the server folder and backups." | "End-to-end encrypted; nobody can read your data." |
| 0.9 cloud | Chỉ khi owner sửa Vision và có bản chạy: "Kepcove Cloud" (theo quyết định owner). | "Kepcove is available as a hosted service." (khi chưa quyết) |
| 1.0 | "Stable enough to build on, with a store and plugin contract that have held for six months." (chỉ khi gate Roadmap đạt; nếu Date-first phải theo gate đã định nghĩa lại) | "Notion replacement; everything app."; ngày GA chưa chốt |

## 3. Phase 0.5: chuẩn bị (01/01 → 04/01/2027)

### 3.1 Mục tiêu

Chuẩn bị đủ để 0.6 public switch thành công mà không phải công khai sớm, không phá dữ liệu, không dùng tên chưa được legal duyệt. `release/0.5` đã là 0.5.0 có tính năng mới (Home/onboarding/vault/router/self-update); 0.5 **không public launch**, **không đổi tên công khai**; brand prep còn lại phải xong trước 0.6 switch, nếu không thì nén vào đầu 0.6 hoặc dời switch. I18n chưa có trong 0.5.

Đầu ra cuối 0.5:

1. Legal/domain: counsel đã nhận việc; tra sơ bộ KEPCOVE + FactKeep; domain và handle chính đã giữ; kế hoạch clearance trước 15/01.
2. Nhận diện: creative direction được chốt; brief P0 asset; wordmark/icon/font/token đang sản xuất; test 10-15 người đã lên lịch hoặc bắt đầu.
3. Rename rehearsal: đã map toàn bộ bề mặt (§9); bản thử trên nhánh/copy; báo cáo test; runbook; alias; data migration; rollback.
4. Nội bộ: Message House; đóng băng asset Factkeep mới; danh sách người cần biết; claim register v0; decision log; người trả lời câu hỏi; kênh nội bộ.
5. Governance: brand book v0.1, rollout v0.1; quy trình duyệt; publisher; 2FA.
6. 0.5 phát hành low-key đúng gate sản phẩm; verify xanh; release notes không nhắc đổi tên.

### 3.2 Workstreams và hạn

| Workstream | Chủ trì | Hạn trong 0.5 | Đầu ra | Trạng thái 01/01/2027 |
|---|---|---|---|---|
| **Legal & domain** | Owner + counsel | 01-04/01: engage + sơ bộ; 15/01: ý kiến trước 0.6 | Email/counsel; báo cáo sơ bộ; domain/handle; risk memo; kế hoạch nộp nhãn hiệu | Chưa bắt đầu |
| **Visual identity** | Design/creative + owner | 02/01: chốt direction; 04/01: brief P0; 10-14/01: asset P0 | Wordmark, icon, favicon, lockups, tokens, light/dark, brand book v0.2; QA contrast | Chỉ có concept board |
| **Rename rehearsal** | Engineer/lead | 02-04/01: bản thử; 11-14/01: chạy lại toàn bộ | Báo cáo rehearsal; runbook; alias; migration; rollback; release dry-run | Chưa bắt đầu |
| **Internal comms & governance** | Product-owner | 02/01 | Message House; danh sách; đóng băng; claim register; template trả lời; test plan | Brand book/rollout v0.1 vừa viết |
| **Test 10-15 người** | Product-owner | 02-05/01: tuyển; 05-10/01: phỏng vấn; 11/01: báo cáo | Biên bản ẩn danh; kết quả hiểu tên/descriptor/demo; khuyến nghị hook | Chưa bắt đầu |
| **Product 0.5.0 (release/0.5)** | Engineer/lead | 04/01 | Release 0.5 low-key; verify xanh; release notes 0.5.0; limits cập nhật; xác nhận brand prep còn lại | Theo release plan; chưa có i18n |
| **Asset P0** | Design | 10-14/01 | Bộ tối thiểu cho 0.6: logo/icon/favicon/OG/avatar/README/docs header/site template | Chưa có |

**Người:** giả định theo release plan (cập nhật 01/01/2027): 1 owner + 1 lead + **5-7 makers** + checker/reviewers + 1-2 GTM/design. 0.8 cần 3 tuần hoặc 7-8 makers; 0.9 cần 6-7 makers; 1.0 cần 4 tháng ổn định + thời gian tích lũy ecosystem. `[assumption]` Ngân sách chưa chốt; owner xác nhận. Nếu thiếu người, cắt scope hoặc dời ngày theo gate (D8).

### 3.3 Legal và domain (không phải tư vấn pháp lý)

1. **Engage counsel ngay 01/01.** Gửi brief ngắn: tên KEPCOVE, sản phẩm open-source agent workspace, kế hoạch công khai 18/01/2027, thị trường dự kiến, việc cần tra, thời hạn. Yêu cầu một ý kiến bằng văn bản trước 15/01.
2. **Tra KEPCOVE:** USPTO, EUIPO, UKIPO, IP Việt Nam (và các thị trường dự kiến khác nếu owner chọn); lớp 9, 42, cân nhắc 35, 41; tên công ty; common law; app stores; npm/PyPI/crates; GitHub/social; domain; sản phẩm cùng ngành. Ghi ngày, nguồn, kết quả.
3. **Xử lý FactKeep conflict:** FactKeep Limited (Anh, company 16223670), factkeep.io, factkeep.com, RandomCodeSpace/factkeep. Không liên hệ bên thứ ba khi chưa có chiến lược pháp lý. Không dùng "Factkeep" công khai; không "built on Factkeep"; archive repo cũ có notice; rà câu chuyện đổi tên và CHANGELOG/migration. Legal cho biết cần tránh gì trong câu chữ công khai.
4. **Domain và handle:**
   - Mua `kepcove.com` (chính), `kepcove.dev` (docs/dev), `kepcove.io`, `kepcove.app`, `kepcove.org` (defensive, redirect về `.com`). Kiểm tra lại đúng tên tại registrar trước khi mua; không mua tên gần giống gây nhầm.
   - Giữ GitHub org `kepcove`; X `@kepcove`; LinkedIn company page; email `hello@`, `beta@`, `security@` (hoặc alias); Product Hunt/App Store nếu cần; package namespace `kepcove` trên crates/npm/PyPI/Homebrew (v0.4 chưa publish package nào; giữ tên trước nếu có ý định).
   - Bật 2FA; registrar lock; WHOIS privacy; auto-renew; thanh toán bằng thẻ/tài khoản của owner/legal entity; lưu biên nhận và ngày. Không dùng tài khoản cá nhân không kiểm soát.
   - **Không đăng gì lên domain mới trước 0.6.** Không park bằng logo/tagline; có thể để blank/redirect nội bộ.
5. **Nhãn hiệu:** nếu sạch, xin owner duyệt ngân sách và nộp đơn KEPCOVE (lớp 9/42, cân nhắc 35/41) theo tư vấn counsel. Không dùng "®" trước khi đăng ký; không dùng "™" nếu legal chưa hướng dẫn.
6. **Rà soát bề mặt công khai:** website copy, trang so sánh Notion (nếu đăng), privacy/terms, cookie/analytics, email marketing, hình ảnh/người mẫu, license font/ảnh/nhạc. Chưa cần cho 0.5 nhưng phải xong trước 0.6/0.7 tương ứng.
7. **Ghi nhận:** biên bản counsel; kết quả search; quyết định của owner; ngày; người. Không lưu thông tin bí mật vào repo công khai.

**Thực tế về thời hạn:** 3 ngày (01-04/01) không đủ cho một full trademark clearance và ý kiến pháp lý đầy đủ. Vì vậy:

- **Đến 04/01:** counsel đã nhận việc; đã có tra sơ bộ; domain/handle đã giữ; không có red flag rõ ràng; owner đã quyết ngân sách/chiến lược.
- **Đến 15/01:** có ý kiến legal bằng văn bản cho phép công khai, hoặc quyết định fallback tên C. Không công khai KEPCOVE trước đó.
- Nếu counsel cần thêm thời gian: **dời 0.6 public switch**, không giảm chuẩn. 0.5 vẫn phát hành low-key dưới tên cũ.

**Gate legal cho 0.6 (G-Legal):** có ý kiến bằng văn bản rằng KEPCOVE không bị chặn rõ ràng cho sản phẩm/dịch vụ dự kiến (hoặc owner chấp nhận rủi ro có văn bản sau khi nghe counsel); domain/handle chính đã giữ; câu chuyện đổi tên đã duyệt; kế hoạch nhãn hiệu đã chốt; không còn câu chữ công khai nào nhắc FactKeep ngoài allowlist.

### 3.4 Visual identity và asset P0

1. **Chốt direction (02/01):** warm archival + ledger; **symbol-only (không chữ cái)** đang khảo sát; palette lõi; serif display + sans UI; paper/ink/cove. Ghi rõ board là concept, không phải final. Tránh "beige + serif" generic: phải giữ hệ ledger (margin, source dot, receipts, approval seal). Đây là quyết định creative direction của owner/design, không phải bỏ phiếu.
2. **Brief P0 asset (sau khi chọn symbol):** wordmark final; symbol-only icon (không K) + chấm nguồn; lockups chính/compact/stacked/reversed/mono; favicon 16/32; app icon ICNS/PNG 1024; social avatars; OG mặc định 1200×630; GitHub social preview 1280×640; README hero; docs header; tagline/descriptor lockup; token sáng/tối; email header; mẫu slide đơn giản.
3. **Chọn font (05-08/01):** serif ứng viên (Source Serif 4, Newsreader, Literata, Spectral, EB Garamond hoặc khác) + sans UI (SF Pro trên Apple, ứng viên web Source Sans 3/IBM Plex Sans). Kiểm license web/app/logo/print; kiểm dấu tiếng Việt; thử ở 16px và display; tránh font mặc định AI startup. Không chốt nếu license chưa rõ.
4. **Vẽ và kiểm:** wordmark/icon ở 16/24/32/64/128/512/1024; nền Paper/Mist/Ink/Cove/Night; light/dark; one-color; in thử nếu có; đo contrast theo token; sửa Moss/Clay làm chữ nhỏ trên Paper (dùng Cove/Ink).
5. **QA:** design checklist ở brand book 8.11; kiểm dark, reduced motion, alt, favicon, truncation tên file, license; owner duyệt.
6. **Không dùng:** board làm logo; Georgia/Helvetica làm font cuối; concept board cũ; logo tạm "đại khái" trên bề mặt công khai. Nếu identity chưa xong, dời switch.
7. **Tiết chế chi tiêu:** chưa thuê chụp ảnh/quay phim lớn trước khi test thông điệp. 0.6 dùng UI thật + GIF ngắn + concept direction; 0.7 mới cần phim demo. `[assumption]` Ngân sách design/photo do owner quyết.

**Test người dùng 10-15 (05-10/01):**

- Mẫu: solo builder/AI adopter đã dùng agent hằng ngày (beachhead), 2-3 team lead, 2-3 agency/consultant. `[assumption]` Tuyển từ mạng lưới cộng đồng; không trả tiền để lấy câu trả lời thuận; ghi rõ nếu có quà cảm ơn.
- Trình tự: (a) cho xem tên + descriptor + demo 2-3 phút, chưa giải thích; (b) hỏi họ thấy đây là gì, cho ai, khác gì Notion/Obsidian/Paperclip, có tin không, có muốn thử không; (c) hỏi cảm giác bằng từ của họ (đối chiếu calm command); (d) cho xem hai phương án tagline/CTA, đo nhớ và hiểu; (e) cho xem hook "Your second brain has a team.", hỏi hiểu gì, có phản cảm không; (f) hỏi cái gì chưa tin/còn thiếu.
- Không hỏi dẫn dắt ("Bạn có thấy Kepcove là open-source agent workspace cho human + agent teams không?"). Ghi nguyên văn, ẩn danh; lưu trữ theo consent.
- **Quyết định:**
  - Nếu đa số hiểu sai là "app ghi chú cá nhân", không gắn được team/agent: sửa descriptor/visual/copy; nếu vẫn thất bại trước khi in, cân nhắc fallback C theo decision gate.
  - Nếu tagline/CTA không nhớ: đổi câu chữ, không nhất thiết đổi tên.
  - Nếu hook "Your second brain has a team." bị hiểu là "AI tự làm thay" hoặc phản cảm: không dùng; dùng "Bring your agents. Keep the facts." hoặc "Agents do the work. The facts stay kept."
  - Báo cáo trung thực: n, ai, câu hỏi, kết quả; không suy diễn quá mẫu nhỏ.

### 3.5 Rename rehearsal

**Mục đích:** biết chính xác phải đổi gì, đổi ở đâu, bao lâu, vỡ gì; chứng minh dữ liệu cũ mở được; có đường lùi. Không làm thay đổi bề mặt công khai trước 0.6.

**Môi trường:** nhánh/copy riêng (ví dụ `release/kepcove-0.6` hoặc fork nội bộ), dữ liệu thử từ tag `v0.4.0`: demo Fernhill, một vault Markdown/Git, một SQLite/server có spaces/agents/tasks. Không thử trên dữ liệu thật của người dùng nếu có.

**Phạm vi rehearsal (chi tiết §9):**

1. Repo/org/package/crate/asset release name; CI/release workflow; tag; version output.
2. CLI binary `kepcove`, alias `factkeep` (dự kiến chỉ trong 0.6), deprecation warning; command name; docs.
3. Env `KEPCOVE_*` + fallback `FACTKEEP_*`; precedence; warning.
4. Config/data: `.factkeep.toml` → `.kepcove.toml`; vault `factkeep.toml` → `kepcove.toml`; `.factkeep/` → `.kepcove/`; login folder; desktop data dir; **store format không đổi**; reserved keys `sys`/`_` giữ nguyên.
5. Desktop bundle: name, ID, data dir migration, notification permission, port; unsigned.
6. Skills/Claude Code plugin/MCP server name; `init --skills/--plugin`; marketplace name.
7. Deploy: systemd/launchd/Docker/Caddy; user/path; migration runbook.
8. Docs/site/links: current docs zero old name; migration page; redirects; allowlist lịch sử.
9. Rollback: backup → restore; old binary; old data; khi nào không rollback được.
10. Biên bản: lệnh, kết quả, ảnh chụp, version, người làm, ngày; lưu nội bộ.

**Ma trận test tối thiểu cho rehearsal:**

| # | Kịch bản | Kỳ vọng | Bằng chứng |
|---|---|---|---|
| R1 | Cài mới 0.6 trên máy sạch | `kepcove --version` đúng; `kepcove server new team` chạy; mở được; demo Fernhill | Log, ảnh |
| R2 | Nâng cấp vault v0.4 → 0.6 | Facts, versions, sources, links còn nguyên; backup được tạo trước; không rewrite ngoài config | Diff, test |
| R3 | Nâng cấp SQLite/server v0.4 → 0.6 | Spaces, keys/roles, tasks, agents, files còn; login works; backup | Log, test |
| R4 | Alias `factkeep` | Lệnh cũ chạy, in cảnh báo deprecation, trỏ cùng hành vi; env cũ được nhận | Output |
| R5 | `FACTKEEP_*` + `KEPCOVE_*` | Mới thắng cũ; cả hai cùng lúc có cảnh báo; không rò key vào log | Test |
| R6 | Config cũ/mới | Đọc `.factkeep.toml`/`factkeep.toml` cũ; ghi canonical mới; vault vẫn mở; không mất note | Diff |
| R7 | Desktop nâng cấp | App `Kepcove.app` mở; dữ liệu cũ được nhập; server cũ không chạy song song; thông báo; không mất space | Ảnh, log |
| R8 | Skills/plugin/MCP | Cài mới bằng `kepcove init --skills/--plugin`; MCP server name mới; tool prefix mới; hướng dẫn gỡ cái cũ | Log |
| R9 | Deploy | Service mới chạy; dữ liệu cũ chuyển được theo runbook; port/TLS; rollback | Log |
| R10 | Docs/links | Không link chết; old-name grep chỉ còn allowlist; migration page đúng | Báo cáo link |
| R11 | Release workflow | Asset name mới; app name/ID/version; checksum; `--version` output; tag | Artifact list |
| R12 | Rollback | Backup cũ phục hồi được; ghi rõ giới hạn (sau khi migrate config, binary cũ không mở config mới) | Test |

**Gate G-Rename (dùng cho 0.6):** R1-R12 đạt hoặc các lỗi còn lại được owner chấp nhận bằng văn bản; không mất dữ liệu; runbook và rollback đã thử; engineer/lead + checker xác nhận.

### 3.6 Internal comms và governance trong 0.5

- **Message House nội bộ:** (1) Sự thật: dự án đang chuẩn bị đổi tên công khai sang Kepcove; sản phẩm và dữ liệu không đổi; (2) Lý do: Factkeep trùng tên/tổ chức/sản phẩm khác; tên mới sạch hơn, phù hợp open-source workspace; (3) Việc cần làm: không tạo tài liệu/asset Factkeep mới; không đăng; chuyển câu hỏi cho product-owner; (4) Thời gian: switch 18/01 nếu gate đạt; (5) Không nói: ngày chưa chốt, tên chưa legal duyệt, chi tiết legal, cam kết tính năng 0.6.
- **Danh sách người cần biết:** owner, lead/engineer, design, product-owner, checker, cộng tác viên đang hoạt động, design partner/private beta contact, bất kỳ ai đã clone/contact (kiểm tra; research nói repo 0 sao, chưa package, nhưng phải xác nhận thực tế).
- **Đóng băng:** từ 02/01 không tạo logo, slide, banner, bài đăng, tài liệu bán hàng mới mang Factkeep. Không đổi tên bề mặt công khai. Không tạo tài khoản mới bằng Factkeep. Giữ nguyên repo/site cũ cho đến switch. Không xóa lịch sử.
- **Kênh nội bộ:** một tài liệu điều phối (decision log + trạng thái gate + claim register + danh sách việc); một kênh chat cho khẩn cấp; một người phát ngôn nội bộ (product-owner); owner là người quyết.
- **Không rò rỉ:** không đăng teaser, không đổi bio/handle công khai, không mua quảng cáo, không gửi email hàng loạt trước 0.6. Domain mới để trống. Không trả lời báo chí/cộng đồng về tên mới trước 0.6; câu trả lời mặc định: "We have no announcement to make today."
- **Liên hệ design partner/private beta:** sau khi có legal clearance (dự kiến 15-16/01), gửi thư cá nhân, không hàng loạt, nêu rõ ngày switch + quyền lợi beta + điều kiện bảo mật nếu có. Không dùng old name trong email công khai; nếu họ biết tên cũ, có thể thảo luận riêng.
- **Quyền xuất bản:** owner + người được chỉ định; 2FA; không chia sẻ mật khẩu; xem §12.
- **Test & lưu trữ:** danh sách người tham gia, consent, biên bản ẩn danh; không đăng thông tin cá nhân.

### 3.7 Ngày phát hành 0.5 (04/01/2027)

- Mục tiêu: ổn định 0.4, verify xanh, fix/perf/bảo mật nhỏ; **không có feature người dùng mới**; không launch.
- Release notes 0.5: nói đúng cái đã sửa/thêm; không nhắc đổi tên; không dùng "Kepcove" công khai; nếu release notes nằm trên repo cũ, vẫn chỉ là bản low-key. Tránh tạo tài liệu marketing mới.
- 0.5 là mốc để chạy G0.5 và bàn giao cho 0.6. Nếu 0.5 trượt nhẹ, vẫn có thể tiếp tục chuẩn bị rename song song; nhưng gate 0.5 phải đạt trước khi switch.
- Nếu owner muốn đổi tên sớm hơn 0.6: không theo kế hoạch này; cần quyết định mới và ít nhất các gate legal/identity/rename phải đạt.

### 3.8 Lịch từng ngày 01-04/01 (đề xuất)

| Ngày | Việc chính | Người |
|---|---|---|
| **Thứ Sáu 01/01** | Họp kickoff owner: chốt A', ngân sách legal/domain, người liên hệ counsel, ngày. Liên hệ counsel; mua domain/handle; bắt đầu brand book/claim register; review board; engineer bắt đầu map rename; soạn thông báo nội bộ | Owner, product-owner, lead/engineer, design |
| **Thứ Bảy 02/01** | Tra sơ bộ; hoàn tất domain/handle + 2FA; chốt creative direction; giao brief P0 asset; gửi thông báo nội bộ + đóng băng; lên danh sách test; rehearsal map | Owner, design, engineer, product-owner |
| **Chủ Nhật 03/01** | Chạy rehearsal R1-R12 bản đầu; draft asset P0; hoàn tất 0.5 verify/release notes; theo counsel; chuẩn bị G0.5 | Engineer, design, product-owner |
| **Thứ Hai 04/01** | Phát hành 0.5 low-key; họp G0.5; xác nhận kế hoạch 0.6 (legal 15/01, identity 14/01, rehearsal 14/01); tiếp tục sản xuất; **không công khai tên mới** | Owner, lead, toàn bộ |

*Lưu ý: lịch này rất chặt; nếu 01/01 mất buổi sáng cho quyết định owner thì các mốc 02-04/01 co lại. Việc không đạt trong 3 ngày không được "cho qua": chuyển thành điều kiện trước 15/01 hoặc dời 0.6.*

### 3.9 Gate G0.5 checklist

- [ ] Owner chốt A' (Kepcove only; rút Factkeep; đổi repo/CLI/package; alias tạm; archive repo cũ) và ghi decision log.
- [ ] Counsel đã nhận việc; có tra sơ bộ KEPCOVE + FactKeep; chưa có red flag rõ ràng; kế hoạch ý kiến trước 15/01.
- [ ] Domain `.com` và ít nhất `.dev`, `.io`, `.app`, `.org` đã mua/giữ; GitHub org, X, email chính đã giữ; 2FA; biên nhận.
- [ ] Creative direction chốt (warm archival + ledger; symbol-only không chữ cái; palette); brief P0 asset đã giao; font/license đang kiểm.
- [ ] Rename rehearsal bản đầu đã chạy; R1-R12 có kết quả; vấn đề mở được ghi rõ; fix đến 14/01.
- [ ] Message House nội bộ đã gửi; đóng băng asset Factkeep mới; danh sách người cần biết; người phát ngôn.
- [ ] Claim register v0; brand book v0.1; rollout v0.1; test plan 10-15; consent/lưu trữ.
- [ ] 0.5 verify xanh; release notes nêu đúng; không có feature mới; không claim đổi tên.
- [ ] Không có rò rỉ công khai; không có thay đổi bề mặt công khai.
- [ ] Owner xác nhận tiếp tục 0.6.

## 4. Phase 0.6: chuyển công khai sang Kepcove (18/01/2027)

### 4.1 Mục tiêu

Đưa toàn bộ bề mặt công khai sang Kepcove **một lần, sạch, có thể kiểm tra**, kèm private beta và data migration; không phải public launch. Đây là "im lặng mà chắc": repo, CLI, package, desktop, docs, site, social, email đổi tên; người dùng cũ (nếu có) được hướng dẫn; người mới thấy sản phẩm thật và giới hạn thật.

### 4.2 Cấu trúc hai cửa

0.6 có **hai nhóm gate độc lập**:

- **G-Rename (bắt buộc để công khai Kepcove):** legal/domain + identity + rehearsal + comms + website. Nếu trượt: không switch.
- **G-Product-0.6 (kiểm soát claim và phạm vi beta):** release notes + verify + tính năng 0.6 thực sự ship + gate private beta. Nếu trượt: **vẫn có thể switch**, nhưng chỉ claim v0.4; bỏ section tính năng chưa ship; beta có thể dời/mở hạn chế hơn.

Lý do tách: không để tính năng trượt kéo dài tên cũ, và không để áp lực ngày đẩy tên chưa legal/identity ra công khai.

### 4.3 Gate chi tiết

| Gate | Tiêu chí đạt | Người xác nhận | Bằng chứng | Nếu trượt |
|---|---|---|---|---|
| **G-Legal** | Ý kiến legal bằng văn bản cho phép công khai KEPCOVE (hoặc owner chấp nhận rủi ro có văn bản sau khi nghe counsel); domain/handle chính; câu chuyện đổi tên + migration/archive đã duyệt; không còn câu công khai nhắc FactKeep ngoài allowlist | Legal + owner | Memo/email; biên nhận domain; bản duyệt | Dời switch; fallback C nếu bị chặn |
| **G-Identity** | Wordmark/icon/favicon/app icon/lockups/tokens/fonts đã duyệt; QA contrast/light/dark/a11y; asset P0 đủ; brand book v0.2 | Owner + design | Asset list; QA checklist | Dời switch; không dùng logo tạm |
| **G-Rename** | Rehearsal R1-R12 đạt; data migration chứng minh; alias; rollback; release workflow; docs/migration | Engineer/lead + checker | Báo cáo rehearsal; log | Dời switch; fix |
| **G-Product-0.6** | 0.6 release notes + tag + verify; release claim sheet; beta readiness (10 design partner, Quality, no P0) theo release plan; hoặc xác nhận chỉ claim v0.4 | Engineering + product-owner | Release notes; claim sheet; test | Bỏ claim/feature chưa ship; private beta dời |
| **G-Comms** | Thông báo đổi tên (legal duyệt); email beta; social copy; FAQ/câu trả lời; người trả lời; support; status; trực 48h | Product-owner + owner | Copy duyệt; danh sách; lịch trực | Switch quiet, hoãn thông báo |
| **G-Website** | Site/docs/limits/migration/security/trust đúng version; link; redirects; favicon/OG; analytics consent; privacy/terms; a11y/dark; mobile | Product-owner + engineer + legal | Checklist website; link check; a11y report | Dời/hoãn site |
| **G-Support** | Install docs; known issues; migration support; feedback kênh; backup nhắc; câu trả lời cho câu hỏi thường gặp; không hứa 24/7 nếu chưa có | Product-owner + engineer | Docs; FAQ; kênh | Bổ sung trước switch |

### 4.4 Lịch trước switch (04/01 → 18/01)

| Ngày | Việc | Người | Đầu ra |
|---|---|---|---|
| 04/01 | G0.5; legal sơ bộ; brief P0; rehearsal plan; claim register v0 | Owner/lead/product-owner | G0.5 đạt; việc mở |
| 05-08/01 | Sản xuất wordmark/icon/tokens; chọn font/license; legal full search; sửa rename; test 10-15 bắt đầu; viết website copy + migration guide | Design, engineer, legal, product-owner | Asset nháp; search; test notes; copy |
| 09-10/01 | Design review; chốt lockups; QA contrast; test tiếp; rehearsal vòng 2; legal theo; dự thảo thông báo đổi tên/FAQ | Design, product-owner, engineer | Asset gần cuối; draft comms; rehearsal report |
| 11-12/01 | Ý kiến legal; owner quyết các điểm mở (D1-D16); release candidate 0.6; legal review site/so sánh/thông báo; chốt migration/archive; hoàn tất test | Owner, legal, lead, product-owner | Quyết định; release candidate; copy duyệt |
| 13-14/01 | Chạy rehearsal full; build release; asset P0 cuối; email/social; danh sách beta; support/FAQ; rollback test; brand book v0.2 | Engineer, design, product-owner | Báo cáo; asset; email; kế hoạch trực |
| **15/01** | **Go/No-Go #1** (legal, identity, rename, comms). Nếu no-go: chốt ngày mới, không công khai | Owner (chủ trì), legal, product-owner, lead, design | Biên bản go/no-go |
| 16/01 | Content freeze; link check; QA a11y/dark/mobile; owner sign-off cuối; chuẩn bị DNS | Product-owner, engineer, design | Freeze checklist |
| 17/01 | Dry run switch; backup dữ liệu demo; kiểm tra tài khoản/2FA/quyền; xác nhận người trực; ngủ sớm | Engineer, product-owner | Dry-run report |
| **18/01** | **Switch day**; 0.6 release (nếu gate sản phẩm đạt); private beta invite; monitoring | Tất cả | Switch hoàn tất; báo cáo ngày |
| 19/01-01/02 | Monitoring 48h/7 ngày/2 tuần; sửa lỗi; retro; brand book v0.3; claim register; chuyển sang 0.7 | Product-owner, engineer | Báo cáo; bài học |

**Quy tắc:** nếu 15/01 no-go vì legal/identity/rename, các việc nội bộ tiếp tục nhưng **không một bề mặt công khai nào đổi sang Kepcove**. Nếu 15/01 go nhưng 16-17/01 phát hiện lỗi nghiêm trọng (dữ liệu, bảo mật, link, pháp lý), owner hoãn ngay; không "cố cho kịp".

### 4.5 Switch-day runbook (18/01/2027)

**Nguyên tắc:** thứ tự từ nguồn (repo, package) ra ngoài (site, social); mỗi bước có người kiểm và rollback; không làm hai việc gây rối cùng lúc; không xóa gì; mọi thay đổi được ghi.

| Bước | Thời điểm | Việc | Người | Kiểm tra | Rollback / lưu ý |
|---|---|---|---|---|---|
| 0 | T-24h (17/01) | Backup demo + store thử; snapshot repo cũ; kiểm tra quyền org; chuẩn bị asset release/checksum; email test; social đăng nhập được | Engineer + product-owner | Danh sách asset; backup mở được | Không xóa backup; khóa tài khoản |
| 1 | T-0 | Owner xác nhận go; mở kênh sự cố; ghi giờ bắt đầu | Owner | Tin nhắn go | Dừng ngay nếu có bất thường |
| 2 | T+0..15' | GitHub: tạo/kiểm org `kepcove`; transfer/rename repo; sửa description/homepage/topics; cập nhật README; bật security; đặt social preview; archive repo cũ/banner; kiểm redirect | Engineer | `github.com/kepcove/kepcove`; link cũ; archive; quyền | Nếu transfer lỗi: giữ nguyên, dùng phương án tạo repo mới; không xóa repo cũ (xem §9.3) |
| 3 | T+15..35' | CLI/package/release: build asset mới; tag v0.6.0 (nếu release); publish release; checksum; kiểm `kepcove --version`; cài thử trên môi trường sạch; alias `factkeep`; xác nhận asset cũ vẫn còn | Engineer/lead | Log cài; version; hash | Nếu lỗi: ẩn release mới, sửa, phát hành lại; không xóa bản cũ |
| 4 | T+35..50' | Desktop: đóng gói `Kepcove.app`; bundle ID; migration data; kiểm unsigned note; upload zip; kiểm app mở + dữ liệu | Engineer | App mở; dữ liệu; Info.plist | Không bắt buộc cho switch nếu chưa kịp; có thể phát hành sau nhưng không để link app cũ trên site |
| 5 | T+50..80' | Website/docs: deploy `kepcove.com`, docs; canonical; sitemap/robots; favicon/OG; 404; redirect; limits/migration/security/privacy/terms; analytics consent; QA light/dark/a11y/mobile; link checker | Engineer + product-owner | Checklist website; link check | Nếu site lỗi: giữ maintenance/rollback bản trước; không đẩy lỗi |
| 6 | T+80..95' | Plugin/skills/MCP: cập nhật `.claude-plugin/marketplace.json`, `packages/claude-code/.mcp.json`, tên skill; test cài mới; hướng dẫn gỡ bản cũ; docs | Engineer | Cài thử; tên server/tool | Giữ hướng dẫn bản cũ; không xóa repo cũ |
| 7 | T+95..110' | Social/email: avatar/banner/bio/link cho X, LinkedIn, GitHub; kiểm SPF/DKIM/DMARC; gửi beta email; đăng thông báo đổi tên đã legal duyệt; **không Show HN/PH** | Product-owner + owner | Link; email test; social live | Có thể hoãn social 24h nếu cần; email đã duyệt mới gửi |
| 8 | T+110..120' | Monitoring: mở site/app/repo trong ẩn danh; kiểm link; kiểm download; kiểm install; kiểm form; ghi lỗi; xác nhận hoàn tất | Product-owner + engineer | Ảnh/log; danh sách lỗi | Hotfix hoặc rollback theo §14 |
| 9 | T+2h, T+24h, T+72h | Kiểm redirect cũ; SEO/index; lỗi người dùng; migration; phản hồi; sửa; báo cáo | Product-owner + engineer | Báo cáo ngày | Nếu sự cố dữ liệu: dừng, khôi phục backup, thông báo |

**Thứ tự ưu tiên nếu thiếu thời gian:** legal/identity/rename/data là bắt buộc; website/repo/CLI/docs là lõi; desktop/plugin/social/email có thể trượt trong ngày nhưng không được để bề mặt cũ (Factkeep) công khai thay cho bề mặt mới ở kênh chính; nếu chưa thể đổi một kênh, gỡ link/tạm ẩn kênh đó thay vì để hai brand.

### 4.6 Thông báo đổi tên và private beta (0.6)

- **Bản chất:** đây là thông báo đổi tên + mời private beta, **không phải public launch**. Không gọi "launch", không Show HN/Product Hunt, không mời báo chí, không mua quảng cáo. (Public beta ở 0.7.)
- **Thông điệp:** "Kepcove is the new name of this project. Same product, same facts, same files. We chose a name that belongs to this project alone. The repository, the command, the packages and the docs are now Kepcove. Old repository links redirect; the old repository is archived. The migration guide explains what to do." (Legal chốt câu chữ; xem brand book 10.8.)
- **Không nhắc:** "built on Factkeep"; FactKeep Limited/factkeep.io; tên cũ trong hero; lý do pháp lý chi tiết; lời hứa 0.7; "better answers"; "autonomous".
- **Private beta:** 20-30 người được mời (design partner/early contact). Nêu rõ tính năng 0.6 nào đã ship, cái gì chưa; backup/limits; kênh feedback; quyền riêng tư (mọi người trong space đọc được; chưa mã hóa). Không gọi là "GA" hay "production-ready".
- **Kênh:** GitHub release + README; site/blog; email mời beta; X/LinkedIn ngắn; doc migration; cộng đồng chỉ khi được owner duyệt. Không crosspost nhiều nơi gây cảm giác launch lớn.
- **Nếu 0.6 feature trượt:** thông báo chỉ nói đổi tên + v0.4 capability + beta mời; không có section "sources/agents" nếu chưa ship. Có thể hoãn beta email, nhưng public surfaces vẫn là Kepcove.
- **Nếu legal yêu cầu không nêu tên cũ:** câu chuyện vẫn dùng "a name that belongs to this project alone"; migration guide dùng "earlier version" thay tên cũ; alias/legacy vẫn hoạt động kỹ thuật; ghi rõ với người dùng cũ qua kênh riêng nếu cần.

### 4.7 Sau switch: 48 giờ, 7 ngày, 2 tuần

- **48h:** trực người; kiểm link/redirect/download/install; kiểm email/social; ghi lỗi; hotfix; xác nhận không có bề mặt công khai nào còn Factkeep ngoài allowlist; kiểm dữ liệu migration từ người dùng thật nếu có.
- **7 ngày:** retro nội bộ; cập nhật brand book v0.3; claim register; sửa FAQ/docs; theo dõi phản hồi; kiểm SEO (tên cũ/tên mới); kiểm route cũ; báo owner.
- **2 tuần:** lên kế hoạch 0.7; chuẩn bị public beta; hoàn tất archive dọn dẹp; xác nhận alias hoạt động đến hết 0.6; nhắc người dùng cập nhật trước khi alias gỡ ở 0.7.
- **Tiêu chí thành công 0.6:** switch hoàn tất không sự cố dữ liệu; link cũ hoạt động/redirect; không có claim vượt version; beta invitations gửi; không có "built on Factkeep"; owner/legal hài lòng với câu chữ; ít nhất một lượt feedback từ beta được ghi nhận.

## 5. Phase 0.7: public beta (01/02/2027)

### 5.1 Mục tiêu và gate

**Mục tiêu sản phẩm (theo release plan):** "Agent teams at work": writer/builder agents, plan-before-work, talk-to-agents-anywhere, team kits, run playbooks, accept-by-mandate, real agent E2E. **Public beta.**

**Gate G0.7 (theo release plan, chưa chốt thay đổi):**

- 20-30 beta active; >=40% activation (source + agent + approved output trong 24h/7 ngày); >=20% W4.
- 5 team pilot; **3 case study thật** (có consent, số liệu thật; nếu chưa có thì gate chưa đạt, không bịa).
- Real agent E2E (không phải script giả); Quality 8/10 ở journey chính; no P0; công khai beta đúng mức.

**Việc thương hiệu:**

- Campaign đầy đủ đầu tiên; chuyển từ "tên mới" sang "công việc thật, bằng chứng thật".
- Ra mắt câu chuyện agent team: người đặt mục tiêu; agent lập kế hoạch, hỏi, làm, bàn giao; người duyệt; receipts còn lại.
- Dùng hook **"Your second brain has a team."** nếu test 0.5 đạt; nếu không, dùng **"Bring your agents. Keep the facts."** / **"Agents do the work. The facts stay kept."**
- Dùng dòng **"Where agent teams work. Under human watch."** làm headline campaign/web (đã có trong README v0.4.0; phù hợp nhất từ 0.7 vì có real agent E2E).
- Tăng cường bằng chứng: demo thật, beta feedback có consent, docs, so sánh trung thực; **chưa gọi GA**.

### 5.2 Kiến trúc thông điệp cho 0.7

| Vai trò | Câu | Dùng ở đâu |
|---|---|---|
| Descriptor | Open-source agent workspace for human + agent teams. | Nav/footer/boilerplate lần đầu |
| Tagline chính | Facts your team and its agents can act on. | Hero, cuối bài, slide |
| CTA | Bring your agents. Keep the facts. | Nút, cuối bài, email, launch |
| Headline campaign | Where agent teams work. Under human watch. | Hero campaign/launch; phù hợp nhất khi real agent E2E đạt |
| Campaign hook | Your second brain has a team. | Social/launch film, sau test |
| Tagline thứ ba | Agents do the work. The facts stay kept. | Launch post, social proof |
| Brand line | Knowledge that keeps its word. | Brand film/cuối bài; không thay tagline chính |
| Bằng chứng | Fact ledger; agents propose; people approve; own files; open source | Mọi bài; kèm giới hạn |

**Không xếp chồng tất cả:** website hero dùng descriptor + tagline + CTA + dòng phụ; social dùng một hook/ý; không nhồi 5 câu vào một màn hình.

**Ý tưởng campaign nội bộ:** "A team, not a chatbot." Dùng làm brief cho design/copy; nếu dùng công khai, tránh chế giễu chat tool nói chung; tốt nhất nói cái mình làm: "Agents that plan, ask and hand in. People who say yes." "A team, not a chatbot" có thể dùng như tiêu đề bài viết/launch post, không phải tagline vĩnh viễn.

### 5.3 Hero workflow và demo

**Chọn một workflow chính cho 0.7** (từ positioning, phải chạy thật):

- **"The weekly tend" (solo):** sources (folder/RSS) vào → researcher đề xuất facts có quote → writer viết brief → tasks → người duyệt → output + stale. Phù hợp beachhead.
- **"Research to brief" (team/agency):** nhiều nguồn → researcher tách claim → writer soạn → editor/người kiểm → duyệt → brief. Phù hợp chứng minh nhiều agent + người duyệt.
- **"Client brain" (team):** import tài liệu khách → agent giữ fact ledger, tạo brief/task → account lead duyệt → audit. Chỉ dùng khi có design partner thật.

**Quy tắc demo:**

- Dùng bản build thật; agent thật; không dùng script giả danh agent. Nếu quay nhiều lần, không ghép để trông như một lần chạy liền mạch nếu không phải; ghi rõ nếu có dựng.
- Không chỉnh UI để trông giống hơn; không giấu lỗi; không cắt bỏ bước người duyệt; không đẩy nhanh đồng hồ giả.
- Fernhill is invented; ghi rõ bằng chữ trên hình/đầu video/mô tả.
- Có caption/transcript; bản tĩnh cho reduced motion; tiếng Anh (hoặc phụ đề nếu cần); không nhạc át lời.
- Không đưa số liệu chưa công bố, khách hàng chưa xin phép, hay tính năng chưa ship vào demo.
- Kết thúc bằng CTA + link limits; nếu dùng hook, dùng đúng câu đã test.

**Bộ phim/demo cho 0.7:** phim 90 giây (social/hero), walkthrough 3 phút (product tour), GIF ngắn cho README/docs. Sản xuất sau khi 0.7 release candidate chạy ổn định; không quay trước khi tính năng đã ship. `[assumption]` Chi phí do owner duyệt; có thể dùng screen recording + người thật đọc thoại (founder) thay vì quay phim đắt tiền.

### 5.4 Kênh, nội dung và lịch

**Kênh chính (theo thứ tự ưu tiên):**

1. **GitHub/repo + docs:** release notes, quickstart, limits, demo GIF; nguồn cho mọi kênh.
2. **Website + blog:** hero mới, workflow, so sánh, launch post.
3. **Hacker News (Show HN):** chỉ khi gate đạt; dùng bản nháp ở brand book 10.2; tài khoản thật; khai báo; trả lời trong ngày; không nhờ vote.
4. **Product Hunt:** chỉ khi gate đạt; gallery/description đúng; không mua upvote; chuẩn bị comment; chọn ngày sau khi owner duyệt; có thể lệch 1-2 ngày so với HN/PH để đội trả lời được.
5. **X + LinkedIn:** thread/single; founder voice; một ý mỗi post; dẫn link; trả lời câu hỏi; không mua engagement.
6. **Email:** beta list/design partner; người đã đồng ý; unsubscribe; không mua list.
7. **Reddit:** chỉ sau khi đọc luật từng sub; tham gia trước; chia sẻ hữu ích; khai báo affiliation; không crosspost spam.
8. **Newsletter/podcast/YouTube:** mời sau khi demo thật; gửi trước limits; không hứa "better answers".
9. **Agency/consultant partners:** thư cá nhân; pilot; không đại chúng.

**Nội dung cần có:**

- Launch post (Show HN) + 3 bài blog: "Your agent team has a memory problem. It's called trust." / "Why we built a fact ledger for agent teams." / "Open-source Notion Agent is the wrong question." (Tiêu đề là đề xuất; nội dung phải có bằng chứng thật, không nói xấu đối thủ.)
- Trang so sánh: Notion Agents, Paperclip, Qotion, Alook, Busabase, AppFlowy, Palimpsest, Obsidian (chỉ khi nghiên cứu cập nhật + legal review).
- 1 demo film 90 giây, 1 walkthrough 3 phút, 2-3 GIF; ảnh chụp UI light/dark.
- 1 template/playbook mẫu (team wiki/data-to-report kit nếu đã ship; ghi rõ).
- FAQ: "Is this a Notion clone?" "Does an agent approve?" "Is my data private?" "Does it work with my agent?" "What does it not do?" "Is there a cloud?"
- Docs quickstart 5 phút (chỉ hứa 5 phút nếu thử được với người mới).

**Lịch đề xuất (T-14 → T+30; điều chỉnh theo gate):**

| Thời gian | Việc | Người |
|---|---|---|
| 18-22/01 | Chốt claim sheet 0.7 (chờ release); chọn hero workflow; brief film/demo; thu feedback beta; xin phép quote/case study thật | Product-owner, GTM, owner |
| 25-29/01 | Quay demo; viết launch post/thread/LinkedIn/email; cập nhật website; legal review so sánh; duyệt asset; chuẩn bị FAQ/support | GTM, design, legal, product-owner |
| 30-31/01 | Freeze nội dung; kiểm link/version; dry-run; danh sách trả lời; xác nhận owner; không rò rỉ trước | Product-owner, owner |
| **01/02** | Release 0.7 nếu gate; cập nhật site/docs; Show HN (nếu duyệt); X/LinkedIn; email; trực trả lời | Tất cả |
| 02-03/02 | Product Hunt (nếu duyệt); Reddit (nếu duyệt); trả lời; không spam; ghi nhận phản hồi | GTM, product-owner |
| 04-08/02 | Tổng hợp tuần 1; sửa lỗi; claim audit; phản hồi báo chí/community; không đổi định vị giữa sóng | Product-owner, engineer |
| 09/02-01/03 | Nội dung tiếp; case study thật; tuyển design partner/team pilot; chuẩn bị 0.8 | GTM, owner |

*Ngày Product Hunt/HN có thể lệch; 01/02 là Thứ Hai; owner/GTM chốt lịch kênh để đội trả lời được. Không đăng nếu gate chưa đạt.*

### 5.5 Đo lường và brand health ở 0.7

- **Sản phẩm:** activation, W4, WVO/team/tuần, team pilot, case study, lỗi; theo North Star **Weekly Verified Outputs (WVO)**; không lấy GitHub stars/HN points làm North Star.
- **Thương hiệu:** sau 2-4 tuần, hỏi 10-15 người mới (không phải beta) xem họ hiểu "Kepcove" là gì, khác Notion/Obsidian ở đâu; đo nhớ tagline/hook; ghi lại; không suy diễn từ mẫu nhỏ.
- **Claim audit:** sau launch, kiểm lại mọi bài đăng/asset xem có câu nào vượt version hoặc thiếu giới hạn; sửa.
- **Ngưỡng thành công:** gate 0.7 đạt; không có sự cố bảo mật/dữ liệu; không có case study bịa; phản hồi tiêu cực được trả lời; không bị gắn nhãn "AI hype" vì phóng đại.

### 5.6 Rủi ro và kịch bản trả lời 0.7

| Rủi ro | Dấu hiệu | Cách xử lý |
|---|---|---|
| HN/Reddit chỉ trích "another AI wrapper", "Notion clone" | Comment đầu | Trả lời cụ thể bằng fact ledger, approval, own files, demo; thừa nhận cái chưa có; không tranh cãi; không xóa critics |
| Kỳ vọng "autonomous company" | Hỏi "agents tự làm hết à?" | Nói rõ: agent đề xuất, người duyệt; mandate giới hạn; không hứa tự động toàn bộ |
| Agent viết sai trong demo | Bug/lỗi rõ | Cho thấy cách sửa/duyệt/từ chối; không giấu; nêu limits; nếu lỗi nghiêm trọng, dừng launch |
| Chi phí/token ngoài dự kiến | Phản hồi beta | Nói rõ BYO model/agent, chi phí ở đâu; không "credit casino"; cung cấp cách theo dõi chi phí nếu có |
| Quá tải support | Nhiều câu hỏi | FAQ, docs, trực, cắt kênh; không mở thêm kênh khi chưa trả lời được |
| Multi-agent fail (40-60% theo IEEE) | Demo thất bại | Không hứa 100%; nói rõ giới hạn; hướng dẫn kiểm tra; thu feedback |
| Case study chưa thật | Áp lực kịp gate | Không bịa; dùng beta quote có consent (nếu đủ) hoặc dời gate/campaign; owner quyết |
| Rò rỉ trước ngày | Post lạ | Không đăng sớm; nếu có, đẩy ngày hoặc chấp nhận; không "đu trend" |

### 5.7 Gate G0.7 brand checklist

- [ ] Claim sheet 0.7 + claim register; release notes/tag/verify; beta label rõ; chưa gọi GA.
- [ ] Real agent E2E đã kiểm; demo dùng bản thật; Fernhill invented; caption/transcript/reduced motion.
- [ ] Website/hero/launch copy đúng version; tagline/CTA/hook đúng; dòng phụ README dùng đúng chỗ.
- [ ] Hook đã test và có kết quả; nếu không đạt, dùng phương án thay đã duyệt.
- [ ] Case study/quote thật có consent; không có "trusted by", logo chưa xin phép, số liệu chưa kiểm.
- [ ] So sánh đối thủ cập nhật + legal review; không dùng "cloned"; không dìm.
- [ ] Show HN/PH/Reddit có người trả lời; owner duyệt từng kênh; luật nền tảng được đọc.
- [ ] Support rota; FAQ; status; rollback nếu lỗi nghiêm trọng.
- [ ] Đo lường baseline; consent/analytics; không gửi nội dung người dùng.
- [ ] Owner sign-off cuối; không push/publish nếu chưa có lời.

## 6. Phase 0.8: team beta (15/02/2027 hoặc 22/02/2027)

### 6.1 Mục tiêu, scope và ngày (D8)

**Mục tiêu sản phẩm (theo release plan, Phương án B):** "Apps, plugins & collaboration": scripts in a box; apps/actions; share plugins; Git/Claude/REST sources; measure/cost; audit/cost; team beta; bắt đầu thu tiền nếu owner duyệt.

**Không có ở 0.8:** tree/rights/search/index (`keep-one-tree`, `describe-one-interface`, `save-the-index`, `find-and-explore`) đã dời sang 0.9; SSO/SAML/SCIM; encryption at rest/E2E; private spaces/page-level privacy; app store payments; mobile full app. Không kể tree/search/index trong copy 0.8.

**Ngày (D8):** 15/02/2027 nếu đủ 7-8 makers hoặc cắt bớt P0; nếu không, **22/02/2027**. Release plan đã ghi 0.8 cần 3 tuần hoặc 7-8 makers. Brand campaign phải có hai nhánh lịch; không đặt cọc báo chí/sự kiện cho 15/02 trước khi owner chốt D8.

**Gate G0.8 (theo release plan):** 10+ trả/cam kết; 5 team pilot; 3 case study thật; scripts/apps an toàn (cases, limits, no escape); share plugins mà một người hiểu được; sources Git/Claude/REST E2E; audit/cost; Quality 8/10; no P0; 30-50% pilot chuyển paid. **Team beta; không gọi 1.0; không gọi enterprise-ready.**

### 6.2 Việc thương hiệu

- **Định vị team/agency:** "Turn knowledge into tools."; "Any agent welcome. Only people approve."; "Bring your agents. Keep the facts." Kể câu chuyện đội: khách hàng/agency giao việc cho agent, review, audit, chi phí; dùng case study thật, có consent, nêu rõ version/date/scope.
- **Bắt đầu thu tiền (nếu owner duyệt):** trang giá/packaging rõ ràng, minh bạch; không "credit casino"; không markup token; BYO model/agent; không giảm giá giả tạo/khan hiếm giả; nêu rõ open-source self-host free vs managed/paid; nêu rõ cloud chưa có nếu chưa duyệt.
- **Plugin/community:** quy ước tên plugin ("Kepcove plugin for X" hoặc "X for Kepcove") và badge "Works with Kepcove"; không dùng logo Kepcove làm logo plugin; không ngụ ý chứng thực; hướng dẫn bảo mật/supply chain; public directory chỉ khi owner quyết; chưa có paid marketplace.
- **Trang dữ liệu/bảo mật cho team:** vẫn phải nói rõ 0.8 chưa có SSO/encryption/private spaces; mọi thành viên space đọc được; dùng space riêng cho việc riêng; đây là điểm dễ mất niềm tin nếu business team giả định có phân quyền chi tiết.
- **Partner/agency:** one-pager, pilot 3-5 seat, hỗ trợ triển khai; không hứa SLA/24/7 nếu chưa có; không white-label khi chưa có chính sách.

### 6.3 Kênh, nội dung, lịch

- **Kênh:** founder-led sales + email cá nhân; LinkedIn (team/agency); case study trên blog; docs cho developer; X ngắn; cộng đồng plugin; đối tác agency. Không chạy ads rộng ở 0.8.
- **Nội dung:** 1-2 case study thật (nếu có); bài "Turn knowledge into tools"; hướng dẫn xây app/plugin; chính sách plugin; trang giá; FAQ team (permissions, data, backup, audit, chi phí); demo team.
- **Lịch:** T-14 (từ 01/02 nếu 0.8 15/02; hoặc 08/02 nếu 0.8 22/02): chốt case study/pilot/giá; T-7: asset/copy/legal; T-1: freeze; ngày release: ra mắt team beta; T+7: retro; T+30: đo chuyển paid.
- **Không làm:** hứa SSO/encryption/page-level privacy cho enterprise; gọi "GA"; dùng customer logo chưa xin phép; đăng giá trước khi owner chốt; giảm giá khan hiếm; nói "thay thế Notion" hay "thay thế Paperclip".

### 6.4 Gate G0.8 brand checklist

- [ ] Claim sheet 0.8 đúng scope (không tree/search/index); release notes/tag/verify; beta label.
- [ ] Pricing/packaging được owner duyệt; đúng số, đúng điều kiện; có FAQ hủy/ hoàn tiền nếu có; không credit casino.
- [ ] Case study thật, có consent, nêu version/date/scope; không có "case study" ghép; test/lỗi không giấu.
- [ ] Trang bảo mật/dữ liệu nói rõ giới hạn 0.8; không ngụ ý enterprise-ready.
- [ ] Plugin/partner guideline + badge; xin phép dùng logo; không dùng logo làm tên plugin.
- [ ] Owner duyệt campaign/giá/kênh; pháp lý (privacy/terms/DPA nếu thu tiền); thuế/hóa đơn nếu bán (owner).
- [ ] Support/FAQ cho pilot; phản hồi; đo NPS/activation/WVO; không bịa chỉ số.

## 7. Phase 0.9: RC, security, scale & enterprise (01/04/2027)

### 7.1 Mục tiêu và scope (cập nhật 01/01/2027)

**Mục tiêu:** "Trust it with the important stuff." Đây là **RC**; theo đề xuất Gate-first, 0.9 RC 01/04/2027 là **bản ổn định cho người dùng**; GA 1.0 là mốc sau khi bằng chứng ecosystem 6 tháng đủ (D11).

**Scope dự kiến `[planned]`:**

- **Tree/rights/search/index:** `keep-one-tree` bước 1-8 (hoặc 5-8 nếu 1-4 xong sớm), `describe-one-interface`, `save-the-index`, `find-and-explore`; sửa hai door admin `store.history`/`tasks` trước khi đóng page; format bump SQLite 4/vault 2/protocol 2 với migration + backup.
- **Identity & access:** SSO/OIDC (mặc định); SAML/SCIM chỉ nếu có khách trả tiền + owner duyệt; audit export; admin controls; roles/scopes.
- **Privacy:** private spaces + chia sẻ page vào space + desk; quyền ở cấp space, **không** ACL từng page cho từng cá nhân; encryption at rest cho server folder + backup; E2E/client-side sau 1.0 trừ khi owner duyệt riêng; key management; data retention/legal deletion; prompt injection/connector exfiltration review.
- **Scale/store:** Postgres, S3 **chỉ nếu có named user + owner duyệt và đủ người**; nếu không, ghi limits và không đưa vào gate; backup/restore; migration/import (Notion/Obsidian/Apple Notes?); performance; load test.
- **Cloud/enterprise:** nếu owner duyệt Vision change: hosted Kepcove Cloud beta (managed, billing, backups, support); nếu không: managed self-host/deployment service + support. Không bán cloud trước khi có.
- **Security/QA:** external security audit; threat model; penetration test; 0 high/critical; docs; SLA/support; incident/rollback; compliance readiness (không claim SOC2 nếu chưa có).
- **Không trong 0.9:** mobile full app, app store payments, feature parity Notion, vector DB, multi-region cloud (trừ khi owner duyệt).

**Gate G0.9 (theo release plan):** security audit 0 high/critical; tree/rights/search/index pass suite + hai door admin đã sửa; private spaces/desks, encryption at rest, OIDC SSO, audit export verified; backup/restore/migration/upgrade tested; 0 P0; Quality 8/10; docs/support; cloud/enterprise pilot nếu có. **RC.**

**Không nằm trong gate 0.9:** "2 store + 5 plugin bên thứ ba" là **điều kiện GA 1.0**, bắt đầu tuyển từ 0.7-0.8; **0.9 RC không phụ thuộc Postgres/S3/cloud**. Không nói "0.9 đã có 2 store + 5 plugin" nếu chưa có. Không nói Postgres/S3/cloud là điều kiện RC.

### 7.2 Cloud (D6) và Vision

- Vision hiện nói **"not a hosted service"**. Owner quyết định cloud trước 0.7 (01/02/2027) theo plan memo; quyết định này ảnh hưởng 0.9.
- **Nếu owner duyệt cloud:** sửa Vision + decision record trước; xác định mô hình hosted, billing, backup, support, DPA, subprocessor, dữ liệu rời máy; 0.9 mới có thể có "Kepcove Cloud beta"; tên/gói/giá theo owner; campaign cloud chỉ khi có bản chạy thật, test, tài liệu.
- **Nếu owner không duyệt:** 0.9 chỉ self-host + managed self-host/deployment/support; không có "Kepcove Cloud"; không nói "hosted"; **không hứa** bằng câu "chúng tôi sẽ sớm có cloud".
- Trong cả hai trường hợp: không dùng "cloud" trong hero/website cho đến khi có; không nói "zero knowledge"/"E2E" mặc định.

### 7.3 Câu chuyện niềm tin và enterprise

- **Campaign:** "Knowledge that keeps its word." (brand line) + "Trust it with the important stuff." (theme) + "Where agent teams work. Under human watch." (secondary). Không hù dọa về AI; không nói xấu đối thủ; không dùng FUD.
- **Trang Trust/Security/Data:** ngày, version, phạm vi; mô tả đúng: OIDC; SAML/SCIM chỉ nếu có; private spaces + desk + space-level permissions; no per-page per-person ACL; encryption at rest cho server folder + backup; E2E/client-side sau 1.0 trừ khi owner duyệt; audit export; Postgres/S3 nếu có; cloud/mô hình vận hành; security contact; disclosure; subprocessors; backup/restore; incident.
- **Không được nói:** SOC2/ISO/HIPAA/GDPR compliant khi chưa có; "E2E"; "end-to-end encrypted"; "zero knowledge"; "SAML mặc định"; "SCIM mặc định"; "enterprise-ready" chung chung; "an toàn tuyệt đối"; "page-level privacy" theo nghĩa ACL từng page/người.
- **Privacy model nói đúng:** "Private spaces with space-level permissions. A personal desk. Share a page into a space when you choose. No per-page per-person ACLs." Nếu product plan đổi, cập nhật trước khi đăng.
- **Audit:** security audit 0 high/critical; công bố tóm tắt phạm vi/ngày/đơn vị kiểm (nếu được phép); không nói "đã kiểm chứng mọi thứ".
- **Enterprise campaign:** account-based, founder-led; procurement pack; security questionnaire; pilot; case study thật; không "enterprise-ready" khi chưa có SSO/audit/DPA; không hứa SLA 24/7 trước khi có; DPA/privacy/legal review.

### 7.4 Migration dữ liệu 0.9 (format bump)

0.9 dự kiến có format bump cho tree/rights/index: SQLite 4, vault 2, protocol 2, kèm migration + backup. Điều này khác với 0.6 (store format không đổi). Vì vậy:

- Trước khi đưa 0.9 ra công khai: viết migration guide; test nâng cấp từ v0.4/v0.6/v0.7/v0.8; backup bắt buộc; restore; rollback (nếu format mới không tương thích ngược, ghi rõ); cảnh báo không chạy bản cũ trên store mới; hướng dẫn nâng cấp mọi máy giữ folder in step (theo thông lệ repo).
- Thông điệp: "Back up first. Update every computer that keeps the folder in step. The upgrade changes the format of the index; older versions cannot open it." Chỉ nói sau khi đã kiểm và release notes xác nhận.
- Không hứa "không cần backup"; không nói "tự động nâng cấp" nếu có bước người dùng; không giấu giới hạn.
- Trang migration/upgrade có version, ngày, đường lùi; support.

### 7.5 Asset, kênh, lịch 0.9

- **Asset:** Trust/Security/Data page; data flow diagram; one-pager enterprise; slide template; procurement FAQ; privacy/terms/DPA; subprocessor list; security contact; accessibility statement; migration/upgrade guide; release notes; demo enterprise 0.9; ảnh light/dark; updated limits.
- **Kênh:** email enterprise/design partner; LinkedIn founder; blog security/architecture; docs; enterprise pilot; 1 sự kiện/roundtable nhỏ nếu owner duyệt (không bịa khách); không đại chúng, không ads rộng.
- **Lịch:** T-21: scope/claim sheet; T-14: audit/pen test; T-7: tài liệu/migration/legal; T-1: freeze; **01/04/2027**: RC release + trust page + enterprise pilot (nếu gate); T+7: retro; T+30: đo.
- **Không làm:** gọi GA/1.0; hứa cloud nếu chưa duyệt; hứa SAML/SCIM/E2E; claim SOC2; bán enterprise trước khi DPA/SSO/audit sẵn sàng; dùng FUD về đối thủ.

### 7.6 Gate G0.9 brand checklist

- [ ] Claim sheet 0.9 + claim register; release notes/tag/verify; scope tree/rights/search/index, OIDC, private spaces/desks, encryption at rest, audit export; không claim 2 store/5 plugin, Postgres/S3/cloud nếu chưa có.
- [ ] Security/trust page + data flow + limits + DPA/privacy; legal review; không claim SOC2/E2E/SAML mặc định.
- [ ] Migration/backup/restore/rollback test; hướng dẫn nâng cấp; thông điệp backup rõ.
- [ ] Cloud quyết định D6; Vision sửa nếu cần; không cloud copy trước.
- [ ] Enterprise asset/one-pager/pilot; không "enterprise-ready" chung chung.
- [ ] Security audit 0 high/critical; nếu có lỗi, dừng campaign/RC; theo §14.
- [ ] Owner/legal/engineer duyệt; người trả lời; support; trực.

## 8. Phase 1.0: GA và consolidation (ngày theo D11)

### 8.1 Quyết định D11: Gate-first hay Date-first

Roadmap v0.4 đặt gate 1.0: **"Two stores and five plugins by others pass the suites for six months."** (hai store và năm plugin do người khác viết, chạy suite liên tục 6 tháng). Tính từ 0.6-0.9 thì không thể đồng thời có 6 tháng bằng chứng cho cả store lẫn plugin và GA 31/07/2027. Đây là **quyết định D11, chưa chốt**; không được coi 31/07 là ngày cố định.

| Phương án | Nội dung | Ưu | Nhược | Hệ quả thương hiệu |
|---|---|---|---|---|
| **Gate-first (đề xuất)** | Giữ nguyên gate Roadmap; 0.9 RC 01/04/2027 là bản ổn định cho người dùng; tuyển store/plugin bên thứ ba từ 0.7-0.8; **GA Q1/2028 (mốc tham chiếu 31/01/2028)** khi đủ 6 tháng bằng chứng | Đúng nguyên tắc gate thắng ngày; không hạ chuẩn; có bằng chứng thật cho 1.0 | GA muộn hơn; cần duy trì 0.9.x/1.x ổn định; campaign GA dời | 0.9 là "stable release" để bán/khuyên dùng; GA campaign "Stable enough to build on" ở Q1/2028; asset/press kit/GA case study chuẩn bị theo mốc Q1/2028; không nói "GA 31/07" |
| **Date-first** | GA 31/07/2027 **chỉ khi owner chủ động định nghĩa lại gate**: vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng tương thích là cam kết 1.x, đo sau GA; ghi rõ vào Roadmap/CHANGELOG | GA đúng 31/07; đáp ứng mong đợi marketing/đối tác | Đổi gate; rủi ro bị coi là hạ chuẩn nếu không ghi rõ; 5 plugin bên thứ ba vẫn cần có thật; 6 tháng chưa được chứng minh tại GA | Mọi copy phải nói đúng gate mới: "vault + SQLite + five third-party plugins pass at RC; six-month compatibility is a 1.x commitment"; không nói "đã pass 6 tháng"; GA 31/07 là Thứ Bảy, cần ngày công bố/đội trực |

**Quyết định bắt buộc:** owner chọn D11 **trước 0.8** (15/02 hoặc 22/02/2027), ghi vào Roadmap/CHANGELOG, rồi cập nhật đồng bộ release plan, marketing plan, brand book, rollout plan, website/deck. Cho đến khi có quyết định: không đăng ngày GA; không đặt cọc báo chí/sự kiện/sản xuất phim GA; chuẩn bị asset dùng lại được (brand book, press kit, case study, ảnh).

**Nếu Gate-first (đề xuất):**

- 0.9 RC 01/04/2027 là bản ổn định cho người dùng; campaign 0.9 có thể nói "release candidate" nhưng thực tế là bản khuyến nghị dùng; không gọi GA.
- 6 tháng tương thích bắt đầu từ khi store contract/plugin protocol được đóng băng và có plugin bên thứ ba; tuyển từ 0.7-0.8; đếm đủ tại GA.
- GA Q1/2028 (mốc tham chiếu 31/01/2028); lịch asset/campaign/ngân sách theo mốc này; brand book v1.0, press kit, GA case study, community kit ở Q1/2028.
- Trong 2027: campaign theo 0.9 RC/1.x ổn định; nội dung case study, migration, team/enterprise; không nói "GA 31/07".

**Nếu Date-first:**

- Owner phải ghi rõ gate được định nghĩa lại vào Roadmap/CHANGELOG và thông báo nội bộ; brand/marketing không được diễn đạt là "đạt 6 tháng" hay "đã ổn định 6 tháng".
- 1.0 GA 31/07/2027; cần có 5 plugin bên thứ ba thật pass tại RC và 2 store vault + SQLite pass; 6 tháng là cam kết 1.x đo sau GA; nếu đến 31/07 vẫn chưa có 5 plugin/2 store pass, gate vẫn trượt (Date-first không có nghĩa bỏ mọi gate).
- 31/07 là Thứ Bảy; chốt ngày công bố (ví dụ 29/07 hoặc 02/08) hoặc đội trực cuối tuần.

### 8.2 Consolidation: việc thương hiệu trước GA

Dù chọn phương án nào, GA cần:

1. **Audit toàn bộ bề mặt:** repo, README, CLI, package, desktop, docs, site, blog, pricing, legal/privacy/terms/DPA, email templates, social bios, GitHub org, release assets, press kit, slides, sales deck, hợp đồng, invoice (nếu có), plugin/partner kit. Tìm Factkeep trong text, metadata, alt, filename, ảnh; chỉ giữ allowlist (§9).
2. **Alias/legacy:** alias `factkeep` theo lịch (dự kiến 0.6; gỡ 0.7; nếu owner kéo dài thì ghi rõ); legacy notice/archive; migration pages; CHANGELOG policy.
3. **Brand book v1.0:** chốt wordmark/icon/font/palette/token; xóa hướng "chưa final"; cập nhật claim register; ghi quyết định D1-D18; ban hành nội bộ.
4. **Asset library:** đầy đủ P0-P4; source/export; license/consent; version; quyền truy cập; backup.
5. **Press kit:** boilerplate đúng version; founder/team facts được duyệt; ảnh; logo; fact sheet; không số liệu chưa kiểm.
6. **Case study & social proof:** chỉ khách thật, consent, số liệu thật, version/date; không "trusted by" giả; không logo chưa xin phép.
7. **Pricing/packaging:** owner chốt; trang giá đúng; không "credit casino"; điều khoản/hủy/hoàn tiền rõ; cloud nếu có.
8. **Accessibility:** audit website/docs/app flow; statement; nói rõ đã test gì, chưa test gì (v0.4 chưa test screen reader/Safari/Firefox/phone; không claim nếu chưa test).
9. **Security/trust:** security page, DPA/privacy, subprocessor, incident plan, disclosure; không claim SOC2 nếu chưa có.
10. **Community/partner kit:** logo usage, badge, plugin naming, nội dung; guideline; xin phép trước.
11. **Đo lường:** brand health, comprehension, trust; NPS/feedback; WVO; case study; baseline; báo cáo.
12. **Legal:** nhãn hiệu (nộp/gia hạn/theo dõi); domain auto-renew; license font/ảnh/nhạc; HĐ/DPA; nhãn hiệu "Kepcove" dùng đúng ™/® theo counsel.

### 8.3 GA campaign (chỉ khi gate đạt)

- **Định vị:** "Stable enough to build on." + tagline "Facts your team and its agents can act on." + CTA "Bring your agents. Keep the facts."; brand line "Knowledge that keeps its word."
- **Bằng chứng:** 6 tháng ecosystem (hoặc gate Date-first đã định nghĩa lại + 5 plugin thật), security audit, docs/support/migration, case study thật, WVO.
- **Kênh:** GA announcement trên site/blog/GitHub/email; founder-led; báo chí/podcast theo owner duyệt; community; launch partners (nếu có); case study.
- **Không:** gọi "Notion replacement", "AI OS", "autonomous"; hứa cloud/E2E/SAML mặc định; dùng số liệu chưa kiểm; nói "6 tháng" nếu Date-first chưa có 6 tháng (nói đúng cam kết 1.x).
- **Ngày:** theo D11; nếu Date-first 31/07 (Thứ Bảy), chốt ngày công bố và đội trực; nếu Gate-first, Q1/2028 (mốc 31/01/2028).

### 8.4 Gate G1.0 brand checklist

- [ ] D11 được owner chốt và ghi vào Roadmap/CHANGELOG; mọi kênh nói đúng gate/ngày.
- [ ] Gate sản phẩm 1.0 đạt theo Roadmap (2 store + 5 plugin bên thứ ba pass 6 tháng) hoặc gate đã định nghĩa lại được ghi rõ, có bằng chứng.
- [ ] Audit bề mặt: không Factkeep ngoài allowlist; không "built on Factkeep"; alias/legacy đúng lịch; không broken links.
- [ ] Brand book v1.0; asset library; press kit; boilerplate; pricing; case study có consent; legal.
- [ ] Security/trust/DPA/privacy; a11y statement; support; incident plan.
- [ ] Owner sign-off; truyền thông nội bộ; trực 30 ngày sau GA; đo lường.
- [ ] Không claim quá gate (đặc biệt Date-first: không nói "6 tháng").

## 9. Naming migration kỹ thuật

> Đây là **yêu cầu và runbook đề xuất** cho owner/engineer; product-owner không sửa product code. Engineer quyết cách hiện thực từng mục, phải đạt các yêu cầu tương thích và test ở §9.8. Tên đích ghi `[proposal]` cần owner/engineer xác nhận trước 0.5; đặc biệt bundle ID và alias duration.

### 9.1 Nguyên tắc

1. **Tách bề mặt thương hiệu khỏi hợp đồng dữ liệu.** Tên hiển thị, repo, CLI, package, asset release, docs, site, email phải là Kepcove. Dữ liệu người dùng, khóa `sys`/`_`, key trang và store contract không đổi tên chỉ vì lý do thương hiệu.
2. **0.6 không đổi store format.** Theo release plan, 0.6 chỉ đổi tên và hardening; dữ liệu v0.4 phải mở được. Format bump (SQLite 4/vault 2/protocol 2) nằm ở 0.9 cùng tree/rights/search/index, có migration + backup riêng (§9.5, §7.4).
3. **Đọc cũ, ghi mới.** 0.6 đọc tên cũ (config, file, env, data dir) và ghi tên mới chuẩn; không xóa dữ liệu cũ; backup trước; báo cho người dùng.
4. **Không chạy hai bản trên cùng store.** Người dùng phải nâng cấp mọi máy giữ folder in step; cảnh báo trong docs/migration.
5. **Alias là kỹ thuật, không phải brand.** `factkeep` (CLI/env) chỉ là alias tạm có cảnh báo, không xuất hiện trong hero/README/docs hiện hành/asset; không "built on Factkeep"; không "formerly known as" trên bề mặt chính.
6. **Không phá người dùng vì thương hiệu.** Không đổi tên khóa dữ liệu, không đổi key trang, không viết lại lịch sử Git (force-push), không xóa release cũ, không xóa repo cũ.
7. **Legal quyết định câu chữ công khai** về tên cũ; engineer quyết định cơ chế tương thích; checker xác nhận; owner duyệt.
8. **Mọi biến đổi có biên bản:** trước/sau, lệnh, kết quả, người làm, ngày; lưu nội bộ.

### 9.2 Bảng tổng hợp bề mặt

| # | Bề mặt | v0.4.0 hiện tại | Mục tiêu Kepcove `[proposal]` | Quy tắc / alias | Owner | Version |
|---|---|---|---|---|---|---|
| 1 | GitHub org/repo | `minhlucvan/factkeep` | `kepcove/kepcove` | Transfer/rename giữ history + redirect, hoặc repo mới + archive repo cũ; xem §9.3 | Engineer + owner | 0.6 |
| 2 | Repo metadata | description, homepage, topics, social preview, README | Mô tả Kepcove; homepage `kepcove.com`; topics; ảnh mới | Không còn Factkeep trong description/README hiện hành | Engineer + design | 0.6 |
| 3 | CLI binary/package | crate `factkeep`, bin `factkeep` | crate `kepcove`, bin `kepcove` | Alias `factkeep` chỉ trong 0.6; gỡ 0.7 (hoặc owner quyết khác) | Engineer | 0.6/0.7 |
| 4 | CLI lệnh | `factkeep add/get/...`, `factkeep server new team`... | `kepcove ...` | Alias chuyển nguyên hành vi; docs chỉ dùng `kepcove`; exit code giữ nguyên | Engineer | 0.6 |
| 5 | Crate/package nội bộ | `factkeep`, `factkeep-app`, `factkeep-conformance`, `factkeep-contract`, `factkeep-core`, `factkeep-example`, `factkeep-mcp`, `factkeep-office`, `factkeep-review`, `factkeep-server`, `factkeep-store-memory`, `factkeep-store-remote`, `factkeep-store-sqlite`, `factkeep-store-vault`, `factkeep-sync`, `factkeep-team`; desktop `factkeep-desktop`; `xtask` | `kepcove`, `kepcove-app`, `kepcove-conformance`, `kepcove-contract`, `kepcove-core`, `kepcove-example`, `kepcove-mcp`, `kepcove-office`, `kepcove-review`, `kepcove-server`, `kepcove-store-memory`, `kepcove-store-remote`, `kepcove-store-sqlite`, `kepcove-store-vault`, `kepcove-sync`, `kepcove-team`; desktop `kepcove-desktop`; `xtask` giữ nguyên | Không publish crates.io ở v0.4; nếu publish sau, dùng tên mới; cập nhật description, Cargo.lock, test/import | Engineer | 0.6 |
| 6 | Release assets | `factkeep-$VERSION-$TARGET.tar.gz/.zip`; `factkeep-desktop-$VERSION-$TARGET.zip`; `Factkeep.app` | `kepcove-$VERSION-$TARGET.*`; `kepcove-desktop-$VERSION-$TARGET.zip`; `Kepcove.app` | Asset cũ giữ nguyên, đánh dấu legacy; asset mới mới dùng tên mới; `--version` in `kepcove X.Y.Z` | Engineer | 0.6 |
| 7 | Env vars công khai | `FACTKEEP_AGENT`, `FACTKEEP_KEY`, `FACTKEEP_PERSON`, `FACTKEEP_STORE`, `FACTKEEP_MODEL`, `FACTKEEP_INSTANCE`, `FACTKEEP_SESSION` | `KEPCOVE_AGENT`, `KEPCOVE_KEY`, `KEPCOVE_PERSON`, `KEPCOVE_STORE`, `KEPCOVE_MODEL`, `KEPCOVE_INSTANCE`, `KEPCOVE_SESSION` | Mới thắng cũ; fallback cũ ở 0.6 (có thể kéo đến 0.9 theo D-Legacy); cảnh báo; không log key | Engineer | 0.6 |
| 8 | Env var nội bộ/test | `FACTKEEP_DESKTOP_DATA`, `FACTKEEP_LISTEN`, `FACTKEEP_APP`, `FACTKEEP_BIN`, `FACTKEEP_PICTURES`, `FACTKEEP_PROGRAM`, `FACTKEEP_COMMITTING`, `FACTKEEP_NOW`, `FACTKEEP_SOURCE`, `FACTKEEP_TEST_*`, `FACTKEEP_TRIAL_*` | `KEPCOVE_*` tương ứng | Không phải public contract; đổi trực tiếp; test cập nhật; desktop data env có fallback `FACTKEEP_DESKTOP_DATA` cho migration | Engineer | 0.6 |
| 9 | Config project | `.factkeep.toml` | `.kepcove.toml` | 0.6 đọc cũ + mới; ghi mới; backup; cảnh báo; không xóa cũ; đọc cũ có thể giữ đến 1.0 (data compat) | Engineer | 0.6 |
| 10 | Config vault | `factkeep.toml` | `kepcove.toml` | Như trên; note/vault không bị viết lại; note giữ key/path; test vault v0.4 | Engineer | 0.6 |
| 11 | Artifacts/data files | `.factkeep/` (files), `.factkeep.files.json`, `.factkeep.lock`, `.factkeep-*.tmp` | `.kepcove/`, `.kepcove.files.json`, `.kepcove.lock`, `.kepcove-*.tmp` | 0.6 đọc/ghi tương thích; không mất file đính kèm; gitignore docs; tmp cũ được dọn theo cơ chế hiện có | Engineer | 0.6 |
| 12 | Settings/login | `$XDG_CONFIG_HOME`/`~/.config/factkeep/logins.json` (Windows `%APPDATA%`), `runner.toml` trong settings folder | `.../kepcove/logins.json`, `.../kepcove/runner.toml` | Copy/đọc cũ; quyền file giữ chặt; không in key; thông báo cho người dùng | Engineer | 0.6 |
| 13 | Desktop app | `Factkeep.app`, `CFBundleName=Factkeep`, `CFBundleIdentifier=dev.factkeep.desktop`, `CFBundleExecutable=factkeep-desktop`, `tauri.conf.json` productName/identifier, `desktop/pack.sh` | `Kepcove.app`, `CFBundleName=Kepcove`, `CFBundleIdentifier=com.kepcove.desktop` (đề xuất; owner/engineer chốt), `CFBundleExecutable=kepcove-desktop`, productName/identifier mới, pack script mới | Dữ liệu cũ `Library/Application Support/dev.factkeep.desktop` được nhập sang `.../com.kepcove.desktop`; xem §9.6; vẫn không ký Apple, không auto-update | Engineer + owner | 0.6 |
| 14 | Claude Code plugin/skills/MCP | marketplace/plugin `factkeep`; skills `factkeep`, `factkeep-team`; `.mcp.json` server `factkeep`; tool prefix `mcp__factkeep`; `.agents/skills/factkeep-change` (dev) | `kepcove`; `kepcove`, `kepcove-team`; server `kepcove`; `mcp__kepcove`; dev skill `kepcove-change` (có thể 1.0) | Cài mới bằng `kepcove init --skills/--plugin`; hướng dẫn gỡ cấu hình cũ; test Claude Code nếu có | Engineer | 0.6 |
| 15 | Deploy | `deploy/factkeep.service`, `deploy/factkeep.plist`, user `factkeep`, `/var/lib/factkeep`, `~/factkeep/team`, `~/factkeep/server.log`, `deploy/Containerfile` binary `/factkeep`, Caddyfile comment | `deploy/kepcove.service`, `deploy/kepcove.plist`, user `kepcove`, `/var/lib/kepcove`, `~/kepcove/...`, binary `/kepcove` | Runbook migrate: stop old, backup, tạo user/dir mới hoặc đổi tên có kiểm soát, cập nhật unit, start, verify; không chạy hai service trên cùng data | Engineer | 0.6 |
| 16 | Docs/site/URLs | repo `docs/`, README; chưa có site | `kepcove.com`, `kepcove.dev`; `.io/.app/.org` redirect về `.com` | Không có site cũ để migrate; link cũ là GitHub; redirect GitHub; docs hiện hành zero old name; migration page noindex; **`factkeep.io` không phải của dự án, không dùng** | Product-owner + engineer | 0.6 |
| 17 | Social/email | chưa có handle chính thức | GitHub org, X `@kepcove`, LinkedIn, `hello@kepcove.com`, `beta@`, `security@` | Mua/giữ 0.5; cập nhật 0.6; 2FA; không để handle cũ làm chính | Owner/product-owner | 0.5/0.6 |
| 18 | Knowledge/internal/dev | `AGENTS.md`, `knowledge/`, `docs/`, skills, `knowledge/schemas/factkeep`, `knowledge/decisions/D-first-release-is-factkeep.md`, `kits/team-wiki/.factkeep.toml`, `kits/team-wiki/wiki/factkeep.toml`, tests/fixtures, error strings | Tên mới ở bề mặt công khai; nội bộ đổi theo lộ trình | Không đổi khóa `sys`/`_` hay key trang; quyết định lịch sử có thể giữ tên cũ sau legal review; không đổi lịch sử Git | Engineer + product-owner | 0.6-1.0 |
| 19 | Dữ liệu/kho khóa | Khóa `sys` + mọi khóa dưới; value một tên bắt đầu `_`; key trang/khóa fact của người dùng | **Giữ nguyên** | Đây là hợp đồng dữ liệu, không phải brand; không đổi trong 0.6-0.9; 0.9 format bump có migration riêng | Engineer | không đổi |
| 20 | Release/tag/CHANGELOG | tag v0.4.0; CHANGELOG 0.1-0.4; release assets cũ | Tag mới v0.5.0/v0.6.0...; CHANGELOG mới có mục rename; lịch sử cũ xử lý theo D14 | Không xóa tag/release cũ; không force-push; chính sách chữ cũ do owner/legal (D14) | Engineer + owner | 0.6 |

### 9.3 Repo, org, archive và redirects

**Mục tiêu:** `github.com/kepcove/kepcove` là repo chính; repo cũ không còn hoạt động công khai như brand cũ; lịch sử, release, issue (nếu có) được giữ; người dùng link cũ đến được nơi mới.

**Hai phương án (owner/engineer chốt trong rehearsal):**

- **Phương án A (khuyến nghị nếu owner có quyền org): Transfer repo `minhlucvan/factkeep` sang org `kepcove` và đổi tên thành `kepcove`.** Giữ issues/PR/stars/history; GitHub thường redirect URL cũ sang URL mới; sau đó tạo/archieve một bản lưu hoặc README notice nếu cần. Kiểm tra hành vi redirect thực tế trên GitHub trước khi công bố; không giả định.
- **Phương án B: Tạo repo mới `kepcove/kepcove` từ lịch sử đầy đủ; archive repo `minhlucvan/factkeep` với banner chuyển hướng.** URL cũ không tự redirect; cần banner + migration page + thông báo. Phù hợp nếu không muốn chuyển quyền/issue hoặc legal muốn tách hẳn.
- **Trong cả hai:** không xóa repo cũ; không force-push; không xóa release/tag cũ; không reuse tên `factkeep` cho repo mới; không đụng `RandomCodeSpace/factkeep` (không phải của dự án). Archive repo cũ (read-only, tắt issue/PR) kèm banner; nếu chọn A, archive bản snapshot nếu cần.

**Nội dung banner repo cũ (legal duyệt):**

```text
This repository is archived and read-only.

The project is now Kepcove: https://github.com/kepcove/kepcove

No further changes are made here. The command name from earlier releases is kept only as a temporary alias in Kepcove 0.6; see the migration guide: https://kepcove.com/docs/migration
```

- Không dùng "built on Factkeep"; không nói xấu; không hứa tính năng.
- Cập nhật URL trong: README, docs, release notes, mô tả social, email, bio, slide, hợp đồng, plugin manifest, package description, `Cargo.toml`/`package.json` metadata, `SECURITY.md`, GitHub topics.
- Kiểm tra: link cũ còn sống; release cũ tải được; archive banner; quyền; redirect; SEO index; 404.
- Cập nhật link ngoài nếu kiểm soát được (bài viết cũ, social); sau 0.6, không trước.

### 9.4 CLI, crate, release, alias

**Tên mới:** binary `kepcove`; package `kepcove`; crates `kepcove-*`; app `Kepcove.app`; asset `kepcove-$VERSION-$TARGET`; desktop `kepcove-desktop-$VERSION-$TARGET`; `--version` in `kepcove X.Y.Z`.

**Alias CLI `factkeep` (đề xuất theo release plan "alias một release"):**

- Chỉ có trong **0.6** (và có thể 0.6.x); **gỡ ở 0.7** trừ khi owner quyết định kéo dài bằng văn bản. Không để alias tồn tại ngầm.
- Cách làm (engineer chọn): cùng binary dùng `argv[0]`, bin phụ, hoặc shim trong bộ cài; không copy code; hành vi giống hệt `kepcove`.
- Khi gọi qua `factkeep`: in một dòng cảnh báo ra stderr: `factkeep is the old name. Use kepcove. This alias is temporary and will be removed in 0.7.` Exit code giữ nguyên; stdout không bị thêm chữ (scripts đọc JSON vẫn sạch nếu chỉ stderr).
- `factkeep --help` hiện tên mới và cảnh báo; docs/README chỉ ghi `kepcove`.
- Không thêm alias `factkeep` vào PATH mới cho người dùng mới; chỉ cài kèm 0.6; người dùng mới nhận `kepcove`.
- Gỡ alias ở 0.7: release notes nêu rõ; nếu owner kéo dài, ghi ngày kết thúc; cảnh báo mạnh hơn.
- Alias KHÔNG được dùng trong: website, README, docs hiện hành, tagline, logo, slide, email; chỉ trong migration guide và code/test/allowlist.

**Env alias:** `FACTKEEP_*` fallback cho `KEPCOVE_*` ở 0.6; mới thắng cũ; nếu cả hai cùng lúc, cảnh báo; không log giá trị key. Đề xuất: fallback công khai ở 0.6; gỡ 0.7 theo release plan. Nếu owner muốn giữ lâu hơn (khuyến nghị cân nhắc vì scripts), quyết định D-Legacy và ghi ngày kết thúc; không im lặng. Env nội bộ/test đổi ngay, không cần alias (trừ `FACTKEEP_DESKTOP_DATA` cho migration desktop).

**Crates/packages:**

- Đổi tên package/crate và binary; cập nhật `Cargo.toml`, `Cargo.lock`, `desktop/Cargo.toml`, `desktop/Cargo.lock`, `crates/*/Cargo.toml`, `xtask`, CI, test.
- v0.4 chưa publish crates/npm/PyPI/Homebrew (theo `docs/limits.md`: chưa có package manager); không nói "đã publish". Nếu sau này publish: tên `kepcove*`; giữ namespace; không dùng tên cũ.
- `cargo install --path crates/cli --locked` vẫn là lệnh build từ source; package name đổi; docs cập nhật.
- Nếu có script/test tham chiếu tên crate cũ, đổi; không để public error/help hiện `factkeep`.

**Release workflow (`.github/workflows/release.yml`):**

- Kiểm tra package `factkeep` → `kepcove`; desktop `factkeep-desktop` → `kepcove-desktop`; `Info.plist`/`tauri.conf.json` strings; app path `Factkeep.app` → `Kepcove.app`; asset names; `--version` = `kepcove X`; `FACTKEEP_APP` → `KEPCOVE_APP`; artifact names; checks/provenance; changelog; release notes; tag check.
- Bản cũ: tag/release 0.4.0 vẫn giữ ở repo cũ/archive; không sửa asset cũ; link từ migration.
- 0.6+ release notes phải nói rõ tên mới + migration + alias (legal duyệt; có thể nhắc tên cũ một lần trong mục migration).

### 9.5 Env, config và tương thích dữ liệu (chi tiết)

**Chính sách đọc/ghi:**

| Loại | 0.6 đọc | 0.6 ghi | 0.7-0.9 | 1.0 |
|---|---|---|---|---|
| Config project `.kepcove.toml` | Mới + cũ (`.factkeep.toml`) | Chỉ mới; nếu gặp cũ: đọc, backup, tạo mới, cảnh báo, giữ cũ | Đọc mới; đọc cũ với cảnh báo (hỗ trợ nâng cấp trực tiếp) | Theo quyết định D-Legacy; khuyến nghị còn đọc cũ đến hết 1.x hoặc có công cụ migrate |
| Vault `kepcove.toml` | Mới + cũ (`factkeep.toml`) | Chỉ mới; không sửa note | Đọc cũ có cảnh báo | Như trên |
| `.kepcove/` artifacts | Mới + cũ `.factkeep/` | Mới; copy/đọc file cũ; không mất | Đọc cũ cảnh báo | Theo D-Legacy |
| Login/config folder | `kepcove/` + `factkeep/` | `kepcove/`; copy khi migrate; quyền file 600 | Đọc cũ cảnh báo | Theo D-Legacy |
| Env public | `KEPCOVE_*` + `FACTKEEP_*` | không ghi | `KEPCOVE_*`; fallback tùy D-Legacy | Chỉ mới (khuyến nghị) |
| Desktop data dir | `com.kepcove.desktop` + `dev.factkeep.desktop` (import) | `com.kepcove.desktop` | Import cũ vẫn hỗ trợ | Có thể giữ import cũ; không xóa dữ liệu cũ |
| Store format | Format v0.4 (không đổi) | Format v0.4 (không đổi) | 0.9 bump SQLite 4/vault 2/protocol 2 + migration | Stable format; migration |

**Quy tắc:**

- **Không migrate âm thầm kiểu phá hủy.** Lần đầu mở bằng 0.6: tạo backup (hoặc yêu cầu người dùng backup) trước khi ghi tên mới; hiển thị thông báo/kết quả migrate; giữ file cũ; không xóa; không ghi đè dữ liệu.
- Nếu cả tên cũ và mới cùng tồn tại: tên mới thắng; cảnh báo; không tự xóa cái cũ. Ghi rõ trong docs.
- **Không chạy 0.4/0.5 và 0.6 trên cùng store** (config mới/cũ có thể lệch); docs cảnh báo; lock file; kiểm tra.
- **0.6 phải mở được dữ liệu v0.4** (vault, SQLite, server, desktop data, artifacts) mà không mất fact/version/history/files/tasks/keys. Test R2-R7, R10.
- **0.9 format bump** có migration riêng: backup bắt buộc; thử trên bản copy; rollback; hướng dẫn mọi máy; không nói "tự động an toàn" nếu chưa test.
- **Không đổi `sys` và `_` keys, key trang, khóa fact, cấu trúc note** vì thương hiệu. Nếu 0.9 thay đổi format, đó là thay đổi kỹ thuật có migration, không phải đổi tên brand.
- **Migration command (đề xuất):** `kepcove migrate` (hoặc tự động khi mở, engineer quyết) với `--dry-run` nếu là lệnh; in rõ file nào đổi, backup ở đâu; không cần mạng; không gửi dữ liệu. Tên lệnh/exact behavior engineer xác nhận; ghi trong release notes/docs.
- **Login/key:** copy file với quyền chặt; không in key; không đưa key vào log/analytics; docs không để key trong lệnh ví dụ công khai dùng biến môi trường.
- **Folder in step:** nâng cấp server trước, rồi mọi máy giữ folder; máy cũ không ghi được theo format mới; docs cảnh báo; test.

### 9.6 Desktop: bundle ID và chuyển dữ liệu

**Hiện tại v0.4.0:**

- `desktop/Info.plist`: `CFBundleExecutable=factkeep-desktop`, `CFBundleIdentifier=dev.factkeep.desktop`, `CFBundleName=Factkeep`, `CFBundleShortVersionString`/`CFBundleVersion` = phiên bản.
- `desktop/tauri.conf.json`: `productName=Factkeep`, `identifier=dev.factkeep.desktop`.
- `desktop/pack.sh`: tạo `Factkeep.app`, chép `factkeep-desktop` và `factkeep`, ký ad hoc cho máy đó, env `FACTKEEP_PROGRAM`.
- Dữ liệu: `~/Library/Application Support/dev.factkeep.desktop` (chứa `server` và `server.log`); `docs/desktop.md`.
- Không ký Apple; không auto-update; chỉ macOS; không mở server team khác.

**Mục tiêu 0.6 `[proposal]`:**

| Mục | Giá trị mới | Ghi chú |
|---|---|---|
| App name | `Kepcove.app` | Dock/Finder/Applications |
| Product name / bundle name | `Kepcove` | `tauri.conf.json`, `Info.plist` |
| Bundle ID | **`com.kepcove.desktop`** (đề xuất; owner/engineer chốt) | Chọn một lần; đổi sau ảnh hưởng dữ liệu/quyền/thông báo |
| Executables | `kepcove-desktop`, `kepcove` | Trong `Contents/MacOS` |
| Data dir | `~/Library/Application Support/com.kepcove.desktop` | Chứa `server`, `server.log` |
| Env | `KEPCOVE_PROGRAM`, `KEPCOVE_DESKTOP_DATA` | Fallback `FACTKEEP_*` cho migration |
| Release asset | `kepcove-desktop-$VERSION-$TARGET.zip` | Giữ chuẩn tên |
| Signing | Vẫn ad hoc/không ký Apple | Không nói "signed/notarized" |
| Auto-update | Vẫn chưa có | Không nói "tự cập nhật" |

**Migrate dữ liệu desktop:**

1. Lần đầu mở 0.6: phát hiện dữ liệu cũ trong `dev.factkeep.desktop`; hiển thị thông báo; yêu cầu/đề nghị backup; **copy** (không move) sang `com.kepcove.desktop`; kiểm tra spaces/keys/pages; ghi log; không xóa bản cũ cho đến khi người dùng xác nhận.
2. Không chạy `Factkeep.app` và `Kepcove.app` cùng lúc trên cùng dữ liệu/port; docs cảnh báo; nếu cả hai cài, gỡ app cũ sau khi xác nhận.
3. Nếu người dùng bỏ qua/không có dữ liệu cũ: tạo không gian mới; app vẫn chạy.
4. 0.9 format bump: app phải backup + migrate data; thông báo; test.
5. Vì app chưa ký Apple, macOS vẫn chặn; docs giữ hướng dẫn allow; không dùng "notarized" "signed" trừ khi sự thật thay đổi.
6. Bundle ID cũ `dev.factkeep.desktop` chỉ còn trong code migration/allowlist, không xuất hiện trên website/README hiện hành.

### 9.7 Docs, site, URL, skills, plugin, deploy

**URL/site (chưa có site cũ; thuận lợi):**

- `kepcove.com`: website chính; `kepcove.dev`: docs/developer (hoặc `kepcove.com/docs`; chốt trước 0.6); `kepcove.io/.app/.org`: redirect 301 về `.com` (hoặc `.dev` cho docs); không park bằng nội dung cũ.
- **Không dùng `factkeep.io`**: đó là tài sản của FactKeep Limited, không phải dự án. Không link, không nhắc như của mình, không mua/đàm phán nếu chưa có chiến lược legal.
- Repo cũ: link GitHub redirect/banner; release cũ còn; docs cũ (nếu có) → trang mới; không có website cũ cần chuyển.
- Trang migration: `kepcove.com/docs/migration` (hoặc `/migrate`), `noindex`, không link từ nav chính; nội dung: ai cần; backup; cài mới; alias; dữ liệu/config/desktop/deploy; link cũ; FAQ; ngày; tên cũ một lần nếu legal cho phép.
- Sitemap/canonical/robots/OG/favicon; 404; redirects; link checker; analytics consent (nếu có); privacy/terms.
- README/docs hiện hành: tên mới, lệnh mới, link mới; screenshot/GIF mới nếu có tên cũ trong UI; không để ảnh cũ chứa `factkeep` trên docs mới (kiểm alt/metadata).
- Internal links: repo docs link ổn định; tránh đổi path không cần thiết.

**Claude Code plugin/skills/MCP:**

- `.claude-plugin/marketplace.json`: name/plugin/description/owner → `kepcove`; `packages/claude-code/.mcp.json`: server name `factkeep` → `kepcove`, command `factkeep` → `kepcove`; skills `factkeep`/`factkeep-team` → `kepcove`/`kepcove-team`; docs `mcp__factkeep` → `mcp__kepcove`.
- Người dùng cũ: gỡ plugin/skill cấu hình cũ; chạy `kepcove init --skills` / `--plugin`; kiểm MCP server mới; xóa allowlist `mcp__factkeep` nếu có; ghi migration.
- `.agents/skills/factkeep-change` (dev skill) đổi `kepcove-change`; `.claude/skills/factkeep-change` link; không ảnh hưởng người dùng cuối; làm khi tiện, trước 1.0.
- Không giữ plugin tên `factkeep` trên marketplace công khai.

**Deploy:**

- `deploy/factkeep.service` → `deploy/kepcove.service`; `Description=Kepcove server`; `User=kepcove`; `ExecStart=/usr/local/bin/kepcove server run /var/lib/kepcove/team --behind-tls-proxy`; `StateDirectory=kepcove`.
- `deploy/factkeep.plist` → `deploy/kepcove.plist`; `Label=kepcove`; path `~/.cargo/bin/kepcove`, dữ liệu `~/kepcove/team`, log `~/kepcove/server.log`.
- `deploy/Containerfile`: `--package kepcove`; binary `/kepcove`; entrypoint; volume `/data`; CMD.
- `deploy/Caddyfile`: comment; user tự đặt domain.
- Runbook migrate cài đặt cũ:
  1. Backup store cũ (theo `docs/backup.md`), dừng service cũ.
  2. Cài binary mới; tạo user/dir mới hoặc rename có kiểm soát; copy dữ liệu (không xóa cũ); quyền 0700.
  3. Cập nhật unit/plist; start; kiểm workspace/key/tasks/page; kiểm login/key; kiểm desktop nếu có.
  4. Chạy migration config/alias; kiểm; gỡ unit cũ; giữ backup.
  5. Folder in step: nâng cấp server trước, rồi từng máy; test sync.
- Không hứa "zero downtime"; nếu cần downtime ngắn, nói rõ; không chạy hai service ghi cùng data.

### 9.8 Kiểm chứng và old-name audit

**Ma trận rehearsal:** dùng R1-R12 ở §3.5; bổ sung:

| # | Kịch bản | Kỳ vọng |
|---|---|---|
| R13 | Old-name audit trên bề mặt công khai | Không còn Factkeep ngoài allowlist; allowlist được ghi rõ (migration, archive, CHANGELOG policy, code alias/test, decision lịch sử) |
| R14 | Link/redirect/release | Link cũ hoạt động hoặc redirect; release cũ tải được; release mới đúng tên; checksum; app mới mở |
| R15 | Docs/help/MCP/skills | Lệnh, help, lỗi, MCP tool names, plugin/skills đều tên mới; không còn `mcp__factkeep` trong docs hiện hành |
| R16 | Migration backup/rollback | Backup trước; bản cũ phục hồi được; không mất dữ liệu; hướng dẫn rõ khi rollback không khả thi |
| R17 | 0.9 format bump (khi tới) | Backup + migrate từ 0.8/0.4; old binary không mở data mới; cảnh báo; restore được |

**Old-name audit (gợi ý lệnh; engineer điều chỉnh):**

```sh
# Trong repo mới, tìm tên cũ trên bề mặt hiện hành
git grep -n -i -E 'factkeep' -- . ':!docs/migration*' ':!CHANGELOG*' ':!.git'
# Trong bản build website/docs: kiểm HTML, sitemap, OG metadata
grep -RIn -i 'factkeep' dist/ || true
```

- **Allowlist dự kiến:** code alias/deprecation, test/fixture, migration page/docs, archive repo, lịch sử quyết định nội bộ (nếu legal cho), CHANGELOG cũ theo D14, tên file nội bộ chưa kịp đổi, bản release cũ.
- **Không được có:** hero, nav, README hiện hành, docs hướng dẫn hiện hành, tagline, logo, ảnh/OG/alt, email marketing, social bio, slide bán hàng, hợp đồng mới, mô tả gói, tên package/asset mới, `--version`, `--help`, tên MCP plugin mới.
- Nên thêm kiểm tra tự động (CI/script) để chặn tên cũ quay lại; owner/engineer quyết cách làm.
- Audit gồm cả ảnh/GIF: OCR hoặc kiểm thủ công; ảnh UI có tên cũ cần chụp lại.
- Ghi kết quả vào báo cáo switch; nếu còn ngoại lệ, nêu rõ người duyệt.

### 9.9 Alias, legacy và chính sách tên cũ (D14)

**Đề xuất lịch (owner quyết):**

| Bề mặt | 0.5 | 0.6 | 0.7 | 0.8 | 0.9 | 1.0 |
|---|---|---|---|---|---|---|
| CLI `factkeep` | cũ | **alias có cảnh báo** | Gỡ (theo release plan) | - | - | - |
| Env `FACTKEEP_*` công khai | cũ | fallback, cảnh báo | Đề xuất còn fallback đến 0.9 (D-Legacy) | còn (nếu D-Legacy) | còn cảnh báo | Gỡ hoặc quyết định cuối |
| `.factkeep.toml`/`factkeep.toml`/`.factkeep/` đọc | cũ | đọc + migrate | đọc cũ cảnh báo | đọc cũ cảnh báo | đọc cũ cảnh báo | Đọc cũ theo chính sách data compat; không xóa dữ liệu người dùng |
| Desktop data dir cũ | cũ | import | import | import | import + format bump | import/giữ |
| Repo cũ | đang dùng | archive/redirect | - | - | - | - |
| Trang migration | - | có (noindex) | cập nhật | cập nhật | cập nhật | cập nhật |
| CHANGELOG cũ | cũ | theo D14 | | | | |

**D14 (owner/legal quyết): chính sách tên cũ trong tài liệu/history:**

- **Khuyến nghị:** bề mặt hiện hành (README, docs, site, release notes mới, help, CLI) **zero tên cũ**; lịch sử 0.1-0.4 chuyển vào archive/repo cũ; CHANGELOG mới bắt đầu từ 0.6 với một dòng ghi chú "Earlier releases were published under a former name; the archive keeps their history."; nếu legal yêu cầu nêu tên cũ, chỉ ở trang migration/archive, một lần, có ngày.
- **Không "built on Factkeep"** trong bất kỳ trường hợp nào, kể cả khi legal cho dùng tên cũ ở migration.
- Không nói "Kepcove is formerly Factkeep" trong hero/README/social; không dùng tên cũ làm SEO; không mua từ khóa "factkeep"; không đặt tên file/asset công khai có tên cũ.
- Archive repo giữ lịch sử; nếu changelog cũ bị chuyển, giữ trong archive; không xóa lịch sử.
- Migration page: nêu tên cũ một lần nếu cần cho người dùng cũ; nếu legal cấm, dùng "earlier releases" và alias/CLI vẫn giúp nhận diện.

**Vì sao không "built on Factkeep":** rủi ro nhầm thương hiệu/pháp lý với FactKeep Limited/factkeep.io/factkeep.com/RandomCodeSpace/factkeep; kéo tên cũ quay lại bề mặt công khai; trái kiến trúc A'. Nếu có ý định nói về engine, nói về kiến trúc Kepcove; nếu legal muốn công khai engine, quay lại bàn legal trước.

### 9.10 Rollback và abort

- **Trước switch:** nếu rehearsal/legal/identity fail, hủy switch; không có bề mặt công khai nào đổi; trạng thái cũ nguyên vẹn. Đây là đường lùi chính.
- **Trong switch:** nếu bước lỗi, dừng ở bước đó; không tiếp tục đẩy; sửa hoặc hoãn; giữ bản cũ; thông báo nội bộ.
- **Sau switch:** ưu tiên hotfix tiến lên (forward fix) hơn là đổi tên lần nữa; chỉ revert nếu legal/an toàn dữ liệu yêu cầu; revert phải có owner + legal, thông báo công khai trung thực.
- **Dữ liệu:** dừng ghi; restore backup; xác minh; thông báo người dùng bị ảnh hưởng; không xóa log; theo §14.
- **Điều kiện dừng khẩn (red button):** mất dữ liệu; lỗi bảo mật nghiêm trọng; legal block; site/CLI hỏng không hotfix được trong thời gian ngắn; bị mạo danh/lừa đảo; khiếu nại nhãn hiệu. Người quyết: owner; legal cố vấn; product-owner điều phối comms.
- **Ghi lại:** biên bản sự cố, nguyên nhân, thời gian, hành động, bài học, cập nhật checklist/claim register.

## 10. Checklist sản xuất asset

### 10.1 Nguyên tắc

- **P0 trước 0.6:** chỉ sản xuất bộ tối thiểu để switch sạch; không làm phim/ảnh đắt tiền trước khi test thông điệp. 0.6 có thể dùng UI thật + GIF ngắn; phim demo 90 giây để 0.7.
- **Không có asset "final" trước khi owner duyệt.** Không đưa board/concept ra công khai; không dùng logo tạm.
- **Tái sử dụng:** ảnh/GIF UI thật từ v0.4/v0.5 có thể dùng lại nhưng phải chụp lại nếu UI hiển thị tên cũ; kiểm alt/metadata.
- **Một asset, một mục đích, một nguồn:** mỗi asset có source, owner, version, license, ngày; lưu theo §12.6 brand book.
- **Gate theo release:** asset 0.7 không đăng trước khi 0.7 ship; asset 0.9 không dùng cho enterprise trước 0.9; asset GA chỉ theo D11.
- **Không sản xuất:** logo 3D, mascot, merchandise, ảnh stock đắt tiền, CGI, video giả, badge "As seen on", logo khách hàng chưa xin phép, chứng nhận giả.

### 10.2 Bộ asset theo đợt

| Đợt | Cần cho | Hạn (đề xuất) | Ghi chú |
|---|---|---|---|
| **P0: Identity lõi** | 0.5/0.6 | 04/01 direction; 10-14/01 asset | Wordmark, icon, lockups, favicon, app icon, tokens, font license, social avatar, OG mặc định, GitHub preview, README/docs header, email header |
| **P1: Switch & private beta** | 0.6 (18/01) | Freeze 16/01 | Homepage, docs, limits, migration, privacy/terms, email, X/LinkedIn, release notes, ảnh/GIF UI thật, ảnh light/dark |
| **P2: Public beta** | 0.7 (01/02) | Freeze 30/01 | Demo 90 giây, walkthrough 3 phút, 2-3 GIF, launch post, thread, LinkedIn, email, PH gallery, blog images, comparison page, case study template |
| **P3: Team beta** | 0.8 (15/02 hoặc 22/02) | Theo D8 | Team one-pager, pricing page (khi duyệt), pilot offer, plugin/partner kit, badge, team case study, docs |
| **P4: RC/enterprise** | 0.9 (01/04) | Freeze 30/03 | Trust/Security/Data page, data flow, security/enterprise one-pager, slide, procurement FAQ, DPA/privacy, subprocessor list, migration guide, a11y statement |
| **P5: GA** | 1.0 (theo D11: Q1/2028 nếu Gate-first; 31/07/2027 nếu Date-first) | Trước GA 6-8 tuần | Press kit, brand book v1.0, asset library, community kit, GA assets, case study, báo cáo 6 tháng |

### 10.3 Bảng asset chi tiết

| Asset | Spec / kích thước | Cần cho | Hạn | Owner | Trạng thái 01/01/2027 | Ghi chú |
|---|---|---|---|---|---|---|
| **Creative direction** | Board + brief | 0.5 | 02/01 | Design/owner | Có board concept | Chốt warm archival + ledger; không chốt board làm final |
| **Wordmark** | SVG (outline), biến thể primary/compact/mono/reversed; PNG @1x/@2x/@3x | 0.5/0.6 | 10-14/01 | Design | Chưa có | Font cuối + license; test 16-1024px |
| **Icon app** | SVG/PNG 1024; tile Ink + symbol-only + chấm; light/dark | 0.6 | 10-14/01 | Design | Định hướng | Test 16/24/32/64/128/512/1024; bản giản lược 16/32; không dùng K |
| **Favicon** | ICO/PNG 16, 32, 48; apple-touch 180 | 0.6 | 12-14/01 | Design/engineer | Chưa có | Nền Paper/Ink; kiểm tab sáng/tối |
| **App icon** | ICNS/PNG set | 0.6 | 12-14/01 | Design/engineer | Chưa có | Theo symbol-only đang khảo sát; chưa có bản cuối; không dùng K |
| **Lockups** | Primary horizontal (symbol + wordmark + tagline), compact, stacked, mono, reversed | 0.6 | 10-14/01 | Design | Chưa có | Clear space; min size; không dùng đường lề làm thanh màu mọi card |
| **Design tokens** | JSON/CSS light/dark; tên `--kc-*` đề xuất | 0.6 | 12-14/01 | Design/engineer | Đề xuất ở brand book 8.2 | Chốt tên; test contrast; chưa claim app đang dùng |
| **Fonts** | License; webfont self-host; bộ dấu tiếng Việt nếu cần | 0.6 | 08-12/01 | Design/owner | Chưa có | Không dùng Georgia/Helvetica làm font cuối; tránh Inter/Poppins/Space Grotesk |
| **GitHub avatar/social preview** | Avatar 460×460; social preview 1280×640 | 0.6 | 14/01 | Design | Chưa có | Không dùng wordmark đầy đủ ở avatar; tile icon |
| **OG image** | 1200×630 light/dark; chữ lớn; logo; an toàn crop | 0.6 | 14/01 | Design | Chưa có | Mỗi trang chính có OG riêng nếu cần |
| **README hero** | Ảnh/GIF 1200-1600px; light/dark; reduced motion | 0.6 | 14/01 | Design/engineer | README v0.4 có GIF | Chụp lại nếu UI/CLI hiện tên cũ; ghi Fernhill invented |
| **Docs header/404** | SVG/PNG | 0.6 | 14/01 | Design | Chưa có | Nhẹ, không nặng trang |
| **Homepage design** | Desktop/mobile; light/dark; a11y | 0.6 | Freeze 16/01 | Design/engineer | Chưa có | Copy theo brand book 10.1; version stamp |
| **Email templates** | Switch, beta, launch; text + HTML; dark; unsubscribe | 0.6/0.7 | 14/01; 30/01 | Product-owner/design | Chưa có | Legal review nếu hàng loạt; SPF/DKIM/DMARC |
| **Social avatars/banners** | Avatar; X header 1500×500; LinkedIn banner; kiểm kích thước hiện hành | 0.6 | 14/01 | Design | Chưa có | Cùng hệ symbol-only/ledger |
| **Migration page** | Web/docs; noindex; tiếng Anh; link | 0.6 | 14/01 | Product-owner/engineer | Chưa có | Legal duyệt; tên cũ một lần nếu được phép |
| **Limits/Security/Data pages** | Web; version, ngày, contact; light/dark | 0.6-0.9 | 14/01 (bản 0.6); 30/03 (0.9) | Product-owner/engineer/legal | Chưa có | Không claim trước; dùng câu mẫu 7.4 brand book |
| **Privacy/Terms/DPA** | Web/PDF; legal | 0.6/0.8/0.9 | 14/01; 0.8; 0.9 | Legal/owner | Chưa có | Không tự viết; DPA khi bán team/enterprise |
| **UI screenshots** | Light/dark; demo Fernhill; 2x; caption/alt | 0.6-0.9 | Theo release | Design/engineer | Có GIF v0.4 | Chụp lại; không sửa UI; không có dữ liệu thật |
| **Demo film 90s** | 16:9 1080p MP4; caption/transcript; poster; bản tĩnh | 0.7 | 29/01 | Design/GTM | Chưa có | UI thật; agent thật; Fernhill; không dùng số chưa công bố |
| **Walkthrough 3 phút** | Như trên; chapters | 0.7 | 29/01 | Design/GTM | Chưa có | Có thể dùng screen recording + founder voice |
| **Launch post/thread/LinkedIn/email** | Text + ảnh; version stamp | 0.7 | 30/01 | Product-owner/GTM | Draft ở brand book | Chỉ sau gate 0.7; owner duyệt |
| **Product Hunt gallery** | Ảnh/GIF theo kích thước PH hiện hành; tagline; mô tả | 0.7 | 30/01 | GTM | Chưa có | Đọc luật PH; không mua vote; owner duyệt |
| **Comparison pages** | Web; 8 đối thủ; bảng; nguồn/ngày | 0.7-0.8 | Theo gate | Product-owner/research/legal | Chưa có | Legal review Notion; cập nhật; không dìm |
| **Blog images** | 1200×630; diagram; light/dark | 0.7-0.9 | Theo bài | Design | Chưa có | Diagram "ledger"; có alt/table |
| **Case study template** | 1-2 trang + consent form; số liệu thật | 0.7-0.8 | 25/01 | Product-owner/GTM | Chưa có | Chỉ khách thật; nêu version/ngày/phạm vi |
| **Team one-pager/pilot offer** | PDF 2 trang; light/dark | 0.8 | Theo D8 | GTM/design | Chưa có | Không hứa SSO/encryption/private spaces |
| **Pricing page** | Web; khi owner chốt; FAQ | 0.8 | Theo D8 | Owner/GTM/design | Chưa có | Không credit casino; không giá giả; đúng điều kiện |
| **Plugin/partner kit** | Badge "Works with Kepcove"; naming; logo usage; 1 trang | 0.8 | Theo D8 | Design/GTM | Chưa có | Không dùng logo làm logo plugin; xin phép |
| **Trust/Security/Data** | Web; data flow; audit summary; contact | 0.9 | 30/03 | Product-owner/engineer/legal | Chưa có | OIDC, at-rest, private spaces+desk; không E2E/SAML mặc định/SOC2 |
| **Enterprise one-pager/slides** | PDF/PPT; procurement FAQ; DPA | 0.9 | 30/03 | GTM/legal | Chưa có | Không "enterprise-ready" chung; theo bằng chứng |
| **Migration/upgrade guide 0.9** | Web/PDF; backup; format bump | 0.9 | 30/03 | Engineer/product-owner | Chưa có | Kiểm thử; nói rõ đường lùi |
| **Accessibility statement** | Web; phạm vi test; ngày; người liên hệ | 0.9/1.0 | Trước GA | Product-owner/engineer | Chưa có | Chỉ nói điều đã test |
| **Press kit** | Boilerplate; founder/team facts; logo; ảnh; fact sheet | 1.0 | Trước GA | Product-owner/design | Chưa có | Số liệu được duyệt; không bịa |
| **Brand book v1.0** | Web/PDF; asset library | 1.0 | Q1/2028 nếu Gate-first; 31/07 nếu Date-first | Product-owner/design | v0.1 | Chỉ hoàn tất khi D11 chốt |
| **Community kit** | Logo usage; badge; template; quy ước tên | 1.0 | Trước GA | Design/community | Chưa có | Không dùng logo sai; không ngụ ý chứng thực |

### 10.4 Tiêu chuẩn kỹ thuật

- **Màu:** digital dùng sRGB; xuất đúng token light/dark; không tự ý đổi hex; ảnh/OG có bản dark nếu hiển thị trên nền tối; kiểm contrast chữ trên ảnh; không đặt chữ nhỏ trên ảnh nền rối.
- **File:** SVG cho logo/icon (có bản outline); PNG/WebP tối ưu; MP4 H.264 cho video; PDF cho print/one-pager; tên file theo brand book 12.5; không "final".
- **Kích thước:** kiểm kích thước nền tảng hiện hành trước khi xuất (OG 1200×630; GitHub social 1280×640; X/LinkedIn/PH đổi theo nền tảng); giữ vùng an toàn; không cắt logo/tagline.
- **Alt text:** mô tả nội dung và điều nó chứng minh, không nhồi từ khóa; logo link trang chủ alt "Kepcove"; ảnh trang trí `alt=""`.
- **Video:** caption/transcript; poster; mô tả âm thanh nếu cần; không autoplay có tiếng; bản tĩnh/toàn bộ chữ cho reduced motion; ghi "Fernhill is invented"; không chỉnh sửa để giả lập tính năng.
- **Text in image:** hạn chế; nếu có, phải có trong alt/caption; không đặt giá/điều kiện pháp lý chỉ trong ảnh.
- **A11y:** đạt contrast; focus; bàn phím; target; không chỉ màu; đọc được ở 200% zoom; kiểm dark; theo brand book 8.10.
- **Version stamp:** ghi version claim + ngày trong asset/landing/footer hoặc metadata; ghi người duyệt.
- **Bản quyền:** font/ảnh/nhạc/icon có license; consent cho người/khách; lưu hồ sơ.

### 10.5 Quy trình duyệt asset

1. **Brief:** mục tiêu, kênh, thông điệp, version claim, kích thước, deadline, người duyệt, ràng buộc legal.
2. **Draft:** design/copy; ghi rõ trạng thái draft.
3. **Review nội bộ:** design lead (hệ thống), product-owner (thông điệp/claim), engineer (UI thật/khả thi), legal (nếu cần).
4. **QA:** brand book 8.11 + 10.4; contrast; light/dark; reduced motion; alt; link; version.
5. **Duyệt:** owner; legal ký nếu thuộc diện legal; ghi claim register.
6. **Xuất bản:** đúng kênh, đúng ngày, đúng version; không sửa sau khi đăng mà không đổi version/đính chính.
7. **Lưu trữ:** source + export + duyệt + license; archive bản cũ.

### 10.6 Rủi ro sản xuất

- 0.5 chỉ 3 ngày: ưu tiên direction + P0; không làm asset 0.7 sớm; nếu thiếu người, thuê/đặt lịch designer nhưng phải brief bằng brand book/board.
- 0.6 gấp: asset P0 phải xong trước 14/01; nếu chậm, dời switch chứ không dùng logo tạm.
- 0.8 ngày có thể 22/02 (D8): asset/campaign dời +1 tuần nếu vậy.
- 1.0 chưa chốt ngày (D11): không sản xuất press kit/GA film quá sớm; ưu tiên asset dùng lại được.
- Không để designer tự bịa claim/tính năng; copy do product-owner/GTM cung cấp version stamp; legal duyệt.
- Không dùng ảnh/AI tạo người thật/testimonial; không dùng ảnh khách hàng khi chưa xin phép.

## 11. Checklist legal

> **Không phải tư vấn pháp lý.** Mọi mục dưới đây cần luật sư/owner xác nhận. Không công khai tên/so sánh/privacy/security claim trước khi có ý kiến legal. Ngày là đề xuất; nếu legal cần thêm thời gian, dời 0.6/campaign theo gate.

### 11.1 KEPCOVE: tra cứu, nộp đơn, theo dõi

- [ ] Engage counsel có kinh nghiệm nhãn hiệu ở thị trường mục tiêu (Mỹ/EU/UK/Việt Nam và nơi khác nếu bán).
- [ ] Tra KEPCOVE: USPTO, EUIPO, UKIPO, IP Việt Nam; lớp 9 (phần mềm/ứng dụng), 42 (SaaS/phần mềm như dịch vụ), cân nhắc 35 (dịch vụ quảng cáo/thương mại), 41 (giáo dục/nội dung); tên công ty; common law; app stores; npm/PyPI/crates; GitHub/social; domain.
- [ ] Đánh giá xung đột gần giống (phonetic/visual/meaning); ý kiến bằng văn bản; nếu rủi ro cao, cân nhắc tên C hoặc thiết kế xung quanh.
- [ ] Quyết định nộp đơn, ngân sách, ưu tiên thị trường/lớp; nộp trước khi launch nếu sạch; dùng "™" theo counsel; không dùng "®" trước khi đăng ký.
- [ ] Theo dõi sau nộp (office action/opposition); lịch gia hạn; lưu hồ sơ.
- [ ] Chính sách nhãn hiệu: ai được dùng logo/tên (community, plugin, partner); quy ước badge; cấm dùng sai; kênh báo cáo.

### 11.2 FactKeep conflict

- [ ] Tài liệu hóa FactKeep Limited (Anh, company 16223670), factkeep.io, factkeep.com, RandomCodeSpace/factkeep; không liên hệ/không thỏa thuận khi chưa có chiến lược pháp lý.
- [ ] Ý kiến legal về việc rút Factkeep khỏi công khai; câu chữ thông báo đổi tên; archive/banner; CHANGELOG/migration; không "built on Factkeep"; không nêu tên bên thứ ba nếu counsel không đồng ý.
- [ ] Không dùng "factkeep.io" như của mình; không link; không mua/đàm phán nếu chưa có quyết định.
- [ ] Archive repo cũ đúng cách; không xóa lịch sử; không để người dùng nhầm; xử lý "passing off"/nhầm thương hiệu nếu có.
- [ ] Theo dõi xung đột/nhầm lẫn; kênh xử lý khiếu nại; câu trả lời mẫu.

### 11.3 Câu chuyện đổi tên, website, thông cáo

- [ ] Legal duyệt: homepage, rename statement, migration page, archive banner, release notes, email, social, FAQ, press kit, boilerplate.
- [ ] Không nói xấu FactKeep Limited/factkeep.io; không cáo buộc; không nêu chi tiết pháp lý; không nói "formerly known as Factkeep" trong hero/README.
- [ ] Không hứa tính năng/ngày trong thông báo; ghi version; giới hạn.
- [ ] Kiểm tra nhãn hiệu bên thứ ba được nhắc (Notion, Paperclip, v.v.) đúng ngữ cảnh so sánh, có nguồn/ngày.

### 11.4 So sánh đối thủ và "Notion"

- [ ] Chỉ so sánh trung thực, dựa trên nguồn công khai, có ngày; lưu bằng chứng (ảnh chụp/trang gốc).
- [ ] Không dìm hàng, không ngụ ý tài trợ/chứng thực; không dùng logo đối thủ làm của mình; không dùng "Notion clone" trong hero/tên/tagline.
- [ ] Legal review từng trang so sánh; quy tắc so sánh thương mại theo từng thị trường; cập nhật định kỳ; gỡ khi hết đúng.
- [ ] Không dùng nhãn hiệu đối thủ trong tên miền/tên gói/quảng cáo trả phí nếu legal chưa cho.

### 11.5 Privacy, dữ liệu, marketing

- [ ] Privacy policy (site, sản phẩm self-host/cloud nếu có, beta), cookies/analytics (chỉ khi có consent nếu luật yêu cầu), email marketing (consent, unsubscribe, địa chỉ, thời hạn lưu).
- [ ] Data flow: dữ liệu nào rời máy (DeepAgent → DeepSeek; trusted HTML; email; hosting; analytics); subprocessors; international transfer; retention; xóa; DSAR; breach.
- [ ] DPA cho team/enterprise; security questionnaire; mô tả đúng 0.9 (private spaces + desk + space-level; OIDC; at rest; audit; SAML/SCIM nếu có; E2E sau 1.0 trừ khi owner).
- [ ] Không claim "GDPR compliant", "zero knowledge", "E2E" khi chưa có; nói đúng "we are working toward..." nếu cần.
- [ ] Consent cho quote/case study/ảnh/người mẫu; quyền rút; dữ liệu cá nhân trong ảnh/demo (tránh).
- [ ] Email/website tuân thủ luật địa phương (CAN-SPAM, GDPR, PECR, Việt Nam nếu bán tại VN); legal xác nhận.
- [ ] Bảo mật: disclosure policy, security.txt, incident plan, backup, access control; không công bố lỗ hổng trước khi vá.

### 11.6 License, terms, thương mại

- [ ] License MIT/Apache-2.0 giữ nguyên cho phần open-source; NOTICE/copyright cập nhật; contributor terms; không đổi license âm thầm.
- [ ] Terms of Service; acceptable use; SLA/support chỉ khi có; refund/cancellation; pricing/packaging; invoice/thuế (owner/legal).
- [ ] Open-source vs paid: nói rõ phần nào miễn phí, phần nào trả phí; không "open-core" mơ hồ; không hứa "free forever" nếu chưa quyết.
- [ ] Plugin/partner: license; trademark; quy ước badge; không để plugin dùng logo như chứng thực.
- [ ] Hợp đồng nhà cung cấp/contractor/designer: IP chuyển giao; bảo mật; quyền dùng font/ảnh/nhạc; tài khoản/domain thuộc owner.

### 11.7 Sự kiện/người thật/quảng cáo

- [ ] Model/property release; music/font/icon license; consent phỏng vấn; không dùng tên khách hàng/số liệu chưa xin phép.
- [ ] Không dùng AI tạo testimonial/người thật; nếu dùng ảnh AI minh họa, ghi rõ và không giả khách hàng.
- [ ] Quảng cáo so sánh/claim tuân thủ luật địa phương; không bịa "miễn phí", "giảm giá", "khan hiếm".
- [ ] Phát ngôn của founder/team trên social: phân biệt ý kiến cá nhân vs brand; không hứa thay công ty.

### 11.8 Compliance claim

- [ ] Không nói SOC2, ISO 27001, HIPAA, PCI, GDPR/CCPA "compliant", "certified" khi chưa có chứng nhận/đánh giá pháp lý.
- [ ] Không nói "accessibility compliant/WCAG"; nói "we are building toward WCAG 2.2 AA" + điều đã test.
- [ ] 0.9: security audit 0 high/critical + tóm tắt phạm vi; DPA/subprocessor; không "enterprise-ready" chung chung.
- [ ] Nếu có yêu cầu ngành (y tế/tài chính), không nhận đến khi có đánh giá; ghi rõ giới hạn.

### 11.9 Lịch legal theo mốc

| Mốc | Việc | Hạn |
|---|---|---|
| 0.5 | Engage counsel; tra sơ bộ; domain/handle; risk memo | 01-04/01; ý kiến trước 15/01 |
| 0.6 | Ý kiến KEPCOVE; rename statement; archive/migration; site privacy/terms; comparison (nếu có) | 15/01 |
| 0.7 | So sánh Notion/đối thủ; beta email; consent case study | Trước 30/01 |
| 0.8 | Team pricing/terms; DPA (nếu bán); plugin/partner terms | Trước 0.8 |
| 0.9 | Privacy/secure claims; DPA; subprocessors; audit; cloud nếu có; enterprise | Trước 0.9 |
| 1.0 | Nhãn hiệu/gia hạn; license; press kit; GA legal; theo D11 | Trước GA |

*Lưu ý: tất cả mục trên cần owner/counsel xác nhận; đây là checklist làm việc, không thay tư vấn pháp lý.*

## 12. Internal comms và quản lý thay đổi

### 12.1 Đối tượng và nhu cầu

| Đối tượng | Cần biết gì | Khi nào | Kênh | Người |
|---|---|---|---|---|
| Owner | Gate, quyết định, rủi ro, câu chữ, ngày | Xuyên suốt | Họp/decision log | Product-owner/lead |
| Lead/engineer | Yêu cầu kỹ thuật, dữ liệu, alias, release | 01/01 trở đi | Brief + issue + rehearsal | Product-owner/engineer |
| Design/GTM | Brief, thông điệp, claim, deadline, D8/D11 | 01/01 trở đi | Brief + brand book | Product-owner |
| Checker/reviewers | Tiêu chí gate, test, bằng chứng | Trước mỗi release | Test plan | Product-owner/lead |
| Design partner/private beta | Tên mới, ngày switch (im lặng), migration, beta, giới hạn | Sau legal clearance (15-16/01) | Email cá nhân | Owner/product-owner |
| Người dùng/người theo dõi cũ (nếu có) | Đổi tên, cách migrate, alias, link cũ, hỗ trợ | 18/01 (switch) | Email/site/migration | Product-owner |
| Cộng đồng/contributor | Tên mới, repo mới, plugin/skill mới, quy ước | 18/01 | Release/README/docs | Product-owner |
| Báo chí/đối tác | Boilerplate, founder facts, câu chuyện (khi được duyệt) | 0.7/GA | Press/1:1 | Owner |

### 12.2 Message House nội bộ (trước 0.6)

- **Sự thật:** Dự án chuẩn bị đổi tên công khai sang Kepcove; sản phẩm, dữ liệu, license không đổi; repo/CLI/package/docs sẽ đổi tên.
- **Lý do:** Tên Factkeep trùng công ty/sản phẩm/repo khác, gây nhầm và rủi ro pháp lý; Kepcove là tên sạch hơn cho open-source agent workspace. Không nói chi tiết legal bên ngoài.
- **Không đổi:** sản phẩm, dữ liệu người dùng, cam kết người duyệt, license MIT/Apache; giới hạn hiện tại vẫn đúng.
- **Việc phải làm:** không tạo asset Factkeep mới; không đăng công khai; dùng "the project" khi cần; chuyển câu hỏi cho product-owner; chuẩn bị migration.
- **Thời gian:** switch 18/01/2027 nếu gate đạt; 0.6 private beta; public beta 0.7 nếu gate.
- **Không nói:** "chắc chắn sẽ launch ngày X" khi gate chưa đạt; chi tiết FactKeep Limited; "chúng tôi sẽ có cloud/SSO/encryption"; "GA 31/07" (D11 chưa chốt).

### 12.3 Thông báo nội bộ mẫu (gửi 02/01, sau khi owner duyệt)

```text
Subject: Kepcove: preparation for the public name switch

Team,

We are preparing to move the public name of the project to Kepcove. The product, the data, the licence and the way agents work do not change. The repository, command line, packages, desktop app and docs will use the new name from the switch, if the legal, identity and migration gates pass.

What this means for now:
- No new Factkeep-branded assets, posts, decks or accounts. Use "the project" until the switch.
- Do not announce or hint at the new name publicly. Domains and handles are being secured quietly.
- Questions from outside: route to [product-owner]. Default answer: "We have no announcement today."
- The switch date is 18 January 2027 if the gates pass. It can move; the gate decides, not the date.

We will share the name, migration guide, beta plan and FAQs when legal clears them.

[Product-owner]
```

*Ghi chú: không dùng "formerly Factkeep" trong email công khai; email nội bộ có thể dùng tên cũ.*

### 12.4 Liên hệ design partner / beta / người dùng cũ

- Chỉ gửi sau khi legal clearance (dự kiến 15-16/01), cá nhân hóa, không CC hàng loạt.
- Nội dung: tên mới, ngày switch, vì sao (câu legal duyệt), cái gì đổi/cái gì không, cách migrate, alias 0.6, link cũ, hỗ trợ, beta, giới hạn dữ liệu.
- Nếu họ biết tên cũ: có thể trao đổi riêng; không viết vào kênh công khai.
- Đề nghị phản hồi; không bắt ký NDA trừ khi cần; tôn trọng consent.
- Người dùng cũ (nếu có): email riêng trước switch, hướng dẫn backup, migration, rollback; hỗ trợ trong 2 tuần; không để họ tự phát hiện.

### 12.5 FAQ / câu trả lời mẫu (nội bộ; câu công khai phải legal duyệt)

| Câu hỏi | Trả lời đề xuất |
|---|---|
| Why the new name? | "The name belongs to this project alone and fits what we are building for human + agent teams." (Không bêu tên bên khác; legal duyệt.) |
| Is it the same product? | "Yes. Same product, same files, same licence. The repository, command, packages and docs use the new name." |
| What happens to my data? | "0.6 keeps the same store format and reads your files. Back up first; the migration guide covers config, desktop and server. No silent rewrite; keep the old copy." |
| What about old links? | "Old repository links redirect to the new one where GitHub supports it; the old repository is archived. The migration page lists the rest." |
| Are you related to FactKeep Limited / factkeep.io? | "No. We are not affiliated with or endorsed by them. That is part of why we chose a new name." (Chỉ dùng nếu legal duyệt; không nói "part of why" nếu chưa được phép.) |
| Will the old command keep working? | "In 0.6, `factkeep` is a temporary alias with a warning. Use `kepcove`. The alias is removed in 0.7." |
| Is it open source? | "Yes. MIT or Apache-2.0, at your choice. The repo and docs are public." |
| Is there a cloud? | "Not in 0.4. We self-host. Cloud is an owner decision; we do not sell a hosted service today." (Nếu owner chưa duyệt; 0.9 theo D6.) |
| Do agents approve? | "No. On a server, an agent can propose and take work; a person approves. A mandate can accept limited changes ahead of time; those are never called approved." |
| Is my space private? | "In 0.4, everyone in a space can read all of its pages. Use a separate space for what is private. 0.9 plans private spaces and a personal desk; permissions are space-level, not per-page per-person ACLs." (Chỉ nói 0.9 là dự kiến.) |
| Is it encrypted? | "0.4 has no encryption. 0.9 plans encryption at rest for the server folder and backups; E2E/client-side is after 1.0 unless the owner approves separately." (Chỉ khi owner duyệt công bố.) |
| When is 1.0 / GA? | "It depends on the 1.0 gate. We have not fixed a GA date yet; the owner will decide between keeping the six-month ecosystem gate or redefining it. No date is promised today." |
| Why is the website sparse? / Why no pricing? | "Open source is free. Paid plans/pricing are not announced yet." |
| I found a wrong claim | "Thank you. Please send the link and version; we will correct it and update the claim record." |

### 12.6 Kênh nội bộ, quyền và ghi chép

- Một **decision log**: ngày, người, quyết định, lý do, ảnh hưởng, deadline.
- Một **gate tracker**: gate nào xanh/vàng/đỏ, ai xác nhận, bằng chứng.
- Một **claim register** (§15.4) và **risk register** (§14).
- Product-owner là đầu mối; owner quyết; lead/engineer xác nhận kỹ thuật; design xác nhận hình ảnh; legal xác nhận pháp lý.
- Không bàn chuyện nội bộ trên kênh công khai; không chụp màn hình gửi ra ngoài; kiểm quyền truy cập tài liệu.
- Sau switch: retro, cập nhật checklist, ghi nhận người làm; không đổ lỗi cá nhân.

## 13. Launch checklists

### 13.1 Checklist chung trước mọi công bố

**Sự thật sản phẩm**

- [ ] Release notes + tag + `cargo xtask verify` cho version sẽ nói; nếu chưa có, không đăng.
- [ ] Release claim sheet được engineer/checker xác nhận; claim register cập nhật; version stamp trên mọi asset.
- [ ] Scope thật đúng với release plan hiện hành (0.8 không tree/search/index; 0.9 gate không 2 store/5 plugin; 1.0 theo D11).
- [ ] Giới hạn bắt buộc đi kèm; link `limits` đúng; không "better answers", "autonomous", "Notion clone".
- [ ] Không có khách hàng/số liệu/testimonial bịa; Fernhill ghi rõ; case study có consent.

**Pháp lý và thương hiệu**

- [ ] Legal duyệt tên/đổi tên/so sánh/privacy/security claim liên quan; không nêu tên cũ ngoài allowlist.
- [ ] Không "built on Factkeep"; không Factkeep trong hero/README/docs/social/email/asset mới.
- [ ] Logo/tagline/descriptor đúng bản đã duyệt; không board/concept; không font chưa license.
- [ ] Ảnh/người mẫu/nhạc/font/icon có quyền; logo khách hàng có consent.
- [ ] Claim không hứa cloud/SSO/SAML/E2E/ACL từng page/SOC2/2 store/5 plugin/GA date khi chưa quyết/đủ.

**Kênh và vận hành**

- [ ] Owner duyệt bản cuối; người đăng; người trả lời comment; support rota; FAQ/canned answers.
- [ ] Link checker; redirect; download; install; form; unsubscribe; SPF/DKIM/DMARC.
- [ ] Website/docs light/dark/mobile/a11y/reduced motion; ảnh có alt; caption/transcript.
- [ ] Status/incident kênh; rollback/hotfix; người quyết dừng.
- [ ] Analytics/consent; không gửi nội dung người dùng; baseline đo.
- [ ] Lịch kênh không dồn cùng ngày; không nhờ vote; đọc luật từng nền tảng.
- [ ] Không đăng trước giờ; không đăng khi gate trượt; không "đu trend" bằng tên cũ.

### 13.2 0.5 (04/01/2027): phát hành nội bộ/low-key

- [ ] Verify xanh; release notes 0.5.0 đúng; rà limits; xác nhận brand prep còn lại; không nhắc tên mới (nếu chưa switch).
- [ ] Không tạo asset marketing Factkeep mới; không công khai Kepcove.
- [ ] G0.5 đạt; việc mở có người/hạn; kế hoạch 0.6 xác nhận.
- [ ] Nội bộ đã biết đóng băng; danh sách người cần biết.

### 13.3 0.6 (18/01/2027): public switch + private beta

**Rename/legal**

- [ ] Legal clearance bằng văn bản; câu chuyện đổi tên/migration/archive duyệt; domain/handle chính đã giữ.
- [ ] Rehearsal R1-R17 đạt (phần áp dụng); data v0.4 mở được; backup/rollback; alias/environment/config/desktop.
- [ ] Repo mới/redirect/archive; README/docs/migration; zero old name ngoài allowlist.
- [ ] CLI/package/release/desktop/plugin/skills/MCP/deploy đổi tên; asset cũ giữ; version đúng.
- [ ] Site/docs/OG/favicon/404/privacy/terms/limits/migration; link check; a11y/dark/mobile.
- [ ] Email/social đổi tên; SPF/DKIM/DMARC; không đăng teaser trước.

**Sản phẩm/beta**

- [ ] 0.6 scope thật (folder/RSS, admin/researcher nếu ship; second secret; marketplace…); nếu trượt, bỏ khỏi copy; chỉ claim v0.4.
- [ ] Private beta 20-30 người; invite; instructions; feedback; limits; backup; không gọi public launch/GA.
- [ ] 10 design partner (theo release plan) hoặc ghi rõ nếu chưa; không giả.
- [ ] Support/FAQ; người trả lời; trực 48h; kênh sự cố.

**Công bố**

- [ ] Thông báo đổi tên legal duyệt; không nêu FactKeep Limited; không "built on"; không hứa 0.7.
- [ ] Không Show HN/PH ở 0.6; chỉ kênh nhẹ/GitHub/email beta/X-LinkedIn ngắn.
- [ ] Owner duyệt lần cuối; ghi giờ; monitoring T+2h/24h/72h.

### 13.4 0.7 (01/02/2027): public beta

- [ ] Gate 0.7 sản phẩm đạt (20-30 beta, 40% activation, 20% W4, 5 team pilot, 3 case study thật, real agent E2E, Quality, no P0); nếu không, dời/không gọi public beta.
- [ ] Release notes/tag/verify; claim sheet; hook test; dùng README line đúng chỗ; tagline/CTA.
- [ ] Demo film/walkthrough dùng UI thật, agent thật; Fernhill; caption/transcript/reduced motion; không cắt ghép gây hiểu nhầm.
- [ ] Show HN/PH/Reddit/LinkedIn/X/email được owner duyệt; luật nền tảng; người trả lời; không mua vote; không crosspost spam.
- [ ] Case study/quote thật có consent; không logo chưa phép; không "trusted by".
- [ ] So sánh đối thủ cập nhật + legal review; không nói xấu.
- [ ] FAQ/support/trực; rollback/dừng nếu lỗi nghiêm trọng; đo lường.
- [ ] Không gọi GA/1.0; không hứa 0.8/0.9/cloud/SSO/encryption.

### 13.5 0.8 (15/02 hoặc 22/02/2027): team beta

- [ ] D8 chốt ngày/scope; release notes/tag/verify; claim sheet; **không tree/rights/search/index**.
- [ ] Gate 0.8 sản phẩm đạt (10+ trả/cam kết, 5 team pilot, 3 case study thật, scripts/apps an toàn, plugins hiểu được, Git/Claude/REST E2E, audit/cost, Quality, no P0, 30-50% paid); nếu không, dời bán/team beta.
- [ ] Pricing/packaging owner duyệt; đúng giá/điều kiện; FAQ; không credit casino; không khan hiếm giả.
- [ ] Case study thật + consent; nêu version/ngày/phạm vi; không giấu lỗi.
- [ ] Trang dữ liệu/bảo mật nói rõ 0.8 chưa có SSO/encryption/private spaces; không "enterprise-ready".
- [ ] Plugin/partner guideline; badge; xin phép logo; không dùng logo làm logo plugin.
- [ ] Legal/terms/DPA (nếu bán); thuế/hóa đơn (owner); support pilot; đo chuyển paid.
- [ ] Không gọi 1.0; không claim tree/search/index; không claim 2 store/5 plugin.

### 13.6 0.9 (01/04/2027): RC, security, scale & enterprise

- [ ] Gate 0.9 đạt: security audit 0 high/critical; tree/rights/search/index pass suite + hai door admin sửa; private spaces/desks, encryption at rest, OIDC, audit export verified; backup/restore/migration/upgrade tested; 0 P0; Quality 8/10; docs/support; cloud/enterprise pilot nếu có. **Không gồm 2 store + 5 plugin; không phụ thuộc Postgres/S3/cloud.**
- [ ] Claim sheet đúng: tree/rights/search/index; OIDC; private spaces + desk + space-level, no per-page per-person ACL; encryption at rest server folder + backup; audit; Postgres/S3/cloud chỉ nếu có; SAML/SCIM chỉ nếu có; E2E chưa.
- [ ] Trust/Security/Data page + data flow + DPA/privacy/subprocessor + security contact; legal review; không SOC2/E2E/SAML mặc định.
- [ ] Migration 0.9 (format bump) + backup/rollback + hướng dẫn mọi máy; release notes; test.
- [ ] Cloud D6: Vision sửa nếu có; không cloud copy nếu không; managed self-host nếu không.
- [ ] Enterprise one-pager/slides/procurement; không "enterprise-ready" chung; không FUD; không hứa SLA/24/7 chưa có.
- [ ] D11 được owner chốt hoặc ít nhất không đăng ngày GA; nếu Gate-first, nói "RC/stable release", không gọi GA; nếu Date-first, chuẩn bị gate mới.
- [ ] Owner/legal/engineer duyệt; trực; đo lường.

### 13.7 1.0: GA (theo D11)

**Trước khi làm bất cứ gì:**

- [ ] D11 được chốt và ghi vào Roadmap/CHANGELOG; nếu Gate-first: GA Q1/2028 (mốc 31/01/2028); nếu Date-first: GA 31/07/2027 với gate định nghĩa lại.
- [ ] Gate 1.0 đạt theo Roadmap (2 store + 5 plugin do người khác viết pass suites 6 tháng) hoặc gate mới được ghi rõ; không nói "6 tháng" nếu chưa có.
- [ ] Nếu Gate-first: 0.9 RC 01/04/2027 đã là bản ổn định; 0.9.x/1.x ổn định; ecosystem evidence đang tích lũy.
- [ ] Nếu Date-first: 31/07 là Thứ Bảy; chốt ngày công bố/đội trực; xác nhận 5 plugin + vault/SQLite pass tại RC.

**Consolidation**

- [ ] Audit toàn bộ bề mặt; zero old name ngoài allowlist; không "built on"; alias/legacy theo lịch.
- [ ] Brand book v1.0; asset library; press kit; boilerplate; pricing; case study; legal.
- [ ] Security/trust/DPA/privacy; a11y statement (điều đã test); support/SLA; incident.
- [ ] Website/docs/dunning/invoice/partner kit/plugin badge/community kit.
- [ ] Owner sign-off; truyền thông; trực 30 ngày; đo lường; retro.

## 14. Risk register

**Thang:** Xác suất (Cao/Trung bình/Thấp) × Tác động (Cao/Trung bình/Thấp). Đây là đánh giá `[assumption]` ngày 01/01/2027, cập nhật sau mỗi gate.

| ID | Rủi ro | Xác suất | Tác động | Dấu hiệu sớm | Giảm thiểu | Owner | Khi kích hoạt |
|---|---|---|---|---|---|---|---|
| R1 | Legal chặn KEPCOVE hoặc có nhãn trùng | Trung bình | Cao | Tra cứu có mark gần giống; counsel do dự | Tra sớm 01-04/01; ý kiến trước 15/01; chuẩn bị tên C; không in/đăng trước | Owner + legal | Dừng công khai; chuyển C; cập nhật kế hoạch/asset |
| R2 | Domain/handle bị mua trước/squatting | Thấp-Trung bình | Cao | Registrar báo đã có; social 404 chuyển thành có chủ | Mua ngay 01/03/01; kiểm tại registrar; không dùng domain gần giống; legal | Owner | Dừng; đàm phán hoặc fallback; không dùng tên gần giống |
| R3 | Rò rỉ tên/teaser trước 0.6 | Trung bình | Trung bình | Có bài đăng, bio đổi, domain park | Đóng băng asset; chỉ người được biết; không đăng; domain trống; kênh nội bộ | Product-owner | Xác nhận nguồn; không đăng thêm; đẩy ngày hoặc giữ lịch nếu legal ok |
| R4 | Tên cũ Factkeep lọt lên bề mặt công khai | Cao nếu không kiểm | Cao | Grep/QA bắt được | Allowlist; audit CI; training; re-capture ảnh; legal review; migration page riêng | Product-owner/engineer | Sửa ngay; đính chính nếu đã đăng; cập nhật checklist |
| R5 | Mất/hỏng dữ liệu khi đổi tên hoặc format bump | Trung bình | Rất cao | Test migration lỗi; người dùng báo mất | Backup bắt buộc; rehearsal R1-R17; không chạy hai bản; test vault/SQLite/server/desktop/folder in step; rollback | Engineer/checker | Dừng ghi; khôi phục backup; thông báo; điều tra |
| R6 | 0.6 quá tải (connectors + agents + rename) | Cao | Cao | Rehearsal/feature chậm | Tách gate rename vs product; switch vẫn đi với v0.4 nếu rename đạt; cắt feature; beta dời; không claim trước | Owner/lead | Bỏ section chưa ship; giữ switch nếu gate; dời beta |
| R7 | 0.8 thiếu người/2 tuần (D8) | Cao | Trung bình | Burn-down chậm; makers <7 | Chốt D8 sớm; 22/02 hoặc cắt P0; tree/search/index dời 0.9; không hứa 15/02 | Owner + lead | Chuyển 22/02/cắt scope; cập nhật campaign/asset |
| R8 | 0.9 scope quá lớn (tree/rights/search/SSO/encryption/audit) | Cao | Cao | Gate đỏ; test chưa xong | 0.9 RC không phụ thuộc Postgres/S3/cloud; cắt P1; gate rõ; không claim 2 store/5 plugin | Owner + lead | Dời RC; không claim enterprise; giữ 1.0 sau gate |
| R9 | Gate 1.0 6 tháng ecosystem không khớp 31/07/2027 (D11) | Cao | Cao | Không có 5 plugin/2 store từ 0.7-0.8 | Gate-first (đề xuất): GA Q1/2028; hoặc Date-first định nghĩa lại gate rõ; không coi 31/07 là cố định | Owner | Dừng đăng ngày GA; chốt D11; cập nhật mọi kênh |
| R10 | Overclaim sản phẩm/security (cloud, SSO, E2E, SOC2, tree/search, 6 tháng) | Trung bình | Cao | Copy có từ cấm; sales hứa quá | Claim sheet/register; legal; training; audit sau campaign; người duyệt | Product-owner/legal | Gỡ/đính chính; đào tạo; cập nhật guardrail |
| R11 | "Verified/truth" bị hiểu là bảo đảm đúng | Trung bình | Trung bình | Phản hồi "sao nguồn sai?" | Không dùng verified truth; nói rõ nguồn là link/quote được ghi; approval ≠ truth; limits | Product-owner | Sửa copy; FAQ; giải thích |
| R12 | Kepcove bị đọc là app ghi chú cá nhân | Trung bình | Cao | Test 0.5 đa số nói "notes app" | Descriptor; bằng chứng open-source/team/agent; visual ledger; test; fallback C | Owner/product-owner | Đổi copy/visual; nếu vẫn thất bại, fallback C |
| R13 | Bị gọi là "Notion clone"/"AI wrapper" | Cao | Trung bình | Comment HN/Reddit | Không dùng clone trong hero; so sánh trung thực; demo fact ledger; trả lời bình tĩnh | Product-owner/GTM | Trả lời bằng bằng chứng; không tranh cãi; sửa copy nếu đúng |
| R14 | Cloud trái Vision (D6) | Trung bình | Cao | Copy/sale nói cloud trước quyết | Không bán cloud trước khi Vision sửa; D6 trước 0.7; 0.9 không phụ thuộc cloud | Owner | Bỏ copy cloud; Vision sửa nếu duyệt; managed self-host nếu không |
| R15 | Sự cố bảo mật/dữ liệu trong campaign | Thấp-Trung bình | Rất cao | Audit/cảnh báo; báo cáo lỗ hổng | Security audit; threat model; incident plan; `SECURITY.md`; trực; không claim trước; disclosure | Owner + engineer + legal | Dừng campaign; xác minh; vá; thông báo trung thực; pháp lý |
| R16 | Mô tả sai privacy 0.9 (ACL từng page, E2E, SAML mặc định) | Trung bình | Cao | Sales/FAQ dùng từ sai | Copy chính xác: space-level, private spaces + desk; OIDC default; at-rest; SAML/SCIM chỉ nếu; E2E sau 1.0; training; legal duyệt | Product-owner/legal | Sửa ngay; đào tạo; đính chính nếu công khai |
| R17 | Accessibility kém/không đạt khi launch | Trung bình | Trung bình | Contrast/keyboard test fail | WCAG 2.2 AA target; checklist; test tay; không claim khi chưa test; budget | Design/engineer | Sửa trước launch; nếu không kịp, ghi rõ chưa test và không claim |
| R18 | Hook "Your second brain has a team." bị phản ứng/hiểu sai | Trung bình | Trung bình | Test 0.5 phản hồi tiêu cực | Test trước; dùng nguyên câu; không "second brain" trần; fallback CTA/tagline | Product-owner/owner | Không dùng hook; đổi sang CTA/tagline đã duyệt |
| R19 | Áp lực "có case study" dẫn tới bịa/ghép | Trung bình | Cao | Gate 0.7 thiếu 3 case study | Không bịa; chỉ quote có consent; dùng beta feedback thật; dời gate/campaign nếu thiếu | Owner/product-owner | Dừng launch; xin/không công bố; xin ý kiến owner về gate |
| R20 | Thiếu ngân sách/người cho legal/design/security/GTM | Trung bình | Cao | Việc trễ; thuê ngoài chậm | Owner chốt sớm (D2, D4, D18); cắt scope; ưu tiên P0; không tiếc tiền legal/security | Owner | Cắt scope/dời ngày theo gate |
| R21 | Community phản ứng với đổi tên | Thấp-Trung bình | Trung bình | Comment tiêu cực; "bỏ tên cũ?" | Đổi khi chưa có người dùng; giải thích ngắn, không đổ lỗi; migration; giữ sản phẩm; không xóa critics | Product-owner | Trả lời công khai bằng câu legal duyệt; hỗ trợ migrate |
| R22 | Repo transfer/archive lỗi; mất link/issue | Thấp | Trung bình | Rehearsal không kiểm được quyền; redirect sai | Rehearsal; snapshot; không xóa; banner; test link; rollback | Engineer | Dùng phương án B; banner; migration; hỗ trợ |
| R23 | Email không tới (SPF/DKIM/DMARC)/spam | Trung bình | Trung bình | Email test vào spam | Cấu hình DNS; test; gửi nhỏ trước; consent; không mua list | Product-owner/engineer | Sửa DNS/gửi lại; không gửi hàng loạt khi chưa đạt |
| R24 | GA rơi cuối tuần/thiếu báo chí | Trung bình | Thấp-Trung bình | 31/07 là Thứ Bảy (nếu Date-first) | Chốt ngày công bố/đội trực; Gate-first Q1/2028 tránh; owner quyết | Owner/GTM | Chọn ngày công bố; chuẩn bị trước |
| R25 | Chuyển đổi 0.9 format bump làm hỏng người dùng | Trung bình | Cao | Test upgrade fail; báo lỗi | Backup bắt buộc; test R17; hướng dẫn; rollback; không vội | Engineer/checker | Dừng rollout; khôi phục; sửa; thông báo |

**Top 8 cần theo dõi tuần:** R1 (legal), R4 (old-name leak), R5 (data), R8 (0.9 scope), R9 (D11/GA), R10 (overclaim), R15 (security), R17 (a11y). R7 (D8) và R16 (privacy wording) sát sau.

**Red button (dừng công bố/launch ngay):**

- Mất dữ liệu người dùng hoặc nghi ngờ mất dữ liệu.
- Lỗ hổng bảo mật nghiêm trọng chưa vá/đang bị khai thác.
- Legal block hoặc khiếu nại nhãn hiệu/nhầm thương hiệu nghiêm trọng.
- Bề mặt công khai chính hỏng (site/CLI/download) không khắc phục được nhanh.
- Claim sai nghiêm trọng đã phát tán rộng (cloud/SSO/E2E/SOC2/case study bịa).
- Bị mạo danh/lừa đảo hoặc tài khoản bị chiếm.
- Người quyết: owner; legal cố vấn; product-owner điều phối; engineer xử lý kỹ thuật.

**Câu giữ chỗ (holding statement; legal duyệt trước khi dùng):**

- Sự cố kỹ thuật: "We are aware of an issue affecting [X]. We have paused [Y] and are investigating. We will share what we know and what we are changing as soon as we can confirm it." Không đoán nguyên nhân.
- Claim sai: "We published a claim that was not accurate for version [X]. Here is what is true: [fact]. We have corrected [asset] and updated our review process."
- Bảo mật: "We are investigating a security report. We have taken [steps]. Please follow [SECURITY.md] for updates and report details privately." Không tiết lộ chi tiết trước khi vá.
- Rename confusion: "Kepcove is the current name of this project. The earlier repository is archived; links redirect. We are not affiliated with other products or companies using a similar name." (legal duyệt)

## 15. Quyết định của owner và hồ sơ claim

### 15.1 Quyết định cần owner chốt

| ID | Quyết định | Phương án | Đề xuất | Hạn | Nếu không quyết |
|---|---|---|---|---|---|
| **D1** | Kiến trúc A' | Kepcove only, rút Factkeep khỏi công khai, đổi repo/CLI/package, alias tạm, archive repo cũ; hay giữ Factkeep | **Chọn A'** | 01-02/01/2027 | Không có kế hoạch thương hiệu; mọi thứ dừng ở nội bộ |
| **D2** | Legal: counsel, ngân sách, nộp nhãn hiệu | Mời counsel + ngân sách; hay tự tra/trì hoãn | **Mời counsel; tra trước 04/01; ý kiến trước 15/01; nộp đơn nếu sạch** | 01/01 (engage); 15/01 (ý kiến) | Không công khai KEPCOVE; 0.6 switch trượt |
| **D3** | Domain/handle/namespace | Mua `.com/.dev/.io/.app/.org`, GitHub org, X, LinkedIn, email, package names; hay tối thiểu `.com`+GitHub | **Mua bộ chính + defensive; 2FA; registrar lock** | 01-03/01/2027 | Không có địa chỉ chính thức; switch trượt |
| **D4** | Creative direction + ngân sách design | Warm archival + ledger + symbol-only (không chữ cái); hay hướng khác | **Chốt hướng nhận diện; ngân sách P0** | 02/01; assets 14/01 | Không có nhận diện; 0.6 trượt |
| **D5** | Wordmark, icon, font cuối | Chọn ứng viên serif/sans; license; wordmark/icon final | **Duyệt sau khi thấy test 16-1024px + license** | 14/01/2027 | Không in/phát hành; switch trượt |
| **D6** | Cloud/hosted & Vision | Sửa Vision để có Kepcove Cloud; hay giữ "not hosted" và chỉ managed self-host/support | **Quyết trước 0.7; nếu chọn cloud phải sửa Vision/tài liệu trước; mặc định không bán cloud** | 01/02/2027 (trước 0.9 prep) | Không nói cloud; 0.9 mặc định self-host; nếu muốn cloud, đó là đổi Vision |
| **D7** | Giá, tên gói, thời điểm đăng | Open-source free; Pro/Teams/Enterprise; cloud nếu có; giá thử nghiệm trong research là giả thuyết | **Chốt trước 0.8; công khai khi owner duyệt; không credit casino** | Trước 0.8 (15/02 hoặc 22/02) | Không đăng pricing; team beta không thu tiền hoặc theo thỏa thuận |
| **D8** | Capacity/ngày/scope 0.8 | 0.8 chỉ còn scripts/apps/plugins + Git/Claude/REST + measure/cost + audit/cost; 15/02 nếu đủ 7-8 makers/cắt P0, nếu không 22/02; tree/rights/search/index dời 0.9 | **Chọn Phương án B (đề xuất product engineering); chốt ngày 15/02 hay 22/02; cấp 7-8 makers hoặc cắt P0** | 05-08/01/2027 (trước khi làm 0.8) | Mặc định 22/02, scope B; không kể tree/search ở 0.8 |
| **D9** | Kênh và ngày campaign | 0.7 Show HN/PH/Reddit; 0.8 team beta; 0.9 enterprise; GA announcement day | **Duyệt từng kênh; không đăng khi gate trượt; 0.7 public beta; 0.6 không Show HN/PH** | Trước mỗi campaign | Không đăng; giữ private/nội bộ |
| **D10** | Campaign hook | "Your second brain has a team." nếu test đạt; nếu không dùng CTA/tagline | **Chỉ dùng sau test; fallback "Bring your agents. Keep the facts."** | 11/01/2027 (sau test) | Không dùng hook; dùng tagline/CTA |
| **D11** | Gate 1.0 vs ngày GA | Gate-first: giữ Roadmap "2 store + 5 plugin do người khác viết pass suite 6 tháng"; 0.9 RC 01/04/2027 là bản ổn định; GA Q1/2028 (mốc 31/01/2028). Date-first: GA 31/07/2027, định nghĩa lại gate (vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) và ghi rõ | **Gate-first (đề xuất); nếu Date-first phải ghi rõ gate mới và không nói "6 tháng"** | **Trước 0.8 (15/02 hoặc 22/02/2027)**; chậm nhất trước 0.9 RC | Không đăng ngày GA; không đặt cọc GA; mặc định không gọi 31/07; asset GA dùng lại được |
| **D12** | Privacy/security 0.9 | Private spaces + chia sẻ page vào space + desk; quyền cấp space, không ACL từng page; SSO OIDC mặc định; SAML/SCIM chỉ nếu khách trả + owner; encryption at rest server folder + backup; E2E sau 1.0 trừ khi owner; Postgres/S3 chỉ nếu named user + owner | **Xác nhận đúng product plan 01/01/2027** | Trước 0.9 (và trước khi viết trust page) | Không nói các tính năng này; không claim enterprise-ready; 0.9 limit |
| **D13** | Câu chuyện đổi tên & câu công khai | Có nêu tên cũ hay không; mức giải thích lý do; ai trả lời | **Legal duyệt câu ngắn, không nêu tên bên thứ ba, không "formerly" trong hero** | 15/01/2027 | Không công bố đổi tên; switch kỹ thuật vẫn làm nếu legal ok |
| **D14** | Chính sách tên cũ/CHANGELOG/archive | Bề mặt hiện hành zero old name; CHANGELOG cũ chuyển archive hay giữ + ghi chú; archive banner; migration page | **Khuyến nghị: archive lịch sử 0.1-0.4; CHANGELOG mới từ 0.6 + ghi chú; migration noindex** | 15/01/2027 | Chưa có policy; switch có thể kẹt ở bước archive/legal |
| **D15** | Alias/legacy kỹ thuật | CLI `factkeep` 0.6 only; env `FACTKEEP_*` 0.6 only hay đến 0.9; đọc config cũ đến khi nào; bundle ID mới; gỡ alias 0.7 hay kéo dài | **CLI alias 0.6; env fallback 0.6 (có thể đến 0.9 nếu muốn); đọc config cũ đến 1.x; bundle ID `com.kepcove.desktop`** | 08/01/2027 | Mặc định theo release plan (alias 0.6; gỡ 0.7); engineer chốt chi tiết; ghi rõ |
| **D16** | Tên gói/cloud/phiên bản thương hiệu | Kepcove Cloud/Pro/Teams/Enterprise; tên gói; "Kepcove for Mac" | **Chưa đặt tên trả phí ở công khai cho đến owner chốt** | Trước 0.8/0.9 | Không đăng tên gói; dùng mô tả chung; 0.8 pricing chờ |
| **D17** | Case study/testimonial/metrics công khai | Chỉ khách thật, consent, số liệu thật; có công bố tên/logo không | **Chỉ khi có consent; nêu version/ngày/phạm vi; không "trusted by" giả** | Trước 0.7 (cho 3 case study gate) | Gate 0.7 thiếu case study; dời/công bố ít hơn; không bịa |
| **D18** | Ngân sách/người | 5-7 makers + checker + 1-2 GTM/design; legal/security audit/design/photo/hosting; tiền cho 0.6-1.0 | **Cấp theo release plan; ưu tiên legal + P0 asset + security audit** | 01-05/01/2027 (và trước 0.9) | Scope cắt/dời ngày; không hứa ngày; 0.8 22/02 |
| **D19** | Thị trường/ngôn ngữ | Global English trước hay Việt Nam; có bản tiếng Việt không | **English trước (sản phẩm/docs v0.4 tiếng Anh); Việt Nam là lựa chọn phase sau nếu owner muốn** | 01-0.5 | Chỉ tiếng Anh; không hứa bản địa hóa |
| **D20** | Accessibility audit/claim | Phạm vi test (web/docs/app), ngân sách, ai làm, khi nào công bố | **Target WCAG 2.2 AA cho web/docs; test screen reader/Safari/Firefox/phone trước khi claim; budget ở 0.8-1.0** | 0.7-0.9 | Không claim "accessible"; ghi rõ chưa test; rủi ro pháp lý/niềm tin |
| **D21** | Người duyệt/xuất bản | Owner + publisher được chỉ định; quyền đăng website/GitHub/social/email; quy trình khẩn | **Owner duyệt cuối; 1 publisher chính + backup; 2FA; không chia sẻ mật khẩu** | 01-02/01/2027 | Không đăng được; hoặc đăng sai thẩm quyền |

### 15.2 Quy tắc mặc định khi owner chưa quyết

- Không có bề mặt công khai nào mang Kepcove; không tạo asset Factkeep mới; không teaser.
- D2 legal chưa xong → không switch; D4/D5 identity chưa xong → không switch.
- D8 chưa chốt → mặc định scope Phương án B + ngày 22/02/2027 cho kế hoạch nội bộ; không đăng ngày 15/02.
- D11 chưa chốt → không đăng ngày GA; không gọi 31/07 là ngày cố định; không đặt cọc báo chí/sự kiện GA; mặc định chuẩn bị theo Gate-first (Q1/2028) vì an toàn hơn.
- D6 chưa chốt → không nói cloud; coi như chưa có; 0.9 self-host/managed self-host.
- D7/D16 chưa chốt → không đăng giá/tên gói; không thu tiền.
- D10 chưa test → không dùng hook; dùng tagline/CTA.
- D12 chưa xác nhận → không nói privacy/SSO/encryption ngoài những gì v0.4/v0.6 đã ship.
- D17 chưa có → không dùng testimonial/logo/case study.
- Không công bố nào thiếu owner duyệt.

### 15.3 Decision log mẫu

| Ngày | ID | Quyết định | Lý do | Người quyết | Ảnh hưởng | Deadline |
|---|---|---|---|---|---|---|
| [ngày] | D11 | [Gate-first / Date-first] | [lý do] | Owner | Release plan, roadmap, brand/GTM, GA assets | [ngày] |

### 15.4 Claim register: mẫu và quy trình

**Mục tiêu:** mỗi câu công khai có hồ sơ; không claim nào "trôi nổi". Product-owner giữ file (đề xuất `work/brand/claim-register.md`), cập nhật trước mỗi release/campaign; owner duyệt; legal duyệt dòng nhạy cảm.

**Cột:**

| Cột | Ý nghĩa |
|---|---|
| ID | CR-001... |
| Claim (EN) | Câu/ý được nói; viết đúng như sẽ dùng |
| Version | Version đã ship + ngày kiểm (v0.4.0, v0.6.0...) |
| Bằng chứng | File/tag/docs/test/release notes/link |
| Giới hạn bắt buộc | Câu phải đi kèm; link limits |
| Trạng thái | `[validated]` / `[planned]` (không được đăng) / `[retired]` / `[draft]` |
| Duyệt bởi | Product-owner + owner; legal nếu cần |
| Ngày duyệt / rà soát lại | Ngày; khi release mới hoặc nguồn đổi |
| Asset/kênh | Website, launch, social, email, sales... |

**Dòng khởi tạo (đề xuất; owner duyệt trước khi dùng):**

| ID | Claim (EN) | Version | Bằng chứng | Giới hạn bắt buộc | Trạng thái |
|---|---|---|---|---|---|
| CR-001 | Open source under MIT or Apache-2.0, at your choice. | v0.4.0 | README, LICENSE | Không nói "free forever" nếu chưa quyết mô hình sau này | `[validated]` |
| CR-002 | Every fact keeps its source, date and history. | v0.4.0 | README, docs | Nguồn là link/quote được ghi; không tự kiểm chứng; không "verified truth" | `[validated]` |
| CR-003 | A correction adds a version; nothing is overwritten. | v0.4.0 | README, limits | Không xóa fact; đánh dấu wrong; old versions vẫn đọc được | `[validated]` |
| CR-004 | Agents propose. People approve. | v0.4.0 | README, limits | Trên server; agent không duyệt; mandate chấp nhận trước không gọi approved; không phải mọi trang chờ yes | `[validated]` |
| CR-005 | Everyone in a space can read all of its pages in 0.4. There is no encryption. | v0.4.0 | README, limits | Dùng space riêng cho việc riêng; 0.9 dự kiến private spaces + desk, at rest; không E2E | `[validated]` |
| CR-006 | Bring agents over MCP or the CLI. | v0.4.0 | README, docs | Không nói mọi app/agent OAuth; PDF/ảnh qua MCP không đọc được | `[validated]` |
| CR-007 | HTML and JavaScript run only after a person trusts that exact version. | v0.4.0 | README, limits | Kèm caveat may_reach/frame/Stop/Take it back; không action; chưa test Firefox/Safari/phone/screen reader | `[validated]` |
| CR-008 | Where agent teams work. Under human watch. | v0.4.0 README | README | Dùng làm dòng phụ/README; headline campaign 0.7 khi real agent E2E đạt; không thay tagline chính | `[validated]` (dòng phụ) |
| CR-009 | 389/400 with the server vs 399/400 with a shared Git folder, with 56% fewer tokens. | v0.4.0 | README, Vision | Chỉ trong bài kỹ thuật; scripts thay agent, Fernhill hư cấu; không nói "better answers"; không hero | `[validated]` có điều kiện |
| CR-010 | Folder and RSS sources with quote-check and stale (0.6). | v0.6.0 (dự kiến) | Release notes 0.6 | Chỉ đăng sau khi ship + test; nêu giới hạn reader; không "verify mọi thứ" | `[planned]` |
| CR-011 | Writer/builder agents, plan first, playbooks, mandates, talk to agents from anywhere (0.7). | v0.7.0 (dự kiến) | Release notes 0.7 | Chỉ sau gate 0.7; nêu giới hạn; real agent E2E | `[planned]` |
| CR-012 | OIDC, private spaces + desk + space-level permissions, encryption at rest, audit export (0.9). | v0.9.0 (dự kiến) | Release notes 0.9, audit | Không E2E/SAML mặc định/SCIM mặc định/SOC2/ACL từng page; Postgres/S3/cloud chỉ nếu có; gate 0.9 không 2 store/5 plugin | `[planned]` |
| CR-013 | Stable enough to build on; 2 store + 5 plugin by others pass suites 6 months (1.0). | v1.0.0 (theo D11) | Bằng chứng 6 tháng | Chỉ khi gate đạt; nếu Gate-first Q1/2028; nếu Date-first dùng gate định nghĩa lại, không nói "6 tháng" | `[planned]` |

**Quy trình:** đề xuất → kiểm version/bằng chứng → viết giới hạn → legal (nếu cần) → owner duyệt → ghi register → đăng → rà soát (trước release/campaign/định kỳ). Claim `[planned]` không được đăng; claim `[retired]` gỡ khỏi asset khi sửa được; claim không có dòng thì không đăng. Claim register là hồ sơ nội bộ; có thể công bố bản tóm tắt "claims and limits" nếu hữu ích.

## 16. Đo lường và sức khỏe thương hiệu

### 16.1 Hiện trạng

Tại 01/01/2027 chưa có baseline thương hiệu, chưa có website, chưa có test người dùng, chưa có khách hàng/case study. Lần đo đầu tiên là test 10-15 người ở 0.5. Mọi ngưỡng dưới đây là `[assumption]` cần owner duyệt, không phải số bịa.

### 16.2 Khung đo

| Nhóm | Câu hỏi | Cách đo | Thời điểm | Ngưỡng/quyết định đề xuất |
|---|---|---|---|---|
| **Hiểu đúng** | Người xem có nói đúng "đây là gì, cho ai"? | Phỏng vấn 10-15 người; xem tên + descriptor + demo; hỏi mở; mã hóa câu trả lời | 0.5; lặp sau 0.7 | Đa số nói đúng open-source agent workspace cho human + agent teams; nếu đa số nói "app ghi chú cá nhân" → sửa/fallback C |
| **Khác biệt** | Họ có nói được khác gì Notion/Obsidian/Paperclip? | Cùng phỏng vấn; hỏi "vì sao chọn/không chọn" | 0.5; 0.7 | Đa số nêu được fact ledger/nguồn/duyệt/file mở; nếu chỉ nói "AI" → thông điệp chưa đủ |
| **Cảm xúc** | Có thấy calm command, không thấy hype/bị quản lý? | Hỏi cảm giác bằng từ của họ; quan sát phản ứng demo | 0.5; sau campaign | Từ khóa tích cực: yên tâm, rõ, kiểm soát, có nguồn; tiêu cực: rối, sợ, thêm việc, "AI hype" → sửa |
| **Tên** | Kepcove có gợi nhầm consumer/notes app? | Hỏi trước khi giải thích; so sánh với "open-source agent workspace" | 0.5; 0.7 | Nếu đa số hiểu sai và thêm descriptor không cứu → decision gate fallback C |
| **Tagline/CTA** | Có nhớ/nhắc lại được? | Hỏi sau 24h/trong tuần; nhắc lại không nhìn | 0.5; 0.7 | Nhớ ý "facts/team/agents" hoặc "bring agents/keep facts"; nếu không, thử câu khác |
| **Hook** | "Your second brain has a team." gây hiểu gì? | Hỏi hiểu, cảm giác, có phản cảm; so với CTA | 0.5 | Nếu bị hiểu là "AI tự làm hết" hoặc phản cảm → không dùng; fallback |
| **Tin cậy** | Có tin sản phẩm giữ dữ liệu/duyệt đúng? | Câu hỏi tình huống; xem trang limits/security | 0.7; 0.9 | Tăng sau khi thấy limit thật; nếu giảm do phóng đại → dừng claim, sửa |
| **Phễu** | Từ site → cài → tạo space → nguồn → agent → output được duyệt | Analytics opt-in; sự kiện; không gửi nội dung; khảo sát | 0.6 trở đi | Theo gate release plan: >=40% activation, >=20% W4 (assumption); WVO/team/tuần >=3 |
| **Beta/team** | Người dùng có quay lại, trả tiền? | Activation, W4, pilot, paid | 0.7-0.8 | Theo gate 0.7/0.8; đo trung thực; không dùng vanity |
| **Doanh nghiệp** | Có vượt security review, pilot, mua? | Pilot, security questionnaire, đàm phán | 0.9 | Theo gate 0.9; không hứa SLA/SSO chưa có |
| **An toàn thương hiệu** | Có claim sai, lỗi old-name, phàn nàn pháp lý? | Claim audit, support, comment, legal | Liên tục | Mục tiêu 0 claim sai nghiêm trọng; 0 rò rỉ tên cũ ngoài allowlist; xử lý trong 24h |
| **Accessibility** | Có đạt tiêu chí đã công bố? | Test contrast, bàn phím, screen reader, browser | Trước claim/1.0 | Không claim "accessible" đến khi test; mục tiêu WCAG 2.2 AA cho web/docs (assumption) |
| **Cộng đồng** | Đóng góp, plugin, người dùng tự nguyện | PR/issue/plugin; không mua | 0.7-1.0 | Theo dõi, không làm North Star; không mua sao/upvote |

**North Star sản phẩm:** **Weekly Verified Outputs (WVO)**: pages/tasks/reports do agent tạo, có nguồn và được người duyệt mỗi tuần. Brand không tách khỏi North Star này; không dùng GitHub stars, số tweet, số note tạo ra làm North Star.

### 16.3 Lịch đo và báo cáo

| Thời điểm | Đo gì | Đầu ra | Người |
|---|---|---|---|
| 0.5 (05-11/01) | Test 10-15; tên/descriptor/tagline/hook/cảm xúc | Báo cáo test; khuyến nghị; quyết định copy/tên | Product-owner |
| 0.6 (18/01-01/02) | Link/redirect, beta invite/accept, câu hỏi support, old-name leak, claim audit | Báo cáo switch + brand book v0.3 | Product-owner |
| 0.7 (01/02-01/03) | Gate 0.7; nhận biết/hiểu biết sau public beta; feedback; case study | Báo cáo 2 tuần; điều chỉnh | Product-owner/GTM |
| 0.8 (15/02 hoặc 22/02-15/03) | Pilot→paid; tin cậy team; pricing; case study | Báo cáo team beta | Product-owner/GTM |
| 0.9 (01/04-01/05) | Enterprise pilot; security review; tin cậy; a11y | Báo cáo RC | Product-owner/GTM |
| 1.0 (theo D11) | Brand health cuối; audit toàn bộ; WVO; case study; NPS | Báo cáo GA; brand book v1.0 | Product-owner/owner |

### 16.4 Nguyên tắc đo

- **Có consent, ẩn danh, không lấy nội dung người dùng**; nói rõ trong privacy; không bán dữ liệu; không dark pattern.
- **Không suy diễn quá mẫu nhỏ** (10-15 người là định tính, không đại diện thống kê); ghi rõ n, ai, cách tuyển, câu hỏi.
- **Không bịa baseline/target**; nếu chưa đo, ghi "chưa có dữ liệu".
- **Không lấy vanity metrics** (stars, upvotes, impressions) làm KPI chính; dùng làm tín hiệu kênh.
- **Quyết định dựa trên dữ liệu + gate:** nếu hiểu sai nặng, sửa copy/visual hoặc fallback C; nếu claim sai, dừng và sửa; nếu gate trượt, dời.
- **Bảo mật dữ liệu nghiên cứu:** lưu trữ có kiểm soát; không để tên/email người tham gia trong repo công khai; xóa khi hết mục đích nếu được yêu cầu.

## 17. Nguồn, cập nhật và giới hạn

### 17.1 Cập nhật so với bản nháp 01/01/2027

Bản v0.1 này đã cập nhật theo phát hiện của product engineering và trao đổi với lead trong ngày 01/01/2027:

1. **D8:** 0.8 bỏ tree/search/index (`keep-one-tree`, `describe-one-interface`, `save-the-index`, `find-and-explore`) → dời sang 0.9; 0.8 chỉ còn scripts/apps/plugins + Git/Claude/REST sources + measure/cost + audit/cost; ngày 0.8 là 15/02 hoặc **22/02/2027** nếu cần 3 tuần/thiếu 7-8 makers.
2. **0.9:** thêm tree/rights/search/index; gate 0.9 **không còn** "2 store + 5 plugin bên thứ ba" (đó là gate 1.0); 0.9 RC **không phụ thuộc Postgres/S3/cloud**; Postgres/S3 chỉ nếu có named user + owner duyệt; cloud theo D6.
3. **D11:** Gate 1.0 theo Roadmap v0.4 "Two stores and five plugins by others pass the suites for six months"; không thể đồng thời với GA 31/07/2027. Release plan đề xuất **Gate-first** (giữ gate; 0.9 RC 01/04/2027 là bản ổn định; GA Q1/2028, mốc tham chiếu 31/01/2028). **Date-first** GA 31/07/2027 chỉ khi owner định nghĩa lại gate (vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) và ghi rõ vào Roadmap/CHANGELOG. D11 **chưa chốt**; 31/07 không phải ngày cố định.
4. **Privacy/SSO/encryption 0.9:** giữ đúng 3 điểm chốt: privacy = private spaces + chia sẻ page vào space + desk, quyền cấp space, không ACL từng page cho từng cá nhân; SSO mặc định OIDC, SAML/SCIM chỉ nếu khách trả tiền + owner duyệt; encryption mặc định at rest cho server folder + backup, E2E/client-side sau 1.0 trừ khi owner duyệt riêng.
5. **Dòng phụ README v0.4.0 "Where agent teams work. Under human watch."** được đưa vào hệ thông điệp như dòng phụ/campaign line, không thay tagline chính.

### 17.2 Nguồn product truth

- Tag `v0.4.0` (31/12/2026): `v0.4.0:README.md`, `v0.4.0:CHANGELOG.md`, `v0.4.0:docs/limits.md`, `docs/desktop.md`, `docs/agent-team.md`, `docs/people.md`, `docs/agents-that-run.md`, `docs/deepagent.md`, `docs/views.md`, `docs/trusted-html.md`, `docs/space-code.md`, `docs/commands.md`, `docs/server.md`, `docs/backup.md`, `knowledge/Vision.md`, `knowledge/Roadmap.md`.
- `knowledge/Roadmap.md` v0.4: gate 1.0 "Two stores and five plugins by others pass the suites for six months".
- `desktop/Info.plist`, `desktop/tauri.conf.json`, `desktop/pack.sh`, `Cargo.toml`, `crates/*/Cargo.toml`, `.github/workflows/release.yml`, `deploy/*`, `.claude-plugin/marketplace.json`, `packages/claude-code/.mcp.json`, `.mcp.json`, `packages/claude-code/skills/*` cho danh sách định danh kỹ thuật ở §9.
- Không dùng working tree 0.2 làm baseline.

### 17.3 Tài liệu chiến lược (01/01/2027, đề xuất)

- [Brand book](brand-book.md) (v0.1; đi kèm).
- [Release plan 0.5-1.0](../strategy/release-plan-0.5-1.0.md) (cập nhật §2.1 D8/D11; §3.4-3.6).
- [Plan memo 0.5-1.0](../strategy/plan-0.5-1.0-memo.md).
- [Product & engineering plan](../strategy/product-engineering-plan.md) (D8 capacity 0.8; D11 gate 1.0).
- [Brand strategy](brand-strategy-agent-workspace.md); [Positioning](../strategy/agent-workspace-positioning.md); [Decision memo v2](../strategy/alternative-positioning-memo.md); [Naming research](../research/name-fit-alternative.md); [Research: GTM](../research/oss-agent-workspace-gtm.md), [agent team platforms](../research/agent-team-platforms.md), [connectors/memory](../research/connectors-memory-market.md), [open-source workspace](../research/open-source-workspace.md).
- Concept board: [PNG](kepcove-agent-workspace-board.png), [SVG](kepcove-agent-workspace-board.svg). Board cũ: `kepcove-brand-board.png/.svg` (đã bị thay thế).
- [Marketing plan 0.6-1.0](../gtm/00-marketing-plan.md) (đã hoàn tất 01/01/2027; đối chiếu lịch/asset/claim với tài liệu này).

### 17.4 Nguồn bên ngoài chính (truy cập 01/01/2027)

- FactKeep: https://www.factkeep.io/ ; Factkeep Limited (Companies House 16223670): https://find-and-update.company-information.service.gov.uk/company/16223670 ; factkeep.com: https://factkeep.com/ ; RandomCodeSpace/factkeep: https://github.com/RandomCodeSpace/factkeep
- Kepcove domain/handle check: ghi nhận trong [name-fit-alternative.md](../research/name-fit-alternative.md) (01/01/2027); phải kiểm lại tại registrar.
- EY: https://en.yna.co.kr/view/RPR20261204000600353 ; IEEE: https://ieeexplore.ieee.org/document/11666599 ; Mem: https://get.mem.ai/blog/mem-is-shutting-down ; Obsidian: https://obsidian.md/2026/
- Notion: https://www.notion.com/pricing ; https://www.notion.com/blog/notion-ai-more-for-less
- Paperclip: https://paperclip.app/product/open-source/ ; https://github.com/paperclipai/paperclip
- Qotion: https://github.com/fastestdevalive/qotion ; Alook: https://github.com/alookai/alook ; Synapse: https://github.com/zai-org/Synapse ; Busabase: https://github.com/busabase/busabase ; AgentTeams: https://github.com/agentscope-ai/AgentTeams ; Palimpsest: https://github.com/itsskofficial/palimpsest
- AppFlowy: https://appflowy.com/ ; AFFiNE: https://affine.pro/ ; Anytype: https://anytype.io/

### 17.5 Giới hạn của kế hoạch

- **Không phải tư vấn pháp lý.** Chưa có legal clearance; chưa nộp nhãn hiệu; chưa mua domain tại thời điểm viết (chỉ ghi nhận trống 01/01/2027). Không công khai trước khi legal/owner duyệt.
- **Chưa có người dùng/khách hàng thật** được ghi nhận trong research tại 01/01/2027; repo 0 sao, chưa package; mọi gate "case study" phải có dữ liệu thật hoặc dời.
- **D8, D11 chưa chốt:** scope/ngày 0.8 và gate/ngày 1.0 có thể đổi; tài liệu này ghi cả nhánh và mặc định an toàn. Không dùng mục nào làm cam kết ngày.
- **0.9/1.0 là dự kiến:** privacy/SSO/encryption/enterprise scope theo product plan 01/01/2027; chưa ship; có thể đổi; phải đối chiếu release notes.
- **Ngân sách/người:** chưa chốt; giả định 1 owner + 1 lead + 5-7 makers + checker + 1-2 GTM/design; 0.8 cần 3 tuần hoặc 7-8 makers; 0.9 cần 6-7 makers; cần owner xác nhận.
- **Chưa có baseline thương hiệu, chưa test người dùng, chưa có nhận diện/website/ảnh cuối.** Mọi ngưỡng brand là `[assumption]`.
- **Ngày:** 0.5-0.9 theo release plan; 0.8 có thể 22/02; 1.0 chưa cố định (D11). 1.0 31/07/2027 là Thứ Bảy nếu Date-first. Gate thắng ngày.
- **Accessibility:** chưa test screen reader/Safari/Firefox/phone; không claim đạt WCAG.
- **Kênh:** luật Hacker News/Product Hunt/Reddit/X/LinkedIn/email thay đổi; đọc lại trước khi đăng.
- **Tài liệu liên quan đã hoàn tất:** product engineering plan, marketing plan, release plan; nếu số liệu/scope khác, ưu tiên release notes + product truth + quyết định owner; cập nhật đồng bộ.

*Hết Kepcove Brand Rollout Plan v0.1. Cập nhật lần cuối 01/01/2027, sau khi tiếp nhận D8/D11 và 3 điểm chốt privacy/SSO/encryption.*
