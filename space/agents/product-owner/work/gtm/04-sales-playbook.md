# 04 — Sales playbook: team 2-50 và agency partner

**Ngày:** 01/01/2027. **Trạng thái:** kế hoạch cho owner duyệt, chưa công bố. **Nền tảng:** định vị/ICP/offer ở [00-marketing-plan.md](00-marketing-plan.md); copy website ở [01-website-copy.md](01-website-copy.md); launch/partner ở [02-launch-playbook.md](02-launch-playbook.md).

> **Đa ngôn ngữ (cập nhật 01/01/2027 tối):** playbook này là **bản English**. Bán/pilot cho team Việt Nam dùng bản địa hóa theo [localization-plan.md](../strategy/localization-plan.md) L2/L3; UI/CLI/lỗi tiếng Việt chỉ claim khi gate tương ứng đạt; tài liệu hợp đồng/terms/privacy/pricing VND hoặc USD, thanh toán, hoá đơn, hỗ trợ là quyết định owner L-D1 và cần counsel trước khi bán. Không hứa tiếng Việt/full trước gate; không ghi tên khách thật vào repo.

**Phạm vi & thời điểm:** bán cho **team 2-50** (agency, studio, startup, research/ops) và tuyển **agency/consultant design partner**. **Chỉ bán/claim những gì đã ship** — nếu tính năng bị dời, cập nhật offer/answers ngay, không hứa ngày. 0.6-0.7: design partner + pilot có hỗ trợ (chưa thu tiền hoặc phí tượng trưng — owner quyết). **0.8 (15/02, hoặc 22/02 nếu cần 3 tuần):** scripts/apps/plugins + Git/Claude/REST sources + measure/cost + audit/cost; bắt đầu thu tiền **self-host support/onboarding**; cloud **chỉ nếu owner duyệt Vision + ship + audit**. **0.9 (01/04, RC — Security, scale & enterprise):** tree/rights/search/index, SSO/OIDC, private spaces + desks, encryption at rest, audit export khi đã ship + audit đạt; **0.9 RC không phụ thuộc Postgres/S3/cloud**; gate 0.9 không còn "2 store/5 plugin". **1.0 GA: Q1/2028 (mốc 31/01/2028) nếu giữ Roadmap gate** (2 store + 5 plugin do người khác viết pass suites 6 tháng); **31/07/2027 chỉ khi owner định nghĩa lại gate (D11 của release plan)** — **sales không hứa GA 31/07**. **Không bán cloud, không hứa SSO/encryption/private spaces trước khi ship.**

**Nguyên tắc bán:** bán bằng chứng, không bán hype; bán pilot trước, hợp đồng năm sau; không bịa khách hàng/case study/số liệu; không nói "trả lời tốt hơn"; không gọi "Notion clone"; không hứa tính năng chưa ship; nói giới hạn trong buổi đầu; không ghi tên khách/công ty thật vào repo (AGENTS.md); mọi thông tin khách để trong CRM ngoài repo, có consent.

---

## 1. Team ICP và qualification

| Phân khúc | Hồ sơ | Nỗi đau chính | Trigger mua | Buyer / người duyệt | Version phù hợp |
|---|---|---|---|---|---|
| **Agency / studio** (2-20) | AI automation agency, Notion/Obsidian consultant, dev/design studio | Deliverable cho khách khó kiểm chứng; tri thức khách phân tán; agent làm sai không ai chịu trách nhiệm; khách đòi own data/self-host | Có khách hỏi "AI làm được không, kiểm chứng thế nào?"; đang dùng Claude Code/MCP cho khách; khách cấm cloud | Founder/partner + account lead; đôi khi IT/security của khách | 0.7 pilot → 0.8 partner |
| **Startup / product team** (5-50) | SaaS/app team, studio sản phẩm | Brief, quyết định, research nằm trong chat/Notion; agent mỗi session phải giải thích lại; cần duyệt/audit | Đã dùng agent hằng ngày; đang trả Notion Business + AI credits; có người bị "mất context" khi nghỉ/handoff | Founder/CTO + ops lead; engineering lead | 0.7 pilot → 0.8 Teams → 0.9 enterprise |
| **Research / ops** (2-50) | Nhóm research, vận hành, tư vấn | Nguồn dữ liệu nhiều; quote/nguồn phải kiểm; báo cáo lặp lại; audit | Có nguồn RSS/tài liệu cập nhật liên tục; cần bằng chứng cho báo cáo/khách | Trưởng nhóm + người duyệt nội dung | 0.7-0.8 |

**Đủ điều kiện (fit score — chấm 0-2 mỗi dòng, ≥8/12 mới mở pilot):**

| Tiêu chí | 0 | 1 | 2 |
|---|---|---|---|
| Dùng agent thật | Chưa dùng | Thử vài lần | Dùng hằng ngày (Claude Code/Codex/Cursor/MCP) |
| Tri thức thật | <20 tài liệu | 20-100 | >100 hoặc nhiều nguồn cập nhật |
| Nỗi đau | "Hay nhưng chưa cần" | Có đau, chưa ưu tiên | Đã mất context/sửa output/không kiểm chứng được, có dự án cụ thể |
| Người đỡ đầu nội bộ | Không có | Có người quan tâm | Owner/cấp có thẩm quyền quyết pilot |
| Dữ liệu & self-host | Cần cloud ngay | Chấp nhận self-host nếu có hỗ trợ | Muốn/chấp nhận self-host, có máy/server |
| Sẵn sàng pilot | Không có thời gian | 4 tuần nhưng hạn chế | 3-5 seat, 30-60 phút/tuần, 1 workflow rõ |

**Anti-ICP (từ chối sớm, lịch sự):** cần SSO/SOC 2/DPA ngay ở 0.6-0.8 (hẹn lại sau 0.9 + audit); muốn full Notion replacement/database; cần mobile app; cần hosted cloud ngay; không có người đỡ đầu; muốn agent tự làm không cần duyệt; đòi E2E encryption ngay (E2E/client-side chỉ sau 1.0 trừ khi owner duyệt riêng).

