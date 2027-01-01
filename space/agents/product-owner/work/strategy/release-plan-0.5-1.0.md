# Release plan 0.5 → 1.0: Kepcove, open-source agent workspace với fact ledger

**Ngày:** 01/01/2027 (cập nhật tối; 02/01/2027 trước khi commit). **Người làm:** product-owner. **Trạng thái:** đề xuất cho chủ sản phẩm, chưa duyệt, chưa công bố. **Baseline kế hoạch ban đầu:** tag `v0.4.0` (31/12/2026), không phải working tree 0.2. **Baseline audit đa ngôn ngữ:** `release/0.5` (Cargo `0.5.0`, commit `afe48338`, 01/01/2027; chưa thấy tag `v0.5.0`); `release/0.5` hiện đã thêm `03d4a5be` (starter page, film) sau snapshot audit. **Nguyên tắc:** gate thắng ngày; không claim tính năng trước khi ship; không phá dữ liệu người dùng.

> **Cập nhật baseline (01/01/2027 tối):** nhánh `release/0.5` đã đặt phiên bản `0.5.0` (commit `afe48338`, 01/01/2027) với Home, tour 3 phút, Bring in notes, Create a space, starter pages, vault/models/profiles, self-update và các fix/perf. Vì vậy các mô tả trước đó của 0.5 là "hardening, không tính năng mới" đã cũ; 0.5 hiện tại là bản phát hành có tính năng. Kế hoạch 0.6-0.9 giữ nguyên phạm vi; tài liệu này bổ sung **track đa ngôn ngữ (EN + VI)**, audit trên `release/0.5`. Các tài liệu brand/marketing viết trước thời điểm này vẫn lấy mốc v0.4.0 và cần rà lại baseline 0.5 khi cập nhật.

Tài liệu liên quan: [Decision memo v2](alternative-positioning-memo.md), [Positioning + product + GTM](agent-workspace-positioning.md), [Brand strategy](../brand/brand-strategy-agent-workspace.md), [Product & engineering plan](product-engineering-plan.md), [Localization plan](localization-plan.md), [Marketing plan](../gtm/00-marketing-plan.md), [Brand book](../brand/brand-book.md), [Brand rollout](../brand/brand-rollout-plan.md).

## 0. Bảng tổng quan

![Kepcove release roadmap 0.5 to 1.0](release-roadmap.png)

| Version | Ngày dự kiến | Theme | Người dùng nhận được gì | Gate chính | Launch |
|---|---|---|---|---|---|
| **0.5** | 04/01/2027 (release/0.5 đã đặt 0.5.0 từ 01/01; chưa tag) | Bản hiện tại: Home & first day, vault/router/profiles, self-update, hardening | Người dùng mới mở Home, tour, Bring in notes, Create a space, starter pages; vault/models/profiles; self-update; **chưa có i18n** | `cargo xtask verify` xanh; không P0; release notes/artifacts; i18n không nằm trong 0.5 | Không public launch; private beta từ 0.6 |
| **0.6** | 18/01/2027 | Trusted sources & first agents | Connector folder/RSS + agent admin/researcher; nguồn có quote-check, stale; brand Kepcove | Real connector E2E; built-in agents chạy thật; 10 design partner; Quality 8/10 | Private beta (mời) |
| **0.7** | 01/02/2027 | Agent teams at work | Writer/builder, plan-before-work, team kits, talk-to-agents-anywhere, playbooks, mandates | 20-30 beta; 40% activation; 20% W4; 5 team pilot; real agent E2E | Public beta (Show HN/PH) |
| **0.8** | 15/02/2027 (hoặc 22/02 nếu cần 3 tuần; xem §2.1) | Apps, plugins & collaboration | Scripts in a box, apps/actions, share plugins, Git/Claude/REST sources, audit/cost | 10+ trả/cam kết; 5 team pilot; apps/scripts an toàn; 3 case study | Team beta, bắt đầu thu tiền |
| **0.9** | 01/04/2027 | Security, scale & enterprise | Tree/rights/search/index, SSO/OIDC, private spaces + desks, encryption at rest, audit export, Postgres/S3 (nếu có named user + owner duyệt), cloud/enterprise quyết định; RC | Security audit 0 high/critical; tree/rights/search; encryption/SSO/audit verified; 0 P0 | RC / enterprise pilot |
| **1.0** | Q1/2028 nếu giữ Roadmap gate; 31/07/2027 chỉ khi owner định nghĩa lại gate (§2.1, D11) | Stable | Hợp đồng ổn định, migration, docs, hỗ trợ, GA | Theo Roadmap v0.4: **2 store + 5 plugin do người khác viết pass suites 6 tháng**; Quality 8/10; không P0; security/docs/support xong | GA |

**Localization track (mới):** 0.6 L0 nền (không chặn gate 0.6, không claim tiếng Việt), 0.7 L1 tiếng Việt beta cho hành trình lõi, 0.8 L2 full EN + VI UI/CLI/lỗi/docs T1/website, 0.9 L3 nội dung đa ngôn ngữ/team/agent/docs T2/RTL readiness, 1.0 L4 ổn định. Chi tiết ở §3.7 và [localization-plan.md](localization-plan.md). Đây là việc tăng thêm; cần 1 maker i18n + 1 biên tập tiếng Việt native; nếu không có, L1/L2 trượt hoặc cắt scope, không hạ chuẩn.

