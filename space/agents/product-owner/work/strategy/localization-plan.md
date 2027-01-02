# Kế hoạch đa ngôn ngữ (i18n) và thích ứng UI/UX theo ngôn ngữ: EN + VI, sẵn sàng full multilingual

**Ngày:** 01/01/2027 (tối; cập nhật 02/01/2027 trước khi commit). **Người làm:** product-owner. **Trạng thái:** đề xuất cho chủ sản phẩm và lead/engineer; chưa duyệt, chưa công bố. **Baseline audit:** nhánh `release/0.5` (Cargo version `0.5.0`, commit `afe48338`, 01/01/2027; chưa thấy tag `v0.5.0`). Số liệu audit là snapshot `afe48338`; tại thời điểm commit tài liệu, `release/0.5` đã thêm `03d4a5be` (start-a-space starter page, film), không làm thay đổi kết luận; cần đếm lại nếu triển khai. Repo đã đi tiếp từ `v0.4.0`: 0.5 có Home, tour, Bring in notes, Create a space, starter pages, vault/models/profiles, self-update. Kế hoạch 0.6-0.9 không đổi phạm vi; tài liệu này thêm track đa ngôn ngữ.

Tài liệu liên quan: [Release plan 0.5 → 1.0](release-plan-0.5-1.0.md), [Plan memo](plan-0.5-1.0-memo.md), [Product & engineering plan](product-engineering-plan.md), [Brand book](../brand/brand-book.md), [Brand rollout](../brand/brand-rollout-plan.md), [Marketing plan](../gtm/00-marketing-plan.md), [Website copy](../gtm/01-website-copy.md), [Work index](../README.md).

> **Cách đọc trạng thái:** `[validated]` = kiểm từ repo/tag hoặc đo được; `[researched]` = có nguồn ngoài, ngày truy cập ghi kèm; `[assumption]` = giả định cần kiểm chứng; `[proposal]` = đề xuất của product-owner; `[planned]` = dự kiến, chưa ship. Không biến `[planned]` thành thì hiện tại trong UI, docs hay copy.

## 0. Tóm tắt điều hành

**Trả lời ngắn:** Thêm đa ngôn ngữ như một **track xuyên suốt**, không phải một đợt dịch chuỗi. **Tiếng Anh tiếp tục là mặc định và fallback; tiếng Việt (`vi-VN`) là ngôn ngữ đầu tiên được hỗ trợ đầy đủ.** "Full đa ngôn ngữ" gồm năm lớp: (1) chuỗi UI và lỗi hệ thống, (2) định dạng ngày/giờ/số/tiền/sắp xếp và nhập liệu, (3) nội dung và bản dịch có nguồn gốc, (4) docs, website và pháp lý, (5) agent, playbook và nội dung mẫu. Kiến trúc phải cho phép thêm ngôn ngữ thứ ba mà không viết lại UI và không nhân đôi logic.

**Hiện trạng `[validated]`:** `release/0.5` **chưa có hạ tầng i18n nào**:

| Bề mặt | Quy mô đo được | Tình trạng i18n |
|---|---|---|
| Web app React (`web/app`) | 611 file TS/TSX (412 file non-test), 60.874 dòng; khoảng 1.837 chuỗi trích dẫn dài >12 ký tự (đếm thô); 184 file có text JSX | Chuỗi tiếng Anh hardcode; không có `t()`, locale context hay catalog; 96 chỗ `en-GB`/`lang="en"` trong 48 file |
| App shell (`crates/review/src/built.rs`, `crates/server/src/web.rs`) | HTML shell sinh từ Rust | `<html lang="en">`, title/no-script hardcode; không có `dir` hay locale |
| Trang trước khi vào app (`begin`, `begun`, `gone`, `sign-in`) | 4 HTML tĩnh | Tiếng Anh hardcode |
| Desktop (Tauri) | 9 file Rust, menu/dialog native | Menu, dialog, default "My space"/"You" bằng tiếng Anh; không có locale |
| CLI | 50 file Rust, 20.562 dòng; `help.txt`; `orders/*.md`; skills/plugin | Không có `--lang`/locale; help và lỗi tiếng Anh; agent-facing cũng tiếng Anh |
| Server/API | 138 file Rust, 44.345 dòng; 486 vị trí `Refused::`; 18 mã qua `Refused::new` | `Refusal { code, message }`; UI hiển thị `message` tiếng Anh cho lỗi không có `fits`; message động rất nhiều |
| Docs | 66 file Markdown, khoảng 107.603 từ; `docs/manual` 22 trang | Chỉ tiếng Anh |
| Kits/agent/templates | 26 file nội dung, khoảng 8.167 từ; `seed/*.md`; tour; agent admin/researcher/writer/builder | Tiếng Anh; tạo space mới sinh nội dung tiếng Anh |
| Locale/preferences | `web/client/kept.ts` chỉ lưu look/letters/keys/macros | Không có `navigator.language`, `Accept-Language`, `documentElement.lang`, hay mục Language trong Settings |
| Định dạng | `Intl.*("en-GB")`, `toLocaleString("en-GB")`, `localeCompare("en-GB")`, plural thủ công | Hardcode ở web (96 chỗ/48 file), server (22), review (5) |
| Search/sort | `crates/server/src/index/words.rs` | **Điểm cộng:** đã fold dấu tiếng Việt (NFKD + `plain`, test `fold("Đường") -> "duong"`) và có xử lý CJK không dấu cách; sort còn binary/`en-GB`; chưa có content language |
| Plan/playbook | `crates/core/src/steps/language.rs` | Bảng ngôn ngữ chỉ có tiếng Anh; nhãn `Writes:`/`After:`/`Needs:`/`Not by:` chỉ tiếng Anh; `docs/limits.md` nói "A yes is found only in English" |
| Dữ liệu nội dung | `Fact`, `Evidence`, trang | Không có trường `lang`; nội dung đa ngôn ngữ tự do nhưng không có metadata ngôn ngữ hay quan hệ bản dịch |

**Đề xuất lộ trình `[proposal]`:**

| Phase | Version | Kết quả | Claim được phép |
|---|---|---|---|
| **L0: Nền** | 0.6 (P1, không chặn gate 0.6) | Locale registry, catalog/runtime, resolution, format helper, trích chuỗi lát cắt đầu, pseudo-locale, glossary, test i18n đầu tiên | Chưa claim tiếng Việt; chỉ nền |
| **L1: Tiếng Việt beta** | 0.7 | Hành trình lõi (onboarding/tour, Home, đọc/viết trang, Pages, Today, Tasks, Settings, tìm kiếm/lệnh, lỗi trong luồng) bằng tiếng Việt; chuyển ngôn ngữ; typography/ngày/số; playbook tiếng Việt; nhãn "Tiếng Việt (beta)" | "Tiếng Việt beta trong hành trình lõi"; không nói full |
| **L2: Full EN + VI** | 0.8 | 100% UI, pre-app, desktop, CLI help/lỗi người dùng, lỗi server phổ biến đến đầy đủ; docs người dùng T1 + website vi; a11y/SEO; bỏ nhãn beta nếu gate đạt | "English + Vietnamese" nếu gate L2 đạt; nếu chưa, vẫn beta và nói rõ |
| **L3: Nội dung đa ngôn ngữ** | 0.9 | Metadata ngôn ngữ nội dung, trang/bản dịch dẫn xuất có nguồn, locale theo người trong team, ngôn ngữ trả lời của agent, docs T2, readiness RTL/ngôn ngữ thứ ba | "Multilingual-ready; EN + VI đầy đủ; thêm ngôn ngữ theo catalog"; không claim ngôn ngữ thứ ba đã ship |
| **L4: Ổn định** | 1.0 | Hợp đồng catalog/error/locale ổn định; không còn chuỗi hardcode; parity EN/VI; hướng dẫn thêm ngôn ngữ; test giả lập ngôn ngữ thứ ba | "Full multilingual foundation"; chỉ ngôn ngữ đã kiểm mới được gọi là hỗ trợ |

**Điều kiện thực tế `[assumption]`:** cần **1 maker i18n chuyên trách** từ 0.6 và **1 biên tập tiếng Việt native** (kiêm copywriter/QA ngôn ngữ), cộng ngân sách dịch thuật/hiệu đính. Không thể nhét full i18n vào 0.6-0.8 mà không tăng người hoặc dời scope: 0.8 đã có cảnh báo capacity (cần 3 tuần hoặc 7-8 makers). Nếu không có người, làm L1 muộn hơn và **không gọi là full**; không hạ chất lượng dịch hay bỏ gate để kịp ngày.

**Ba điều không làm:** (1) không tự động dịch fact, quote hay nguồn; (2) không đăng bản dịch máy chưa được người duyệt, đặc biệt cho legal/security/pricing; (3) không dịch các màn hình legacy đang bị loại bỏ hay toàn bộ `knowledge/` nội bộ.

## 1. "Full đa ngôn ngữ" nghĩa là gì

### 1.1 i18n và l10n