**Red flags:** "gửi báo giá trước đã" mà không chịu discovery; đòi cam kết tính năng/thời hạn cloud; dữ liệu khách quá nhạy cảm mà không chấp nhận self-host + giới hạn hiện tại; chỉ muốn license rẻ để tự làm hết; đòi dùng tên khách làm marketing ngay.

---

## 2. Phễu bán hàng và CRM stages

```text
Lead → Qualified → Discovery → Demo → Pilot proposed → Pilot active → Converted → Expansion
                                                              ↘ Nurture / Closed lost
```

| Stage | Định nghĩa / điều kiện vào | Việc cần làm | Điều kiện ra | SLA |
|---|---|---|---|---|
| **Lead** | Có tên, công ty/loại hình, nguồn (form, partner, email, cộng đồng), lý do quan tâm | Ghi CRM; gửi tài liệu 1 trang "what Kepcove is / is not"; xếp lịch discovery nếu fit sơ bộ | Đủ 6 tiêu chí cơ bản → Qualified | 48h |
| **Qualified** | Fit score ≥8/12; có người đỡ đầu; chấp nhận self-host/pilot | Gửi email xác nhận + lịch 30-40 phút; gửi trước 1 trang giới hạn + demo video | Đã book discovery | 3 ngày |
| **Discovery** | Đã nói chuyện 30-40 phút; ghi pain, workflow, dữ liệu, rào cản, ngân sách, thời gian | Ghi notes; xác định 1 use case; nói rõ beta/limits; xác định bước tiếp | Có use case + người duyệt + lịch demo/pilot → Demo | 1 tuần |
| **Demo** | Demo 15-20 phút dùng demo space/công ty bịa + use case khách (nếu có dữ liệu mẫu) | Demo theo script mục 4; nói giới hạn; gửi summary + tài liệu | Khách đồng ý pilot hoặc từ chối rõ | 1 tuần |
| **Pilot proposed** | Đã gửi proposal pilot (mục 5) bằng văn bản: phạm vi, seat, tuần, giá, điều kiện, success criteria | Follow-up; trả lời pháp lý/bảo mật; ký xác nhận (email/ngắn) | Khách xác nhận pilot + owner nội bộ | 1-2 tuần |
| **Pilot active** | Kickoff xong; 3-5 seat; 1 workflow; có lịch check-in tuần | Onboarding; weekly check-in; ghi WVO/activation/feedback; xử lý lỗi | Hết 4 tuần; có quyết định go/no-go | 4 tuần |
| **Converted** | Khách ký trả tiền (0.8+: self-host support/onboarding; cloud nếu có) | Hợp đồng/hoá đơn; onboarding; lịch QBR | Trả tiền + chạy thật | 2 tuần sau pilot |
| **Expansion** | Thêm seat/space/use case/agency partner | QBR; case study (consent); giới thiệu | Tăng seat/doanh thu hoặc referral | Mỗi quý |
| **Nurture / Closed lost** | Chưa đúng lúc / thiếu tính năng (SSO/OIDC, private spaces, encryption at rest, cloud) | Ghi lý do; hẹn lại theo release (0.9/1.0); gửi release note phù hợp | Quay lại khi có tính năng | 3-6 tháng |

**CRM fields tối thiểu:** company/agency, segment, source, owner, stage, fit score, use case, seats dự kiến, agent programs, data sensitivity, self-host ok?, security review?, budget range, decision date, next step + ngày, pilot start/end, activation/WVO, lý do thắng/thua, consent marketing (yes/no), link proposal/hợp đồng. **Không lưu nội dung khách trong repo**; CRM ngoài repo; mã hoá/không chia sẻ công khai.

---

## 3. Discovery: 20 câu hỏi và cách hỏi

**Cấu trúc 30-40 phút:** 0-3' mục tiêu cuộc gọi + giới thiệu (Kepcove là public beta, self-host là mặc định, chưa có cloud/SSO/encryption at rest); 3-8' bối cảnh & stack; 8-20' nỗi đau + workflow + dữ liệu; 20-28' quyết định/ngân sách/pilot; 28-35' tóm tắt + bước tiếp; 35-40' câu hỏi của khách. **Không pitch trong 10 phút đầu.** Ghi nguyên văn câu nói của khách về nỗi đau (không diễn giải).

**Nhóm 1 — Bối cảnh & stack:**
1. Team gồm bao nhiêu người, vai trò gì; ai viết nhiều nhất?
2. Đang dùng agent nào (Claude Code, Codex, Cursor, Claude/ChatGPT, khác), cho việc gì, tần suất, chi phí/tháng?
3. Tri thức/notes hiện nằm ở đâu (Notion, Obsidian, Apple Notes, Google Drive, chat)? Ai sở hữu?
4. Đã từng dùng MCP/CLI/agent tự động cho team chưa? Kết quả?

**Nhóm 2 — Nỗi đau & workflow:**
5. Kể một lần gần nhất agent viết/draft thứ gì đó mà team phải sửa hoặc không tin. Chuyện gì đã xảy ra?
6. Làm sao team biết một con số/cam kết trong tài liệu hiện còn đúng? Nguồn ở đâu?
7. Khi nguồn thay đổi (giá, ngày giao, chính sách), các trang liên quan được cập nhật thế nào? Ai nhớ?
8. Handoff giữa người/agent diễn ra thế nào? Có phải dán lại context không?
9. Workflow nào lặp lại (brief, báo cáo, onboarding, release, weekly report)? Mất bao lâu/tuần?
10. Ai là người duyệt cuối? Hiện duyệt bằng cách nào (chat, comment, họp)?

**Nhóm 3 — Rủi ro, dữ liệu, audit:**
11. Ai được đọc/ghi tri thức nào? Có cần tách theo khách/hợp đồng không?
12. Có yêu cầu self-host/own data không? Vì sao? Có máy/server nào dùng được?
13. Có cần audit/export/duyệt cho khách/hội đồng không? Hình thức nào?
14. Có cần SSO/SOC 2/HIPAA/DPA ngay không? Khi nào?
15. Lo ngại gì nhất về agent (bịa, prompt injection, sửa sai, chi phí)?