**Giả định:** 1 owner + 1 lead + **5-7 makers** (theo Phương án B của product engineering) + checker/reviewers + 1-2 GTM/design; 0.6 cần 2,5 tuần; 0.8 cần 3 tuần hoặc 7-8 makers; 0.9 cần 6 tuần và 6-7 makers; 1.0 cần 4 tháng ổn định + thời gian tích lũy bằng chứng ecosystem. Nếu 0.6 trượt, dời 0.6-0.9 theo gate; **không dời gate 1.0 một cách âm thầm**.

## 1. Baseline: v0.4.0 và 0.5.0

**0.5.0 trên `release/0.5` (01/01/2027) thêm:** Home & first day, tour 3 phút, Bring in notes, Create a space, starter pages, vault/models/profiles, self-update, cùng fix/perf. **Chưa có i18n/tiếng Việt, chưa thấy brand switch Kepcove.** Phần 0.6-0.9 dưới đây vẫn dựa trên v0.4.0 + release/0.5; i18n bắt đầu từ 0.6.

`[validated]` từ tag v0.4.0:

- **Fact ledger:** facts có nguồn/lịch sử/as-of/stale; sửa bằng version mới, không ghi đè.
- **Pages & kinds:** pages, properties, kinds, rules, computed values/checks; views (numbers, tables, boards, cards, calendars, bars, lines, progress, text), approved drafts, personal views.
- **Trusted HTML:** scripts chạy sau khi người duyệt đúng version; frame tách biệt; quyền theo view; Stop/Take it back; không agent/mandate nào tin được.
- **Spaces as code:** kinds/rules/views/mandates as files; `space get/check/try/hand-in`; yes một lần.
- **Agents:** agent pages, handbook/skills, messages, bring back, marketplace, runner + DeepAgent + dsh, custom harness for admin; agent team tasks/plans/playbooks, approvals/mandates, roles/keys, MCP/CLI.
- **Files:** Office/PDF/CSV/text/HTML view; Office edits; folder sync; trusted HTML; Mac desktop app; installers.

**Chưa có/đang mở:** connectors tự động (`add-sources` 0/26, còn mở 26), built-in agent templates đầy đủ (`offer-built-in-agents` 7/16, còn mở 9), custom harness (`run-another-harness` 5/6, còn mở 1), second secret, private page rights, encryption, SSO, Postgres/S3, cloud/hosted. Quy ước: `xong/tổng`.

## 2. Vì sao thứ tự này

Định vị **Kepcove = open-source agent workspace + fact ledger**: agent team làm việc thật, nhưng sự thật có nguồn, thay đổi có duyệt, dữ liệu của bạn. Để định vị đứng được, cần chứng minh theo thứ tự:

1. **Nguồn vào có bằng chứng** (0.6): không có connector thì chỉ là MCP note app; nhưng connector phải kèm quote-check/stale, không phải ETL.
2. **Agent team làm việc thật** (0.7): built-in agents, plan, team kits, playbooks, conversation; người duyệt.
3. **Apps/plugins & cộng tác** (0.8): scripts an toàn, apps, share plugins, sources Git/Claude/REST, audit/cost; team bắt đầu trả tiền. Tree/search/index dời sang 0.9 (Phương án B).
4. **Tin cậy & quy mô** (0.9): tree/rights/search/index, SSO/OIDC, private spaces + desks, encryption at rest, audit export, Postgres/S3 nếu có nhu cầu, cloud/enterprise; RC.
5. **Ổn định** (1.0): hợp đồng store/plugin, migration, docs, hỗ trợ, bằng chứng ecosystem 6 tháng; GA (xem §2.1).

### 2.1 Ba điểm gãy phải xử lý

**A. Capacity 0.8.** 5-6 makers trong 2 tuần chỉ có khoảng 10-12 người-tuần, trong khi phạm vi 0.8 ban đầu (scripts + apps + plugins + sources + tree/interface/index/find) cần khoảng 24,5-35,5 người-tuần. **Đề xuất Phương án B:** 0.8 chỉ còn scripts/apps/plugins + sources mở rộng + measure + cost (15-22 người-tuần; cần 3 tuần hoặc 7+ makers); dời `keep-one-tree`, `describe-one-interface`, `save-the-index`, `find-and-explore` sang cửa sổ 6 tuần của 0.9. 0.8 giữ ngày 15/02 chỉ khi đủ 7-8 makers hoặc cắt bớt P0; nếu không, 0.8 là 22/02/2027. 0.6/0.7 giữ ngày nếu gate đạt. Chi tiết: [product engineering §5.3, D8](product-engineering-plan.md).

**B. Gate 1.0 "6 tháng ecosystem" vs 31/07/2027.** Roadmap v0.4 ghi gate 1.0: **"Two stores and five plugins by others pass the suites for six months"** (hai store và năm plugin **do người khác viết**). Tính ngày: 0.6 + 6 tháng = 18/07/2027; 0.7 + 6 tháng = 01/08/2027; 0.8 = 15/08/2027; 0.9 = 01/10/2027. Trong khi plugin form đầy đủ chỉ có ở 0.8 và store contract chỉ đóng băng sau tree (0.8/0.9). Vì vậy **không thể đồng thời đủ 6 tháng cho cả store lẫn plugin và GA 31/07/2027**. Hai lựa chọn cho owner (D11):

- **Gate-first (đề xuất, đúng nguyên tắc gate thắng ngày):** giữ nguyên gate Roadmap; 0.9 RC 01/04/2027 là bản ổn định cho người dùng; tuyển store/plugin bên thứ ba từ 0.7-0.8; **GA dự kiến Q1/2028** (mốc tham chiếu 31/01/2028) khi bằng chứng 6 tháng đủ. Không hạ gate âm thầm.
- **Date-first:** giữ GA 31/07/2027 **chỉ khi owner chủ động định nghĩa lại gate** thành "2 store hiện có (vault + SQLite) + 5 plugin bên thứ ba pass suite tại RC; 6 tháng tương thích là cam kết 1.x, đo sau GA" và ghi rõ vào Roadmap/CHANGELOG. Đây là đổi gate, không phải điều chỉnh lịch.

