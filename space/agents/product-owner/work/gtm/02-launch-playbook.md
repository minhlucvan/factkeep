# 02 — Launch playbook: Kepcove 0.6 → 1.0

**Ngày:** 01/01/2027. **Trạng thái:** kế hoạch cho owner duyệt, chưa công bố. **Baseline:** tag `v0.4.0`; kế hoạch release: [release-plan-0.5-1.0.md](../strategy/release-plan-0.5-1.0.md); định vị/claim/ICP: [00-marketing-plan.md](00-marketing-plan.md); copy: [01-website-copy.md](01-website-copy.md); nội dung: [03-content-seo.md](03-content-seo.md); bán hàng & partner: [04-sales-playbook.md](04-sales-playbook.md).

**Luật số 1: gate thắng ngày.** Không launch vì đến ngày; không hạ gate để kịp ngày. Không đăng tính năng chưa ship; không bịa số/khách/case study. Mọi post phải khai báo "I'm one of the makers", nêu giới hạn, và không bao giờ mua upvote/nhờ bạn bè vote.

**Phân vai:** **Owner** — quyết định go/no-go, ngân sách, giá, cloud, phát ngôn chính; **Lead** — nội dung kỹ thuật, release notes, xác nhận claim; **Marketing lead** — kế hoạch, copy, kênh, đo lường, sổ kênh; **Engineer** — build, demo, docs, sửa lỗi; **Designer** — visual, video, gallery; **Checker** — chạy journey thật, chấm Quality, xác minh số; **Sales (owner + marketing từ 0.8)** — pilot, partner, case study.

---

## 0. Snapshot sẵn sàng (theo tag `v0.4.0`; task xong/tổng)

| Thay đổi | Tiến độ | Release | Ghi chú cho launch |
|---|---|---|---|
| `add-sources` | **0/26** | 0.6 (P0 folder/RSS) | Chưa có dòng code; là điều kiện tiên quyết của 0.6 |
| `offer-built-in-agents` | **7/16** | 0.6 (admin/researcher) → 0.7 (writer/builder) | Còn 9 task |
| `run-another-harness` | **5/6** | 0.6 | Còn 1 task |
| `add-second-secret` | chưa có tasks | 0.6 | Bảo mật cookie/header; không phải điểm bán |
| `add-from-a-marketplace` | 1/9 | 0.6 | Marketplace hoàn tất |
| `start-with-one-line` | 5/14 | 0.6 | Onboarding một dòng |
| `plan-before-the-work` | 3/15 | 0.7 | Còn 12 task |
| `talk-to-agents-anywhere` | 3/26 | 0.7 | Còn 23 task |
| `add-team-kits` | 5/6 | 0.7 | Gần xong |
| `run-playbooks` | 11/23 | 0.7 | Còn 12 task |
| `accept-by-mandate` | 11/19 | 0.7 | Còn 8 task |
| `run-scripts-in-a-box` | 2/42 | 0.8 | Còn 40 task — rủi ro lớn nhất 0.8 |
| `build-apps-in-a-space` | 0/12 | 0.8 | Chưa bắt đầu |
| `share-plugins` | (proposal) | 0.8 | Phụ thuộc 0.7-0.8 |
| `keep-one-tree` / `describe-one-interface` / `save-the-index` / `find-and-explore` | 7/50 · 14/29 · 13/22 · 8/19 | **0.9** (dời từ 0.8) | Tree/rights/search/index; khối lượng lớn — nằm trong cửa sổ 6 tuần của 0.9 |
| `measure-every-step` | (proposal) | 0.8 | Speed + eval |
| SSO/OIDC, private spaces + desks, encryption at rest, audit export, Postgres/S3 (nếu có named user + owner duyệt) | chưa có change tương ứng trong tag | 0.9 | Chưa estimate; rủi ro lớn nhất 0.9 |

**Kết luận cho marketing:** 0.6 (18/01) và 0.7 (01/02) rất căng; 0.8 cần 3 tuần hoặc 7-8 makers; 0.9 nặng (tree/rights/search + SSO/OIDC + encryption at rest + audit). **Không đặt launch đại chúng lên ngày chưa có nền.** Chuẩn bị sẵn phương án hoãn/hạ cấp cho từng mốc; owner quyết định tại go/no-go T-3.

**✅ Đã chốt theo [release plan §2.1](../strategy/release-plan-0.5-1.0.md) + [product-engineering-plan](../strategy/product-engineering-plan.md) (Phương án B):**
- **0.8 (15/02, hoặc 22/02 nếu cần 3 tuần):** chỉ scripts-in-a-box, apps/actions, share plugins, Git/Claude/REST sources, measure/cost, audit/cost, bắt đầu thu tiền self-host/support. **Bỏ search/index/tree — dời sang 0.9.** 0.8 giữ 15/02 chỉ khi đủ 7-8 makers hoặc cắt P0; nếu không là 22/02.
- **0.9 (01/04, RC):** theme **Security, scale & enterprise**; thêm tree/rights/search/index (keep-one-tree, describe-one-interface, save-the-index, find-and-explore); **RC không phụ thuộc Postgres/S3/cloud**; **gate 0.9 không còn "2 store/5 plugin"** — ecosystem (2 store + 5 plugin do người khác viết) là điều kiện GA 1.0, bắt đầu tuyển từ 0.7-0.8.
- **1.0 (GA):** **Gate-first (đề xuất): Q1/2028, mốc 31/01/2028** nếu giữ Roadmap gate "2 store + 5 plugin do người khác viết pass suites 6 tháng"; **31/07/2027 chỉ khi owner định nghĩa lại gate (D11)**. 0.9 RC 01/04/2027 là bản ổn định cho người dùng.
- **Marketing bám release đã ship:** không giữ claim cho tính năng dời; 0.8/1.0 là mục tiêu, gate thắng ngày; owner chốt D8/D11/D15. 0.6/0.7 có thể cắt P1 theo capacity (onboarding 3.x/4.x, marketplace P1, private source; team kind, playbook events, data-to-report kit, source mandate...).

---

## 1. Nguyên tắc và phân vai