**Nhóm 4 — Quyết định, ngân sách, pilot:**
16. Nếu thử, ai duyệt? Quy trình mua/pilot trong team thế nào?
17. Ngân sách cho công cụ/AI hằng tháng là bao nhiêu? Đang trả cho gì?
18. Nếu pilot 4 tuần, thành công nghĩa là gì (đo bằng gì)? Ai dùng hằng ngày?
19. Có thể bắt đầu với 3-5 seat + 1 workflow trong 2 tuần tới không? Dữ liệu mẫu nào được phép dùng?
20. Điều gì khiến anh/chị **không** chọn Kepcove?

**Cách nghe:** câu trả lời tốt = có tên công cụ, có workflow, có số giờ/tuần, có người duyệt, có ngày; câu trả lời xấu = "AI là tương lai", "chắc hay", "cần xem đã". **Ghi chú mẫu:** pain (trích lời), workflow hiện tại, dữ liệu/chính sách, người duyệt, ngân sách, rào cản, use case pilot, bước tiếp + ngày.

---

## 4. Demo script 15-20 phút

**Nguyên tắc:** demo **sản phẩm thật, dữ liệu bịa** (demo space "Fernhill"/công ty bịa trong repo — **không phải khách thật**; không dùng tên khách khi chưa consent). Chỉ dùng tính năng đã ship tới version đang demo; không demo 0.8/0.9 ở buổi 0.7. Nói giới hạn **trước** khi khách hỏi. Chuẩn bị: máy đã cài, demo space sẵn, video dự phòng, tài liệu 1 trang, câu trả lời limits/security. Nếu demo lỗi: kể + dùng video + hẹn buổi khác; không diễn.

**Chuẩn bị trước buổi (30 phút):** chọn 1 use case từ discovery (vd. "client brief từ nguồn", "weekly research brief", "handbook/ops luôn đúng"); chọn 3-4 màn hình; xác nhận version; chuẩn bị câu hỏi khách có thể hỏi; gửi trước 1 trang "what Kepcove is / is not" + limits.

| Phút | Màn hình / việc làm | Lời nói chính | Version |
|---|---|---|---|
| 0-2 | — | "Hôm nay em muốn cho anh/chị xem đúng workflow [use case], không phải tour tính năng. Dữ liệu là công ty bịa; sản phẩm là bản thật. Đây là public beta; em sẽ nói rõ cái gì chưa có." | — |
| 2-5 | Space + pages/kinds + agent pages | "Đây là space của team. Pages và kinds; mỗi agent có trang riêng: đang làm gì, hỏi gì, task, journal; handbook/skills là page và thay đổi chờ người duyệt." | `[v0.4]` |
| 5-8 | Source → tray → reader → quote → approve | "Đây là nguồn RSS/folder. Item vào tray trên máy, raw content không vào store. Reader đề xuất fact kèm quote; runner kiểm quote; người duyệt hoặc mandate có giới hạn quyết. Fact rests on item; nguồn đổi thì fact báo stale." | `[v0.6]` |
| 8-12 | Built-in agents + hand over/plan | "Admin/researcher/writer/builder là template; một press, đọc handbook, yes. Em giao việc: [use case]; có thể yêu cầu plan trước — plan là page, duyệt xong mới thành task. Agent hỏi khi thiếu, rồi hand in." | `[v0.6]` admin/researcher; `[v0.7]` writer/builder, plan-first |
| 12-15 | Task/plan/tasks, approval, receipt | "Đây là task và plan; mỗi page vẫn chờ duyệt riêng. Em xem thay đổi, nguồn, ngày, version; nói yes/no. Nếu là mandate: 'accepted under the mandate', không phải 'approved by a person'." | `[v0.4]` + `[v0.7]` |
| 15-18 | View/dashboard; roles/keys; history | "View trên page hoặc on top of a kind; view chỉ cho tôi nếu muốn. Đây là role/key: agent tối đa work, không duyệt; key có thể kết thúc. Journal/audit ai làm gì." | `[v0.4]`; audit/cost `[v0.8]` |
| 18-20 | Limits/security + next step | "Cái chưa có: chưa SSO/OIDC, chưa mã hoá at rest, chưa private spaces (0.9 mới có; private spaces + desks ở cấp space, không phải quyền từng page cho từng người), chưa cloud; self-host là mặc định. Nếu hợp, bước tiếp là pilot 3-5 seat/4 tuần — em gửi proposal hôm nay." | `[v0.4]` limits; `[0.9 →]` kế hoạch |

**Biến thể:**
- **Solo builder (10-12 phút):** bỏ roles/audit/team; tập trung vault/folder → source → agent → approve → receipt → stale; CTA self-host/ beta.
- **Agency (20 phút):** thêm "mỗi khách một space" (tách dữ liệu), deliverable có nguồn/duyệt, export/handoff, partner pilot; nói rõ chưa white-label/cloud; CTA partner.
- **Team pilot (20 phút):** thêm roles/approval flow, view cho team, tasks/plan, audit; nói rõ 0.8 mới có audit/cost, 0.9 mới có SSO/OIDC/private spaces/encryption at rest; CTA pilot.

**Không demo:** tính năng 0.8/0.9 khi chưa ship; "AI tự làm hết"; "trả lời tốt hơn"; so sánh dìm đối thủ; dữ liệu khách thật khi chưa được phép; tên khách chưa consent.

**Sau demo:** gửi email tóm tắt (use case, tính năng đã thấy + version, giới hạn, pilot proposal, bước tiếp + ngày); ghi CRM.

---

## 5. Pilot 3-5 seat × 4 tuần

**Mục tiêu pilot:** chứng minh **một workflow thật** tạo ra output được duyệt, có nguồn, và một người trong team tự chạy được không cần chúng ta. Pilot không phải "cài xong là hết"; là học chung + đo.

**Phạm vi:** 3-5 seat; 1 space (tách dữ liệu khách/nội bộ); 1 workflow chính + tối đa 1 workflow phụ; 1 nguồn dữ liệu (folder hoặc RSS; 0.8 thêm Git/REST/Claude sessions); 1-2 agent (built-in hoặc agent của khách); dữ liệu mẫu nhỏ (không phải toàn bộ công ty).