Ghi chú: các ngày 0.6-0.9 và tài liệu marketing/brand dùng 0.8 15/02, 1.0 31/07 như **mục tiêu**; khi owner chốt D8/D11, cập nhật đồng bộ release plan, roadmap, marketing và brand rollout. Gate luôn thắng ngày.

**C. Đa ngôn ngữ (EN + VI) là việc lớn, không phải "dịch chuỗi".** Audit `release/0.5`: 412 file web non-test, ~1.837 chuỗi trích dẫn thô, 486 vị trí `Refused::`, 66 file docs ~107.600 từ, chưa có hạ tầng i18n nào; xem [localization-plan.md](localization-plan.md) §2. Nếu cộng full EN + VI vào 0.6-0.8 mà không thêm người, sẽ lặp lại điểm gãy capacity của 0.8. **Đề xuất:** L0 nền ở 0.6 (P1, **không chặn gate**), L1 tiếng Việt beta ở 0.7, L2 full EN + VI ở 0.8 (hoặc 0.9 nếu thiếu người), L3 nội dung đa ngôn ngữ ở 0.9, L4 ổn định ở 1.0; cần **1 maker i18n từ 0.6 + 1 biên tập tiếng Việt native**. Nếu không có người/ngân sách: dời L1/L2 hoặc cắt scope, **không gọi full**; chi tiết §3.7 và L-D1.

## 3. Release-by-release

### 3.1 0.5: bản hiện tại (release/0.5, 0.5.0; tag dự kiến 04/01/2027)

**Thực tế trên nhánh:** 0.5.0 đã có Home & first day, tour 3 phút, Bring in notes, Create a space, starter pages, vault/models/profiles, self-update, và các fix/perf (Windows runner/search timing, MCP long-poll, sync save race, verify nhanh hơn). Đây là bản phát hành có tính năng, không còn là "hardening không feature" như dự thảo trước.

**Còn lại trước khi tag:** `cargo xtask verify` trên các nền tảng có runner; release notes/artifacts; owner thử; không P0. **Brand prep/rename:** chưa thấy trên nhánh `release/0.5`; cần owner/lead xác nhận. Nếu chưa làm, nén brand prep/rename rehearsal vào đầu 0.6 trước public switch, hoặc dời switch; không giả định đã xong.

**Phạm vi i18n:** **không có** trong 0.5. Track đa ngôn ngữ bắt đầu L0 ở 0.6 (không chặn gate 0.6), L1 tiếng Việt beta ở 0.7.

**Không trong 0.5:** connectors, built-in agents mới, cloud, SSO, i18n/tiếng Việt, đổi tên công khai.

**Gate 0.5:** verify xanh; không P0; release notes/artifacts rõ; 0.5.0 đúng version. **Không launch đại chúng; private beta từ 0.6.**

**Rủi ro:** gộp thêm feature vào 0.5 làm trượt ngày; brand prep chưa xong sẽ chặn 0.6 switch; đừng để i18n chen vào 0.5.

### 3.2 0.6: Trusted sources & first agents (18/01/2027), private beta

**Mục tiêu:** "Bring your data in, bring your first agents." Người dùng thấy nguồn ngoài vào theo vòng, agent biến thành fact có quote, nguồn đổi thì stale; agent admin/researcher chạy thật; sản phẩm mang tên Kepcove.

**Phạm vi:**
- **add-sources P0:** folder + RSS trước; tray/round/bookmark; reader (script hoặc agent); quote-check; source item/version/hash; stale khi item đổi/mất; source key/audit; raw content không vào store; private source; budgets/reader limits (tối thiểu); source mandate nếu kịp (P1).
- **offer-built-in-agents:** admin + researcher; one-click; key/limit/consent; dsh default; window option; finish `run-dsh-agents` (18/28, còn mở 10).
- **run-another-harness:** custom harness cho admin (5/6, còn mở 1); hoàn tất.
- **add-second-secret:** cookie + header secret; ticket cho frame; security fix.
- **add-from-a-marketplace:** finish (1/9, còn mở 8); `start-with-one-line` (5/14, còn mở 9) onboarding.
- **Brand switch:** repo/CLI/package/desktop/docs sang Kepcove; `factkeep` alias tạm; archive repo cũ; legal/domain; không "built on Factkeep".
- **Self-host first:** chưa bán cloud; installer/package; docs; known limits.
- **Localization L0 (P1, không chặn gate 0.6):** locale registry; catalog/runtime; resolution (cookie/localStorage/Accept-Language); `lang`/`dir` cho app shell/pre-app; format helpers; trích chuỗi lát cắt đầu; pseudo-locale; test i18n đầu tiên; glossary. **Không claim tiếng Việt.** Nếu chưa xong, chuyển sang 0.7; không đổi gate 0.6 vì i18n.

**Không trong 0.6:** writer/builder đầy đủ, team kits, apps/scripts, SSO, cloud, page-level privacy, tiếng Việt beta/full (chỉ L0 nền nếu kịp), website/docs tiếng Việt.

**Gate 0.6:** real connector E2E (folder/RSS → proposed facts with checked quote → stale when item changes); agent admin/researcher chạy thật với dsh, không phải script giả; source key/audit; 10 design partner; Quality 8/10 ở các journey chính; không P0; brand switch checklist xong. **Private beta 20-30 người; chưa Show HN/PH đại chúng.** L0 i18n **không** là điều kiện gate 0.6; nếu ship, chỉ là nền, không claim tiếng Việt.