1. **Chỉ launch thứ chạy thử được.** Show HN/PH cần bản dùng ngay (demo + quickstart + docs); landing page đơn thuần là không đủ và vi phạm luật Show HN.
2. **Một kênh, một lần, một thông điệp.** Không đăng cùng nội dung nhiều sub cùng lúc; không relaunch trong 2 tuần; mỗi release có 1 thông điệp chính.
3. **Claim freeze T-7.** Từ T-7, copy/claim bị khóa; chỉ sửa lỗi chính tả và điều kiện do pháp lý. Mọi thay đổi lớn cần marketing + lead duyệt.
4. **Hai người duyệt trước khi đăng.** Marketing + lead/engineer (và legal cho comparison/enterprise). Ghi vào sổ publish: ngày, version, người duyệt.
5. **Nói giới hạn trong cùng bài.** Mỗi launch post có phần "what doesn't work yet" + link limits. Đây là lợi thế niềm tin, không phải điểm yếu.
6. **Khai báo & tôn trọng cộng đồng.** "I'm one of the makers"; đọc rules từng kênh; không mua upvote; không tài khoản ảo; không tranh cãi khi bị xoá.
7. **Đo trước, khoe sau.** Không báo "thành công" nếu chưa có activation; launch scorecard T+7; đọc số một cách trung thực.
8. **Không hứa cloud/Pro/SSO/OIDC/encryption.** Nếu khách hỏi: "self-host là mặc định; hosted đang được cân nhắc, chỉ bán khi ship"; không nói "encrypted" trần, không hứa SAML/SCIM/E2E mặc định.

**RACI gọn:** assets → marketing (copy) + designer (visual) + engineer (docs/demo); go/no-go → owner quyết, lead tư vấn, checker xác minh; kênh → marketing (owner phát ngôn trên HN/PH/Reddit, trả lời comment cùng lead/engineer); sales/partner → owner + marketing; số liệu → marketing + checker.

---

## 2. Lịch launch tổng

| Release | Ngày | Loại launch | Go/no-go | Kênh chính | Người chính | Fallback nếu gate trượt |
|---|---|---|---|---|---|---|
| 0.5 | 04/01 (T2) | Nội bộ/low-key; release/0.5 đã 0.5.0 (Home/onboarding/vault/router/self-update) | 04/01 | Không | Lead + owner | Không public launch; chưa có i18n; brand prep còn lại phải xong trước 0.6 switch |
| 0.6 | 18/01 (T2) | Private beta (20-30 invite) | 15/01 | Email/DM 1:1, waitlist, GitHub release notes, 2 bài nền | Marketing + owner + engineer | Dời 0.6 và 0.7-0.8 mỗi bản +1 tuần; vẫn chỉ private |
| 0.7 | 01/02 (T2) | Public beta | 29/01 | Show HN, Product Hunt, blog, comparison, GitHub, Reddit, newsletter, YouTube, agency | Marketing lead + owner + design + engineer + checker | Dời public beta 1-2 tuần; giữ private beta; **không** Show HN/PH khi chưa đủ demo/activation |
| 0.8 | 15/02 (T2) hoặc **22/02 nếu cần 3 tuần** | Team beta (bắt đầu thu tiền self-host/support) | 12/02 (hoặc 19/02) | Founder sales, agency, case study, blog apps/plugins, Reddit value, webinar | Owner + marketing + engineer + design | Release kỹ thuật 0.8 nếu kịp; **team beta launch dời 2-4 tuần** tới khi có 10+ trả/cam kết; không tuyên bố doanh thu giả |
| 0.9 | 01/04 (T5) | RC / enterprise pilot | 25/03 | Enterprise/agency outreach, trust/security page, LinkedIn, webinar, docs | Owner + lead + marketing | Dời RC tới khi audit 0 high/critical + tree/rights/search + SSO/OIDC, private spaces + desks, encryption at rest verified; **RC không phụ thuộc Postgres/S3/cloud** |
| 1.0 | **Q1/2028 (mốc 31/01/2028)** nếu giữ Roadmap gate; **31/07/2027 chỉ khi owner định nghĩa lại gate (D11)** | GA | T-7 trước ngày GA đã chốt | Show HN/PH (nếu khác rõ), newsletter, podcast/YouTube, customer stories, partner program, launch film | Owner + lead + marketing + sales + design | **Không gọi 1.0/GA** khi chưa đủ gate (**2 store + 5 plugin do người khác viết pass suites 6 tháng**, audit, docs/support/migration) |

**Ghi chú ngày (D11/D16):** **Gate-first (đề xuất):** giữ Roadmap gate → GA **Q1/2028** (mốc 31/01/2028); 0.9 RC 01/04/2027 là bản ổn định cho người dùng; GA launch khi bằng chứng 6 tháng đủ. **Date-first:** GA 31/07/2027 chỉ khi owner chủ động định nghĩa lại gate (2 store hiện có + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) và ghi rõ vào Roadmap/CHANGELOG; khi đó 31/07 là Thứ Bảy → launch week 26-30/07, comms chính 29/07 (hoặc owner dời release lên 29/07). `[owner quyết]` Ngày 0.8/1.0 là **mục tiêu, gate thắng ngày**.

---

## 3. Checklist theo release

### 3.1 0.6 — Trusted sources & first agents (private beta, 18/01)

**Mục tiêu:** 20-30 beta invite, 10 design partner, activation ≥40% (đo sau 7 ngày), 0 lỗi P0.

**Gate go/no-go (15/01):**
- [ ] `add-sources` P0: folder + RSS chạy E2E: source được duyệt → items vào tray → reader đề xuất fact có quote → runner check quote → fact rests on item; item đổi/mất → stale.
- [ ] Raw content không vào store; key/password bị giữ lại; source key/audit; private source hoạt động trong space 1 người.
- [ ] `offer-built-in-agents`: admin + researcher chạy thật với `dsh` (không phải script giả); key + limit + consent; window option; `run-another-harness` xong (5/6 → 6/6).
- [ ] `add-second-secret`; marketplace hoàn tất; onboarding một dòng; brand switch checklist (repo/CLI/package/desktop/docs/alias `factkeep`/archive repo cũ/legal/domain).
- [ ] Store format không phá dữ liệu; migration/alias test; `cargo xtask verify` xanh; Quality 8/10 journey chính; 0 P0.
- [ ] 10 design partner đã đồng ý; 20-30 beta invite sẵn sàng; onboarding checklist + form đo activation; FAQ limits.

**Asset:** release notes + CHANGELOG công khai; README mới (Kepcove); docs/sources + quickstart; demo video 2-3 phút (công ty bịa, agent thật nếu có); 2 bài nền tảng (xem [03](03-content-seo.md)); email mời beta; onboarding checklist; limits/FAQ.

**Kênh:** 1:1 email/DM tới design partner + waitlist đã chọn; GitHub release notes; blog 2 bài; **không** Show HN/PH/Reddit đại chúng.

**Ngày:** 05/01–11/01 rename rehearsal + copy freeze; 11/01 feature freeze; 15/01 go/no-go; 18/01 release + mời; 19-22/01 onboarding 1:1; 25/01–05/02 check-in tuần.

**Đo:** invite gửi/chấp nhận; source đầu tiên; agent đầu tiên; first approved output; WVO; lỗi/kẹt onboarding; feedback "fact ledger" có hiểu không.