**Chúng ta cần từ khách:** 1 owner nội bộ (quyết định + dùng hằng ngày); 3-5 seat; 30-60 phút/tuần check-in; dữ liệu mẫu được phép dùng; phản hồi trung thực; người duyệt; chấp nhận public beta + giới hạn; nếu muốn case study: consent bằng văn bản.

**Chúng ta cung cấp:** onboarding 1 buổi (60-90 phút) + quickstart; cài đặt self-host hỗ trợ (máy khách hoặc máy chúng ta nếu khách đồng ý — rõ ràng ai giữ dữ liệu); starter kit theo use case; check-in tuần 30-60 phút; kênh hỗ trợ (email/chat) với thời gian phản hồi thỏa thuận; tổng kết bằng văn bản + khuyến nghị; không dùng tên/nội dung khách nếu chưa consent.

**Tuần theo tuần:**

| Tuần | Việc chính | Đầu ra | Đo |
|---|---|---|---|
| **1 — Set up** | Space; invite seats; nguồn đầu tiên; agent đầu tiên; duyệt handbook; chạy một task nhỏ | Source + agent + first approved output | Activation trong 7 ngày; lỗi onboarding |
| **2 — Real work** | Giao task thật; dùng plan nếu cần; duyệt; xem source/history; xử lý stale | 1-2 output được duyệt | WVO; thời gian tới output; câu hỏi/lỗi |
| **3 — Team** | Seat thứ 2; roles; view; approval flow; mandate nếu phù hợp; audit/journal | Workflow lặp lại được bởi người khác | Seats active; approval usage; WVO/team/tuần |
| **4 — Review** | Đo lường; phỏng vấn; xác định go/no-go; viết tóm tắt; nếu go: proposal trả tiền | Báo cáo kết quả + quyết định | W4; NPS/CSAT; go/no-go; case study consent |

**Pricing pilot (giả định — owner chốt):** 0.7: miễn phí cho 5 đội pilot đầu, đổi lại feedback + case study (consent). 0.8: có thể thu phí tượng trưng (vd. $250-500 cho 3 seat/4 tuần) hoặc trả trước năm thì credit; mục tiêu là **test WTP**, không phải doanh thu. Mọi phí phải ghi trong proposal trước khi bắt đầu; không bất ngờ.

**Success criteria (go/no-go):** (1) ít nhất 1 approved output built from a source; (2) một người trong team tự chạy được workflow không cần chúng ta; (3) WVO/team/tuần ≥ 3 trong 2 tuần cuối; (4) người duyệt dùng approval thật; (5) không có sự cố dữ liệu/bảo mật P0; (6) khách nói rõ có tiếp tục và trả tiền hay không. **Pilot fail cũng là dữ liệu:** ghi lý do, phỏng vấn, cải thiện; không ép ký.

**Từ chối/hoãn pilot:** khách không có người đỡ đầu; không có workflow; không chấp nhận beta; cần cloud/SSO ngay; dữ liệu quá nhạy cảm với giới hạn hiện tại.

---

## 6. Offer và pricing cho team

| Gói | Giá (giả thuyết) | Gồm | Khi nào bán |
|---|---|---|---|
| **Open Source** | $0 | Core MIT/Apache-2.0; self-host; cộng đồng | Luôn |
| **Kepcove Teams** | **$20-25/seat/tháng** billed annually; tối thiểu 3 seat `[DRAFT]` | Onboarding + starter kit; priority support; Teams self-host; audit export/SSO/OIDC/private spaces/encryption at rest **khi đã ship 0.9**; hosted **chỉ nếu** cloud ship | 0.8 (self-host support/onboarding); cloud ở 0.9+ nếu duyệt |
| **Kepcove Pro (hosted)** | **$12-15/seat/tháng** billed annually `[DRAFT]` `[CLOUD]` | Hosted, backup, managed updates, email support | **Chỉ sau** khi owner sửa Vision + cloud ship + audit; trước đó: "not on sale", waitlist |
| **Kepcove Enterprise** | Custom | Self-host support, SSO/OIDC (SAML/SCIM chỉ nếu thỏa thuận), audit export, encryption at rest, SLA, deployment, training | 0.9+ khi SSO/audit/encryption at rest đã ship + audit đạt |

**Quote mẫu (minh họa, không phải báo giá):** 5 seat × $20 × 12 tháng = **$1,200/năm** (chưa thuế); pilot 4 tuần có thể credit vào năm đầu. Tính minh họa để khách thấy cách tính; **owner chốt giá trước khi quote**.

**Chính sách đề xuất:** annual = 2 tháng miễn phí so với monthly; founding price 12 tháng cho 100 đội đầu (owner quyết); không lifetime cho AI/hosting; không bán credit/token; không tính phí agent; không khóa core; nếu dừng trả Teams: giữ dữ liệu + core self-host, mất hosting/onboarding/priority support.

**Không làm:** báo giá trước khi discovery; giảm giá để thắng pilot (làm sai tín hiệu WTP); hứa cloud/SSO/SAML/E2E để chốt; bán "lifetime"; bán license cho core open-source; cam kết SLA khi chưa có nguồn lực.

---

## 7. Objections

