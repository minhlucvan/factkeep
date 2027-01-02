# Localization memo: English + Tiếng Việt, sẵn sàng full multilingual

**Ngày:** 01/01/2027 (tối; cập nhật 02/01/2027). **Người nhận:** chủ sản phẩm. **Người gửi:** product-owner. **Trạng thái:** đề xuất, chưa duyệt. **Baseline audit:** `release/0.5` (Cargo `0.5.0`, commit `afe48338`, 01/01/2027; chưa thấy tag `v0.5.0`). Audit là snapshot `afe48338`; `release/0.5` hiện có thêm `03d4a5be` (starter page, film), không đổi kết luận. **Chi tiết:** [localization-plan.md](localization-plan.md).

## Trả lời ngắn

**Thêm đa ngôn ngữ như một track xuyên suốt, không phải một đợt dịch chuỗi.** English tiếp tục là mặc định/fallback; **tiếng Việt (`vi-VN`) là ngôn ngữ đầu tiên được hỗ trợ đầy đủ**. "Full" gồm: UI + lỗi + CLI người dùng, định dạng ngày/số/sắp xếp/nhập liệu, nội dung có nguồn, docs/website/legal, agent/playbook/nội dung mẫu. Kiến trúc phải cho phép thêm ngôn ngữ thứ ba mà không viết lại UI.

**Hiện trạng:** `release/0.5` chưa có hạ tầng i18n nào. Audit: 412 file web non-test (~60.874 dòng, ~1.837 chuỗi trích dẫn thô), 486 vị trí `Refused::`, 66 file docs (~107.600 từ), tour/seed/agent handbook tiếng Anh, plan/playbook parser chỉ tiếng Anh, không có locale resolution hay content `lang`. Điểm cộng: tìm kiếm đã fold dấu tiếng Việt (`fold("Đường") -> "duong"`) và xử lý CJK; CSS đã dùng nhiều logical property.

## Điều phải làm (năm lớp)

1. **UI/hệ thống:** catalog + runtime; `lang/dir`; Settings → You → Language; app shell/pre-app; menu desktop; CLI help/lỗi người dùng; lỗi server hiển thị. Giữ nguyên command/key/field/route/error code/JSON.
2. **Định dạng/nhập liệu:** `Intl` cho ngày/giờ/số/tiền/list/plural/collation; `vi-VN` (dd/mm, 24h, 1.234.567,89, 250.000 ₫, week start Monday); timezone; IME Telex/VNI; font/dấu/line-height; pseudo-localization; layout 320-1440/200% zoom.
3. **Nội dung/agent/playbook:** không tự dịch fact/quote/nguồn; bản dịch là dẫn xuất có provenance/stale; plan/playbook tiếng Việt cần bảng ngôn ngữ + nhãn dòng riêng; agent trả lời theo ngôn ngữ người yêu cầu; seed/tour/handbook theo locale khi tạo space; space cũ không tự dịch.
4. **Docs/website/legal:** docs người dùng T1/T2 + website `/vi/` (hreflang/canonical/SEO), biên tập native; legal/pricing/terms tiếng Việt cần counsel; `knowledge/` nội bộ giữ English.
5. **Sẵn sàng ngôn ngữ mới:** locale registry, catalog, format, collation, font, RTL/CJK readiness, adding-a-language test; **chưa ship ngôn ngữ thứ ba/RTL thật trước 1.0**.

## Lộ trình đề xuất