**Hoãn/rollback:** connector E2E fail, agent thật chưa chạy, rename vỡ CLI/data, legal chưa xong → dời 0.6 + 0.7-0.8 mỗi bản 1 tuần; vẫn chỉ private.

---

### 3.2 0.7 — Agent teams at work (public beta, 01/02)

**Mục tiêu:** 30-50 active; Show HN + PH; 5 team pilot; 3 câu chuyện được duyệt; 300+ waitlist.

**Gate go/no-go (29/01):**
- [ ] 20-30 beta active; activation ≥40%; W4 ≥20% (cohort 0.6 đủ chín); 5 team pilot đang chạy; 3 câu chuyện design partner đã được duyệt công bố (định nghĩa do owner chốt — xem 00 mục 12 D5).
- [ ] `offer-built-in-agents` xong (writer/builder); `plan-before-the-work`, `talk-to-agents-anywhere`, `add-team-kits`, `run-playbooks`, `accept-by-mandate` đủ P0 đã ship; real agent E2E (source → research → plan → draft → approve → output); Quality 8/10; no P0.
- [ ] 0.6 public-switch xong; website 0.7 đã publish; pricing chỉ self-host free + pilot + talk-to-us; comparison pages đã legal rà; limits/security cập nhật; Show HN/PH assets sẵn sàng; demo dùng bản 0.7 thật.
- [ ] Waitlist email sẵn sàng; docs quickstart không cần build từ source; installer/Docker đã kiểm tra.

**Asset:** website 0.7; launch blog; Show HN draft; PH gallery + maker comment; 8-10 comparison pages (đăng dần, legal rà); demo video "folder/RSS → agent → plan → approve → output"; docs/quickstart; press/newsletter kit; waitlist email; Reddit drafts; YouTube demo; sổ kênh.

**Kênh & ngày:**
- T-10 (22/01): copy freeze, legal comparison xong; staging.
- T-7 (25/01): quay demo, chuẩn bị PH gallery, gửi pitch newsletter/YouTube/agency (trước launch).
- T-3 (29/01): go/no-go.
- T-2 (30/01): email waitlist "public beta opens Tuesday".
- T0 (01/02, Thứ Hai): blog launch + GitHub release + Show HN (sáng US ET) + X/LinkedIn; PH có thể T+1 (02/02) hoặc T+2 (03/02) để không dồn và để trả lời comment.
- T+1/T+2: Reddit value posts theo luật từng sub; newsletter follow-up; agency outreach.
- T+7 (08/02): scorecard + quyết định điều chỉnh.

**Nội dung:** "A team, not a chatbot." — plan first, tasks/handoffs, built-in agents, approvals/mandates, sources with receipts; honest proof + limits; "self-host now".

**Đo:** launch scorecard (mục 6); signup→quickstart→activation; top kênh; chất lượng lead team; hàng đợi hỗ trợ; số câu hỏi "có cloud không".

**Hoãn/rollback:** gate trượt (đặc biệt W4/case study chưa chín) → dời public beta 1-2 tuần, giữ private, tiếp tục onboarding; không đăng khi chưa có demo thật; nếu legal/rename chưa xong → không launch.

---

### 3.3 0.8 — Apps, plugins & collaboration (team beta, 15/02; hoặc 22/02 nếu cần 3 tuần)

**Mục tiêu:** bắt đầu thu tiền self-host support/onboarding; 10+ trả/cam kết; 5 team pilot; 3 case study; 2-3 agency partner.

**Phạm vi (release plan §2.1):** scripts-in-a-box, apps/actions, share plugins, Git/Claude/REST sources, measure/cost, audit/cost. **Không gồm search/index/tree — dời 0.9; không đưa vào claim/asset 0.8.**

**Gate go/no-go (T-3: 12/02, hoặc 19/02 nếu 0.8 là 22/02):**
- [ ] `run-scripts-in-a-box` P0 an toàn (cases, limits, không escape); `build-apps-in-a-space` P0 (views + actions, rights/history/undo, apps pages); `share-plugins` (add từ folder/Git; quyền rõ; update hỏi lại; remove); Git/Claude/REST sources E2E; measure/cost; audit/cost.
- [ ] 30-50% pilot→paid (đo sau 4 tuần); 10+ trả/cam kết (owner định nghĩa: invoice vs LOI/hợp đồng); 3 case study; Quality 8/10; no P0; pricing/Teams đã owner duyệt; billing/quy trình hợp đồng sẵn sàng.
- [ ] Sales kit + partner kit v1; security/trust page; hỗ trợ khách trả tiền (kênh, SLA tạm).

**Asset:** blog "turn knowledge into tools" + demo apps/plugins; case study 1-2 (consent); pricing page mở Teams self-host; partner kit; sales deck; webinar "client brain cho agency"; comparison cập nhật; video apps/plugins.

**Kênh & ngày:** T-7 sales enablement; T-3 go/no-go; T0 (15/02 hoặc 22/02) release + blog + email; T+1 webinar/partner outreach; T+7 case study; T+14 review. Reddit r/selfhosted, r/AI_Agents (value post, không spam); newsletter/podcast follow-up; YouTube demo.

**Đo:** paying teams/seats, pilot conversion, partner pipeline, lỗi bảo mật script/app, support load, chi phí onboarding.

**Hoãn/rollback:** scripts/apps chưa an toàn hoặc chưa có 10 trả/cam kết → vẫn release 0.8 kỹ thuật nếu gate kỹ thuật đạt, nhưng **dời team beta launch 2-4 tuần**; không tuyên bố doanh thu/khách hàng khi chưa có; không gọi "team beta" nếu chưa bán được.

---

### 3.4 0.9 — Security, scale & enterprise (RC, 01/04)

**Mục tiêu:** RC; tree/rights/search/index; SSO/OIDC; private spaces + desks; encryption at rest; audit export; 1-2 enterprise pilot; 2-3 agency active; cloud **chỉ nếu** owner duyệt + ship; audit sạch. **0.9 RC không phụ thuộc Postgres/S3/cloud; gate 0.9 không còn "2 store/5 plugin".**