| Phản đối | Ý thật | Câu trả lời (ngắn, đúng) | Bằng chứng / version | Khi nào nên dừng |
|---|---|---|---|---|
| "Đã có Notion Agent." | "Tại sao đổi?" | "Notion Agent mạnh trong Notion. Kepcove không thay Notion: nó open-source, self-host, giữ fact-level receipts, agent nào cũng vào, dữ liệu trong file của bạn. Hai cái có thể dùng cùng." | `[v0.4]` + `[v0.6-0.7]`; demo; không nói "tốt hơn" | Khách chỉ muốn full Notion workspace/cloud → giới thiệu Notion/AppFlowy, hẹn 0.9 |
| "Đã có Paperclip." | "Khác gì?" | "Paperclip quản lý đội agent (org chart, budget, connectors). Kepcove giữ tri thức/bằng chứng (fact ledger, task/playbook, approvals). Có thể chạy team trên Paperclip, giữ facts ở Kepcove." | `[v0.4]` + docs; chưa có tích hợp chính thức → nói rõ | Khách cần org chart/budget control → Paperclip; dùng cả hai nếu hợp |
| "Qotion/AppFlowy đủ." | "Không cần thêm." | "Họ mạnh docs/database self-host. Kepcove không phải Notion clone; là fact ledger + agent work + receipts. Nếu cần database đầy đủ, họ hợp hơn." | `[v0.4]`; comparison pages | Khách cần feature parity Notion → dừng |
| "Đã có Obsidian." | "Notes đã đủ." | "Obsidian giữ file; Kepcove trỏ vào vault, thêm agent team, nguồn, duyệt, stale. Files vẫn ở chỗ cũ." | `[v0.4]` vault + sources `[v0.6]`; nêu chưa thử với Obsidian đang mở | Khách chỉ muốn notes cá nhân, không agent → Obsidian đủ |
| "ChatGPT/Claude đã nhớ." | "Không cần lớp khác." | "Họ nhớ trong chat của họ. Kepcove giữ ngữ cảnh trong file của bạn, có nguồn, nhiều agent đọc được, mang đi được." | `[v0.4]` | Khách không cần kiểm chứng/chia sẻ → không fit |
| "Sao không dùng Claude Code + Git folder?" | "Đơn giản hơn." | "Nếu một agent làm việc nhỏ và anh/chị đọc hết, folder Markdown là đủ — README nói vậy. Kepcove cho nhiều agent/người, cần nguồn/duyệt/stale. Chúng tôi thua về độ đúng hai lần đo nội bộ, nên đừng tin lời, hãy thử." | `[v0.4]` eval honesty | Khách chỉ one agent, đọc hết → khuyên dùng folder; để cửa sau |
| "Có cloud không? Không self-host được." | "Rào cản vận hành." | "Self-host là mặc định; hosted đang được đánh giá, chưa bán, chưa hứa ngày. Nếu bắt buộc cloud ngay, chúng ta chưa hợp nhau — để lại email, chúng tôi báo khi/ nếu có." | `[CLOUD]` | Khách bắt buộc cloud → nurture |
| "An toàn không? Có mã hoá/SSO không?" | "Risk/compliance." | "Hiện: self-host, key theo agent (tối đa work, không duyệt), approvals mặc định, audit/journal, không usage data. Chưa có: mã hoá at rest, SSO, private spaces — kế hoạch 0.9 (OIDC; private spaces + desks ở cấp space, không phải quyền từng page cho từng người; encryption at rest cho server folder + backup; audit export). Sau audit ngoài. Chúng tôi không claim SOC 2/encrypted trước khi có." | `[v0.4]` limits; `[0.9 →]` kế hoạch | Khách cần SSO/SOC 2/encryption ngay → hẹn sau 0.9 + audit |
| "Có phải Notion clone?" | "Sợ feature parity." | "Không. Chúng tôi không đua database/template; giữ sự thật có nguồn, thay đổi có duyệt, và công việc agent." | `[v0.4]` | Khách muốn clone → dừng |
| "AI viết sai/prompt injection thì sao?" | "Tin cậy." | "Agent chỉ đề xuất; người duyệt; thấy nguồn/ngày/version; stale báo. Sources giữ raw content ngoài store, quote được kiểm, nhưng nội dung vẫn có thể chứa chỉ dẫn độc — không có gì an toàn tuyệt đối. Cấp quyền như cho contractor mới; đọc trước khi duyệt." | `[v0.4]` + `[v0.6]` | Khách đòi "an toàn tuyệt đối" → nói rõ không có |
| "Giá bao nhiêu? Đắt không?" | "Ngân sách." | "Core self-host miễn phí. Teams dự kiến $20-25/seat/tháng (năm), thử nghiệm; pilot trước; không credit, không markup token. So sánh: Notion Business $20 + credit, AppFlowy Pro $12, Busabase $10/$20, Alook $20/$40 per bot." | Benchmark research 01/01/2027; `[DRAFT]` | Khách chỉ muốn free mãi → self-host; không ép |
| "Có thể trả $10/seat?" | "Mặc cả." | "Giá đang thử nghiệm; $20-25 phản ánh onboarding + support + (nếu có) hosting. Nếu ngân sách $10, có thể self-host free và mua support theo giờ/khóa đào tạo — hoặc để chúng tôi xem lại sau pilot." | pricing test | Đừng phá giá thị trường; ghi nhận |
| "Beta quá sớm, đợi 1.0." | "Rủi ro." | "Hợp lý. Nếu đợi: 0.9 (01/04/2027) là RC/ bản ổn định nếu Gate-first, có tree/rights/search, SSO/OIDC, private spaces + desks, encryption at rest, audit export; 1.0 GA dự kiến Q1/2028 (mốc 31/01/2028) nếu giữ Roadmap gate, hoặc 31/07/2027 nếu owner định nghĩa lại gate (D11). Pilot 0.7-0.8 rẻ và đổi được ảnh hưởng roadmap; nhưng không phải cho mọi team." | release plan; `[0.9 →]`; D11 | Khách cần ổn định ngay → nurture tới GA (Q1/2028 nếu Gate-first) hoặc 0.9 RC nếu chấp nhận RC; hẹn lại |
| "Cần SAML/SCIM." | "Enterprise identity." | "Mặc định 0.9 là OIDC; SAML/SCIM chỉ nếu có khách trả + owner duyệt. Nếu bắt buộc SAML/SCIM ngay, chúng tôi chưa đáp ứng — ghi vào danh sách chờ." | release plan 0.9 | Không hứa SAML/SCIM mặc định |
| "Cần E2E encryption." | "Dữ liệu rất nhạy." | "Kế hoạch 0.9 là encryption at rest cho server folder + backup; E2E/client-side sau 1.0 trừ khi owner duyệt riêng. Nếu bắt buộc E2E ngay, chúng tôi chưa có." | release plan | Nói rõ không có; không lách |
| "Cần quyền riêng từng page/người." | "Phân quyền." | "0.9 dự kiến private spaces + desks: quyền ở cấp space; một page có thể giữ trong space; **không** có ACL từng page cho từng cá nhân. Hiện mọi người trong space đọc được mọi page — dùng space riêng cho từng khách." | `[v0.4]` limits; `[0.9 →]` | Khách cần per-page ACL → chưa đáp ứng; ghi nhận |
| "Sao không bán license self-host?" | "Muốn trả tiền cho phần mềm." | "Core là MIT/Apache-2.0, free; chúng tôi bán onboarding/support/enterprise (và hosting nếu có), không bán giấy phép dùng core. Như vậy khách không bị khóa." | `[v0.4]` license | — |
| "Công ty nhỏ quá, chưa cần." | "Chưa ưu tiên." | "Đúng — nếu chưa có 3+ người cùng viết/duyệt và agent hằng ngày, self-host/folder có thể đủ. Khi có, quay lại." | — | Không đẩy |
| "Team sẽ không dùng." | "Adoption." | "Pilot 3-5 seat với 1 workflow thật; onboarding + check-in; nếu tuần 2 không ai dùng, dừng sớm. Chúng tôi không tính phí pilot để ép." | pilot plan | Nếu không có owner nội bộ → không fit |
| "Nếu Kepcove đóng cửa?" | "Vendor risk." | "Open source MIT/Apache-2.0; dữ liệu Markdown/Git/SQLite; self-host. Anh/chị giữ core và dữ liệu. Chúng tôi không giữ con tin." | `[v0.4]` | — |