**Rủi ro:** quote-check precision thấp; prompt injection qua nguồn; dsh/harness thật chưa ổn định; rename làm vỡ data/CLI; đừng mở connector quá rộng.

### 3.3 0.7: Agent teams at work (01/02/2027), public beta

**Mục tiêu:** "A team, not a chatbot." Agent team nhận việc, lập kế hoạch, phối hợp, tạo pages/tasks/output, người duyệt; public beta.

**Phạm vi:**
- **Writer/builder** templates; hoàn tất `offer-built-in-agents`.
- **plan-before-the-work:** plan as page dưới task; yes đúng version; steps thành tasks; task plan/space-from-files (3/15, còn mở 12).
- **talk-to-agents-anywhere:** một hộp từ mọi nơi; một conversation cho agent/team; questions/jobs/answers; không agent-to-agent chat (3/26, còn mở 23).
- **add-team-kits:** team wiki + data-to-report kit (5/6, còn mở 1); onboarding.
- **run-playbooks:** playbook/run/steps/yes/no; app pages (11/23, còn mở 12).
- **accept-by-mandate:** mandate checks; script? (11/19, còn mở 8); source mandate P1.
- **Agent teams:** roles/tasks/handoff via tasks; không chat giữa agent; clear.
- **Public beta:** Show HN/Product Hunt; self-host; 30-50 beta; 5 team pilot; content/case study.
- **Localization L1 (điều kiện để gọi 0.7 có tiếng Việt beta):** pre-app, onboarding/tour, Home, đọc/viết trang, Pages, Today, Tasks, Settings, search/command palette, lỗi trong luồng; chuyển ngôn ngữ; typography/dấu; ngày/giờ/số/sort; IME; plan/playbook tiếng Việt; seed/tour/agent reply cốt lõi; nhãn "Tiếng Việt (beta)"; native review. Chi tiết [localization-plan.md](localization-plan.md) §8-10.

**Không trong 0.7:** apps/actions, scripts box, share plugins, SSO, cloud, docs/website tiếng Việt đầy đủ (L2), toàn bộ UI tiếng Việt (màn hình ngoài hành trình lõi có thể còn tiếng Anh; ghi rõ).

**Gate 0.7:** 20-30 beta active; >=40% activation (source + agent + approved output trong 24h/7 ngày); >=20% W4; 5 team pilot; 3 case study; real agent E2E; Quality 8/10; no P0. **Public beta; chưa gọi GA/1.0.** Nếu L1 ship: core journeys tiếng Việt, native review ký, layout/dấu/IME/ngày/số/a11y pass, beta label; nếu L1 chưa xong: 0.7 public beta tiếng Anh và không gọi "Vietnamese supported".

**Rủi ro:** multi-agent failure 40-60% (IEEE); agent sửa sai; cost/token; kỳ vọng "autonomous company" quá mức; cần claim guardrail.

### 3.4 0.8: Apps, plugins & collaboration (15/02/2027, có thể 22/02), team beta

**Mục tiêu:** "Turn knowledge into tools." Apps/actions an toàn, scripts trong box, share plugins, thêm connector (Git/Claude/REST), audit/cost; team bắt đầu trả tiền.

**Phạm vi:**
- **run-scripts-in-a-box P0:** JS box (no file/network/clock/store/keys), script library, query order, tests/cases; P0 trước, các phần nâng cao sau.
- **build-apps-in-a-space P0:** views + actions; buttons; actions with rights/history/undo; apps pages; cases; chưa apps store/payment.
- **share-plugins:** plugin add from folder/Git; what it brings; rights; update asks again; remove; directory list (private first; public directory owner quyết).
- **add-sources mở rộng:** Git, Claude sessions, REST API; budget/chi phí; share fact có nguồn cho team.
- **Dời sang 0.9 (Phương án B):** `keep-one-tree`, `describe-one-interface`, `save-the-index`, `find-and-explore`. Lý do: capacity 0.8 và format bump (SQLite 4, vault 2, protocol 2) không nên làm trong 2 tuần.
- **measure-every-step:** speed/agent eval; Quality; performance.
- **audit/cost dashboard:** token/spend theo agent/workspace; trừ khi owner quyết khác.
- **Team beta:** bắt đầu thu tiền (self-host license/support; cloud nếu owner duyệt); pilot 3-5 seat.
- **Localization L2 (điều kiện để gọi 0.8 là English + Vietnamese):** 100% UI còn lại (mọi màn hình/trạng thái), pre-app, desktop nếu active; CLI help/lỗi người dùng; lỗi server hiển thị (ưu tiên lỗi phổ biến → đầy đủ); docs T1 tiếng Việt + README; website `/vi/` (homepage, pricing, docs landing, security/limits, FAQ) + SEO/hreflang; search/sort/a11y; translation workflow; claim register. Nếu capacity không đủ, L2 dời sang 0.9 và 0.8 chỉ còn VI beta/EN.

**Không trong 0.8:** tree/rights/search-index/interface (dời 0.9), SSO/SAML, encryption/E2E, private spaces, multi-tenant cloud, app store payments, mobile full app. **Không claim full tiếng Việt/docs T2/nội dung dịch nếu L2 chưa đạt.**

**Gate 0.8:** 10+ trả/cam kết; 5 team pilot; 3 case study; scripts/apps an toàn (cases, limits, no escape); share plugins a person hiểu; sources Git/Claude/REST E2E; audit/cost; Quality 8/10; no P0; 30-50% pilot chuyển paid. **Team beta; không gọi 1.0.** Thêm: nếu claim "English + Vietnamese", L2 phải đạt G-L2 (0 missing key/hardcoded, 0 English leakage top journeys, CLI/lỗi server, docs T1/site, native review, legal review); nếu chưa, vẫn ghi rõ English + Vietnamese beta.