**Gate go/no-go (25/03):**
- [ ] External security audit 0 high/critical; threat model; pen test; incident/rollback plan; security questionnaire answers + DPA mẫu (legal).
- [ ] Tree/rights/search/index: `keep-one-tree` bước 1-8 (tree/rights), `describe-one-interface`, `save-the-index`, `find-and-explore`; hai door admin `store.history`/`tasks` đã sửa trước khi đóng page; format bump SQLite 4/vault 2/protocol 2 với migration + backup.
- [ ] SSO/OIDC (SAML/SCIM chỉ nếu có khách trả + owner duyệt); private spaces + desks (space-level; không ACL từng page); encryption at rest cho server folder + backup (E2E/client-side sau 1.0 trừ khi owner duyệt riêng); audit export; backup/restore/migration/upgrade tested; 0 P0; Quality 8/10; docs/support. **Postgres/S3 chỉ nếu có named user + owner duyệt và đủ người — không bắt buộc; ecosystem (2 store + 5 plugin bên thứ ba) là điều kiện GA 1.0, bắt đầu tuyển từ 0.7-0.8.**
- [ ] Enterprise pilot 1-2 đã xác định; nếu cloud: owner đã sửa Vision + cloud ship + billing/backup/support + audit + DPA; nếu không: offer managed self-host/support thay thế.

**Asset:** trust/security page (không claim SOC 2; không nói "encrypted" trần; nêu đúng "encryption at rest for the server folder and backups"); blog "tree, rights and search" (nếu ship); enterprise one-pager; security questionnaire; DPA; RC release notes; blog "what changed for security"; webinar; LinkedIn/X; case study enterprise (khi có).

**Kênh & ngày:** audit trước 25/03; T-7 docs/DPA; T-3 go/no-go; 01/04 RC; 01-30/04 enterprise pilot outreach. **Không** gọi GA; **không** đăng cloud nếu chưa duyệt/ship; nếu cloud ship, launch riêng sau audit, không gộp vào RC.

**Đo:** enterprise pilot, security review pass, agency active, docs completeness, support SLA, 0 P0 trong 30 ngày.

**Hoãn/rollback:** audit còn high/critical hoặc SSO/OIDC, private spaces, encryption at rest chưa verified → dời RC + 1.0; không nới audit; không claim "enterprise-ready" khi chưa đạt.

---

### 3.5 1.0 — Stable (GA: Q1/2028 nếu giữ Roadmap gate; 31/07/2027 chỉ khi owner định nghĩa lại gate — D11)

**Mục tiêu:** GA; theo Roadmap gate: **2 store + 5 plugin do người khác viết pass suites 6 tháng**; 5 case study; 5 agency; 15-25 paying teams (owner chốt). **Gate-first (đề xuất):** GA Q1/2028 (mốc 31/01/2028); 0.9 RC 01/04/2027 là bản ổn định cho người dùng. **Date-first:** chỉ khi owner định nghĩa lại gate bằng văn bản (Roadmap/CHANGELOG).

**Gate go/no-go (T-7 trước ngày GA đã chốt):**
- [ ] Theo Roadmap v0.4: 2 store + 5 plugin **do người khác viết** pass suites 6 tháng; store contract + plugin protocol đóng băng; versioning/deprecation + migration tested. **Nếu Date-first:** owner đã định nghĩa lại gate rõ ràng (2 store hiện có + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x) và ghi vào Roadmap/CHANGELOG.
- [ ] Security audit; privacy policy; DPA; support/SLA; incident/backup/rollback; docs 1.0; Quality 8/10; no P0; owner sign-off.
- [ ] Pricing chốt; billing; customer stories có consent; partner program; migration guide; support staffing.

**Asset:** GA site copy; pricing chốt; 5 customer stories; launch film; docs/community; migration guide; partner program; Show HN/PH mới (chỉ nếu sản phẩm đã khác rõ); newsletter/podcast/YouTube; webinar; changelog 1.0.

**Kênh & ngày:** Gate-first: GA Q1/2028 (mốc 31/01/2028), launch week sau khi bằng chứng 6 tháng đủ; Date-first: 26-30/07 launch week, comms chính 29/07 (hoặc theo owner). Show HN + PH + blog + email; podcast/YouTube phát trong tuần; customer stories; Reddit value posts; agency co-marketing.

**Đo:** GA scorecard; ARR; retention; case studies; support; community; error rate.

**Hoãn/rollback:** thiếu bất kỳ gate nào → **không gọi 1.0/GA**; giữ 0.9.x; owner thông báo lý do; không đặt ngày mới trước khi có kế hoạch đóng gate.

---

## 4. Channel playbooks

### 4.1 Show HN (0.7 và 1.0)