**Nguyên tắc trả lời:** thừa nhận phần đúng của khách trước; không nói "tốt hơn"; nêu giới hạn thật; đưa bằng chứng + version; nếu không phù hợp, nói thẳng và giới thiệu lựa chọn khác (kể cả đối thủ) — đây là cách xây trust và nhận referral.

---

## 8. Security & own-data conversation

**Script 5 câu (dùng ở discovery/demo/pilot, cập nhật theo version):**
1. "Self-host là trust boundary: anh/chị chạy server, giữ file, quyết định ai truy cập."
2. "Key theo workspace/agent; agent không bao giờ quá `work`; agent không duyệt; key có thể kết thúc; journal/audit ghi ai làm gì."
3. "Mặc định mọi thay đổi chờ người; mandate có giới hạn, ghi 'accepted under the mandate', không phải 'approved'."
4. "Hiện chưa có: mã hoá at rest, SSO, private spaces; mọi người trong space đọc được mọi page. 0.9 đang lên kế hoạch: SSO/OIDC, private spaces + desks (cấp space, không phải quyền từng page cho từng người), encryption at rest cho server folder + backup, audit export, sau audit bảo mật ngoài. E2E/client-side sau 1.0 trừ khi owner duyệt riêng; SAML/SCIM chỉ nếu có khách trả + owner duyệt; Postgres/S3 chỉ nếu có named user + owner duyệt."
5. "Prompt injection là rủi ro thật: nội dung agent đọc có thể chứa chỉ dẫn độc. Sources giữ raw content ngoài store và kiểm quote, nhưng không làm nội dung an toàn. Cấp quyền như contractor mới; đọc trước khi duyệt; dùng space/máy riêng cho việc không tin."

**Nói rõ khi khách hỏi "có chứng nhận gì không":** không SOC 2, không HIPAA, không GDPR compliance claim (chỉ có thể hỗ trợ khách tự đánh giá; privacy policy/DPA ở 0.9-1.0). Không nói "encrypted" trần; nói đúng "encryption at rest for the server folder and backups" khi đã ship. Không claim "E2E" trước khi có.

**Câu hỏi security review nên hỏi khách:** dữ liệu nào được phép vào; ai được đọc; có cần tách theo khách/hợp đồng; có cần SSO/OIDC/SAML/SCIM; có cần encryption at rest/E2E; có cần audit export; có cần lưu trữ/xoá theo luật nào; ai là security owner của khách; có cần pentest report/audit report trước khi ký; có chấp nhận self-host trên hạ tầng của họ không.

**Những gì chúng ta có thể ký (0.7-0.8):** NDA; pilot agreement ngắn (phạm vi, seat, thời gian, dữ liệu mẫu, không bảo hành production); consent case study. **Chưa nên ký:** SLA 24/7, cam kết SOC 2/HIPAA, cam kết E2E, cam kết cloud/uptime, DPA toàn diện trước khi legal xong (0.9). Nếu khách cần: đưa vào danh sách chờ 0.9/1.0.

**Upgrade path:** nêu rõ cái gì đến ở 0.9/GA để khách lên kế hoạch: 0.9 (01/04/2027, RC) — tree/rights/search/index, SSO/OIDC, private spaces + desks, encryption at rest, audit export, audit ngoài; Postgres/S3 chỉ nếu có named user + owner duyệt; cloud chỉ nếu owner duyệt + ship; **RC không phụ thuộc Postgres/S3/cloud**. 1.0 GA: Q1/2028 (mốc 31/01/2028) nếu giữ Roadmap gate "2 store + 5 plugin do người khác viết pass suites 6 tháng"; 31/07/2027 chỉ khi owner định nghĩa lại gate (D11); SLA enterprise. Không hứa ngày trước khi owner chốt; không dùng "coming soon" như cam kết; **không hứa GA 31/07**.

---

## 9. Case study template

**Điều kiện:** khách đồng ý bằng văn bản (email đủ); cho xem trước toàn bộ; có thể ẩn danh ("một agency 6 người ở Đông Nam Á") nếu không muốn nêu tên; không bịa số; mọi số liệu khách xác nhận; không dùng logo khi chưa được phép; không đăng nội dung/dữ liệu khách.

**Cấu trúc (1-2 trang):**
1. **Tóm tắt một dòng:** ai, làm gì, kết quả chính (có số khách xác nhận).
2. **Bối cảnh:** loại team, quy mô, stack agent, tri thức ở đâu.
3. **Vấn đề:** 2-3 câu, dùng lời khách (đã duyệt).
4. **Cách làm:** space, nguồn, agent, workflow, approval; version dùng.
5. **Kết quả:** WVO/team/tuần, thời gian tới output, output được duyệt, giờ tiết kiệm (nếu khách đo), trích dẫn khách.
6. **Giới hạn & bài học:** cái gì chưa có/khó; khách làm gì để bù; điều gì sẽ tốt hơn ở version sau.
7. **Trích dẫn:** 1-3 câu, có tên/chức danh (hoặc ẩn danh), đã duyệt.
8. **CTA:** self-host / team pilot / partner.