**Rủi ro:** script box quá lớn (40 task); build-apps 12 task; plugin supply chain; scope creep; support self-host; không bán cloud trước khi có.

### 3.5 0.9: Security, scale & enterprise (01/04/2027), RC

**Mục tiêu:** "Trust it with the important stuff." Tree/rights/search/index, SSO/OIDC, private spaces + desks, encryption at rest, audit export, Postgres/S3 (nếu có named user + owner duyệt), cloud/enterprise; release candidate.

**Phạm vi:**
- **Tree/rights/search/index:** `keep-one-tree` bước 1-8 (hoặc 5-8 nếu 1-4 xong sớm), `describe-one-interface`, `save-the-index`, `find-and-explore`; sửa hai door admin `store.history`/`tasks` trước khi đóng page; format bump SQLite 4/vault 2/protocol 2 với migration + backup.
- **Identity & access:** SSO/OIDC; SAML/SCIM chỉ nếu có khách trả + owner duyệt; audit export; admin controls; roles/scopes.
- **Privacy:** private spaces + share page với space + desk; quyền ở cấp space, **không** có ACL từng page cho từng cá nhân; encryption at rest cho server folder + backup; E2E/client-side sau 1.0 trừ khi owner duyệt riêng; key management; data retention/legal deletion; prompt injection/connector exfiltration review.
- **Scale/store:** Postgres, S3 (chỉ nếu có named user + owner duyệt **và** đủ người; nếu không, ghi limits và không đưa vào gate); backup/restore; migration/import (Notion/Obsidian/Apple Notes?); performance; load test.
- **Cloud/enterprise:** nếu owner duyệt Vision change: hosted Kepcove Cloud beta (managed, billing, backups, support); nếu không: managed self-host/deployment service + support. Không bán cloud trước khi có.
- **Security/QA:** external security audit; threat model; penetration test; 0 high/critical; docs; SLA/support; incident/rollback; compliance readiness (không claim SOC2 nếu chưa có).
- **RC:** 0.9 freeze; 1.0 chỉ sửa lỗi/ổn định.
- **Localization L3 (nội dung đa ngôn ngữ):** metadata ngôn ngữ nội dung (qua proposal/spec nếu cần); bản dịch trang/fact dẫn xuất có provenance + stale, không tự động dịch fact/quote; team locale/workspace default; agent reply language + handbook/skill tiếng Việt; docs T2; RTL/third-language readiness; translation ops; enterprise locale controls. Nếu owner không duyệt content translation, ghi rõ giới hạn và giữ L2; không claim multilingual content.

**Không trong 0.9:** mobile full app, app store payments, feature parity Notion, vector DB, multi-region cloud (trừ khi owner duyệt), ngôn ngữ thứ ba ship thật, tự động dịch fact/quote, toàn bộ `knowledge/` nội bộ.

**Gate 0.9:** security audit 0 high/critical; tree/rights/search/index pass suite + hai door admin đã sửa; private spaces/desks, encryption at rest, OIDC SSO, audit export verified; backup/restore/migration/upgrade tested; 0 P0; Quality 8/10; docs/support; cloud/enterprise pilot nếu có. **RC.** 0.9 RC **không** phụ thuộc Postgres/S3/cloud; ecosystem (2 store + 5 plugin bên thứ ba) là điều kiện GA 1.0, bắt đầu tuyển từ 0.7-0.8. Nếu claim "multilingual-ready": G-L3 phải đạt (bản gốc/quote bảo toàn, bản dịch stale đúng, team/agent locale test, docs T2, adding-language dry-run, no P0).

**Rủi ro:** scope enterprise quá lớn; cloud Vision conflict; encryption migration; SSO/SAML; compliance claims; support 24/7; đừng hứa cloud khi chưa ship.

### 3.6 1.0: Stable (Q1/2028 nếu giữ Roadmap gate; 31/07/2027 chỉ khi owner định nghĩa lại gate), GA

**Mục tiêu:** "Stable enough to build on." Hợp đồng store/plugin ổn định; migration; docs; hỗ trợ; bằng chứng ecosystem 6 tháng; GA.

**Phạm vi:**
- Freeze store contract + plugin protocol; versioning/deprecation; migration; compatibility tests.
- Security/docs/support: security audit; privacy policy; DPA; support/SLA; incident; backups; rollback.
- Quality: theo Roadmap v0.4, **2 store + 5 plugin do người khác viết** pass suites 6 tháng; nếu owner chọn Date-first (D11), gate được định nghĩa lại rõ ràng trong Roadmap/CHANGELOG. Quality 8/10; no P0; performance/a11y; real agents E2E.
- Pricing/packaging: open-source free; Pro/Teams/Enterprise; cloud nếu có; không credit casino.
- Launch: GA; customer stories; docs; community; partner program.
- **Localization L4:** hợp đồng catalog/error/locale ổn định; không còn chuỗi hardcode; parity EN/VI; hướng dẫn và test thêm ngôn ngữ; docs/site parity; EN/VI 100%; a11y.

**Không trong 1.0:** mobile native full app, Notion parity, meeting notetaker, vector DB, paid marketplace, multi-region, ngôn ngữ thứ ba chưa kiểm, tự động dịch fact/quote.