**Luật & điều kiện (đọc lại [Show HN guidelines](https://news.ycombinator.com/showhn.html) trước khi đăng):** phải là thứ bạn làm, **dùng thử được ngay**; không phải landing page/signup; không nhờ bạn bè upvote; tiêu đề `Show HN: ...`; có thể viết thêm comment ngữ cảnh. `[researched]`

**Chuẩn bị trước:** bản chạy được (self-host quickstart test trên máy sạch); demo video 2-3 phút; docs + limits; repo public + license; 2-3 người trực comment cả ngày launch; câu trả lời sẵn cho "how is this different from X", "does it work with Claude Code?", "is there a cloud?", "why should I trust it?", "it's just Markdown/MCP". **Không** đăng nếu chưa có bản dùng được hoặc chưa có người trực.

**Tiêu đề (chọn 1):**
- `Show HN: Kepcove – open-source agent workspace with a fact ledger` (chính, 0.7)
- `Show HN: Kepcove 1.0 – an open-source agent workspace for teams and their agents` (1.0)
- `Show HN: Kepcove – agents that show their receipts` (test nếu muốn ngắn)

**Cấu trúc:** link tới trang sản phẩm có demo/quickstart; comment đầu tiên của maker: là gì, chạy được gì hôm nay (version), dùng thử thế nào, khác gì X, không làm được gì, số liệu đã đo (kể cả đã thua), muốn nghe phản hồi gì. Xem draft mục 5.1.

**Thời điểm:** ngày trong tuần, giờ Mỹ sáng (giả định phổ biến; chưa kiểm chứng) — ưu tiên lúc bạn trực được cả ngày. Không đăng trùng ngày với PH/Reddit launch; chọn T0 hoặc T+1.

**Xử lý comment:** trả lời trong 1-2 giờ đầu; thừa nhận giới hạn; cảm ơn người chỉ lỗi; không phòng thủ; không nói "có trong roadmap" nếu chưa có kế hoạch thật; ghi lại mọi feature request vào sổ. **Không** xoá comment chỉ trích; **không** nhờ đồng đội upvote.

**Đo:** điểm/comments (tham khảo), traffic, quickstart starts, signup, chất lượng câu hỏi, feature requests, "cloud?" count. **Không lấy điểm làm KPI chính.**

### 4.2 Product Hunt (0.7, 1.0 nếu khác rõ)

**Chuẩn bị:** tagline ≤60 ký tự: `The open-source agent workspace with a fact ledger.`; mô tả ngắn; 5-7 ảnh/gallery (hero, fact ledger với nguồn, agent page, plan/task, approval, sources/tray, limits/security); demo 1-2 phút; maker comment; trả lời comment cả ngày; không mua upvote; kiểm tra chính sách relaunch trước 1.0 (giả định PH cần ~6 tháng/sản phẩm mới; **kiểm tra lại**).

**Thời điểm:** T+1/T+2 sau Show HN (tránh dồn); đầu tuần (T3/T4) nếu trực được; `[assumption]`; không đăng ngày lễ.

**Đo:** upvote/comment (tham khảo), traffic/signup có UTM, số team pilot, chất lượng comment. Nếu bị ẩn/không lên: bình tĩnh, hỏi PH, không mua; tiếp tục kênh khác.

### 4.3 Reddit (chọn lọc, đúng luật)

| Sub | Góc nội dung | Format | Luật self-promo (kiểm tra lại trước khi đăng) | Version |
|---|---|---|---|---|
| r/selfhosted | Self-host + own data + limits; "what we built and where it falls short" | New Project Megathread nếu có; hoặc bài value trước | Self-promo ~10% + New Project Megathread (nguồn thứ cấp); khai báo maker | 0.6/0.7/0.8 |
| r/AI_Agents | Kỹ thuật: task lock, approval, quote-check, mandate, MCP | Bài kỹ thuật + thảo luận | Kiểm tra rules; không link bán hàng | 0.7/0.8 |
| r/ClaudeCode | "We point agents at a fact ledger" — handoff/context/duyệt | Bài học + câu hỏi | Trả lời câu hỏi thật trước; không link trước | 0.6+ |
| r/ObsidianMD | Vault + agents: học được gì | Bài học, không pure promo | Obsidian cấm pure self-promo; chỉ Discord `#content-update` (nguồn research) — **kiểm tra lại** | 0.7 |
| r/LocalLLaMA | Self-host/BYO model/không token markup | Bài kỹ thuật + demo | Kiểm tra rules; tránh hype | 0.7 |
| r/Notion | So sánh trung thực, credit/lock-in | Chỉ thread ghim định kỳ nếu luật cho phép | Self-promo chỉ trong thread ghim (nguồn LaunchList) — **kiểm tra lại** | 0.7 |
| r/PKMS | Fact ledger + PKM | Thảo luận "what we learned" | Không pure promo | 0.7 |
| r/SideProject, r/indiehackers | Build-in-public, số liệu thật | Câu chuyện + bài học | Disclose; mỗi sub một luật | 0.7/0.8 |
| r/ChatGPT, r/ProductivityApps | Context/memory | Thảo luận; tránh link | Self-promo vào mega thread (nếu có) | 0.7 |
| r/macapps | Mac app | Chỉ khi app đủ tốt | Dev tự đăng/App Pile | 0.8+ (cân nhắc) |

**Luật chung:** tham gia ≥4 tuần trước; khai báo maker; không đăng cùng nội dung nhiều sub một lúc; không xoá rồi đăng lại; đọc rules từng sub; không dùng tài khoản mới; nếu bị xoá → xin lỗi nếu sai, hỏi mod, chờ 2-4 tuần; ghi sổ kênh. Draft tham khảo mục 5.3.

### 4.4 Newsletter, podcast, YouTube

| Đích | Vì sao | Góc pitch | Lead time | Trả phí/earned | Version |
|---|---|---|---|---|---|
| The Neuron (700K+), Ben's Bites (100K+), Latent Space (80K), Lenny's (1.2M) `[research; verify hiện tại]` | Tới AI adopter/team | "Open-source agent workspace with receipts"; demo 3 phút; honest eval; own data | 2-4 tuần | Có thể trả phí hoặc earned; ngân sách `[assumption]` $1.5-4k/placement; chỉ sau 0.7 khi có activation | 0.7+ |
| Latent Space podcast | Chiều sâu kỹ thuật (MCP, memory, agent infra) | Câu chuyện fact ledger vs vector memory; số đo thật | 3-6 tuần | Earned/guest | 0.7+, 1.0 |
| Mac Power Users | Mac/Apple | Mac app + self-host + own data | 3-6 tuần | Earned/guest | 0.8+ |
| Tool Finder (456K), Thomas Frank (301K), AI Jason, Matthew Berman `[research; verify]` | Demo trực quan | Demo 2-3 phút; không nói tính năng chưa ship | 2-4 tuần | Nhiều kênh nhận sponsor; ngân sách `[assumption]` | 0.7+ |

**Pitch rule:** gửi cá nhân hóa, ngắn (≤150 từ), có link demo 2 phút + 3 số thật; không gửi bản tin "AI-powered"; không hứa exclusive nếu không có; chấp nhận "no". Draft mục 5.7-5.8.

### 4.5 MCP Registry, Glama, awesome lists

- **Điều kiện:** repo public, license, docs cài đặt 1 dòng, MCP server chạy được (`kepcove serve --mcp` — xác nhận tên lệnh sau 0.6), bảo mật rõ, demo space.
- **Bước:** đăng MCP Registry + Glama; cập nhật mô tả có "fact ledger, approvals, self-hosted"; PR vào awesome-selfhosted, awesome-ai-agents và các list MCP/agent phù hợp — đọc CONTRIBUTING từng list; một số yêu cầu project trưởng thành/hoạt động `[assumption]`.
- **Không:** trả tiền để lên list; gửi PR trùng; mô tả quá đà. **Đo:** install/click từ directory; MCP connections (nếu đo được).

### 4.6 Agency partners

- **Tuyển:** 20 agency/consultant AI automation, Notion/Obsidian consultant, Mac/iOS studio → 5 call → 2-3 design partner (0.7) → 2-3 active (0.8) → 5 active (1.0). Draft outreach mục 5.9.
- **Offer (owner quyết):** design partner 0.6-0.7: pilot miễn phí 1 khách + onboarding + co-marketing, đổi lại feedback + case study + consent. Từ 0.8: referral 10-15% năm đầu hoặc partner margin ~20%; partner kit; deal registration; kênh hỗ trợ riêng; **không white-label trước 1.0**.
- **Enablement:** demo space (công ty bịa), pitch deck, pricing sheet, security FAQ, pilot template, "what not to claim" list, case study template.
- **Đo:** partner sign-ups, active partners, pipeline, referral revenue, client pilot conversion. Chi tiết [04-sales-playbook.md](04-sales-playbook.md) mục 9.

### 4.7 Kênh khác

- **GitHub:** repo public 0.6; README rõ license/limits/architecture; release notes mỗi bản; Discussions; good first issues; SECURITY.md.
- **X/LinkedIn:** build-in-public tuần 1-2 post: số liệu thật, bài học, demo ngắn; không auto-spam; founder/owner là tiếng nói chính.
- **Discord/Slack cộng đồng:** tham gia thật, trả lời trước; không spam link.
- **Docs/SEO:** comparison pages + blog là kênh dài hạn (xem [03](03-content-seo.md)); không đặt SEO làm kênh chính cho 0.7.
- **Webinar:** 0.8 "client brain cho agency"; 0.9 "security & enterprise"; 1.0 GA; 30-45 phút, có demo thật, ghi lại.

---

## 5. Launch post drafts

### 5.1 Show HN (0.7) — title + first comment

**Title:** `Show HN: Kepcove – open-source agent workspace with a fact ledger`

**First comment (maker):**
> Hi HN — I'm [name], one of the makers of Kepcove. We built an open-source, self-hosted workspace where human and agent teams work on the same facts.
>
> The short version: point it at a folder of notes (or an Obsidian vault), or connect a folder/RSS source. Bring your own agent over MCP/CLI — such as Claude Code, with our plugin — or use the built-in admin/researcher/writer/builder templates. Agents take work, ask questions, plan, write pages and edit real files. But every fact keeps its source, date and version, corrections add a version instead of overwriting, facts resting on a changed source go stale, and only a person approves what counts.
>
> What works today (v0.7): the fact ledger, pages/views, trusted HTML, spaces as code, tasks/plans/playbooks, approvals and limited mandates, MCP/CLI, the Mac app, built-in agents, and sources with quote checks for folders and RSS. What doesn't: no Notion import, no SSO, no encryption at rest and no private spaces yet (planned 0.9), Mac/Chromium tested — no mobile, no hosted cloud.
>
> We also publish the numbers that don't flatter us. Against a shared Git folder our agent teams did worse on accuracy twice (389/400 vs 399/400 and 85.6 vs 97.8/100), though model cost was lower. If one agent and a plain folder is enough for you, use that.
>
> Try it: [quickstart link] · Demo space with an invented company: [link] · Limits: [link]
>
> We'd love feedback on the fact ledger and the approval model in particular. Happy to answer anything.

`<!-- Không nhờ upvote; không xoá comment chỉ trích; trả lời trong 1-2h đầu; nếu có lỗi P0 trong launch, dừng và sửa trước. -->`

### 5.2 Product Hunt (0.7)

**Tagline:** `The open-source agent workspace with a fact ledger.`
**Short description:** `Bring your agents. Keep the facts. Every fact keeps its source and history; agents propose and people decide — on the change, or ahead of time within limits. Self-hosted, open source.`
**Maker comment:**
> Hey Product Hunt — we're Kepcove. Agents are good at producing work and bad at showing receipts. Kepcove is an open-source, self-hosted agent workspace built around a fact ledger: sources, dates, versions, staleness, approvals, and a human yes before anything counts.
>
> Bring Claude Code or another MCP agent, or use the built-in admin, researcher, writer and builder templates. Connect a folder, an Obsidian vault, or an RSS feed; a reader proposes facts with quotes and the runner checks them. Your files stay in Markdown/Git/SQLite.
>
> We're in public beta. Today there is no hosted cloud, no SSO and no encryption at rest yet — those are on the roadmap, and we won't sell them before they ship. The self-hosted core is free under MIT OR Apache-2.0. We'd love your feedback on what makes a fact ledger useful in your daily work.

### 5.3 Reddit (drafts, chỉ đăng sau khi đã tham gia & đọc rules)

**r/selfhosted (value post hoặc New Project Megathread):**
> **Title:** We built an open-source, self-hosted agent workspace with a fact ledger — here's what it does and where it falls short
> I'm one of the makers. Kepcove is a self-hosted workspace for human + agent teams: facts keep source/date/version, corrections add a version, facts go stale when a source changes, and agents can only propose. Data lives in Markdown/Git or SQLite; MIT OR Apache-2.0. Today's limits: no SSO, no encryption at rest, no private spaces yet (0.9), Mac app only, no cloud. Self-host core is free; we're testing a paid team support plan later. Would love feedback from self-hosters on what's missing for your setup. [link only if allowed by rules/thread]

**r/AI_Agents (technical):**
> **Title:** How we stop agent teams from silently rewriting the facts they work on
> Short technical post: task locks + approval by default + mandates (accepted ≠ approved) + source items with quotes checked by a runner + stale propagation. What broke in our own evals, including losing to a shared Git folder twice on accuracy. We'd like critique on the lock/approval design and prompt-injection boundaries. Code and limits linked in comments per sub rules.

**r/ClaudeCode (no hard link first):**
> **Title:** What I learned pointing Claude Code at a shared fact ledger instead of re-pasting context
> Talk about handoffs, plans, asking the agent to hand in instead of edit everything, and what still breaks. Mention Kepcove only as the tool we built; link in a comment if asked and allowed. Offer the quickstart.

**r/ObsidianMD (chỉ khi hợp lệ):**
> **Title:** What we learned pointing agents at an Obsidian vault (and what we didn't solve)
> Vault stays in place; pages get sources/approvals/stale; we haven't tested with Obsidian open at the same time. Ask for vault edge cases. No pure promo; link only in Discord `#content-update` or per rules. `[kiểm tra lại luật]`

**r/Notion (chỉ thread ghim, nếu luật cho phép):**
> Short: "We're building an open-source, self-hosted alternative for agent work with fact-level receipts — not a Notion clone. Happy to answer how it differs." No separate launch post.

**r/LocalLLaMA:**
> **Title:** Self-hosted agent workspace with a fact ledger, BYO model, no token markup
> Focus: self-host, own files, BYO agent/model, limits; ask about model/harness preferences; no hype.

**r/SideProject / r/indiehackers:**
> **Title:** We're building Kepcove in public: public beta of an agent workspace where every fact has a receipt
> Numbers we can share (launch scorecard, not invented): what we tried, what failed, what we'd change. Ask for feedback on positioning. Disclose maker.

### 5.4 GitHub release notes intro (0.7)

> **Kepcove 0.7 — Agent teams at work (public beta)**
> This release adds plan-first work, one place to talk to agents and teams, writer and builder templates, starter kits, playbooks in the app, and exception-based mandates. It also opens the public beta.
> What works, what changed, and what does not work yet: [link to limits]. Evaluations and known issues: [link]. Security: please report privately per SECURITY.md.
> If you are upgrading: make a copy of your server first; see "Update" in the docs.

### 5.5 Private beta invite email (0.6)

**Subject:** `You're invited: Kepcove private beta`
> Hi [name],
> Thanks for asking about Kepcove. We're opening a small private beta and would like to include you.
> Kepcove is an open-source agent workspace for human + agent teams: your facts keep their source and history, agents propose and a person approves, and your files stay yours. In this beta you can connect a folder or an RSS feed, let a reader propose facts with quotes, and run the built-in admin and researcher agents on a Mac (or bring your own agent such as Claude Code).
> It is early. There is no SSO, no encryption at rest and no private spaces yet; the limits page says exactly what is not ready. We'll ask you for 30-45 minutes a week for four weeks and honest feedback; we'll never use your name or content without written consent.
> Start here: [quickstart link]. Reply with a time for a 20-minute onboarding call and we'll walk through it with you.
> — [name], Kepcove

### 5.6 Waitlist "public beta is open" email (0.7)

**Subject:** `Kepcove public beta is open — start self-hosting`
> Hi [name], you asked to hear when Kepcove opens up. The public beta is live today.
> Kepcove is an open-source, self-hosted agent workspace for human + agent teams: every fact keeps its source and history, agents propose and people decide what counts — on the change, or ahead of time within limits — and your files stay yours. In v0.7 you can bring your own agent over MCP/CLI or use built-in templates, plan first, hand over work, and keep the receipts.
> What's not ready yet: no SSO, no encryption at rest and no private spaces (planned 0.9; private spaces and desks are space-level, not per-person page permissions), no hosted cloud, Mac/Chromium tested. The limits page is honest and short: [link].
> Start self-hosting: [quickstart]. If you have a team and want a 4-week pilot for 3-5 seats, reply to this email.
> — [name], Kepcove

### 5.7 Newsletter pitch email

**Subject:** `Story pitch: open-source agent workspace where agents show receipts`
> Hi [name] — I'm [name] from Kepcove. We're building an open-source, self-hosted agent workspace with a fact ledger: every fact keeps its source and history, sources are quote-checked, and only people approve what agents change.
> The hook we think your readers would care about: agents are good at producing work and bad at showing receipts. We publish our own evals, including where agent teams lost to a shared Git folder on accuracy.
> Demo (2 min): [link] · Repo: [link] · Launch post: [link]. We're in public beta; happy to give a straight interview or an exclusive demo, and we won't ask you to say anything that isn't shipped. — [name]

### 5.8 Podcast / YouTube pitch

**Subject:** `Guest/demo: the trust layer for agent teams (open source, self-hosted)`
> Hi [name] — [name] from Kepcove. We've built an open-source agent workspace with a fact ledger: sources, versions, staleness, approvals, and a human yes. I can show a 3-minute demo of a folder/RSS source becoming a quoted fact, an agent handing in a draft, and a person approving it — or talk honestly about what didn't work in our evals (we lost to a shared Git folder twice on accuracy).
> Links: [demo] [repo] [limits]. We're in public beta, self-hosted, MIT/Apache-2.0. No need to cover anything that isn't shipped. — [name]

### 5.9 Agency partner outreach email

**Subject:** `Partner pilot: verifiable agent work on your client's own infrastructure`
> Hi [name] — I'm [name] from Kepcove. We're building a self-hosted, open-source agent workspace for teams: a fact ledger with sources, history, approvals and audit, where agents do the work and people keep the receipts.
> For agencies, the practical pitch: you can run a 4-week pilot for one client (3-5 seats), on their infrastructure, and hand them a deliverable whose claims trace to sources and approvals. We're looking for 2-3 design partners to pilot with us; we provide onboarding, the partner kit and a co-written case study (only with your client's consent).
> We're in public beta; no hosted cloud, no SSO or encryption at rest yet — we'll be upfront with your client about limits. Would a 20-minute call this week make sense? — [name], Kepcove

### 5.10 Team beta (0.8) & GA (1.0) — khung ngắn

**0.8 blog/email:** `Turn knowledge into tools` — scripts in a box, buttons that act, plugins from a folder or Git, Git/REST/Claude-session connectors, measure/cost, audit/cost; **bắt đầu Teams self-host support/onboarding**; nêu rõ 10+ team trả/cam kết nếu đã đạt; **không nhắc search/index/tree (0.9)**; không gọi GA.
**1.0 GA post:** `Kepcove 1.0 — stable enough to build on` — hợp đồng store/plugin ổn định; theo Roadmap gate: 2 store + 5 plugin do người khác viết pass suites 6 tháng (Gate-first: GA Q1/2028; Date-first: owner định nghĩa lại gate); security audit; docs/support/migration; 5 câu chuyện khách hàng (có consent); pricing chốt; vẫn nói rõ giới hạn (không Notion parity, không mobile native, cloud chỉ nếu có).

---

## 6. Measurement

**UTM:** `utm_source` (hn, ph, reddit_selfhosted, reddit_aiagents, reddit_claudecode, newsletter_neuron, youtube_toolfinder, partner_<name>, github, x, linkedin…), `utm_medium` (launch, post, email, partner, podcast), `utm_campaign` (`0.6-private`, `0.7-public-beta`, `0.8-team-beta`, `0.9-rc`, `1.0-ga`), `utm_content` (asset). Ghi mỗi post vào sổ kênh.

**Sự kiện đo (website):** waitlist/beta request; quickstart start/complete (nếu đo được); GitHub click; demo video play; pricing view; team pilot request; contact sales; newsletter subscribe. **Product (opt-in, không nội dung):** source connected, agent hired, first approved output, WVO, W4 return, approvals/mandates used. **Không** dùng cookies quảng cáo; privacy policy trước 0.7.

**Scorecard T+7 (mẫu):**

| Chỉ số | 0.6 private | 0.7 public | 0.8 team | 0.9 RC | 1.0 GA |
|---|---|---|---|---|---|
| Invite/beta gửi & chấp nhận | 30 / ≥15 | — | — | — | — |
| Visit (launch week) | — | ghi nhận; không hứa | ghi nhận | ghi nhận | ghi nhận |
| Waitlist mới | ≥100 | ≥300 tổng | — | — | — |
| Quickstart start / activation | ≥40% (30 người) | ≥30-50 active; ≥40% activation | 10+ paying teams | 1-2 enterprise pilot | 15-25 paying teams |
| W4 | đo sau 4 tuần | ≥20% | ≥20% | ≥20% | ≥20% |
| Team pilot | 0-2 | 5 | 5 active; 30-50% convert | 30-50% | — |
| Case study (consent) | 0 | 3 | 3-5 | 5 | 5 |
| Agency partner | 2-3 design | 2-3 | 2-3 active | 2-3 | 5 |
| Chất lượng lead | phỏng vấn 5 | 10 cuộc | 10 cuộc | 3 enterprise | 10 |
| Lỗi P0 | 0 | 0 | 0 | 0 | 0 |

**Nhịp:** scorecard T+7; báo cáo tuần thứ Hai; review tháng với owner; quyết định tiếp tục/điều chỉnh dựa trên activation & WVO, **không** dựa trên traffic hay điểm HN/PH. Nếu traffic cao mà activation thấp: sửa onboarding/định vị, không đổ thêm tiền kênh.

**Kênh nào hiệu quả:** tính chi phí/design partner, chi phí/team trả tiền, chất lượng lead — không chỉ visitor. Ghi rõ giả định và giới hạn attribution (direct, GitHub, self-reported "how did you hear about us?").

---

## 7. Rollback và khi nào hoãn

**Nguyên tắc:** hoãn là quyết định bình thường, không phải thất bại. Không bao giờ hạ gate, không đăng khi chưa chạy được, không sửa số liệu.

| Tình huống | Dấu hiệu | Hành động | Ai quyết |
|---|---|---|---|
| P0 / mất dữ liệu / lỗ hổng bảo mật trước launch | Bug nghiêm trọng, báo cáo bảo mật, data loss | **Dừng launch**; sửa + verify + viết incident note; công bố lại sau | Lead + owner |
| Gate trượt | connector/agent chưa E2E, <40% activation, chưa đủ pilot/case study | Dời release + launch (0.6-0.8 mỗi lần 1-2 tuần; 0.9/1.0 theo gate); vẫn private/early nếu phù hợp | Owner |
| Rename/legal chưa xong | Chưa có tên/domain/legal | Không public switch; dùng tên tạm nội bộ; hoãn 0.6/0.7 public | Owner |
| Cloud bị từ chối / chưa ship | Owner không sửa Vision; cloud chưa sẵn sàng | Xoá mọi claim/plan Pro/Cloud; pricing chỉ self-host; FAQ "we do not host your data"; Teams = self-host support | Owner + marketing |
| Bị flag/xoá trên HN/PH/Reddit | Post bị remove, tài khoản bị hạn chế | Không tranh cãi, không đăng lại cùng ngày, không dùng alt; xin lỗi nếu sai; hỏi mod; chờ 2-4 tuần; tiếp kênh khác | Marketing |
| Backlash "clone/spam/overclaim" | Comment tiêu cực lan rộng | Trả lời thật, thừa nhận giới hạn, sửa copy nếu sai, đăng correction kèm ngày; không xoá; họp postmortem | Marketing + owner |
| Sự cố bảo mật sau launch | Báo cáo lỗ hổng, dữ liệu bị lộ/đổi | Thông báo trong 24h theo SECURITY/incident plan; vá; hướng dẫn mitigations; cập nhật docs; xin lỗi; không giấu | Owner + lead |
| Activation thấp | <15% sau 30 người beta | Tạm dừng paid channels (vốn đã không chạy); 10 phỏng vấn; sửa onboarding; xem lại ICP/định vị | Marketing + owner |
| Không ai trả sau 60 ngày | 0 cam kết | Dừng team beta launch; đọc lại kill criteria; xem lại giá trị/giá | Owner |
| Feedback cho thấy claim sai | Người dùng chỉ ra điều copy nói mà sản phẩm không làm | Sửa copy ngay, ghi correction nếu public; kiểm tra claim register; thông báo nội bộ | Marketing + lead |
| Launch trùng tin lớn/khủng hoảng cộng đồng | Tin tức chiếm sóng | Dời launch 2-7 ngày nếu được; không chen vào thảm họa | Marketing + owner |

**Relaunch:** không relaunch cùng kênh trong 2 tuần; PH/Show HN chỉ lần nữa khi có thay đổi lớn thật (1.0) và kiểm tra luật; nếu launch tệ, ưu tiên sửa sản phẩm + onboarding + case study trước.

---

## 8. Việc owner cần duyệt cho từng launch

- [ ] 0.5/0.6: chốt rename A' + legal/domain; chốt ngày; duyệt danh sách 10 design partner; duyệt nội dung email mời + demo; duyệt ngân sách onboarding.
- [ ] 0.7: go/no-go (T-3); duyệt định nghĩa "case study" (design-partner story hay khách trả tiền); duyệt website/pricing self-host + pilot; duyệt Show HN/PH/Reddit posts; duyệt ngân sách newsletter/YouTube; duyệt câu trả lời "cloud?".
- [ ] 0.8: duyệt giá Teams + pilot fee + hợp đồng; duyệt "trả/cam kết" nghĩa gì; duyệt partner terms; duyệt case study + consent; duyệt launch/hoãn team beta.
- [ ] 0.9: duyệt phạm vi tree/rights/search/index, SSO/OIDC (SAML/SCIM chỉ nếu có khách trả), private spaces + desks, encryption at rest, audit; duyệt Postgres/S3/cloud (có/không — không bắt buộc); duyệt DPA/SLA; duyệt enterprise offer; duyệt công bố audit (nếu được).
- [ ] 1.0: duyệt **D11 (Gate-first Q1/2028 hay Date-first 31/07 + định nghĩa lại gate)**; duyệt mục tiêu + pricing chốt; duyệt câu chuyện khách hàng; duyệt ngày/launch week GA; sign-off cuối.

---

## 9. Nguồn và giả định

- Sản phẩm: tag `v0.4.0` (CHANGELOG, README, docs/limits.md, docs/start.md, SECURITY.md); proposal trong `knowledge/changes/*` (task count snapshot v0.4.0).
- Release plan: [release-plan-0.5-1.0.md](../strategy/release-plan-0.5-1.0.md); định vị: [00-marketing-plan.md](00-marketing-plan.md); nội dung: [03-content-seo.md](03-content-seo.md); sales/partner: [04-sales-playbook.md](04-sales-playbook.md).
- Kênh & luật: [Show HN rules](https://news.ycombinator.com/showhn.html); [Obsidian community guidelines](https://help.obsidian.md/community-guidelines); [r/selfhosted](https://www.reddit.com/r/selfhosted/), [r/Notion](https://www.reddit.com/r/Notion/), [r/AI_Agents](https://www.reddit.com/r/AI_Agents/), [r/ClaudeCode](https://www.reddit.com/r/ClaudeCode/), [r/ObsidianMD](https://www.reddit.com/r/ObsidianMD/), [r/LocalLLaMA](https://www.reddit.com/r/LocalLLaMA/); [Product Hunt](https://www.producthunt.com/); [MCP Registry](https://registry.modelcontextprotocol.io/).
- Case/benchmark: [oss-agent-workspace-gtm.md](../research/oss-agent-workspace-gtm.md), [segments-and-channels.md](../research/segments-and-channels.md), [open-source-workspace.md](../research/open-source-workspace.md). Mọi quy mô kênh/giá sponsor là snapshot 01/01/2027 hoặc `[assumption]`, phải kiểm tra lại trước khi đăng/pitch.
- **Giả định:** ngày giờ đăng, thứ tự kênh, hiệu quả PH/HN/Reddit, giá newsletter/YouTube, phản hồi cộng đồng, số lead từ từng kênh — chưa kiểm chứng; sẽ calibrate sau 0.6.
