# Plan memo: Kepcove 0.5 → 1.0

**Ngày:** 01/01/2027 (tối). **Người nhận:** chủ sản phẩm. **Người gửi:** product-owner. **Trạng thái:** đề xuất, chưa duyệt. **Baseline:** tag `v0.4.0` (31/12/2026); cập nhật: `release/0.5` đã đặt `0.5.0` (commit `afe48338`, 01/01/2027, chưa thấy tag `v0.5.0`).

## Một trang

Chúng ta đang ở **0.5.0 trên `release/0.5`** (Home & first day, tour, Bring in notes, Create a space, starter pages, vault/models/profiles, self-update; thêm fix/perf). 0.5 **chưa có i18n**; 0.6-0.9 vẫn còn trống phần lớn. Đây là cách điền chúng để tới **1.0** mà vẫn giữ định vị **Kepcove = open-source agent workspace + fact ledger**, đồng thời thêm **tiếng Anh + tiếng Việt**:

| Version | Ngày | Theme | Kết quả người dùng |
|---|---|---|---|
| 0.5 | 04/01/2027 (release/0.5 đã 0.5.0 từ 01/01; chưa tag) | Home & first day, vault/router, self-update, hardening | Bản hiện tại; **chưa có i18n**; chưa thấy brand switch |
| 0.6 | 18/01/2027 | Trusted sources & first agents | Folder/RSS connector + quote-check + stale; agent admin/researcher; brand Kepcove; private beta; **L0 i18n nền (P1, không chặn gate)** |
| 0.7 | 01/02/2027 | Agent teams at work | Writer/builder, plan-before-work, team kits, talk-to-agents, playbooks, mandates; public beta; **tiếng Việt beta hành trình lõi (L1, nếu đạt)** |
| 0.8 | 15/02/2027 (hoặc 22/02 nếu cần 3 tuần) | Apps, plugins & collaboration | Scripts in a box, apps/actions, share plugins, Git/Claude/REST sources, audit/cost; team beta; **full EN+VI UI/docs T1/website (L2, nếu đủ người)** |
| 0.9 | 01/04/2027 | Security, scale & enterprise | Tree/rights/search/index, SSO/OIDC, private spaces + desks, encryption at rest, audit export, Postgres/S3 (nếu có named user + owner duyệt), cloud/enterprise; RC; **nội dung đa ngôn ngữ/team/agent/docs T2/RTL readiness (L3)** |
| 1.0 | Q1/2028 nếu giữ Roadmap gate; 31/07/2027 chỉ khi owner định nghĩa lại gate | Stable | Hợp đồng store/plugin ổn định, migration, docs, hỗ trợ, bằng chứng ecosystem 6 tháng; **i18n ổn định, EN/VI parity**; GA |

![Kepcove release roadmap 0.5 to 1.0](release-roadmap.png)

**Quy tắc:** gate thắng ngày; không launch trước khi có real agent E2E; không claim tính năng trước version; không bán cloud trước khi ship.

## Ba điểm gãy phải quyết