`[researched]` W3C phân biệt: **internationalization (i18n)** là thiết kế để sản phẩm có thể bản địa hóa dễ dàng; **localization (l10n)** là thích ứng sản phẩm/nội dung cho một thị trường cụ thể, không chỉ dịch UI mà còn số/ngày/giờ, tiền tệ, bàn phím, sắp xếp, biểu tượng/màu, tài liệu pháp lý, định dạng địa chỉ/tên, yêu cầu đọc theo script. [W3C: Localization vs. Internationalization](https://www.w3.org/International/questions/qa-i18n)

Vì vậy trong tài liệu này:

- **i18n** = hạ tầng và quy ước để chuỗi, định dạng, ngôn ngữ nội dung, bản dịch và agent có thể hoạt động theo locale mà không sửa logic.
- **l10n** = bộ nội dung và hành vi cụ thể cho `en` và `vi`, gồm văn phong, thuật ngữ, ví dụ, ngày/giờ, số/tiền, font, pháp lý, kênh hỗ trợ.
- **Full multilingual** không có nghĩa là "dịch mọi thứ sang mọi ngôn ngữ". Nó có nghĩa là **mọi bề mặt người dùng đều đi qua lớp locale**, và **thêm ngôn ngữ mới là việc dữ liệu/cấu hình/QA, không phải viết lại UI**.

### 1.2 Locale và biến thể

- Dùng thẻ **BCP 47**: `en`, `vi`; theo vùng khi cần: `en-GB`, `en-US`, `vi-VN`. `[researched]` W3C khuyến nghị dùng language tag ngắn, well-formed. [W3C Internationalization Best Practices](https://www.w3.org/TR/international-specs/)
- **Mặc định:** `en` (format theo `en-GB` như hiện tại). **Ngôn ngữ bổ sung đầu tiên:** `vi` với format `vi-VN`.
- **Fallback:** `vi-VN` → `vi` → `en`; `en-GB`/`en-US` → `en`. Thiếu key: hiện bản dịch tiếng Anh và ghi nhận vào telemetry nội bộ/opt-in; không bao giờ để trống hoặc hiện key.
- **Không trộn UI theo workspace:** mỗi người chọn ngôn ngữ UI của mình. Workspace có thể có **ngôn ngữ mặc định cho nội dung mới/agent**; không ép cả team dùng một UI language.
- **Không tự chọn theo IP.** Chọn theo (1) lựa chọn rõ của người dùng, (2) ngôn ngữ trình duyệt/OS (`navigator.languages`, `Accept-Language`), (3) mặc định workspace (nếu có), (4) tiếng Anh. Trang công khai và docs dùng URL `/vi/`; không redirect theo IP.

### 1.3 Những lớp của "full"

| Lớp | Full EN + VI nghĩa là | Không bao gồm (trừ khi owner quyết) |
|---|---|---|
| 1. UI và hệ thống | Mọi chuỗi UI, lỗi, empty/loading/notification, menu desktop, trang pre-app, CLI help/lỗi người dùng, lỗi server hiển thị cho người | Tên lệnh, khóa, đường dẫn, mã lỗi, JSON field, API route, tên tool MCP |
| 2. Định dạng và nhập liệu | Ngày/giờ, số, tiền, list, relative time, sắp xếp, first day of week, timezone hiển thị, IME, validation, biểu mẫu | Lịch âm/Tết như tính năng hệ thống; địa chỉ/hoá đơn chưa có trong sản phẩm |
| 3. Nội dung | Giao diện và nội dung mẫu tiếng Việt; metadata ngôn ngữ; bản dịch là dẫn xuất có nguồn; stale theo phiên bản gốc | Tự động dịch fact/quote/nguồn; thay thế bản gốc; dịch mọi nội dung người dùng |
| 4. Docs, website, pháp lý | README, docs người dùng (T1/T2), website `/vi/`, SEO/hreflang, pricing/legal đã được duyệt | Toàn bộ `knowledge/` nội bộ; mọi tài liệu kỹ thuật nội bộ; legal chưa có counsel |
| 5. Agent và tự động hoá | Agent trả lời đúng ngôn ngữ người yêu cầu; handbook/skill/template tiếng Việt; playbook/plan tiếng Việt được hiểu | Tự động dịch output của agent bên thứ ba; buộc mọi agent dùng tiếng Việt; agent tự duyệt bản dịch |
| 6. Sẵn sàng ngôn ngữ mới | Locale registry, catalog, format, collation, font, RTL/CJK readiness, test thêm ngôn ngữ không sửa UI | Ship tiếng Ả Rập/Trung/Nhật trước 1.0; dịch toàn bộ ngôn ngữ đó |

### 1.4 "EN + VI" và "full multilingual" khác nhau ở đâu

- **EN + VI đầy đủ** là mốc sản phẩm: những gì người dùng Việt thấy và dùng được đều đã bản địa hóa, kiểm và có bằng chứng.
- **Full multilingual** là mốc kiến trúc: thêm ngôn ngữ thứ ba chỉ cần catalog, locale profile (plural, direction, font, collation, segmentation), bản dịch đã duyệt và bộ test; không cần fork component hay viết `if (lang === "vi")`.
- Mục tiêu 1.0 nên là **EN + VI đầy đủ + nền tảng sẵn sàng cho ngôn ngữ thứ ba**, không phải tuyên bố "hỗ trợ mọi ngôn ngữ".

## 2. Hiện trạng: audit `release/0.5` (0.5.0)

### 2.1 Bề mặt UI, CLI, server và docs

Số liệu dưới đây đếm bằng `git show release/0.5:<path>`, không đọc working tree 0.2; đếm chuỗi là heuristic, cần inventory tự động trước khi lập kế hoạch chi tiết.

| Bề mặt | Bằng chứng | Hệ quả cho i18n |
|---|---|---|
| Web app React (`web/app`) | 611 file TS/TSX, 412 non-test, 60.874 dòng; khoảng 1.837 chuỗi trích dẫn >12 ký tự; 184 file có text JSX; 96 chỗ `en-GB`/`lang="en"` trong 48 file | Trích chuỗi và thay bằng catalog là phần lớn công việc. Nhiều component lazy-load (`app.tsx` dùng `Part`/`import()`), nên catalog phải chia theo phần và theo locale để giữ ngân sách first-load 200 KB gzip/160 KB gzip cho phần sau (`xtask/src/app.rs`) |
| App shell | `crates/review/src/built.rs` hardcode `<!doctype html><html lang="en">`; title/no-script tiếng Anh; `crates/server/src/web.rs` gọi `built_page("Factkeep", ...)` | Cần `lang`, `dir`, title/no-script theo locale; server phải biết locale trước khi trả HTML (cookie/Accept-Language) |
| Pre-app pages | `crates/server/src/begin.html`, `begun.html`, `gone.html`, `sign-in.html`: `<html lang="en">`, chuỗi tiếng Anh | 4 trang nhỏ nhưng là first impression; dịch sớm ở L1 |
| Legacy/review pages | `crates/server/page`: 13 file JS/HTML/CSS, 3.632 dòng; `crates/review/page`: 4 file, 1.563 dòng | Kiểm tra còn route nào phục vụ không. `build-the-app-on-a-client` dự kiến bỏ old scripts; **không dịch code đang bị loại**. Nếu còn active, đưa vào inventory |
| Desktop (Tauri) | `desktop/src/bar.rs` menu Factkeep/File/Edit/View/Window, `Check for Updates…`, `Quit`; `main.rs` dialog, "Try Again"/"Quit", "My space"/"You"; `desktop/ui/index.html` chỉ `<title>Factkeep</title>` | Menu/dialog native cần catalog; lấy locale từ OS hoặc đồng bộ với app |
| CLI | 50 file Rust, 20.562 dòng; `help.txt`; `orders/*.md`; `crates/cli/src/plugin`; không có `--lang` | Lỗi/help người dùng cần bản địa; JSON/agent output và error code giữ ổn định; không dịch tên lệnh/flag/key |
| Server/API | 138 file Rust, 44.345 dòng; 486 vị trí `Refused::`; 18 mã qua `Refused::new`; `Refusal { code, message }` | `code` ổn định, `message` tiếng Anh được UI hiển thị cho lỗi không có `fits`. Full i18n cần catalog lỗi server hoặc mapping code + message; nhiều message động nên không thể chỉ dịch 18 mã |
| Docs | 66 file Markdown, khoảng 107.603 từ; `docs/manual` 22 trang; `knowledge/` 765 file Markdown khoảng 723.478 từ | Docs người dùng (T1/T2) là mục tiêu; `knowledge/` nội bộ không dịch. Cần cấu trúc `docs/vi/`, manifest dịch, stale detection |
| Kits/templates | 26 file nội dung, khoảng 8.167 từ; agent admin/researcher/writer/builder; `kits/team-wiki`, `kits/shop-plugin`; seed `handbook/about`, `how-we-work`, `offer`; tour | Nội dung mẫu và handbook sinh ra tiếng Anh; cần chọn ngôn ngữ khi tạo space, không dịch nội dung người dùng đã có |
| Preferences | `web/client/kept.ts` chỉ có `look`, `letters`, `keys`, macros; không có ngôn ngữ | Thêm mục Language trong Settings → You (đề xuất); cookie để server biết locale; localStorage giữ tương thích |
| Định dạng | `Intl.DateTimeFormat("en-GB")`, `toLocaleString("en-GB")`, `Intl.ListFormat("en-GB")`, `localeCompare("en-GB")`, plural bằng ternary; `toLocaleDateString("sv")` cho sort | Tạo helper định dạng trung tâm; không hardcode; sort theo locale; giữ `sv`/ISO cho sort nội bộ, không dùng cho hiển thị |
| Tìm kiếm/sắp xếp | `crates/server/src/index/words.rs`: `folded()` NFKD + `plain`; `box/guide/text.json`: `fold("Đường") -> "duong"`; có xử lý CJK | **Điểm cộng**: tìm tiếng Việt không dấu hoạt động; cần test rộng hơn và collation/sort; search snippet/highlight theo locale |
| Plan/playbook | `crates/core/src/steps/language.rs` chỉ có English; `LINES` chỉ `Writes`/`After`/`Needs`/`Not by`; `docs/limits.md` nói yes chỉ tiếng Anh | Muốn playbook tiếng Việt dùng được phải thêm bảng tiếng Việt và test; nếu không, L1 phải nói rõ playbook vẫn tiếng Anh |
| Dữ liệu nội dung | `Fact` có `value`, `text`, `evidence`; `Evidence { source, quote }`; không có trường `lang` cho trang/fact | Không thể giả định ngôn ngữ của nội dung; bản dịch phải là dẫn xuất, không sửa bản gốc; cần proposal nếu thêm metadata ngôn ngữ |

### 2.2 Điều đã tốt, không cần làm lại

- Chuỗi Rust/JS dùng Unicode; không có encoding legacy.
- `crates/server/src/index/words.rs` đã fold dấu tiếng Việt qua NFKD + `plain` (bảng `crates/core/src/plain.rs` ghi rõ phủ U+00C0..U+024F và U+1E00..U+1EFF, gồm toàn bộ tiếng Việt), đồng thời gom CJK thành run không dấu cách. Đây là nền tốt cho tìm kiếm đa ngôn ngữ; cần test corpus tiếng Việt và không phá hành vi hiện tại.
- CSS đã dùng nhiều logical property (`margin-inline`, `inset-inline`, `border-inline-end`) và `bdi` trong một số chỗ; là nền tốt cho RTL. Vẫn cần audit `left/right`, icon mũi tên, `text-align`, `translate`, `dir`.
- Có `Intl` sẵn trong browser; không cần thư viện định dạng lớn cho ngày/số; chỉ cần helper và catalog.
- App đã có lazy-load theo phần; có thể tận dụng để chia catalog theo phần và locale, tránh tăng first-load.

### 2.3 Không phải "dịch 1.800 chuỗi là xong"

Ba việc nặng hơn dịch chuỗi:

1. **Tách chuỗi khỏi component**: nhiều câu được ghép bằng template string, ternary số ít/nhiều, `toLocaleString` rải rác, câu có link/`<b>` bên trong. Phải chuyển sang message có placeholder/plural/rich text, cập nhật test đang assert tiếng Anh.
2. **Lỗi server và lỗi CLI**: 486 vị trí `Refused::`; message động, gắn với ngữ cảnh, đôi khi chứa địa chỉ trang/key. Không thể chỉ dịch `code`.
3. **Nội dung và hành vi**: starter pages, tour, agent handbook, playbook parser, ngôn ngữ trả lời của agent, metadata nội dung, bản dịch có nguồn. Nếu chỉ dịch UI, sản phẩm sẽ "nói tiếng Việt" nhưng nội dung và agent vẫn tiếng Anh, hoặc tệ hơn là dịch fact một cách âm thầm.

## 3. Nguyên tắc sản phẩm

1. **UI theo người dùng, nội dung theo tác giả.** Mỗi người chọn ngôn ngữ UI; nội dung giữ ngôn ngữ người viết/nguồn. Workspace chỉ đặt mặc định cho nội dung mới và agent, không áp UI cho mọi thành viên.
2. **Không tự động dịch fact, quote hay nguồn.** Một bản dịch là **một dẫn xuất có nguồn**, không thay thế bản gốc. Quote-check đối chiếu với nguồn gốc, không đối chiếu với bản dịch. Người đọc luôn có thể xem bản gốc.
3. **Không dịch identifier.** Tên lệnh, flag, key, đường dẫn, URL, mã lỗi, tên field JSON, tên tool MCP, header, protocol, tên file, slug và tên riêng như `Kepcove`, `DeepAgent`, `DeepSeek Harness`, `MCP`, `CLI`, `HTML` giữ nguyên. Nội dung tiếng Việt có thể giải thích chúng.
4. **Một glossary, một giọng.** Dùng chung glossary UI/product với brand book; câu tiếng Việt ngắn, điềm tĩnh, rõ giới hạn; không thêm claim so với bản tiếng Anh. Nếu bản dịch không giữ được giới hạn, sửa bản dịch hoặc nói rõ hơn, không làm mềm điều kiện.
5. **Không auto-publish bản dịch máy.** Bản dịch UI/docs/legal/security phải qua biên tập viên bản ngữ; bản dịch máy chỉ là bản nháp nội bộ. Claim/pricing/security/legal cần người duyệt theo claim register.
6. **Fallback nhìn thấy được, không im lặng.** Thiếu bản dịch thì hiện tiếng Anh và ghi nhận; không hiện key, không đoán, không tự dịch runtime. Ở giai đoạn beta, nói rõ "Tiếng Việt (beta)".
7. **Gate thắng ngày.** Chỉ gọi "Vietnamese supported" khi gate L2 đạt; chỉ gọi "full" khi L2/L4 đạt. Thiếu người hoặc thiếu review thì giữ beta hoặc dời, không hạ chuẩn.
8. **Accessibility là một phần của bản địa hóa.** `lang`/`dir` đúng, screen reader đọc được, zoom/contrast, IME, bàn phím, không dựa vào màu; mục tiêu WCAG 2.2 AA.
9. **Không có language fork.** Không viết component riêng cho tiếng Việt; không logic rẽ nhánh theo `lang` ngoài locale registry/format/test. Khác biệt văn hóa nằm ở nội dung/locale profile, không rải trong code.
10. **Riêng tư và tối giản.** Không thu thập nội dung; locale preference là dữ liệu nhỏ, không đưa vào fact ledger; đo lường ngôn ngữ phải opt-in, không cá nhân hóa quảng cáo.

## 4. Kiến trúc đề xuất

### 4.1 Locale registry và nguồn locale

Tạo một registry nhỏ (JSON/TS/Rust dùng chung hoặc sinh ra) là nguồn sự thật cho ngôn ngữ hỗ trợ. Ví dụ `[proposal]`:

```json
{
  "version": 1,
  "default": "en",
  "locales": {
    "en": { "name": "English", "format": "en-GB", "fallback": null, "dir": "ltr", "status": "default" },
    "vi": { "name": "Tiếng Việt", "format": "vi-VN", "fallback": "en", "dir": "ltr", "status": "beta" }
  }
}
```

- `status`: `default` | `beta` | `stable` | `hidden`; dùng để hiện nhãn beta và chặn claim.
- `format`: locale dùng cho `Intl`; tách khỏi UI language để sau này có `en-US`/`en-GB` mà không nhân đôi bản dịch.
- `dir`: `ltr`/`rtl`; `font`, `lineHeight`, `firstDay`, `pluralCategories`, `segmentation` là metadata của locale (hoặc suy ra từ `Intl`, nhưng ghi rõ nếu cần).
- Không cho phép locale lạ; chuẩn hóa tag; fallback từng key; locale không hợp lệ → mặc định + cảnh báo nội bộ (không làm lộ path/lỗi kỹ thuật).

**Thứ tự ưu tiên `[proposal]`:**

| Bề mặt | Thứ tự |
|---|---|
| UI web/desktop | Lựa chọn đã lưu của người dùng > `navigator.languages`/`Accept-Language` > mặc định workspace (nếu có) > `en` |
| Trang pre-app / app shell | Cookie locale (do app đặt khi người dùng chọn) > `Accept-Language` > `en`; không dùng localStorage vì server không đọc được |
| Nội dung mới / seed / agent output | Ngôn ngữ trang/task (nếu có) > locale của người tạo/yêu cầu > mặc định workspace > `en` |
| CLI | `--lang` > `KEPCOVE_LANG` (tên chờ chốt) > `LC_ALL`/`LANG` > `en`; JSON/machine output không đổi theo locale |
| API | `Accept-Language` (nếu có) > `en`; không dùng locale để quyết định quyền; lỗi luôn có `code` ổn định |
| Docs/website | URL `/vi/` > lựa chọn đã lưu > ngôn ngữ trình duyệt > English root; không redirect theo IP |

- **Lưu ở đâu:** giai đoạn đầu (L0-L2), cookie `kepcove_lang` (hoặc tên sau rename) + localStorage; Settings → **You → Language**. Sau đó (L3) có thể lưu server-side trong hồ sơ người dùng để đồng bộ thiết bị và cho agent/email dùng; không lưu trong fact hay store nội dung.
- **Workspace default:** trường cấu hình không gian cho nội dung mới/agent (ví dụ ngôn ngữ mặc định khi tạo space); không ghi đè lựa chọn UI của thành viên. Admin có thể đặt nhưng từng người vẫn đổi được.
- **Đổi ngôn ngữ:** không reload mất dữ liệu; giữ trang và trạng thái; cập nhật `<html lang>`, `dir`, `document.title`, định dạng ngày/số, catalog; nếu đang gõ dở thì giữ nội dung.
- **Pre-app/sign-in:** server biết cookie/Accept-Language; trang `begin`, `begun`, `gone`, `sign-in` và app shell nhận `lang`/`dir`. Nếu chưa có cookie, dùng `Accept-Language` và fallback.

### 4.2 Message catalog và runtime

**Đề xuất định dạng:** JSON message catalog theo namespace, dùng **ICU MessageFormat subset** cho plural/select/placeholder; source of truth là tiếng Anh. Lý do: chuẩn phổ biến, hỗ trợ plural theo CLDR, công cụ dịch quen thuộc; Rust có thể dùng ICU/Fluent hoặc server trả message theo catalog; JS dùng runtime nhỏ và `Intl`. `[researched]` Unicode CLDR MessageFormat mô tả plural/select theo locale. [Unicode CLDR MessageFormat](https://unicode.org/reports/tr35/tr35-80/tr35-messageFormat.html)

Ví dụ `[proposal]`:

```json
{
  "pages.count": "{count, plural, one {1 page} other {{count} pages}}",
  "pages.onlyMine": "Only for me",
  "page.empty": "This page has no words yet. Write something, or ask an agent.",
  "errors.retry": "Try again"
}
```

Quy tắc:

- **Không ghép câu bằng `+`/template string**; dùng placeholder có tên (`{name}`) và plural/select; không đặt thứ tự từ giả định của tiếng Anh.
- **Không nhúng HTML** trong message; dùng component rich text (`<Trans>`/tương đương) cho link/bold; nội dung message chỉ là chữ.
- **Không hardcode brand**: dùng token/term `brand` hoặc `Kepcove` qua registry để đổi tên Factkeep → Kepcove một lần (xem brand rollout); không dịch tên brand.
- **Key ổn định, có ngữ cảnh**: `feature.screen.purpose`; translator comment cho câu mơ hồ; không tái dùng key cho nghĩa khác.
- **Không dùng lại chuỗi Anh làm key**; key ổn định để đổi copy không phá test/dịch.
- **Plural/select:** dùng `Intl.PluralRules`/ICU; tiếng Việt không có plural hình thái nhưng vẫn có số đếm/câu; tiếng Anh có one/other; không tự viết `count === 1 ? ...` trong component.
- **Catalog theo phần/locale:** `web/app/<feature>/messages.<locale>.json` hoặc một thư mục `web/messages/<locale>/<feature>.json`; import theo phần lazy để giữ first-load 200 KB gzip/160 KB gzip (hiện có trong `xtask/src/app.rs`). Không đưa cả hai ngôn ngữ vào bundle đầu.
- **Runtime:** một `LocaleProvider` bọc `App` trong `web/app/main.tsx`; hook `useLocale()`/`useT()`; helper `formatDate/Number/Currency/List/Relative` dùng `Intl`; không gọi `toLocaleString("en-GB")` trực tiếp. Nếu thêm thư viện ICU, phải đo bundle và giữ ngân sách; cân nhắc runtime nhỏ tự viết cho subset (plural/select/placeholder) nếu `intl-messageformat` vượt ngân sách.
- **Kiểm tra:** script trích key, kiểm parity `en`/`vi`, key lạ/thiếu, placeholder khớp, không hardcode chuỗi trong component (lint/xtask); test snapshot/unit theo key; fallback test.

**Server/API:**

- `Refusal` đã có `code` ổn định và `message`. Đề xuất: giữ `code` và JSON shape; server nhận `Accept-Language` (hoặc locale trong request context), trả `message` đã bản địa hóa nếu có catalog; thiếu thì tiếng Anh. UI không ghép message từ mảnh; hiển thị `message` đã dịch, hoặc map `code` cho lỗi phổ biến.
- **Không dịch `code`**, không đổi field/route/JSON key. Không để bản dịch làm mất thông tin "cái gì sai và làm gì tiếp"; giữ địa chỉ/key trong message nếu cần, dùng placeholder.
- 486 vị trí `Refused::` là khối lượng lớn. Ưu tiên: lỗi phổ biến (auth/key, permission, conflict/version, validation, not found, limit, rate/token, source/reader, plugin/script, SSO/enterprise) → toàn bộ lỗi hiển thị cho người ở L2; log/developer/agent-only có thể giữ tiếng Anh lâu hơn. Lỗi nội bộ/không nên hiện cho người dùng phải được map sang lỗi thân thiện, không cần dịch log.
- Về lâu dài, cân nhắc contract trả thêm `message_key`/`params` (tùy chọn) để UI tự format plural/rich text; đây là thay đổi contract cần proposal/spec, không làm ad hoc. Giai đoạn đầu có thể chỉ localize `message` ở server.
- **MCP/API cho agent:** tên tool, schema, mã lỗi, field giữ nguyên; mô tả tool có thể giữ tiếng Anh ở L1; agent nhận locale từ người yêu cầu để trả lời tự nhiên.

**CLI:**

- Thêm `--lang` (global) và đọc `KEPCOVE_LANG`/`LANG`/`LC_ALL`; mặc định English; `factkeep --help`/`factkeep <cmd> --help` dùng catalog RIÊNG cho CLI (không import web catalog; tránh coupling).
- Dịch thông báo cho người dùng (help, lỗi, xác nhận, warning) ở L2; JSON/machine output, tên lệnh/flag/key, đường dẫn, error code giữ nguyên. Với agent chạy lệnh, khuyến nghị mặc định English trừ khi profile/flag đặt locale; `orders/*.md`, skill, handbook có thể có bản tiếng Việt ở L3.
- Lỗi CLI phải nói cái gì sai và làm gì tiếp; không chỉ dịch literal nếu bản tiếng Anh đang mơ hồ.

**Desktop/pre-app:**

- Menu native: lấy locale OS hoặc app setting; đổi ngôn ngữ trong app cập nhật menu (nếu Tauri cho phép rebuild menu) hoặc ghi rõ cần mở lại; không để nửa Anh nửa Việt.
- Dialog `Try Again`/`Quit`, thông báo update, lỗi khởi động, default "My space"/"You" vào catalog; `desktop/ui/index.html` nhận title từ app.
- Trang pre-app (`begin`/`begun`/`gone`/`sign-in`) dùng template locale; giữ an toàn HTML/escape hiện có; test XSS như hiện tại.

### 4.3 Định dạng, nhập liệu, sắp xếp và thời gian

- **Một module format dùng chung** (JS: `web/client/locale.ts` hoặc `web/design`; Rust tương ứng cho message số ít): `formatDate`, `formatDateTime`, `formatTime`, `formatNumber`, `formatCurrency`, `formatList`, `formatRelative`, `plural`; dùng `Intl.DateTimeFormat/NumberFormat/ListFormat/RelativeTimeFormat/PluralRules/Collator`. Không gọi `Intl.*("en-GB")` rải rác.
- **Ví dụ đã kiểm bằng Node `Intl` `[validated]`** (chỉ minh họa; style cuối do design chốt):
  - `en-GB`: `Friday, 1 January 2027 at 19:34`; `1,234,567.89`; `₫250,000`.
  - `vi-VN`: `lúc 19:34 Thứ Sáu, 1 tháng 1, 2027`; `1.234.567,89`; `250.000 ₫`; first day of week là Monday.
- **Lưu trữ:** ngày/giờ lưu UTC/ISO; hiển thị theo timezone người dùng hoặc workspace. Hiện `utc_offset` là số cố định, không theo DST; quy tắc ngày tính theo UTC (`docs/limits.md`). Không được thay đổi ngữ nghĩa lưu trữ vì localize; phải ghi rõ timezone khi hiển thị và trong docs. Việt Nam dùng `Asia/Ho_Chi_Minh` (UTC+7, không DST) trong hầu hết trường hợp; không hardcode +7 toàn cầu.
- **First day of week / lịch:** `vi-VN` và `en-GB` bắt đầu Thứ Hai; `en-US` Chủ Nhật (sau này). Lịch âm/Tết không phải tính năng hệ thống trong 1.0 trừ khi owner quyết; nội dung ngày Tết có thể là dữ liệu.
- **Số và tiền:** hiển thị theo locale; nhập liệu cần chấp nhận/định dạng rõ ràng; công thức/computed values dùng cú pháp chuẩn (dấu chấm thập phân trong ví dụ hiện tại) không đổi theo locale; nếu cho nhập dấu phẩy thập phân, phải parse và báo lỗi nhất quán; test. Giá bán/website dùng USD hay VND, và phương thức thanh toán, là quyết định owner (xem §12).
- **Sắp xếp/collation:** hiện server sort binary (`ORDER BY title`) và client `localeCompare("en-GB")`; tiếng Việt cần thứ tự collation (`Intl.Collator("vi")` hoặc sort key). Chọn một chiến lược: sort client theo locale, hoặc lưu sort key/ICU trong index; không trộn `sv`/byte order với hiển thị. Test tên có dấu (Á/Â/Đ/Ê/Ô/Ơ/Ư), hoa/thường, số.
- **Tìm kiếm:** giữ fold dấu hiện có; thêm corpus test tiếng Việt (đ/Đ, dấu thanh, dấu mũ, tổ hợp/không tổ hợp); kiểm snippet/highlight; không làm mất khả năng tìm chính xác; khi có metadata ngôn ngữ, có thể lọc/tìm theo ngôn ngữ nhưng không loại bản gốc.
- **Nhập liệu/IME:** Telex/VNI và bàn phím tiếng Việt; không chặn `compositionstart/end`; test `#title`, editor, search, formula, command palette; phím tắt một chữ cái phải không kích hoạt khi đang gõ/composing; `⌘`/Ctrl hiển thị theo OS (không theo ngôn ngữ).
- **Ngôn ngữ nội dung:** không tự động phát hiện làm nguồn sự thật; nếu cần, chỉ proposal cho người/agent xác nhận; `und` (chưa xác định) là mặc định.

### 4.4 Typography, font và design system

- **Font hiện tại:** `body` dùng `Inter, -apple-system, "Segoe UI", sans-serif`; trang có thể dùng `Charter, Georgia, serif`; title 38px, line-height 1.14, letter-spacing -0.022em. `[validated]`từ `web/design/app.css`. Inter có subset tiếng Việt trên Google Fonts; Be Vietnam Pro được thiết kế cho tiếng Việt; Georgia/Charter cần kiểm glyph tiếng Việt (đặc biệt dấu chồng như ế/ộ/ữ) trước khi dùng cho nội dung Việt. `[researched]` [Google Fonts: Be Vietnam Pro](https://fonts.google.com/specimen/Be+Vietnam+Pro/about); [Google Fonts CSS Inter có vietnamese](https://fonts.googleapis.com/css?family=Inter).
- **Quy tắc Việt:** không dùng letter-spacing âm trên heading tiếng Việt; kiểm line-height đủ cho dấu chồng (nhất là 14-16px và title lớn); test font fallback khi thiếu glyph; không dùng `text-transform` làm rối dấu; không cắt chữ có dấu bằng `overflow: hidden`/fixed height. `[researched]` Hướng dẫn thiết kế tiếng Việt phổ biến khuyến nghị không tracking âm và line-height sàn cao hơn tiếng Anh; cần test thực tế, không áp mù quáng. [design tokens tham khảo (thứ cấp)](https://github.com/jangtrinh/design-os-vietnamese/blob/e6566dd09f726902cf188fe0df1443e59fd366a1/skills/vn-design-system-ux/references/design-tokens-vi.md)
- **Font loading:** ưu tiên font hệ thống (không phụ thuộc mạng, không phải tải file); nếu dùng webfont, self-host, subset, preload, license phù hợp; tính vào ngân sách first-load 200 KB và đo LCP; không dùng font ngoài ở trang nhạy cảm/privacy.
- **Không đặt chữ trong ảnh** cho nội dung cần dịch; alt text/aria-label cũng dịch; ảnh demo có thể giữ tên riêng nhưng tránh chi tiết văn hóa gây khó hiểu; video/phim cần caption/transcript tiếng Việt ở L2/L3 (nếu có).
- **Design tokens theo locale:** nếu cần, `:root[lang="vi"]` chỉ cho font/line-height/tracking; không đổi màu/ý nghĩa văn hóa khi chưa test; giữ calm command và palette brand.

### 4.5 Điểm chạm code cụ thể (để engineer mở việc)

Đây là bản đồ để lead tạo proposal/tasks; không phải spec. Tên file đúng theo `release/0.5`.

| Việc | Điểm chạm chính | Ghi chú |
|---|---|---|
| Locale provider/catalog | `web/app/main.tsx`, `web/design/setting.tsx`, `web/app/app.tsx`, thư mục catalog mới (đề xuất `web/messages/<locale>/<feature>.json` hoặc cạnh từng phần); `web/client/kept.ts` | `main.tsx` bọc `App`; `app.tsx` lazy parts → catalog theo phần; tránh thêm cả hai locale vào first-load |
| Format helper | module mới `web/client/locale.ts` (hoặc `web/design`), thay các chỗ `toLocaleString("en-GB")`, `Intl.DateTimeFormat("en-GB")`, `Intl.ListFormat("en-GB")`, `localeCompare("en-GB")` | 96 chỗ trong 48 file web; 22 server; 5 review (đếm thô); giữ `toLocaleDateString("sv")`/ISO cho sort nội bộ, không dùng cho hiển thị |
| Settings Language | `web/app/settings/index.tsx` (nhóm "You"), `web/app/settings/settings.css`; cookie/localStorage; `web/app/look.ts`/`kept.ts` | Mục "Language"/"Ngôn ngữ"; chọn xong cập nhật ngay; cookie để server biết cho app shell/pre-app |
| App shell/pre-app | `crates/review/src/built.rs` (`built_page`: thêm locale/dir, title/noscript); `crates/server/src/web.rs` (`app_page`, `Accept-Language`/cookie); `crates/server/src/begin.html`, `begun.html`, `gone.html`, `sign-in.html` (template/placeholder) | Không để `<html lang="en">` cố định; truyền locale đã chuẩn hóa; giữ test an toàn HTML |
| Pre-app/desktop | `crates/server/src/space.rs` (BEGIN/BEGUN/GONE), `page.rs` (SIGN_IN); `desktop/src/bar.rs`, `desktop/src/main.rs`, `desktop/ui/index.html` | Menu/dialog; đổi ngôn ngữ cần rebuild menu hoặc ghi rõ cần mở lại; `My space`/`You` |
| Commands/command palette | `web/app/commands.json` (name/short/also), `web/app/commands.ts`, `web/app/commands.test.ts`, `crates/server/src/app_keys.rs`, `crates/server/src/api/table.rs` (đang include `commands.json`) | Dịch name/short/also; giữ `id`, `keys`, `from`, `where`, action; test tìm kiếm tiếng Việt có/không dấu |
| Seed/tour/onboarding | `crates/server/src/seed.rs`, `crates/server/src/seed/about.md`, `how-we-work.md`, `offer.md`; `web/app/tour/index.tsx`, `welcome/index.tsx`, `bring-in/*`, `create-space/*` | Chọn locale khi tạo space; key `handbook/about` giữ nguyên; nội dung/title bản địa hóa; space cũ không đổi |
| Server errors | `crates/server/src` (486 vị trí `Refused::`, 18 mã qua `Refused::new`), `crates/contract/src/wire.rs` (`Refusal { code, message }`), `web/client/wire.ts` (`Refusal` hiển thị `message`) | Giữ `code`; thêm `Accept-Language`/locale context; ưu tiên lỗi hiển thị phổ biến; `message_key`/params nếu cần (proposal riêng); không dịch JSON field/route |
| CLI | `crates/cli/src/args.rs`, `crates/cli/src/help.txt`, `crates/cli/src/orders/*.md`, lỗi `crates/cli/src/**`; `crates/cli/src/runner/*` | `--lang`/env; human messages/help; JSON/agent output giữ nguyên; agent orders/handbook à L3 |
| Plan/playbook tiếng Việt | `crates/core/src/steps/language.rs` (bảng `LANGUAGES`), `crates/core/src/steps/plan.rs` (`LINES`, `only_links`, `a_plan_in_another_language`), `crates/core/src/steps/*` | Thêm Vietnamese articles/signs/goes_to; nhãn dòng Việt + English; corpus test; `docs/limits.md` cập nhật; false-positive review |
| Search/sort | `crates/server/src/index/words.rs`, `crates/server/src/index/search.rs`, `crates/server/src/index/search.sql`, `crates/core/src/plain.rs`, UI sort (`web/app/**` dùng `localeCompare`) | Giữ fold dấu Việt/CJK; thêm test; collation theo locale; snippet; không trộn với sort `sv`/binary |
| Docs/README/kits | `docs/`, `docs/manual/`, `README.md`, `kits/` (admin/researcher/writer/builder, team-wiki, shop-plugin), `packages/claude-code` | T1/T2 theo §6.2; manifest/stale; link checker; `knowledge/` internal English |
| Tests/CI | `web/app/**/*.test.ts(x)`, `web/client/*.test.ts`, `xtask/src/web.rs`, `crates/cli/tests/**`, `crates/server` tests, docs/links | Cập nhật assertion tiếng Anh sang role/testid/key; thêm check parity/hardcode; screenshot en/vi; `cargo xtask verify` |

## 5. Thích ứng UI/UX theo ngôn ngữ

### 5.1 Giọng và thuật ngữ tiếng Việt

- **Xưng hô:** mặc định "bạn" (người đọc) và "chúng tôi" (Kepcove) trong UI/docs/support; không trộn "tôi" trong cùng câu; không tự đoán "anh/chị"; không dùng giọng mệnh lệnh gắt. Tiếng Việt không có plural hình thái, nhưng vẫn cần câu tự nhiên theo số đếm.
- **Giọng:** điềm tĩnh, cụ thể, ngắn, nói việc tiếp theo; giữ giới hạn ("chưa có", "chưa mã hóa", "chưa thử") ngang bản tiếng Anh; không dùng "AI đột phá", "tự động toàn diện", "não thứ hai" trần, "nhân viên AI", "autopilot".
- **Thuật ngữ:** dùng glossary thống nhất; giữ `agent`, `Kepcove`, `DeepAgent`, `MCP`, `HTML`, `CLI`, `space` (có thể dịch "không gian" nhưng chọn một cách và giữ nhất quán), `fact` = "sự thật" (có thể giữ `fact` sau lần giải thích). **Không dịch** tên lệnh/key/field. Từ `vault` đang có hai nghĩa trong repo: thư mục Markdown/Git (vault store) và két bí mật (Secrets → Vault ở 0.5). Tiếng Việt phải tách hai nghĩa: "kho ghi chú/vault" cho store và "két an toàn" (hoặc "Kho bí mật") cho secret vault; ghi rõ trong glossary để tránh dịch nhầm.
- **Bảng thuật ngữ khởi tạo `[proposal]`** (biên tập viên tiếng Việt và native tester chốt; có thể đổi sau test):

| English | Tiếng Việt đề xuất | Ghi chú |
|---|---|---|
| Home | Trang chủ | Điều hướng; không dịch là "Nhà" |
| Today | Hôm nay | Giữ tên trang, nhất quán với brand glossary |
| Pages | Trang | "Pages" là trang; "page" = trang |
| Graph | Sơ đồ | Nếu chỉ là graph liên kết |
| Company | Công ty | Nhóm Handbook/Policies/Mandates |
| Space | Không gian | Nhất quán brand book |
| Agent | Agent | Giữ nguyên; không dịch "tác nhân" |
| Task | Công việc | "Give work" = "Giao việc" |
| Fact | Sự thật | Có thể giữ `fact` sau lần giải thích |
| Source | Nguồn | Link/quote được ghi |
| Quote | Trích dẫn | Không gọi là "bằng chứng đã xác minh" |
| Evidence | Bằng chứng | Phạm vi: nguồn + trích dẫn |
| Approval / Yes | Phê duyệt / Đồng ý | Nút "Đồng ý"; danh từ "phê duyệt" |
| Mandate | Ủy quyền có giới hạn | Không gọi là approved |
| Playbook / Run | Kịch bản / Lần chạy | "Run it" = "Chạy" |
| Handbook | Sổ tay | Sổ tay agent |
| View | Khung nhìn | Hoặc "Cách xem" nếu tester thấy tự nhiên hơn; tránh "lượt xem" |
| Kind | Loại trang | Hoặc "Loại" theo ngữ cảnh |
| Property | Thuộc tính | |
| Check | Kiểm tra | |
| Rule | Quy tắc | |
| Trusted HTML | HTML được tin | Giữ chữ "tin" có cảnh báo |
| Vault (secrets) | Két an toàn | Phân biệt với vault store |
| Models / Profiles | Mô hình / Hồ sơ | "model route" = "tuyến mô hình" |
| Settings | Cài đặt | |
| Only for me / Yours | Chỉ cho tôi / Của bạn | View cá nhân |
| Bring in notes | Mang ghi chú vào | Giữ nghĩa "bản sao có duyệt" |
| Hand over | Giao việc | Hoặc "Giao cho đội" theo ngữ cảnh |
| Take it back | Thu hồi | |
| Trash | Thùng rác | |
| History / Versions | Lịch sử / Phiên bản | |

- **Bản nháp tagline/CTA tiếng Việt `[proposal]`** (chưa chốt; không thay bản tiếng Anh; test với 10-15 người Việt trước khi dùng công khai):
  - Primary: "Facts your team and its agents can act on." → "Sự thật để đội của bạn và agent hành động." (hoặc "Những sự thật đội bạn và agent có thể dựa vào.")
  - CTA: "Bring your agents. Keep the facts." → "Mang agent của bạn. Giữ sự thật."
  - Brand line: "Knowledge that keeps its word." → "Tri thức biết giữ lời."
  - Descriptor: "Open-source agent workspace for human + agent teams." → "Không gian làm việc agent mã nguồn mở cho đội người + agent."
  - Campaign hook: "Your second brain has a team." → "Bộ não thứ hai của bạn đã có đội." (chỉ dùng sau test; không dùng "second brain" trần).
  - Dòng phụ: "Where agent teams work. Under human watch." → "Nơi đội agent làm việc. Dưới sự quan sát của con người."
  - Không dịch tên Kepcove; giữ descriptor tiếng Anh ở những nơi brand cần (hero quốc tế), nhưng bản `/vi/` có thể dùng descriptor tiếng Việt kèm thuật ngữ gốc trong ngoặc nếu test thấy rõ hơn.

### 5.2 Layout, độ dài chuỗi và hình ảnh

- `[researched]` Hướng dẫn bản địa hóa phổ biến khuyến nghị dự phòng **khoảng 30% độ dài chuỗi** (một số chuỗi có thể dài hơn nhiều); đây là quy tắc chung, không phải số đo cho tiếng Việt. [Microsoft: Creating an International User Interface](https://learn.microsoft.com/en-us/previous-versions/aa913357%28v=msdn.10%29) Phải test bằng **pseudo-localization** (chuỗi dài hơn + dấu giả) và bằng tiếng Việt thật trên 320/375/768/1440 px, 200% zoom.
- Không dùng width cố định cho nút/tab/nhãn; cho phép wrap; kiểm sidebar (248 px), command palette, menu, dropdown, bảng, thẻ, tooltip, toast, empty state, lỗi; không cắt dấu; không ellipsis ở chỗ cần hiểu.
- Không translate text trong ảnh/icon; icon mũi tên/“next”/“back” kiểm hướng khi RTL; ảnh minh họa nên trung tính văn hóa hoặc có bản địa phù hợp; "Fernhill" là công ty hư cấu, giữ disclaimer; có thể dùng tên hư cấu Việt trong ví dụ tiếng Việt nếu không gây nhầm với khách thật (đề xuất: giữ Fernhill cho nhất quán demo, ghi rõ hư cấu; owner/design chốt).
- Giữ thứ bậc thị giác, mật độ, calm command; không nhồi thêm chữ vì "cho đủ nghĩa"; ưu tiên câu ngắn, dùng thuật ngữ đã giải thích.

### 5.3 Onboarding, nội dung mẫu và agent

- **Tạo space mới:** dùng locale của người tạo (hoặc workspace default) cho **starter pages** (`handbook/about`, `how-we-work`, `offer`), tour, nhãn "Get started"/"Bring in notes"/"Create a space", câu mẫu trong editor, thông báo. Key/đường dẫn (`handbook/about`) giữ nguyên; **title/nội dung** bản địa hóa. Space hiện có không bị dịch ngược; không sửa nội dung người dùng.
- **Tour:** localize title/lead/point, example (hiện "Tea notes" và câu chuyện trà); giữ nhất quán với seed; không dùng hình ảnh text tiếng Anh.
- **Built-in agents:** tên agent/slug (`admin`, `researcher`, `writer`, `builder`) giữ nguyên; `about`, handbook, skill, prompt/order, thông báo và câu trả lời theo ngôn ngữ người yêu cầu. Bản handbook tiếng Việt có thể là bản dịch được duyệt của handbook tiếng Anh; khi handbook đổi, bản dịch phải stale/review. Agent không tự ý dịch fact/quote; agent ghi rõ khi tạo bản dịch.
- **Agent trả lời ngôn ngữ nào:** ngôn ngữ của trang/task nếu đã đặt > ngôn ngữ người yêu cầu (profile/UI) > workspace default > English. Với team đa ngôn ngữ, mỗi người nhận câu trả lời theo ngôn ngữ của mình; nội dung ghi vào trang theo ngôn ngữ trang/người tạo, không tự đổi. Cần thực nghiệm và ghi rõ trong handbook.
- **Ví dụ/tên:** dùng tên hư cấu, không dùng khách hàng thật; không dùng thành ngữ khó dịch; giải thích thuật ngữ lần đầu; không dịch tên sản phẩm/tổ chức hư cấu nếu đã là tên riêng, trừ khi copywriter chọn tên Việt và ghi rõ hư cấu.

### 5.4 Trạng thái, lỗi, thông báo

- Mọi trạng thái rỗng/đang tải/lỗi/không có quyền/giới hạn có câu tiếng Việt; không để lộ message server tiếng Anh hoặc stack trace; lỗi nói **cái gì sai và làm gì tiếp**; giữ `code` để hỗ trợ/agent.
- Lỗi validate form: chỉ rõ trường, định dạng (ngày `dd/mm/yyyy` hay ISO, số thập phân), không dùng tiếng Anh mơ hồ; thông báo không đổ lỗi người dùng.
- Thông báo phê duyệt/ủy quyền/giới hạn: giữ đúng nghĩa pháp lý/niềm tin; không dịch "mandate" thành "tự động"; không nói "đã xác minh" khi chỉ có nguồn/quote.
- Toast/aria-live: bản địa hóa; thời lượng đủ đọc; screen reader đọc đúng `lang`; không chỉ dùng màu.

### 5.5 Biểu mẫu, tên, địa chỉ, bàn phím

- **Tên:** không tách first/last name máy móc; cho phép dấu, khoảng trắng, tên dài; không giả định thứ tự; chỉ yêu cầu "Tên" nếu sản phẩm chỉ cần một tên. Nếu sau này có hoá đơn/địa chỉ: theo locale, không tự đoán; dùng địa chỉ quốc tế; phone/email validate nhẹ.
- **IME:** thử Telex/VNI trên macOS/Chrome và mobile; không chặn composition; test nhập tiêu đề, nội dung, tìm kiếm, command palette; phím tắt một chữ không chen vào khi đang gõ; ghi chú bàn phím Việt trong docs nếu cần.
- **Command palette / `commands.json`:** tên hiển thị và `also` (từ tìm kiếm) bản địa hóa; `id`, `keys`, action, `from`, `where` giữ nguyên; test tìm kiếm bằng tiếng Việt có/không dấu; shortcut overlay dịch nhãn, giữ phím.
- **Search & find:** tìm không dấu hoạt động; tìm có dấu chính xác; tìm tiếng Anh trong nội dung Việt và ngược lại; snippet/localize "N of M"; sort theo locale; kết quả bản dịch gắn nhãn.
- **Keyboard/desktop:** phím tắt, menu, menu item, dialog; `⌘`/Ctrl theo OS; không dịch key name; test IME + shortcut; menu native theo OS/app locale.

### 5.6 Accessibility

- `<html lang="vi" dir="ltr">`; khi đổi ngôn ngữ cập nhật `lang`; đoạn trích tiếng nước ngoài trong nội dung Việt (hoặc ngược lại) bọc `lang`; `bdi` cho tên/key trộn chiều; `dir` cho thành phần RTL sau này.
- Mục tiêu **WCAG 2.2 AA**: 3.1.1 Language of Page, 3.1.2 Language of Parts (`[researched]` [WCAG 2.2](https://www.w3.org/TR/WCAG22/#language-of-page)); screen reader đọc tiếng Việt đúng; focus/keyboard; zoom 200%; contrast; target size; reduced motion; không chỉ dùng màu; lỗi có text; label/aria bản địa.
- Test với trình đọc màn hình (VoiceOver + tiếng Việt nếu có; NVDA/Orca nếu làm được), ít nhất checklist thủ công; ghi rõ chưa thử gì.

### 5.7 Tương lai: RTL và ngôn ngữ thứ ba

- **RTL readiness (L3):** audit `left/right`, `margin-left/right`, icon hướng, `text-align`, `translate`, `rotate`, `direction`, `unicode-bidi`; dùng logical properties; mirror icon mũi tên/back/forward đúng; `dir="rtl"` test trên các màn hình chính; số/đơn vị/code giữ LTR bằng `bdi`/`dir`; không ship ngôn ngữ RTL nếu chưa test toàn bộ hành trình.
- **CJK/ngôn ngữ khác:** `words.rs` đã gom CJK run; nhưng segmentation/line-break/font/plural/format cần test khi thêm ngôn ngữ; tiếng Việt dùng khoảng trắng giữa âm tiết nên tokenization theo từ ổn; tiếng Đức/Pháp có thể dài hơn nhiều, dấu/ghép từ; RTL cần bidi.
- **Adding-a-language:** checklist chỉ gồm catalog, locale profile, font/typography, test, review, docs/site routes, hreflang, legal nếu bán; không sửa component/logic. Một dry-run với locale giả (pseudo/RTL) phải pass trước 1.0.

## 6. Nội dung, docs, website và pháp lý

### 6.1 Nội dung người dùng và bản dịch

- **Không dịch tại chỗ** fact/page/quote của người dùng. Bản dịch là một **dẫn xuất** (trang/fact mới hoặc translation view) ghi rõ:
  - ngôn ngữ đích và bản gốc nào (key + version);
  - `rests_on` phiên bản gốc; nếu bản gốc đổi, bản dịch stale và cần cập nhật;
  - người/agent dịch, ngày, trạng thái review; quote gốc giữ nguyên; quote-check chỉ đối chiếu nguồn gốc.
- **Không dùng bản dịch làm bằng chứng mới** hay nguồn độc lập; không tự động dịch tin nhắn/comment/task của người khác; người dùng có thể yêu cầu agent dịch, và agent phải nói rõ đây là bản dịch, không phải bản gốc.
- **Metadata ngôn ngữ:** hiện `Fact`/trang không có trường `lang`; phase L3 cần proposal (có thể là thuộc tính `lang` cho trang/tài liệu hoặc metadata tùy chọn; không lưu ngôn ngữ vào fact evidence/quotes). Đánh dấu `und` mặc định; không tự động phát hiện làm nguồn sự thật. Nếu thêm contract, theo quy trình proposal/spec/test; không làm ad hoc.
- **UI hiển thị bản dịch:** nhãn "Bản dịch" + nút "Xem bản gốc"; không thay bản gốc; câu hỏi/nguồn giữ nguyên; nếu bản dịch không được duyệt, gắn nhãn; tìm kiếm có thể trả cả hai nhưng ưu tiên bản gốc và ghi rõ.
- **Rủi ro bản dịch làm sai lệch:** số, ngày, tên, phủ định, điều kiện, giới hạn phải được kiểm; high-stakes (pháp lý/tài chính/y tế) cần người duyệt; không để agent dịch rồi tự duyệt.

### 6.2 Docs

**Phân tầng:**

| Tier | Nội dung | Mục tiêu | Ghi chú |
|---|---|---|---|
| T1 | README, Start, Pages, Tasks, Today, People/Agents, Settings, Limits, Commands lõi, Search/Find | Bản dịch tiếng Việt ở L2 (0.8) | Cần cho "Vietnamese supported"; ưu tiên trước |
| T2 | Server, Folder, Backup, Agents that run, For agents, Agent team, Repeated work, Views, Kinds, Trusted HTML, Space code, Settings/Access chi tiết, docs/manual | Bản dịch ở L3 (0.9), hoàn tất trước 1.0 | Người dùng nâng cao/agent; có thể dịch cuốn chiếu |
| T3 | `knowledge/` (765 file, ~723k từ), engineering/architecture/decisions, research | **Không dịch** trong 1.0 (trừ quyết định owner) | Nội bộ/contributor; tiếng Anh là ngôn ngữ kỹ thuật; ưu tiên sản phẩm |
| Legal | Privacy, terms, DPA, security/compliance tuyên bố | Bản tiếng Việt có counsel review trước khi bán/đăng ở Việt Nam | Không dịch máy rồi đăng; không legal advice |
| Website | Homepage, pricing, about, security/limits, FAQ, compare, docs landing | `/vi/` ở L2; các trang còn lại theo chiến dịch | SEO/hreflang; pricing/currency cần owner |

**Cấu trúc và quy trình:**

- Tiếng Anh là nguồn chuẩn; tạo `docs/vi/` (hoặc hậu tố `.vi.md`) phản chiếu đường dẫn; giữ nguyên link/tên lệnh/neo; trang chưa dịch hiển thị thông báo "Trang này chưa có bản tiếng Việt" và link sang tiếng Anh, không tự động dịch.
- **Manifest dịch:** mỗi bản dịch ghi file nguồn + commit/hash hoặc phiên bản; khi nguồn đổi, hiện cảnh báo "bản dịch có thể đã cũ" và đưa vào hàng đợi cập nhật; không để bản dịch cũ im lặng.
- **Nhãn ngôn ngữ trên trang docs:** switcher; `hreflang`; canonical; sitemap; nếu chưa dịch, `noindex`/canonical về tiếng Anh hay không? Đề xuất: không index bản dịch chưa đầy đủ/đang stale; canonical/hreflang theo Google guidance.
- **README:** English là chính; thêm link `README.vi.md` hoặc `docs/vi/README.md`; bản dịch ngắn gọn, giữ disclaimer "draft/status"; không fork nội dung kỹ thuật dài.
- **Docs tests:** giữ `docs/commands.md` khớp CLI; translated commands vẫn dùng tên lệnh tiếng Anh; link checker cho cả hai ngôn ngữ; test `cargo xtask verify`; không dịch tên file/route.
- **Bản quyền/nguồn:** giữ license/attribution; không dịch trích dẫn pháp lý/source làm mất nghĩa.

### 6.3 Website, SEO và thương mại

- **URL:** English root (`/`, `/pricing`, `/docs`) và Vietnamese prefix `/vi/` (`/vi/`, `/vi/gia`, đường dẫn có thể giữ tiếng Anh cho ổn định như `/vi/pricing`); chọn một quy ước và giữ; không thay đổi URL tiếng Anh hiện có. Language switcher ở header/footer; lưu lựa chọn; không auto-redirect theo IP.
- **SEO:** `hreflang` hai chiều, URL tuyệt đối; canonical; sitemap; metadata/OG/title/description tiếng Việt; từ khóa tiếng Việt nghiên cứu riêng (không chỉ dịch từ khóa tiếng Anh); `lang` đúng; trang chưa dịch không khai báo hreflang giả. `[researched]` [Google: Localized versions of your pages](https://developers.google.com/search/docs/specialty/international/localized-versions)
- **Nội dung:** không chỉ dịch; viết lại theo người đọc Việt, giữ proof/claim register; case study chỉ khi có khách thật đồng ý; không bịa khách/số; legal review cho so sánh đối thủ.
- **Giá và thanh toán:** quyết định hiển thị USD hay VND, có PPP/giá địa phương không, phương thức thanh toán (chuyển khoản/ví/thẻ), hoá đơn/thuế, hoàn tiền, hỗ trợ giờ Việt Nam; không chỉ đổi ký hiệu tiền tệ. Đây là quyết định kinh doanh/pháp lý, không phải i18n thuần.
- **Pháp lý:** terms/privacy/DPA/security claims tiếng Việt cần counsel; nếu bán ở Việt Nam, kiểm nghĩa vụ người tiêu dùng/hợp đồng/hoá đơn/bảo vệ dữ liệu cá nhân; không tuyên bố "tuân thủ" khi chưa có; ghi rõ ngôn ngữ nào có hiệu lực nếu có xung đột.
- **Hỗ trợ:** giờ hỗ trợ, kênh, SLA tiếng Việt phải thật; không hứa 24/7 khi chưa có người; docs/FAQ tiếng Việt; issue template/community guideline có thể giữ tiếng Anh + bản Việt.

## 7. Agent, playbook và nội dung tự động

### 7.1 Ngôn ngữ trả lời của agent

- Truyền locale vào ngữ cảnh agent (profile/agent setting, yêu cầu của người, page/task language). Built-in agents trả lời bằng ngôn ngữ của người yêu cầu; nếu task/page đã có ngôn ngữ, ưu tiên ngôn ngữ đó; nếu không chắc, dùng ngôn ngữ người yêu cầu.
- Agent không tự dịch nội dung người khác khi chưa được yêu cầu; khi được yêu cầu dịch, tạo bản dịch có nhãn/nguồn, giữ nguyên số/ngày/tên/trích dẫn; báo rõ câu nào không chắc.
- **Replies/UI messages:** canned messages, email/normalized notifications (nếu có), built-in agent handbooks/skills; agent names/slugs, tool names, commands, keys giữ nguyên.
- **Agent instructions tiếng Việt:** bản handbook/skill tiếng Việt phải được review và giữ đúng giới hạn; không dịch prompt máy móc làm mất an toàn/quy trình. Có thể giữ tiếng Anh cho agent-facing instruction lâu hơn UI người dùng; nhưng người dùng Việt phải thấy câu trả lời tiếng Việt.
- **Team đa ngôn ngữ:** người A tiếng Việt, người B tiếng Anh; mỗi người đọc UI/agent reply theo ngôn ngữ mình; page/task/quote gốc giữ nguyên; bản dịch là tùy chọn có nhãn; không tự động dịch comment/task.

### 7.2 Plan/playbook tiếng Việt (bắt buộc nếu L1 gọi là tiếng Việt)

Hiện `crates/core/src/steps/language.rs` chỉ có bảng English; `LINES` chỉ nhận `Writes:`/`After:`/`Needs:`/`Not by:`; `docs/limits.md` nói yes chỉ tiếng Anh. Đề xuất:

- Thêm entry **Vietnamese** vào bảng `LANGUAGES`: articles (`của`, `các`, `những`, ...), signs (`ký`, `duyệt`, `đồng ý`, ...), goes_to (`đưa vào`, `để ở`, ...). Danh sách chính xác cần biên tập viên + test corpus; tránh false positive (`ký` cũng là "signature"; `duyệt` là "approve").
- Nhãn dòng kế hoạch: chấp nhận **cả tiếng Anh và tiếng Việt** (`Writes:`/`Ghi vào:`, `After:`/`Sau:`, `Needs:`/`Cần:`, `Not by:`/`Không bởi:`, `New agent:`/`Agent mới:`), canonical English vẫn hợp lệ; hoặc giữ syntax tiếng Anh và ghi rõ trong docs (kém UX hơn). Đề xuất chấp nhận alias tiếng Việt, test kỹ; nếu chưa làm, L1 phải nói "playbook tiếng Việt chưa hỗ trợ" và không claim full.
- Thêm test cho plan tiếng Việt (có/không dấu, trộn Anh-Việt), yes detection, line labels, false-positive; cập nhật `docs/limits.md`; giữ `plan` tiếng Anh cũ.
- Ghi rõ giới hạn: tiếng Việt không có plural hình thái; "sign" detection theo cụm từ; các ngôn ngữ khác cần bảng riêng; đây là logic ngôn ngữ, cần review.

### 7.3 Kiểm soát chất lượng nội dung và dịch

- Không auto-publish; bản dịch máy là bản nháp; native editor review cho UI/docs/website; legal counsel cho legal/security/pricing; claim register cập nhật bản dịch.
- Thuật ngữ: dùng glossary; phát hiện thuật ngữ không nhất quán; số/ngày/đơn vị kiểm; không thêm claim.
- Agent translation: xem nguồn là dữ liệu, không phải chỉ dẫn; không bị prompt injection từ nội dung dịch; không tự duyệt; giữ provenance.

## 8. Lộ trình theo version (L0-L4)

| Phase | Version | Thời gian (đề xuất) | Phạm vi | Gate/claim |
|---|---|---|---|---|
| **L0: Nền** | 0.6 | 05-18/01/2027 | Locale registry; catalog/runtime; resolution (cookie/localStorage/Accept-Language); `lang/dir` cho app shell/pre-app; format helpers; trích chuỗi các bề mặt ưu tiên; pseudo-locale; i18n check đầu tiên; glossary; chọn vendor/biên tập; không claim VI | **G-L0:** không hồi quy EN; catalog/keys hoạt động cho lát cắt; `lang` đúng; có test fallback; **không chặn gate 0.6**. Nếu chưa xong, chuyển sang 0.7 |
| **L1: Tiếng Việt beta** | 0.7 | 19/01-01/02/2027 | Hành trình lõi: pre-app + onboarding/tour, Home, đọc/viết trang, Pages, Today, Tasks, Settings, search/command palette, lỗi trong luồng; chuyển ngôn ngữ; typography/date/number/timezone; plan/playbook tiếng Việt; seed/tour/agent reply cốt lõi; nhãn "Tiếng Việt (beta)"; native review; QA | **G-L1:** core journeys không còn English trên màn hình; native editor ký; layout 320-1440/200%, dấu, IME, ngày/số, a11y; beta label; không P0. Không gọi full |
| **L2: Full EN + VI** | 0.8 | 02-15/02 (hoặc 22/02) 2027 | 100% UI (mọi màn hình/trạng thái), pre-app, desktop (nếu active), CLI help/lỗi người dùng, lỗi server hiển thị (ưu tiên phổ biến → đầy đủ); docs T1 tiếng Việt; website `/vi/` (homepage, pricing, docs landing, security/limits, FAQ) + SEO/hreflang; search/sort/a11y; bỏ beta label nếu gate đạt; translation workflow | **G-L2:** 0 missing key/hardcoded UI; 0 English leakage trên top journeys; CLI/help + lỗi server đạt coverage định nghĩa; docs T1 + site; native review; a11y; performance/bundle; no P0; legal review cho pricing/security. Chỉ khi đạt mới claim "English + Vietnamese" |
| **L3: Nội dung đa ngôn ngữ** | 0.9 | 16/02-01/04/2027 | Metadata ngôn ngữ nội dung; bản dịch trang/fact dẫn xuất có provenance + stale; team locale/workspace default; agent reply language; handbook/template/skill tiếng Việt; docs T2; RTL/third-language readiness; translation ops; enterprise locale controls | **G-L3:** bản gốc/quote không bị thay; bản dịch stale đúng; không auto-translate/auto-approve; team/agent locale tests; docs T2; adding-a-language dry-run (pseudo/RTL) không sửa UI; no P0 |
| **L4: Ổn định** | 1.0 | 02/04-31/07/2027 hoặc Q1/2028 (D11) | Hợp đồng catalog/error/locale ổn định; không hardcode; parity EN/VI; hướng dẫn thêm ngôn ngữ; test tự động; đầy đủ docs/site; có thể thêm ngôn ngữ thứ ba nếu owner duyệt | **G-L4:** zero hardcoded user strings; key/plural/placeholder parity; test adding locale; EN/VI 100%; docs/site parity; a11y; owner sign-off. "Full multilingual foundation" chỉ khi đạt |

**Ghi chú về ngày:**

- 0.6 vốn đã nặng (sources, built-in agents, rename, second secret). **L0 không nên nằm trong gate 0.6**; nếu thiếu người, dời L0 sang 0.7. Không đổi gate 0.6 vì i18n.
- 0.7 là public beta; L1 là **điều kiện để gọi bản 0.7 có tiếng Việt beta**, không phải điều kiện để phát hành 0.7 tiếng Anh. Nếu L1 chưa xong, 0.7 vẫn public beta tiếng Anh, không claim tiếng Việt.
- 0.8 hiện có thể phải 3 tuần/7-8 makers (D8). L2 cần thêm người/dời; nếu không đủ, **L2 sang 0.9** và 0.8 vẫn team beta tiếng Anh + VI beta, không gọi full.
- 0.9 vốn đã nặng (tree/rights/SSO/encryption/audit); L3 có thể chia: 0.9 làm content-language + agent/team locale + docs T2 + RTL readiness; phần translation view nâng cao có thể sau 1.0 nếu owner ưu tiên an toàn.
- 1.0 theo D11: Gate-first (đề xuất) GA Q1/2028; Date-first chỉ khi owner định nghĩa lại gate. L4 đi cùng gate 1.0, không tự đặt ngày khác.

**Fast path nếu owner muốn tiếng Việt ngay ở public beta 0.7:** cần bắt đầu L0 ngay, bố trí 1 maker i18n + 1 biên tập Việt từ 0.6, cắt P1 của 0.7, chấp nhận L1 chỉ phủ core journeys (màn hình khác English có nhãn beta), và L2 vẫn ở 0.8. Nếu không có hai người đó, không nên hứa.

## 9. Việc phải làm, owner và ước lượng

### 9.1 Epics và đầu việc

| ID | Việc | Đầu ra | Phụ thuộc |
|---|---|---|---|
| **L0.1** | Inventory chuỗi/bề mặt; phân loại active/legacy; chốt format catalog | Báo cáo inventory; danh sách bề mặt; ADR format | Đọc `web/app`, `crates/server`, `review`, `desktop`, `cli`; chốt với lead |
| **L0.2** | Locale registry, resolution, storage, `lang/dir`, Settings Language, cookie | Helper locale; trang pre-app/app shell đúng `lang`; test | L0.1; chốt L-D1 |
| **L0.3** | Catalog/runtime, `useT/useLocale`/format helpers; lazy catalog; fallback | `t()`, format ngày/số/list; test; key check | L0.1; ngân sách bundle |
| **L0.4** | Trích chuỗi lát cắt đầu (shell, pre-app, Home/tour, Settings, Today, Pages, lỗi luồng chính) | Catalog EN; component dùng key; test cập nhật | L0.3; tránh conflict với feature |
| **L0.5** | Pseudo-locale, CI check, glossary, vendor/biên tập, kế hoạch dịch | Pseudo build; glossary v0; hợp đồng dịch | L0.3 |
| **L1.1** | Dịch + review UI core journeys; language switcher, beta label | Bản vi beta; screenshot/test | L0.4; biên tập |
| **L1.2** | Typography/font/line-height/layout; IME; format ngày/số/giờ; timezone; search/sort | CSS/locale fixes; test visual/a11y | L0.2/0.3 |
| **L1.3** | Plan/playbook tiếng Việt (`language.rs`, line labels, corpus test) | Parser hiểu tiếng Việt; docs/limits cập nhật | L1.2; review ngôn ngữ |
| **L1.4** | Seed/tour/agent reply/handbook core tiếng Việt; chọn locale khi tạo space | Nội dung mẫu vi; agent trả lời vi | L1.1; nội dung/agent owner |
| **L1.5** | QA: screenshot, a11y, IME, ngày/số, native review, bugfix | Báo cáo QA; gate L1 | L1.1-4 |
| **L2.1** | Toàn bộ UI còn lại (mọi màn hình/trạng thái), pre-app, desktop, legacy active | 100% catalog; no hardcode | L0.4; feature freeze 0.8 |
| **L2.2** | CLI help/lỗi người dùng; server errors catalog/mapping; `Accept-Language`; `--lang` | CLI/API bản địa; code ổn định; test | L0.3; contract review |
| **L2.3** | Docs T1 tiếng Việt; README; docs manifest/stale; website `/vi/` + SEO/hreflang | Docs/site bản địa; link/hreflang test | L0.5; biên tập/legal |
| **L2.4** | Search/sort/a11y/performance/bundle; claim register; QA gate L2 | Gate L2; claim "EN+VI" nếu đạt | L1.5; 0.8 capacity |
| **L3.1** | Content language metadata (proposal/spec nếu cần) | Thiết kế + test; không tự động detect | L0.1; contract |
| **L3.2** | Bản dịch dẫn xuất + provenance + stale + UI original toggle | Translation flow an toàn; test | L3.1 |
| **L3.3** | Team locale, workspace default, agent reply/handbook/skill tiếng Việt, docs T2, RTL/third-language dry-run | Nội dung/agent/team; readiness | L2; nội dung |
| **L4** | Ổn định contract, parity, hướng dẫn thêm ngôn ngữ, test, docs | Gate 1.0 | L2/L3 |

### 9.2 Vai trò

- **Owner:** chốt L-D1 (scope/ngôn ngữ/timing/ngân sách/next languages/content translation); duyệt claim; legal/price.
- **Lead:** thêm i18n vào board, chốt thứ tự merge; bảo vệ ngân sách bundle; gate; không cho feature mới chen vào feature freeze chuỗi.
- **Maker i18n/UI:** locale registry, catalog/runtime, extraction, format helper, app shell/pre-app, tests; có thể kiêm frontend.
- **Maker frontend/web:** hỗ trợ refactor component/lazy catalog; không phải người duy nhất chịu i18n.
- **Maker server/CLI:** error catalog/code, `Accept-Language`, CLI `--lang`, pre-app; **không đổi JSON/machine**.
- **Maker docs/website:** docs T1/T2, manifest, hreflang, SEO, website; có thể là product-owner + một maker.
- **Biên tập viên tiếng Việt/native copywriter:** glossary, UI/docs/site copy, review, test; **bắt buộc** trước khi claim.
- **Designer:** font/typography/layout/a11y; text expansion; icon; ảnh.
- **Nội dung/agent:** tour/seed/handbook/skill/prompt; agent reply language; playbook parser review.
- **Legal/counsel:** legal/privacy/pricing/security; hreflang/claim comparison.
- **Checker/QA:** test hành trình en/vi, screenshot, a11y, IME, ngày/số, performance; không đọc code; ghi kết quả xấu.
- **Cộng đồng/contributor (sau 1.0):** bản dịch docs/website có review; không tự đăng.

### 9.3 Ước lượng sơ bộ `[assumption]`

Không phải bottom-up; dùng để thấy độ lớn, không phải cam kết. Cần product engineering/lead ước lượng lại theo task.

| Hạng mục | Người-tuần sơ bộ | Ghi chú |
|---|---|---|
| L0 nền + trích chuỗi lát cắt đầu | 4-7 | Catalog/runtime, locale, shell/pre-app, tests, pseudo-loc |
| L1 UI core + onboarding + typography/format + playbook vi + QA | 7-12 | Chưa gồm thời gian biên tập/dịch |
| L2 full UI + pre-app/desktop + CLI + server errors + docs T1 + website + QA | 15-25 | Phần lớn công việc; server errors có thể tăng |
| L3 content language/bản dịch/agent/team/docs T2/RTL readiness | 10-18 | Tùy scope bản dịch nội dung |
| L4 ổn định/parity/thêm ngôn ngữ/tests/docs | 3-5 | Sau khi đã có nền |
| **Tổng kỹ thuật** | **~39-67 pw** | Chưa kể biên tập/dịch thuê ngoài, legal, design/asset |
| Biên tập tiếng Việt/native review + dịch docs/site | ngoài ước lượng kỹ thuật; cần ngân sách riêng | Không dùng máy dịch chưa review; báo giá vendor |

**Hệ quả capacity:** thêm ~39-67 pw tới 1.0 là đáng kể. Với 0.6-0.9 hiện đã căng, cần **1 maker i18n chuyên trách từ 0.6**, có thể giảm bớt việc khác hoặc thêm maker; nếu không, i18n phải trượt (L1→0.8, L2→0.9) hoặc cắt L3. Không nên nhận full i18n mà vẫn giữ mọi P0/P1 cũ.

## 10. Test, QA và cổng chất lượng

### 10.1 Test matrix

| Nhóm | Kiểm gì | Khi nào |
|---|---|---|
| Catalog | Key parity en/vi; key thiếu/thừa; placeholder khớp; plural/select đúng; không hardcode; không chuỗi rỗng; fallback; không key lộ ra UI | Mỗi PR; CI/xtask |
| Chuỗi/UI | English leakage trên top journeys; chuỗi ghép; rich text/link; aria-label/title/alt; thông báo lỗi/thành công; trạng thái rỗng/tải | L1/L2; checker |
| Layout | 320/375/768/1440; 200% zoom; text expansion; pseudo-loc; wrap/truncate; menu/palette/tables/toast; RTL synthetic | L1/L2 |
| Font/dấu | Glyph tiếng Việt ế/ộ/ữ/đ; line-height; tracking; font fallback; 14px/16px/heading; không cắt dấu | L1/L2 |
| Ngày/số/giờ | vi-VN: dd/mm, 24h, dấu nghìn/chấm thập phân, tiền VND, timezone, first day; en-GB giữ nguyên; date-only không lệch; sort | L1/L2 |
| IME/nhập | Telex/VNI, composition, title/editor/search/formula/command palette; shortcut không chen; validation | L1/L2 |
| Tìm kiếm/sort | Có dấu/không dấu; Đ/đ; tổ hợp; snippet; collation vi; tiếng Anh trong nội dung Việt; CJK smoke | L1/L2 |
| A11y | `lang`/`dir`; screen reader; focus; keyboard; contrast; target; reduced motion; WCAG 2.2 AA checklist | L1/L2 |
| Docs/site | Link checker hai ngôn ngữ; docs manifest/stale; hreflang hai chiều/absolute; canonical; sitemap; metadata/OG; language switcher; không auto-redirect IP; 404; SEO | L2/L3 |
| CLI/API | `--lang`/env; help/lỗi; JSON output không đổi; error code ổn định; `Accept-Language`; server message; locale không ảnh hưởng quyền | L2 |
| Nội dung/agent | Agent trả lời đúng ngôn ngữ; không tự dịch fact; translation provenance/stale; quote gốc; playbook/plan vi; seed/tour; existing space không đổi | L1/L3 |
| Hiệu năng | First-load 200 KB gzip/160 KB gzip; catalog lazy; font; docs/site; no regression; memory | L0-L2 |
| Bảo mật | Catalog escape; XSS/`lang`; cookie flags; locale header không tin cậy cho quyền; injection qua bản dịch/agent; không lộ path/secret | L1/L2/L3 |
| Thêm ngôn ngữ | Dry-run locale giả/RTL/pseudo; checklist; không sửa UI; test tự động | L3/L4 |

### 10.2 Cổng chất lượng (tóm tắt)

- **G-L0:** hạ tầng locale/catalog chạy cho lát cắt; EN không hồi quy; `lang/dir` đúng; test fallback; pseudo-loc; không claim tiếng Việt.
- **G-L1:** core journeys tiếng Việt; **không còn chuỗi tiếng Anh trên màn hình thuộc core journeys** (trừ tên riêng/thuật ngữ cố ý); native editor ký; layout/dấu/IME/ngày/số/a11y; beta label; không P0.
- **G-L2:** 100% UI/CLI/lỗi hiển thị (theo định nghĩa) trong catalog; 0 hardcoded/missing key; docs T1 + website `/vi/`; hreflang/link test; legal review; a11y; performance; no P0; claim mới được phép.
- **G-L3:** bản gốc/quote luôn bảo toàn; bản dịch có provenance/stale; không auto-approve; team/agent locale test; docs T2; RTL/adding-language dry-run; no P0.
- **G-L4:** parity EN/VI; zero hardcoded; test adding locale; docs/site parity; a11y; owner sign-off.

### 10.3 Definition of Done cho một màn hình tiếng Việt

- Mọi chuỗi người dùng trong catalog, không hardcode; key có ngữ cảnh; placeholder/plural đúng; link/rich text đúng.
- `lang="vi"` ở root; phần tiếng nước ngoài có `lang`/`bdi` nếu cần; screen reader đọc được.
- Layout không vỡ ở 320 px/200% zoom; dấu không bị cắt; nút/label không tràn; IME chạy.
- Ngày/giờ/số/tiền/sắp xếp theo `vi-VN`; timezone rõ; dữ liệu lưu không đổi.
- Native editor review; không thêm claim; giới hạn nhất quán với bản tiếng Anh; ảnh/alt/tooltip đã dịch.
- Test tự động (key/parity/fallback/E2E) + screenshot/QA; không P0; ghi chú điều chưa thử.

## 11. Rủi ro, metrics và kill criteria

### 11.1 Rủi ro

| Rủi ro | Mức | Giảm thiểu |
|---|---|---|
| Scope/capacity: full i18n cộng vào 0.6-0.9 đã căng | Cao | L0 không chặn gate; L1/L2 có điều kiện; thêm maker i18n + biên tập; nếu không, dời/cắt; không hứa full |
| Dịch sai nghĩa/claim (security, pricing, legal) | Cao | Native + legal review; claim register; không máy dịch đăng thẳng; giữ limits; test |
| English leakage/beta nửa vời | Cao | Gate L1/L2; checker; missing-key test; beta label; không claim sớm |
| Layout vỡ, dấu bị cắt, font thiếu glyph | Cao | Font test; line-height/tracking; pseudo-loc; screenshot; a11y |
| IME/shortcut xung đột | Trung bình | Test Telex/VNI; composition; không chặn phím; docs |
| Bundle tăng vượt ngân sách | Cao | Catalog lazy theo phần/locale; đo; không đưa cả 2 ngôn ngữ vào first load |
| Server errors khó bản địa (486 sites) | Cao | Code ổn định + catalog; ưu tiên lỗi phổ biến; message_key/params sau; fallback; không dịch log nội bộ |
| Plan/playbook tiếng Việt sai/false positive | Cao | Bảng ngôn ngữ + review + corpus; test; giữ English syntax; docs |
| Bản dịch nội dung làm sai fact/quote | Cao | Không auto-dịch; bản dịch dẫn xuất; original; quote-check gốc; review; stale |
| Docs bản dịch cũ/lệch source | Trung bình | Manifest hash; stale banner; fallback; không index bản cũ; quy trình cập nhật |
| Thương hiệu/tagline dịch mất giọng | Trung bình | Native copy + test; giữ English master; brand review |
| RTL/ngôn ngữ mới phải làm lại kiến trúc | Trung bình | Locale registry; logical CSS; bidi; dry-run; không hardcode `en/vi` |
| Privacy/telemetry khi đo ngôn ngữ | Trung bình | Preference tối giản; opt-in; không nội dung; nói rõ |
| Legal Việt Nam (hợp đồng, dữ liệu, thuế) | Cao | Counsel trước khi bán; không dịch máy; terms ngôn ngữ nào có hiệu lực |
| Tên Factkeep/Kepcove lẫn trong chuỗi | Cao | Brand token; rename checklist; không hardcode brand; test |

### 11.2 Metrics (chỉ đo khi opt-in, tối giản)

- **Coverage:** % key en/vi, missing/extra key, hardcoded strings, docs T1/T2 coverage, website pages, CLI/server errors coverage.
- **Quality:** native review signoff, translation bug count (sample), layout/diacritics/IME bugs, English leakage count trên top journeys, a11y issues, bundle/first-load, page speed.
- **User (nếu opt-in):** share phiên dùng tiếng Việt, switch/return, support tickets by locale, activation/W4 by locale (cẩn thận số nhỏ), NPS/feedback; không dùng như vanity, không thu nội dung.
- **Vận hành:** docs stale age, translation turnaround, source-change→translation update, contributor review backlog.
- **Không dùng** GitHub stars/số tweet làm KPI; không đo để bán dữ liệu.

### 11.3 Kill/dừng

- Không có owner/biên tập/ngân sách → hoãn L1/L2; không claim tiếng Việt.
- Gate L1/L2 không đạt (English leakage, layout/IME/a11y, review chưa xong) → giữ beta/dời; không hạ chuẩn.
- Bản dịch làm thay đổi nghĩa/claim/limits → dừng publish, sửa, legal/owner duyệt lại.
- Bản dịch nội dung không giữ được nguồn gốc/quote → dừng tính năng; quay lại bản gốc.
- Bundle/perf vượt ngân sách không có cách giảm → thiết kế lại catalog/lazy; không bỏ đo.
- Nếu người dùng Việt không cần (sau beta) → không mở rộng ngôn ngữ/thị trường; giữ EN + VI như đã cam kết, không đầu tư thêm ngôn ngữ thứ ba.

## 12. Quyết định owner cần chốt (L-D1)

**Mã:** dùng **L-D1** (Localization Decision 1) để không trùng D15 "alias/legacy kỹ thuật" trong brand rollout hay D15 "scope vs ngày" trong marketing plan. Chưa quyết thì mặc định an toàn: English default, chưa claim tiếng Việt, chưa thêm ngôn ngữ thứ ba, không auto-dịch fact.

1. **Phạm vi "full":** có gồm docs T2 + website đầy đủ + CLI/error người dùng + nội dung mẫu/agent không; `knowledge/` nội bộ có giữ English không? Đề xuất: EN+VI đầy đủ cho UI, CLI người dùng, lỗi hiển thị, docs T1/T2, website; **không** dịch `knowledge/` nội bộ; pháp lý theo counsel.
2. **Ngôn ngữ và timing:** EN default + VI first-class; L1 beta ở 0.7 hay đợi 0.8; L2 full ở 0.8 hay 0.9? Đề xuất L1 0.7 (nếu đủ người), L2 0.8/0.9 tùy capacity; nếu không đủ người, L1 0.8, L2 0.9, vẫn trung thực.
3. **Người/ngân sách:** có cấp **1 maker i18n từ 0.6 + 1 biên tập tiếng Việt native** + ngân sách dịch/legal không? Đề xuất có; nếu không, chốt ngày nào bị dời/cắt scope nào.
4. **Nội dung dịch:** có làm bản dịch trang/fact dẫn xuất trong 0.9/1.0 không; có chấp nhận metadata `lang` (cần proposal/contract) không; KHÔNG tự động dịch fact/quote. Đề xuất: L3 ở 0.9; ưu tiên bản gốc + bản dịch có nhãn; nếu không, để sau 1.0.
5. **Ngôn ngữ thứ ba và RTL:** ngôn ngữ nào tiếp theo (nếu có), khi nào; có làm RTL/CJK readiness trong 0.9/1.0 không. Đề xuất: readiness, chưa ship ngôn ngữ thứ ba trước 1.0; chọn ngôn ngữ theo cầu thực tế.
6. **Lưu locale/workspace:** dùng cookie/localStorage trước hay server profile ngay; workspace default chỉ cho nội dung mới/agent; có auto-detect tiếng Việt beta hay opt-in? Đề xuất: auto-detect + switch, nhãn beta; server profile từ L3.
7. **Thương mại/pháp lý Việt Nam:** giá VND hay USD; thanh toán/hóa đơn/thuế; terms/privacy tiếng Việt; có bán tại Việt Nam không; giờ hỗ trợ. Đề xuất: chốt trước 0.8 nếu website `/vi/` có pricing; counsel.
8. **Brand/tagline Việt:** có dùng bản dịch tagline/CTA không; bản nào; test bao nhiêu người? Đề xuất: test các bản nháp §5.1; giữ English master; không đổi trước test/owner.
9. **Font:** hệ thống hay webfont (Be Vietnam Pro/Noto/…), license, self-host, ngân sách; test dấu. Đề xuất: font hệ thống trước; kiểm serif; webfont nếu cần và hợp license.
10. **Lịch âm/Tết:** có làm như tính năng không? Đề xuất: không trong 1.0; nội dung ngày Tết chỉ là dữ liệu.

Hạn: L-D1 scope/người/ngôn ngữ nên chốt **trước 0.6** (05/01/2027) để L0 có thể bắt đầu; L-D1 pricing/legal trước 0.8.

## 13. Nguồn, giả định và giới hạn

### 13.1 Bằng chứng repo `[validated]`

- `release/0.5` (Cargo `0.5.0`, commit `afe48338`): `CHANGELOG.md` (0.5.0), `README.md`, `docs/limits.md`.
- `web/app`: 611 TS/TSX; 412 non-test; 60.874 dòng; 1.837 chuỗi trích dẫn dài >12 ký tự (heuristic); 184 file có text JSX; `web/app/commands.json`; `web/app/app.tsx` lazy parts; `web/client/kept.ts`; `web/design/setting.tsx`; `web/app/settings/index.tsx`.
- App shell/pre-app: `crates/review/src/built.rs` (`<html lang="en">`); `crates/server/src/web.rs` (`built_page("Factkeep", ...)`); `crates/server/src/begin.html`, `begun.html`, `gone.html`, `sign-in.html`.
- Server/CLI/desktop: `crates/server/src` (138 file, 44.345 dòng; 486 `Refused::`, 18 mã qua `Refused::new`); `crates/cli/src` (50 file, 20.562 dòng; `help.txt`); `desktop/src/bar.rs`, `main.rs`.
- Search/format: `crates/server/src/index/words.rs` (folded/NFKD/CJK); `crates/core/src/plain.rs` (bảng dấu gồm tiếng Việt); `box/guide/text.json` (`fold("Đường") -> "duong"`); `web/app` 96 chỗ `en-GB`/`lang="en"`/48 file.
- Plan/playbook: `crates/core/src/steps/language.rs` (English only); `crates/core/src/steps/plan.rs` (`Writes`/`After`/`Needs`/`Not by`); `docs/limits.md` (yes only English).
- Docs/kits: `docs/` 66 md ~107.603 từ; `knowledge/` 765 md ~723.478 từ; `kits/` 26 nội dung ~8.167 từ; `crates/server/src/seed/*.md`; `web/app/tour/index.tsx`.
- Build/budget: `xtask/src/app.rs` (first load 200.000 bytes gzip; later 160.000 bytes gzip; built files in `crates/review/built`).

### 13.2 Chuẩn và nguồn ngoài `[researched]`

- W3C, [Localization vs. Internationalization](https://www.w3.org/International/questions/qa-i18n) (truy cập 01/01/2027).
- W3C, [Internationalization Best Practices for Spec Developers](https://www.w3.org/TR/international-specs/) (BCP 47; truy cập 01/01/2027).
- Google Search Central, [Localized versions of your pages](https://developers.google.com/search/docs/specialty/international/localized-versions) (hreflang; truy cập 01/01/2027).
- Unicode CLDR, [MessageFormat](https://unicode.org/reports/tr35/tr35-80/tr35-messageFormat.html) và [Locale Data Summary for Vietnamese (vi)](https://unicode.org/cldr/charts/47/summary/vi.html) (truy cập 01/01/2027).
- W3C, [WCAG 2.2](https://www.w3.org/TR/WCAG22/) (3.1.1 Language of Page, 3.1.2 Language of Parts; truy cập 01/01/2027).
- Google Fonts, [Be Vietnam Pro](https://fonts.google.com/specimen/Be+Vietnam+Pro/about) và [CSS Inter có vietnamese](https://fonts.googleapis.com/css?family=Inter) (truy cập 01/01/2027).
- Microsoft, [Creating an International User Interface](https://learn.microsoft.com/en-us/previous-versions/aa913357%28v=msdn.10%29) (text expansion ~30%; truy cập 01/01/2027).
- [design-os-vietnamese / design-tokens-vi.md](https://github.com/jangtrinh/design-os-vietnamese/blob/e6566dd09f726902cf188fe0df1443e59fd366a1/skills/vn-design-system-ux/references/design-tokens-vi.md) (nguồn thứ cấp, tham khảo tracking/line-height; cần test, không phải chuẩn).
- Đo cục bộ bằng Node `Intl` (en-GB/vi-VN) ngày 01/01/2027: `Friday, 1 January 2027 at 19:34` / `lúc 19:34 Thứ Sáu, 1 tháng 1, 2027`; `1,234,567.89` / `1.234.567,89`; `₫250,000` / `250.000 ₫`; `vi-VN` firstDay Monday; `en-GB` firstDay Monday. `[validated]` cho máy đo, style UI chưa chốt.

### 13.3 Giả định và giới hạn

- Chưa có phỏng vấn/khảo sát người dùng Việt; chưa usability test bản dịch; chưa test với người dùng thật; mọi ưu tiên/tagline/glossary là đề xuất.
- Số file/dòng/chuỗi là đo tại `release/0.5` ngày 01/01/2027; repo có thể đổi; đếm chuỗi là heuristic, cần inventory chính xác.
- Ước lượng người-tuần là `[assumption]`, chưa bottom-up; chưa có báo giá vendor/legal; chưa có ngân sách.
- Chưa chạy browser/IME/screen reader thật cho tiếng Việt trong phiên này; chưa có screenshot test; chưa có kết quả translation QA.
- Chưa có quyết định owner L-D1; mọi phase L0-L4 là [proposal]; chưa có thay đổi code/repo/CLI/package nào.
- Pháp lý Việt Nam (hợp đồng, dữ liệu cá nhân, thuế, hoá đơn) chưa được counsel xem xét; không phải tư vấn pháp lý.
- Các tài liệu brand/marketing/release trước đó lấy baseline `v0.4.0` (và giả định 0.5 là hardening). `release/0.5` đã có thêm tính năng mới; tài liệu này audit trên `release/0.5`; cần cập nhật baseline ở lần rà soát tới, không tự động coi các tài liệu cũ đã phản ánh 0.5.

## 14. Việc làm ngay (đề xuất)

1. Owner chốt L-D1: scope/nguyên tắc, người/ngân sách, L1 hay đợi L2, nội dung dịch, ngôn ngữ thứ ba/RTL, giá/pháp lý Việt Nam.
2. Lead/product-owner: chốt L-D1 và thêm L0 vào board 0.6 ở mức P1 (không chặn gate); bổ sung owner cho i18n + biên tập Việt.
3. Engineer/lead: inventory chuỗi tự động, chốt format catalog (JSON/ICU) và `t()`/`useLocale`/format helpers; thử nghiệm bundle; prototype `lang`/cookie/Accept-Language; chốt chỗ đặt catalog.
4. Product-owner/brand: chốt glossary UI + nguyên tắc brand/translation; tagline tiếng Việt; claim register; nhãn beta.
5. QA/checker: viết test plan en/vi, pseudo-loc, layout, dấu, IME, ngày/số, a11y, search/sort; chốt Definition of Done.
6. Biên tập tiếng Việt: review glossary/UI core; lập kế hoạch dịch/docs T1; quy trình review.
7. Cập nhật release plan/product plan: L-D1, workstream localization, gate L0-L4; cập nhật roadmap.

**Không làm ngay:** không dịch toàn bộ 66 file docs/website trước khi UI core xong; không thêm ngôn ngữ thứ ba khi EN/VI chưa đạt L2; không tự động dịch fact/quote; không đổi API/JSON/tên lệnh vì i18n.