| Phase | Version | Kết quả | Claim |
|---|---|---|---|
| **L0 Nền** | 0.6 (P1, không chặn gate) | Registry, catalog/runtime, resolution, `lang/dir`, format helper, trích chuỗi lát cắt đầu, pseudo-loc, glossary, test | Chưa claim tiếng Việt |
| **L1 Tiếng Việt beta** | 0.7 | Core journeys: pre-app, onboarding/tour, Home, đọc/viết trang, Pages, Today, Tasks, Settings, search/command palette, lỗi trong luồng; typography/dấu/IME/ngày/số/sort; playbook tiếng Việt; seed/tour/agent reply cốt lõi; nhãn beta | "Tiếng Việt beta hành trình lõi", native review; không nói full |
| **L2 Full EN + VI** | 0.8 (hoặc 0.9 nếu thiếu người) | 100% UI/pre-app/desktop active; CLI help/lỗi người dùng; lỗi server hiển thị; docs T1 + README; website `/vi/`; a11y; bỏ beta nếu gate đạt | "English + Vietnamese" nếu gate L2 đạt |
| **L3 Nội dung đa ngôn ngữ** | 0.9 | Content language metadata; bản dịch dẫn xuất có provenance/stale; team locale; agent reply language + handbook/skill tiếng Việt; docs T2; RTL/third-language readiness | "Multilingual-ready"; không claim ngôn ngữ thứ ba |
| **L4 Ổn định** | 1.0 (theo D11) | Hợp đồng catalog/error/locale; không hardcode; EN/VI parity; hướng dẫn + test thêm ngôn ngữ; docs/site parity | "Full multilingual foundation" nếu gate đạt |

## Cần làm ngay

1. **Owner chốt L-D1:** phạm vi full; L1 beta 0.7 hay đợi 0.8; L2 0.8 hay 0.9; cấp **1 maker i18n + 1 biên tập tiếng Việt native**; có làm bản dịch nội dung 0.9 hay sau 1.0; ngôn ngữ thứ ba/RTL; giá/pháp lý Việt Nam; tagline Việt; font.
2. **Lead/engineer:** inventory chuỗi tự động; chốt catalog JSON/ICU + `t()`/`useLocale`/format helper; thử bundle; prototype `lang`/cookie/Accept-Language; chốt chỗ đặt catalog.
3. **Product/brand:** chốt glossary + tagline Việt (bản nháp trong brand book §5.4), claim register, nhãn beta; biên tập Việt review.
4. **QA:** test plan en/vi, pseudo-loc, layout, dấu, IME, ngày/số, a11y, search/sort, docs/hreflang.

## Capacity và quyết định

Ước lượng sơ bộ **39-67 người-tuần kỹ thuật tới 1.0** (chưa kể biên tập/dịch/legal/design) `[assumption]`. Cần **1 maker i18n chuyên trách từ 0.6 + 1 biên tập tiếng Việt native**. 0.8/0.9 vốn đã căng: nếu không có người, dời L1/L2 hoặc cắt L3; **không hạ chuẩn, không gọi full**. Không đưa L0 vào gate 0.6; L1/L2 là điều kiện để claim, không phải điều kiện để phát hành bản tiếng Anh.

## Không làm

- Không tự động dịch fact/quote/nguồn hoặc thay bản gốc; không dùng bản dịch làm bằng chứng.
- Không đăng máy dịch chưa review cho legal/security/pricing/UI.
- Không dịch `knowledge/` nội bộ, tài liệu kỹ thuật nội bộ hay màn hình legacy đang bỏ.
- Không ship ngôn ngữ thứ ba/RTL thật trước 1.0; chỉ readiness.
- Không hứa "Vietnamese supported/full" trước gate; không thêm ngôn ngữ bằng fork UI.

## Tài liệu

- [Localization plan đầy đủ](localization-plan.md) (audit, kiến trúc, UI/UX, docs/site, agent/playbook, test, risk, quyết định L-D1)
- [Release plan](release-plan-0.5-1.0.md) §2.1, §3.7, §4, §6-8
- [Product engineering plan](product-engineering-plan.md) workstream 4.12, L-D1
- [Brand book](../brand/brand-book.md) §5.4, [Brand rollout](../brand/brand-rollout-plan.md) §1.4
- [Marketing plan](../gtm/00-marketing-plan.md), [Website copy](../gtm/01-website-copy.md)