1. **0.8 không đủ capacity nếu ôm tree/index.** 5-6 makers × 2 tuần = 10-12 người-tuần, trong khi phạm vi ban đầu cần 24,5-35,5 người-tuần. **Đề xuất Phương án B:** 0.8 chỉ còn scripts/apps/plugins + sources + measure + cost; dời tree/interface/index/find sang 0.9 (cửa sổ 6 tuần). 0.8 giữ 15/02 chỉ khi có 7-8 makers hoặc cắt P0; nếu không là 22/02.
2. **Gate 1.0 "6 tháng" không khớp 31/07/2027.** Roadmap v0.4: "Two stores and five plugins **by others** pass the suites for six months". 0.6+6 tháng = 18/07; 0.7 = 01/08; 0.8 = 15/08; 0.9 = 01/10; trong khi plugin form đủ ở 0.8, store contract đóng băng sau tree. **Đề xuất Gate-first:** giữ nguyên gate, 0.9 RC 01/04/2027 là bản ổn định, GA **Q1/2028** (mốc tham chiếu 31/01/2028). Nếu muốn GA 31/07/2027, owner phải chủ động định nghĩa lại gate (vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) và ghi rõ trong Roadmap/CHANGELOG. Không hạ gate âm thầm.
3. **Đa ngôn ngữ (EN + VI) không thể chỉ là "dịch chuỗi".** Audit `release/0.5`: 412 file web non-test, ~1.837 chuỗi trích dẫn thô, 486 vị trí `Refused::`, 66 file docs ~107.600 từ, chưa có hạ tầng i18n. **Đề xuất:** L0 nền ở 0.6 (P1, không chặn gate), L1 tiếng Việt beta ở 0.7, L2 full EN+VI UI/CLI/lỗi/docs T1/website ở 0.8 (hoặc 0.9 nếu thiếu người), L3 nội dung đa ngôn ngữ/team/agent/RTL readiness ở 0.9, L4 ổn định ở 1.0. Cần **1 maker i18n + 1 biên tập tiếng Việt native**; ước lượng sơ bộ ~39-67 người-tuần tới 1.0, chưa kể dịch/legal. Không đủ người thì dời/cắt, **không gọi full**. Chi tiết [localization-plan.md](localization-plan.md).

## Đa ngôn ngữ (EN + VI) trong một đoạn

English vẫn là mặc định/fallback; tiếng Việt (`vi-VN`) là ngôn ngữ đầu tiên được hỗ trợ đầy đủ. UI theo người dùng, nội dung theo tác giả. **Không tự động dịch fact/quote/nguồn**; bản dịch là dẫn xuất có nguồn, có nhãn và stale theo bản gốc. Plan/playbook tiếng Việt cần bảng ngôn ngữ + nhãn dòng riêng (hiện chỉ có tiếng Anh). "Full multilingual" = EN+VI đầy đủ + nền tảng thêm ngôn ngữ thứ ba không sửa UI; không hứa ngôn ngữ thứ ba trước 1.0. Owner chốt L-D1 (scope, timing, người, content translation, giá/pháp lý Việt Nam, tagline/font). Chi tiết: [localization-plan.md](localization-plan.md).

## Vì sao thứ tự này

1. **0.6 phải có nguồn có bằng chứng trước.** Không có connector thì chỉ là MCP note app; nhưng connector phải kèm quote-check/stale, không phải ETL. `add-sources` đang 0/26 (còn mở 26); `offer-built-in-agents` 7/16 (còn mở 9); `run-another-harness` 5/6 (còn mở 1); `add-second-secret` chưa có tasks. Đây là release nặng nhất; nếu trượt, dời 0.6-0.8 mỗi bản 1 tuần. (Quy ước: `xong/tổng`.)
2. **0.7 chứng minh agent team làm việc thật.** `plan-before-the-work`, `talk-to-agents-anywhere`, `add-team-kits`, `run-playbooks`, `accept-by-mandate`; writer/builder. Đây là public beta, Show HN/PH, 5 team pilot.
3. **0.8 biến tri thức thành app/plugin và bắt đầu thu tiền.** `run-scripts-in-a-box`, `build-apps-in-a-space`, `share-plugins`, Git/Claude/REST sources, audit/cost; team beta. Tree/search/index dời sang 0.9.
4. **0.9 là tin cậy & quy mô.** Tree/rights/search/index, SSO/OIDC, private spaces + desks, encryption at rest, audit export, Postgres/S3 nếu có named user + owner duyệt, cloud/enterprise; RC. **1.0** là ổn định + bằng chứng ecosystem 6 tháng theo Roadmap; xem quyết định gate ở trên.

## Sáu quyết định lớn cần owner