**Gate 1.0 (theo Roadmap v0.4):** "Two stores and five plugins by others pass the suites for six months". security audit; docs; support; migration; no P0; Quality 8/10; owner sign-off. **GA.** Nếu giữ nguyên gate: GA **Q1/2028** (mốc tham chiếu 31/01/2028). Nếu owner muốn GA 31/07/2027: phải chủ động định nghĩa lại gate (vault + SQLite + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) và ghi rõ; không hạ gate âm thầm. **Thêm G-L4:** zero hardcoded user strings; EN/VI parity; docs/site parity; adding-language test; a11y; nếu chưa đạt, 1.0 không được gọi "full multilingual foundation".

### 3.7 Localization track (EN + VI), cross-cutting

Chi tiết đầy đủ: [localization-plan.md](localization-plan.md). Track này **không thay thế** phạm vi sản phẩm; nó chạy song song và chạm mọi bề mặt. **Không có i18n trong 0.5.0** (`release/0.5`).

| Phase | Version | Phạm vi chính | Gate / claim | Người |
|---|---|---|---|---|
| **L0 Nền** | 0.6, P1 không chặn gate | Registry, catalog/runtime, resolution (cookie/localStorage/Accept-Language), `lang`/`dir`, format helper, trích chuỗi lát cắt đầu, pseudo-loc, glossary, test | G-L0: EN không hồi quy; `lang` đúng; fallback test; **không claim VI**; nếu chưa xong chuyển 0.7 | 1 maker i18n + frontend + biên tập |
| **L1 Tiếng Việt beta** | 0.7 | Core journeys: pre-app, onboarding/tour, Home, đọc/viết trang, Pages, Today, Tasks, Settings, search/command palette, lỗi trong luồng; typography/dấu/IME/ngày/số/sort; playbook/plan tiếng Việt; seed/tour/agent reply cốt lõi; nhãn beta | G-L1: core journeys không English; native editor ký; layout/dấu/IME/ngày/số/a11y; beta label; no P0. Nếu chưa xong: 0.7 tiếng Anh, **không gọi Vietnamese supported** | i18n maker + biên tập + designer + QA |
| **L2 Full EN + VI** | 0.8 (hoặc 0.9 nếu capacity) | 100% UI/pre-app/desktop active; CLI help/lỗi người dùng; lỗi server hiển thị; docs T1 + README; website `/vi/` + SEO/hreflang; search/sort/a11y; bỏ beta nếu gate đạt | G-L2: 0 missing/hardcoded; 0 English leakage top journeys; CLI/server error coverage; docs T1/site; native review; legal (pricing/security); a11y; performance; no P0. Chỉ khi đạt mới claim "English + Vietnamese" | i18n maker + docs/website + biên tập + legal + QA |
| **L3 Nội dung đa ngôn ngữ** | 0.9 | Content language metadata; bản dịch dẫn xuất có provenance/stale; team locale/workspace default; agent reply language + handbook/skill vi; docs T2; RTL/third-language readiness; translation ops; enterprise controls | G-L3: bản gốc/quote bảo toàn; không auto-translate/auto-approve; bản dịch stale đúng; team/agent locale test; docs T2; adding-language dry-run; no P0 | maker nội dung/agent + docs + biên tập + reviewer |
| **L4 Ổn định** | 1.0 (theo D11) | Hợp đồng catalog/error/locale; không hardcode; parity EN/VI; hướng dẫn thêm ngôn ngữ; test; docs/site parity | G-L4: zero hardcoded; parity; adding-language test; docs/site; a11y; owner sign-off. Chỉ khi đạt mới gọi "full multilingual foundation" | lead + i18n maker + QA |

**Capacity:** ước lượng sơ bộ khoảng 39-67 người-tuần kỹ thuật tới 1.0 (chưa kể biên tập/dịch/legal/design); xem [localization-plan.md](localization-plan.md) §9.3. Cần **1 maker i18n chuyên trách từ 0.6 + 1 biên tập tiếng Việt native**; nếu không, L1/L2 trượt hoặc cắt scope (không hạ chuẩn, không gọi full). Điều này cộng thêm vào capacity 0.8/0.9 vốn đã căng; owner cần chốt L-D1 trước 0.6.

**Quyết định owner:** L-D1 trong [localization-plan.md](localization-plan.md) §12 và §8 bên dưới: phạm vi full; beta 0.7 hay đợi 0.8; người/ngân sách; content translation; ngôn ngữ thứ ba/RTL; giá/pháp lý Việt Nam; tagline Việt; font.

## 4. Workstreams song song

| Workstream | Owner | 0.5 | 0.6 | 0.7 | 0.8 | 0.9 | 1.0 |
|---|---|---|---|---|---|---|---|
| Sources/connectors | engineer | thiết kế | folder/RSS | source mandate/reader | Git/Claude/REST, budget/share | scale/security | stable |
| Agent team | engineer | built-in templates | admin/researcher | writer/builder, plan, team, playbooks | scripts/apps | enterprise | stable |
| Apps/scripts | engineer | không | không | không | scripts P0, apps/actions | hardening | stable |
| Tree / rights / search | engineer | không | không | không | không | tree/rights/search/index | stable |
| Ecosystem (2 store + 5 plugin by others) | owner + lead + devrel/support | không | không | bắt đầu tuyển plugin | bắt đầu tuyển store + plugin | clock 6 tháng | GA khi đủ |
| Brand rename | owner + engineer + design | legal/domain/rehearsal | **switch Kepcove** | campaigns | campaigns | enterprise brand | consolidation |
| Cloud/enterprise | owner + engineer | quyết định | không | không | quyết định lại: cloud beta nếu duyệt | SSO/encryption/audit | GA |
| Security | engineer + reviewer | fixes | second secret | threat model | scripts/plugins | audit/pen test | ongoing |
| Docs/support | product-owner + engineer | limits/docs | beta docs | public docs | team docs | enterprise docs | GA docs |
| Marketing | marketing | brand prep | private beta | public beta | team beta | RC/enterprise | GA |
| Localization (EN + VI) | i18n maker + biên tập Việt + product-owner | không | L0 nền (P1, không chặn gate) | L1 tiếng Việt beta core | L2 full EN+VI UI/CLI/lỗi/docs T1/site | L3 nội dung/team/agent/docs T2/RTL readiness | L4 ổn định, parity, hướng dẫn thêm ngôn ngữ |
| Quality/evals | checker | verify | connector/agent eval | team eval | apps/scripts eval | security/scale | 6-month evidence |