**Ví dụ cách viết (mẫu, KHÔNG phải khách thật — không đăng):** `[Tên khách] là một [agency 6 người] chuyên [dịch vụ]. Trước đây, [mô tả workflow cũ] mất [số giờ] mỗi tuần. Với Kepcove [v0.7], họ kết nối [nguồn], dùng [agent] để [việc], và [người duyệt] duyệt [số] output mỗi tuần. Sau 4 tuần, [chỉ số khách xác nhận]. "Trích dẫn" — [Tên, Chức danh]. Giới hạn: [chưa SSO/private spaces/...]`

**Checklist publish:** consent bằng văn bản · khách xem trước · số liệu khách xác nhận · không tên khách/nội dung trong repo (lưu CRM/Drive) · không bịa logo/ảnh · version ghi rõ · giới hạn ghi rõ · 2 người duyệt (marketing + owner) · cập nhật khi version thay đổi.

---

## 10. CRM, pipeline và metrics

**Pipeline targets (giả định; calibrate sau 0.7):**

| Mốc | Qualified | Discovery | Demo | Pilot | Converted | Case study | Agency active |
|---|---|---|---|---|---|---|---|
| 0.6-0.7 (đến 01/02) | 25 | 15 | 10 | 5 | 0-2 | 3 (design-partner story) | 2-3 design |
| 0.8 (đến 15/02 hoặc 22/02 nếu cần 3 tuần) | 35 | 20 | 15 | 5 active | 10+ trả/cam kết | 3 | 2-3 |
| 0.9 (đến 01/04) | 50 | 30 | 20 | 8-10 | 8-15 đội | 5 | 2-3 active + 5 training |
| **1.0 (Gate-first: Q1/2028, mốc 31/01/2028; Date-first: 31/07/2027 chỉ khi owner định nghĩa lại gate)** | 80 | 45 | 30 | 12-15 | 15-25 đội | 5 | 5 |

**Mốc doanh thu/sales:** 0.8 (15/02 hoặc 22/02), 0.9 (01/04), **1.0 theo D11**: Gate-first Q1/2028 (mốc 31/01/2028) hoặc Date-first 31/07/2027 nếu owner định nghĩa lại gate. Mục tiêu doanh thu ở hàng 1.0 chỉ áp dụng khi GA thực tế diễn ra; trước đó dùng mốc 0.9 (8-15 đội). **Không đưa ngày GA 31/07 vào proposal/hợp đồng khi chưa có quyết định D11.**

**Funnel metrics:** lead→qualified (≥50%), qualified→discovery (≥60%), discovery→demo (≥60%), demo→pilot (≥40%), pilot→paid (≥40% ở 0.8-0.9 — gate: ≥2/5 rồi 30-50%), cycle length (discovery→pilot ≤ 3 tuần; pilot→paid ≤ 2 tuần sau pilot), win/loss reasons, CAC (thời gian + tiền; không có ads nên chủ yếu là thời gian founder).

**Pilot metrics (mỗi đội):** activation (source + agent + approved output trong 7 ngày), WVO/team/tuần (≥3), seats active (≥3/5), approval usage, time-to-first-output (đo thật, không đặt mục tiêu không có cơ sở), W4 return, NPS/CSAT, lỗi P0/P1, số giờ hỗ trợ của chúng ta. **Revenue metrics:** teams trả tiền, paid seats, ARR run-rate, pilot→paid %, churn/expansion, ARPA, thời gian thu tiền. **Partner metrics:** partner sign-up, active (có deal), pipeline, referral revenue, partner-sourced case study.

**Nhịp:** CRM cập nhật mỗi lần tương tác; pipeline review thứ Hai (owner + marketing); pilot check-in tuần; báo cáo tháng (funnel, pilot, revenue, partner, win/loss); review sau mỗi release. **Không báo cáo "pipeline" bằng lead chưa qualify.**

**Dữ liệu & riêng tư:** CRM ngoài repo; không ghi tên khách/công ty thật vào repo hoặc tài liệu chia sẻ công khai (AGENTS.md); thông tin nhạy cảm (bảo mật, hợp đồng) trong thư mục có quyền truy cập hạn chế; consent trước khi dùng tên/trích dẫn; xoá khi khách yêu cầu.

---

## 11. Agency partner offer

**Hồ sơ partner:** AI automation agency; Notion/Obsidian consultant; dev/design studio; có 3+ khách cần agent/workflow, đã dùng MCP/automation, chấp nhận beta + feedback, minh bạch với khách.

**Giá trị cho partner:** triển khai cho khách trên hạ tầng khách (self-host, own data); deliverable có nguồn/duyệt/audit; giảm rủi ro "AI làm sai"; tạo doanh thu dịch vụ (setup, onboarding, template, audit); khác biệt so với bán Notion/chatbot.

**Offer (đề xuất — owner chốt):**
- **Design partner (0.6-0.7):** pilot miễn phí cho 1 khách (3-5 seat/4 tuần); onboarding + partner kit; co-marketing (case study, consent); đổi lại feedback tuần + input roadmap + quyền dùng tên (consent). Không phí.
- **Referral (từ 0.8):** 10-15% doanh thu năm đầu cho hợp đồng do partner mang lại; hoặc
- **Implementation margin:** partner mua/định giá dịch vụ triển khai của mình; Kepcove bán license/support trực tiếp; margin thỏa thuận (~20% `[DRAFT]`); chọn một mô hình, tránh chồng chéo.
- **Partner kit:** demo space, pitch deck, 1-page "what Kepcove is/is not", pricing sheet, security FAQ (đúng limits hiện tại), pilot template, party agreement mẫu, case study template, danh sách "không được claim" (SSO/OIDC/SAML/SCIM/encryption at rest/private spaces/cloud/SOC 2 trước khi ship).
- **Enablement:** half-day training; kênh partner riêng; release notes sớm; quarterly partner call; deal registration (tránh trùng khách).
- **Không (trước 1.0 trừ khi owner duyệt):** white-label, resell cloud (chưa có), public directory, revenue guarantee, cam kết SLA thay Kepcove.