1. **Cloud:** Vision hiện nói "not a hosted service". Nếu muốn Kepcove Cloud, cần sửa Vision; nếu không, 0.9 là managed self-host/support và marketing không bán cloud. Đề xuất: **không làm multi-tenant cloud trước 0.9; quyết định ở 0.7**.
2. **Rename:** Factkeep trùng FactKeep Limited/factkeep.io/factkeep.com/RandomCodeSpace/factkeep. Đề xuất A': **Kepcove là brand công khai duy nhất**; 0.5 chuẩn bị; 0.6 chuyển công khai; giữ alias `factkeep` một release; archive repo cũ. Nếu không rename, brand/marketing plan phải làm lại.
3. **Privacy/enterprise scope:** private spaces + desks (space-level, không ACL từng page); encryption at rest (E2E sau 1.0 nếu khách trả); SSO/OIDC, SAML/SCIM chỉ nếu khách trả; Postgres/S3 chỉ nếu có named user; audit export; compliance.
4. **Capacity (D8):** cấp 5-7 makers; 0.8 cần 3 tuần hoặc 7-8 makers; 0.9 cần 6-7 makers. Không đủ người thì cắt scope hoặc dời ngày theo gate.
5. **Gate 1.0 (D11):** giữ Roadmap gate → GA Q1/2028 (đề xuất) hay định nghĩa lại gate → GA 31/07/2027? Quyết định phải ghi vào Roadmap/CHANGELOG.
6. **Đa ngôn ngữ (L-D1):** phạm vi full (UI/CLI/lỗi/docs T1/T2/website/legal; `knowledge/` nội bộ giữ English); L1 beta 0.7 hay đợi 0.8; L2 0.8 hay 0.9; cấp 1 maker i18n + 1 biên tập Việt; có làm bản dịch nội dung 0.9 hay sau 1.0; ngôn ngữ thứ ba/RTL; giá/pháp lý Việt Nam; tagline Việt/font.

## Điều kiện tiên quyết

- 0.6: real connector E2E; agent admin/researcher thật; 10 design partner; Quality 8/10; brand switch xong.
- 0.7: >=40% activation; >=20% W4; 5 team pilot; 3 case study; real agent E2E; public beta.
- 0.8: 10+ trả/cam kết; 5 team pilot; apps/scripts an toàn; sources Git/Claude/REST; 3 case study.
- 0.9: security audit 0 high/critical; tree/rights/search/index; 0 P0; private spaces/desks, encryption at rest, OIDC SSO, audit export, backup/restore/migration tested; Postgres/S3/cloud không chặn RC.
- 1.0: Roadmap gate "2 store + 5 plugin do người khác viết pass suites 6 tháng" (hoặc gate owner định nghĩa lại); Quality 8/10; docs/support/migration; **i18n L4 parity/no hardcoded/adding-language test**; GA.
- i18n: L1 core journeys không English + native review (nếu claim VI beta); L2 100% UI/CLI/lỗi/docs T1/site + legal review (nếu claim EN+VI); L3 bản gốc/quote bảo toàn + team/agent locale + docs T2 + adding-language dry-run; L4 zero hardcoded + parity.

## Điều không làm

Không đua Notion parity (database/template/meeting notes); không xây vector DB; không multi-region cloud; không app store payments; không mobile full app trước 1.0; không hứa "agent thông minh hơn" hay "autonomous company"; không tự động dịch fact/quote; không dịch `knowledge/` nội bộ hay màn hình legacy; không đăng máy dịch chưa review cho legal/security/pricing. Tập trung: nguồn có bằng chứng, agent team làm việc thật, apps/plugins, tin cậy/enterprise, EN+VI.

## Tài liệu

- [Release plan chi tiết](release-plan-0.5-1.0.md)
- [Product & engineering plan](product-engineering-plan.md)
- [Localization plan (EN + VI, full multilingual)](localization-plan.md)
- [Positioning + product + GTM](agent-workspace-positioning.md)
- [Marketing plan](../gtm/00-marketing-plan.md)
- [Brand book](../brand/brand-book.md) · [Brand rollout](../brand/brand-rollout-plan.md)
- [Product-owner work index](../README.md)

**Giả định:** 1 owner + 1 lead + 5-7 makers + **1 maker i18n + 1 biên tập tiếng Việt native** + checker/reviewers + 1-2 GTM/design; 0.6 nặng nhất; 0.8 cần 3 tuần hoặc 7-8 makers; 0.9 cần 6 tuần và 6-7 makers; 1.0 cần 4 tháng ổn định + thời gian bằng chứng ecosystem. Cần owner xác nhận nhân sự/ngân sách và chốt D8/D11/L-D1.