## 5. Metrics và gate chất lượng

**North Star:** **Weekly Verified Outputs (WVO)**: pages/tasks/reports do agent tạo, có nguồn và được người duyệt/tuần.

| Nhóm | Chỉ số | Ngưỡng |
|---|---|---|
| Activation | source + agent + approved output trong 24h/7 ngày | >=40% (0.7) |
| Retention | W4 return | >=20% (0.7) |
| Giá trị | WVO/team/tuần | >=3 |
| Tin cậy | % output có nguồn + duyệt | 100% mặc định |
| Tin cậy | silent edits | 0 |
| Tin cậy | rollback | <1 phút |
| Doanh thu | free -> paid | >=5-10% sau 60 ngày (0.8) |
| Team | pilot -> trả | >=2/5 (0.8), 30-50% (0.9) |
| Chất lượng | Quality dimensions | 8/10 mỗi chiều |
| Kỹ thuật | `cargo xtask verify` | xanh mỗi release |
| Bảo mật | high/critical | 0 (0.9/1.0) |
| Ổn định | P0 | 0 |
| Đa ngôn ngữ | hardcoded/missing key; English leakage trên top journeys | 0 (L1/L2); UI/CLI/lỗi/docs T1/site coverage theo gate |
| Đa ngôn ngữ | docs T1/T2, website `/vi/`, hreflang, native review | theo G-L2/G-L3; không claim trước |
| Đa ngôn ngữ | first-load/bundle; font; a11y | trong ngân sách; WCAG 2.2 AA checklist; no P0 |

**Không dùng** GitHub stars, số tweet, hay số note tạo ra làm North Star.

## 6. Resourcing (giả định)

- **Owner:** quyết định Vision/cloud, tên/legal, giá, release, thử nghiệm; không quản lý từng task.
- **Lead:** chia việc, merge, chạy verify, báo cáo; 1.
- **Makers:** 5-7 (sources, agents, apps/scripts, tree/server, security/enterprise, brand/CLI/package, docs); 1-2 part-time. 0.8 cần 3 tuần hoặc 7-8 makers; 0.9 cần 6-7 makers. Nếu không đủ, cắt scope theo gate (xem §2.1, D8).
- **Localization:** 1 maker i18n chuyên trách từ 0.6 + 1 biên tập tiếng Việt native (kiêm copywriter/QA ngôn ngữ) + ngân sách dịch/legal; ước lượng sơ bộ 39-67 người-tuần kỹ thuật tới 1.0 (chưa kể biên tập/dịch/design/legal), `[assumption]`. Nếu không có hai người này, L1/L2 phải dời hoặc cắt; không thể vừa giữ toàn bộ P0/P1 cũ vừa full i18n với cùng 5-7 makers.
- **Checker:** 1, chạy journey thật, chấm Quality; không đọc code.
- **Reviewers:** 1-2, review bảo mật/kiến trúc.
- **Design/GTM:** 1-2; marketing, brand, sales.
- **Ước lượng thô:** 0.5 1 tuần; 0.6 2,5-3 tuần; 0.7 2 tuần; 0.8 3 tuần; 0.9 6 tuần; 1.0 4 tháng ổn định + thời gian tích lũy bằng chứng ecosystem; cộng buffer 20-30%. `[assumption]` cần owner xác nhận nhân sự thực tế. Nếu owner chọn Gate-first (đề xuất), GA là Q1/2028; nếu muốn GA 31/07/2027, phải định nghĩa lại gate theo D11.

## 7. Rủi ro & quyết định