**Quy trình tuyển:** 20 outreach → 5 call → 2-3 design partner (0.7) → 2-3 active (0.8) → 5 active (1.0). Tiêu chí chọn: có khách thật, hiểu giới hạn, chấp nhận beta, minh bạch với khách, không hứa quá. **Đo:** partner active, pipeline, referral revenue, client pilot conversion, case study. Chi tiết outreach ở [02](02-launch-playbook.md) mục 5.9.

---

## 12. Sales scripts (rút gọn)

**Outreach team (email/LinkedIn, ≤120 từ):**
> Hi [name] — I'm [name] from Kepcove. We're building an open-source, self-hosted agent workspace with a fact ledger: agents do real work, every fact keeps its source and history, and only people approve what counts. We're looking for 5 teams for a 4-week pilot (3-5 seats, one real workflow). We help with setup and give you a written read-out. It's a public beta; self-host is the default; no hosted cloud yet. Worth 20 minutes this week? — [name]

**Discovery follow-up (sau call):** tóm tắt pain + use case + 2 câu hỏi mở; gửi 1 trang giới hạn + demo; đề xuất demo/pilot + ngày.

**Pilot proposal email:** phạm vi (3-5 seat, 4 tuần, 1 workflow, dữ liệu mẫu), việc hai bên, lịch, phí/điều kiện, success criteria, giới hạn/beta, consent case study (tùy chọn), bước tiếp + ngày; đính kèm pilot agreement ngắn.

**Kickoff agenda (60-90'):** mục tiêu + thành công; giới hạn/beta; cài đặt/space/roles; nguồn + agent; chạy thử 1 task; lịch check-in; kênh hỗ trợ; ai làm gì.

**Weekly check-in (30-60'):** WVO tuần; blocker; phản hồi; quyết định nhỏ; bước tiếp. Ghi CRM.

**Sau pilot (go):** báo cáo kết quả + proposal Teams; hợp đồng/hoá đơn; onboarding; QBR 30 ngày. **(no-go):** hỏi lý do, xin phép giữ liên lạc, hẹn lại theo release (SSO/OIDC, private spaces, encryption at rest, cloud); không ép.

**Win-back (3-6 tháng):** gửi release note đúng tính năng khách chờ (vd. 0.9 SSO/OIDC); hỏi lại nhu cầu; đề nghị pilot mới nếu phù hợp.

---

## 13. Việc owner cần quyết (sales)

1. **Giá:** chốt khung Open Source $0, Teams $20-25 (năm), Pro $12-15 (chỉ nếu cloud), Enterprise custom; pilot fee 0.7/0.8; "founding price" 12 tháng; ngày chốt trước khi quote khách (đề xuất 20/02/2027).
2. **Định nghĩa gate:** "10+ trả/cam kết" = invoice hay LOI/hợp đồng; "3 case study" = design-partner story hay khách trả tiền; 30-50% pilot→paid đo khi nào (đề xuất 15/01/2027).
3. **Cloud:** quyết định trước 15/02/2027; nếu không, bán managed self-host/support; sales không hứa cloud.
4. **Security/enterprise:** phạm vi 0.9 — tree/rights/search/index; SSO/OIDC (SAML/SCIM chỉ nếu có khách trả + owner duyệt); private spaces + desks (space-level, không ACL từng page); encryption at rest (E2E sau 1.0 trừ khi owner duyệt riêng); audit export; Postgres/S3/cloud **không bắt buộc** (chỉ nếu có named user + owner duyệt); audit ngoài; DPA/SLA; **không claim SOC 2**.
5. **Partner terms:** referral 10-15% hay margin ~20%; design partner free; white-label (mặc định không trước 1.0); deal registration; ngân sách partner kit.
6. **Pháp lý:** NDA/pilot agreement/DPA mẫu; consent case study; privacy policy; ai ký.
7. **CRM/tools & ngân sách:** CRM ngoài repo; ngân sách pilot support; thời gian owner cho sales (đề xuất 20-30% từ 0.7-0.9).
8. **Ai bán:** owner + marketing lead; có thuê sales/agency partner trước 0.9 không (đề xuất chưa; dùng partner).
9. **Gate 1.0 vs ngày (D11 của release plan):** Gate-first giữ Roadmap gate → GA **Q1/2028** (mốc 31/01/2028), 0.9 RC 01/04/2027 là bản ổn định; hay Date-first → GA 31/07/2027 nhưng owner phải định nghĩa lại gate rõ ràng (2 store hiện có + 5 plugin bên thứ ba pass tại RC; 6 tháng là cam kết 1.x). **Sales không hứa GA 31/07; proposal/CRM ghi đúng kịch bản owner chốt.**

---

## 14. Nguồn & giả định

- Sản phẩm: tag `v0.4.0` (README, docs/limits.md, SECURITY.md); proposal `knowledge/changes/*`; [release-plan-0.5-1.0.md](../strategy/release-plan-0.5-1.0.md) (bao gồm scope 0.8/0.9, privacy/SSO/encryption 0.9, D8/D11); [product-engineering-plan.md](../strategy/product-engineering-plan.md).
- Định vị/ICP/offer: [00-marketing-plan.md](00-marketing-plan.md), [agent-workspace-positioning.md](../strategy/agent-workspace-positioning.md), [brand-strategy](../brand/brand-strategy-agent-workspace.md).
- Benchmark giá & đối thủ: [alternative-positioning.md](../research/alternative-positioning.md), [open-source-workspace.md](../research/open-source-workspace.md), [agent-team-platforms.md](../research/agent-team-platforms.md), [oss-agent-workspace-gtm.md](../research/oss-agent-workspace-gtm.md), [segments-and-channels.md](../research/segments-and-channels.md) (snapshot 01/01/2027; phải kiểm chứng lại trước khi quote khách).
- **Giả định:** fit score, conversion, pilot→paid, giá, phí pilot, partner margin, cycle length, pipeline targets, nhu cầu enterprise — chưa kiểm chứng; calibrate sau 10 discovery + 5 pilot. Không có khách hàng thật, doanh thu hay case study nào trong tài liệu này; mọi ví dụ là quy trình/mẫu, không phải khách thật.