| Rủi ro | Mức | Giảm thiểu |
|---|---|---|
| 0.6 quá tải (connectors + agents + rename) | Cao | Ship folder/RSS trước; Git/Claude/REST sang 0.8; rename rehearsal 0.5; nếu trượt, dời 0.6-0.8 1 tuần |
| Capacity 0.8/0.9 không đủ makers | Cao | Phương án B: dời tree/interface/index/find sang 0.9; 0.8 3 tuần hoặc 7-8 makers; 0.9 6-7 makers; cắt P1; nếu không đủ thì dời ngày theo gate |
| i18n cộng thêm làm quá tải 0.6-0.9 | Cao | L0 không chặn gate 0.6; L1/L2 có điều kiện; cấp 1 maker i18n + 1 biên tập Việt từ 0.6; nếu không, dời L1/L2 hoặc cắt L3; không gọi full |
| Dịch sai nghĩa/claim (security, pricing, legal) hoặc English leakage | Cao | Biên tập native + legal review; claim register; không đăng máy dịch; gate L1/L2; nhãn beta; fallback; checker |
| Layout/dấu/IME/font/bundle vỡ khi thêm tiếng Việt | Cao | Pseudo-loc; test 320-1440/200%; font/line-height/tracking; IME Telex/VNI; catalog lazy; ngân sách first-load; a11y |
| Server errors khó bản địa (486 vị trí) | Cao | `code` ổn định; catalog/mapping cho lỗi hiển thị; ưu tiên lỗi phổ biến; fallback; message_key/params sau; không dịch log nội bộ |
| Bản dịch nội dung làm sai fact/quote | Cao | Không auto-dịch; bản dịch dẫn xuất có provenance; quote-check gốc; stale theo version; review; dừng nếu không giữ nguồn |
| Docs bản dịch cũ/lệch nguồn | Trung bình | Manifest hash; stale banner; fallback; không index bản cũ; quy trình cập nhật; legal review |
| Plan/playbook tiếng Việt false positive | Cao | Bảng ngôn ngữ + corpus test + review; giữ English syntax; docs/limits; nếu chưa làm, L1 không claim playbook Việt |
| Gate 1.0 "2 store + 5 plugin do người khác viết pass 6 tháng" không khớp 31/07/2027 | Cao | Gate-first: GA Q1/2028 (đề xuất); nếu owner muốn 31/07/2027 thì phải định nghĩa lại gate và ghi rõ; không hạ gate âm thầm |
| Cloud trái Vision | Cao | Không bán cloud trước khi owner duyệt Vision; 0.9 có thể là managed self-host/support |
| Rename vỡ CLI/data/docs | Cao | Alias `factkeep` một release; store format không đổi; test migration; archive repo cũ; legal trước |
| Security/connector/prompt injection | Cao | Source tray/quote-check; second secret; principal/audit; external audit 0.9 |
| Scope creep apps/enterprise | Cao | Không làm Notion parity, meeting notes, vector DB; cắt P1/P2; gate |
| Multi-agent failure/cost | Trung bình | Claim guardrail; budgets; approvals; eval; không hứa autonomous |
| Self-host support | Trung bình | Docs; installer; managed support; không hứa 24/7 trước khi có |
| Marketing overclaim | Cao | Chỉ claim version đã ship; no "better answers"; no "Notion clone" hero; beta labels |
| WTP team chưa chứng minh | Trung bình | 10-15 phỏng vấn; pilot trả tiền; pricing test 0.7/0.8 |

## 8. Việc cần owner quyết

1. **Cloud:** có duyệt Vision change để làm hosted Kepcove Cloud không? Nếu không, 0.9 là managed self-host/support; marketing không bán cloud.
2. **Rename:** chốt A' (Kepcove only; repo/CLI/package rename; alias `factkeep` tạm; archive repo cũ). Nếu không, brand/marketing plan phải làm lại.
3. **Dates & capacity:** chấp nhận 0.5 04/01 (release/0.5 đã 0.5.0 từ 01/01; chưa tag), 0.6 18/01, 0.7 01/02, 0.8 15/02 (hoặc 22/02 nếu 3 tuần), 0.9 01/04; và cấp **5-7 makers + 1 maker i18n + 1 biên tập Việt** (0.8 cần 3 tuần hoặc 7-8 makers; 0.9 cần 6-7 makers). Nếu không đủ người, cắt scope hoặc dời ngày theo gate; i18n có thể dời L1/L2.
4. **Privacy/enterprise scope:** private spaces + desks (space-level, không ACL từng page); encryption at rest (E2E sau 1.0?); SSO/OIDC, SAML/SCIM chỉ nếu khách trả; Postgres/S3 chỉ nếu có named user; audit export; compliance.
5. **Pricing:** open-source free; Pro/Teams/Enterprise; cloud/managed support; không credit.
6. **Mobile:** giữ Mac app; iPhone/Android companion sau 1.0 hay 0.9? (không chặn 1.0).
7. **Ngân sách/người:** legal/domain, security audit, hosting, design, GTM.
8. **Gate 1.0 vs ngày (D11):** giữ Roadmap gate "2 store + 5 plugin do người khác viết pass 6 tháng" → GA Q1/2028 (đề xuất) hay định nghĩa lại gate → GA 31/07/2027? Quyết định này phải ghi vào Roadmap/CHANGELOG; không hạ gate âm thầm.
9. **Đa ngôn ngữ (L-D1):** chốt phạm vi "full" (UI/CLI/lỗi/docs T1/T2/website/legal; nội bộ `knowledge/` giữ English), ngôn ngữ (EN default + VI first-class), timing (L1 beta 0.7 hay đợi 0.8; L2 0.8 hay 0.9), người/ngân sách (1 maker i18n + 1 biên tập Việt), bản dịch nội dung có provenance (0.9 hay sau 1.0), ngôn ngữ thứ ba/RTL readiness, giá/pháp lý Việt Nam, tagline Việt, font. Chi tiết: [localization-plan.md](localization-plan.md) §12.

## 9. Nguồn

- `v0.4.0` tag: CHANGELOG, README, docs/limits, docs/agents-that-run, knowledge/Quality, knowledge/Team, knowledge/Roadmap.
- `release/0.5` (Cargo `0.5.0`, commit `afe48338`, 01/01/2027): CHANGELOG, README, docs/limits, web/app, crates/server, crates/cli, crates/core/steps, desktop, docs, kits; audit đa ngôn ngữ trong [localization-plan.md](localization-plan.md).
- `v0.4.0` proposals: add-sources, offer-built-in-agents, run-another-harness, add-second-secret, add-from-a-marketplace, plan-before-the-work, talk-to-agents-anywhere, add-team-kits, run-playbooks, accept-by-mandate, run-scripts-in-a-box, build-apps-in-a-space, share-plugins, measure-every-step.
- [Positioning + product + GTM](agent-workspace-positioning.md); [Decision memo v2](alternative-positioning-memo.md); [Localization plan](localization-plan.md); [Nghiên cứu định vị thay thế](../research/alternative-positioning.md).
