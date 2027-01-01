# Product & engineering plan: Kepcove 0.5 → 1.0

**Ngày:** 01/01/2027 (cập nhật tối). **Người làm:** product-owner (nhánh product-engineering-writer). **Trạng thái:** đề xuất kỹ thuật cho lead, engineer và chủ sản phẩm; chưa duyệt, chưa công bố. **Baseline:** kế hoạch ban đầu đọc tag `v0.4.0` (31/12/2026); cập nhật: `release/0.5` đã đặt `0.5.0` (commit `afe48338`, 01/01/2027) với Home/onboarding/vault/router/self-update; audit i18n trên `release/0.5`. **Ngày dự kiến:** 0.5 04/01, 0.6 18/01, 0.7 01/02, 0.8 15/02 (hoặc 22/02 theo D8), 0.9 01/04, 1.0 theo D11: Q1/2028 nếu giữ Roadmap gate; 31/07/2027 chỉ khi owner định nghĩa lại gate. Release plan đã chọn **Phương án B** (dời tree/interface/index/find sang 0.9) và ghi D8/D11 tại [release plan §2.1](release-plan-0.5-1.0.md). **Đa ngôn ngữ (EN + VI):** L-D1 và workstream 4.12; chi tiết ở [localization-plan.md](localization-plan.md).

Tài liệu liên quan: [Release plan 0.5 → 1.0](release-plan-0.5-1.0.md), [Plan memo](plan-0.5-1.0-memo.md), [Positioning + product + GTM](agent-workspace-positioning.md), [Decision memo v2](alternative-positioning-memo.md), [Brand strategy](../brand/brand-strategy-agent-workspace.md), [Localization plan](localization-plan.md), [Product-owner README](../README.md).

Tài liệu repo đã đọc tại `v0.4.0`: `CHANGELOG.md`, `README.md`, `docs/limits.md`, `docs/agents-that-run.md`, `docs/server.md`, `docs/commands.md`, `docs/for-agents.md`, `docs/releasing.md`, `docs/desktop.md`, `SECURITY.md`, `knowledge/Quality.md`, `knowledge/Team.md`, `knowledge/Vision.md`, `knowledge/Roadmap.md`, `knowledge/Architecture.md`, `knowledge/Foundation.md`, `knowledge/Journeys.md`, `knowledge/00 Index.md`, `evals/README.md`, `evals/swarm/RESULTS.md`, và **18 proposal + tasks + verification** của các change còn mở (danh sách ở §2.5 và Phụ lục B).

---

## 0. Cách đọc và quy ước

- **[validated]**: đọc trực tiếp từ tag `v0.4.0` (file, code, changelog, verification) trừ khi ghi khác.
- **[assumption]**: ước lượng của người lập kế hoạch; cần owner/lead xác nhận.
- **[decision-needed]**: cần chủ sản phẩm (hoặc lead, nếu được owner giao) chốt trước khi build.
- **[no-proposal]**: chưa có OpenSpec proposal trong repo tại `v0.4.0`; theo `AGENTS.md`, phải viết proposal, owner đồng ý mới code. Kế hoạch này chỉ phác thảo phạm vi để xin proposal.
- **Đơn vị ước lượng:** **pw** = người-tuần của một maker (một người làm 5 ngày), đã gồm test, red/green, break-on-purpose và `cargo xtask verify`; **không** gồm thời gian lead review/merge, checker chạy journey, owner duyệt và các lần chạy model có trả tiền. Mọi con số pw là `[assumption]`, suy ra từ số task còn mở, kích thước các change đã biết và độ phức tạp của crate bị ảnh hưởng.
- **Giả định đội** (dùng cho mọi phép tính capacity): 1 owner, 1 lead, **5 makers** (0.8–0.9 đề xuất 6–7), 1 checker, 1–2 reviewers, 1–2 design/GTM; owner không quản lý từng task. Đây là giả định, cần owner xác nhận ngân sách và người (§7, D8 và D13).
- **Quy tắc gate thắng ngày:** ngày là mục tiêu, gate là cam kết. Trượt gate thì cắt scope hoặc dời ngày; không hạ gate, không thêm ngoại lệ. Không launch trước khi có real-agent end-to-end; không claim tính năng trước version đã ship; không bán cloud trước khi có sản phẩm cloud thật.
- **Một nguồn sự thật:** product truth là repo ở tag tương ứng. Tài liệu này không thay `knowledge/changes/*`; khi mâu thuẫn, proposal + spec trong repo thắng, trừ khi owner quyết khác bằng văn bản.

---

## 1. Tóm tắt điều hành và nguyên tắc

### 1.1 Tóm tắt

Chúng ta đang ở **v0.4.0**, một sản phẩm đã có fact ledger, pages/kinds/properties, views, trusted HTML, spaces as code, agents as pages, runner/DeepAgent, Mac desktop app, Office files, tasks/plans/playbooks, approvals/mandates, MCP/CLI/HTTP và marketplace nội bộ. Nhưng **18 change còn mở** (102/348 task đã xong, **246 task còn mở**; §2.5) nằm đúng trên con đường tới định vị **Kepcove = open-source agent workspace + fact ledger**: nguồn vào có bằng chứng, agent mặc định chạy thật, đội agent làm việc thật, apps/plugins, rồi tin cậy/enterprise.

Kế hoạch 0.5 → 1.0 chia thành một release 0.5 (ban đầu là hardening; cập nhật 01/01/2027 tối: `release/0.5` đã là 0.5.0 với Home/onboarding/vault/router/self-update) rồi bốn release tính năng (0.6–0.9) và một giai đoạn ổn định 4 tháng (1.0). Điểm khác biệt của kế hoạch kỹ thuật này so với release plan: **ước lượng bottom-up cho thấy 0.6, 0.7, đặc biệt 0.8 và 0.9 vượt capacity của đội 5 makers**. Cụ thể, 0.8 theo kế hoạch (scripts + apps + share plugins + sources mở rộng + search/index/tree + đo lường + audit/cost) cần khoảng **26–36 pw** trong khi 5 makers × 2 tuần chỉ có **10 pw**. Vì vậy tài liệu này đưa ra hai phương án điều chỉnh (§5.3): **Phương án B (đề xuất)** dời `keep-one-tree` phần cây dữ liệu, `describe-one-interface`, `save-the-index`, `find-and-explore` sang cửa sổ 6 tuần của 0.9; đưa Postgres/S3 ra khỏi gate 0.9 nếu không có named user; và nêu rõ owner phải chốt ngày hay scope (§7 D8). **Đa ngôn ngữ EN+VI** là workstream 4.12, quyết định L-D1.

Điểm kỹ thuật quan trọng nhất: **0.8 là điểm gãy format**. `keep-one-tree` đổi SQLite lên format 4, vault lên `format = 2` (ở lần move đầu của một trang có trang con), wire lên protocol 2, id của mọi thứ chuyển sang id bất biến. Càng để muộn càng đắt vì càng nhiều dữ liệu người dùng phải migrate; nhưng làm vội trong 2 tuần là rủi ro mất dữ liệu. Đề xuất: tree (bước 1–4) là ưu tiên số một của 0.9 (cửa sổ 6 tuần), không phải 0.8.

### 1.2 Nguyên tắc kỹ thuật bất biến

1. **Không phá vỡ dữ liệu người dùng.** Lịch sử chỉ thêm, không ghi đè, không xoá version (`[validated]` `D-commits-add-versions`). Mọi thay đổi format phải: sao lưu trước; chỉ đi một chiều; chương trình cũ từ chối file mới với thông báo rõ ("update Factkeep"); có test mở file format cũ; có đường lùi bằng bản sao. Không release nào được làm hỏng store 0.1–0.4.
2. **Gate thắng ngày, và gate phải đo được.** Gate nằm trong repo (`knowledge/Quality.md`, `Journeys.md`, verification của từng change) hoặc trong tài liệu này với điều kiện kiểm chứng cụ thể. Không hạ check, không nới scenario để kịp ngày (`AGENTS.md` Never #5).
3. **Không claim trước.** Tính năng chỉ vào CHANGELOG/docs khi đã ship. Không claim "trả lời tốt hơn", "ít token hơn" hay "tự động" trước khi có số đo hợp lệ. Bằng chứng hiện có rất hẹp: eval thứ nhất không cho thấy lợi ích; eval thứ hai (swarm) cho **389/400** câu đúng với server so với **399/400** với folder, server **ít token hơn 56%**, chênh **-3.8 điểm/100 (KTC 95%: -8.4 đến -0.8)**, và theo luật của chính eval đó **không** tính là "tốt bằng và rẻ hơn" (`[validated]` `knowledge/Vision.md`, `evals/swarm/RESULTS.md`). Vision nói rõ: nếu không cho thấy lợi ích thì không claim, và nếu shared mind không hơn folder thì không build tiếp.
4. **Open-source core, self-host mặc định.** Store contract 5 lời gọi, mọi thứ lưu là fact, core thuần không I/O, phần ngoài core là plugin/chương trình riêng (`[validated]` `knowledge/Architecture.md`, `Foundation.md`). Vision hiện nói rõ **"not a hosted service"**; cloud/hosted là quyết định của owner, không phải mặc định của kế hoạch này.
5. **Người duyệt, không phải agent.** Chỉ người được duyệt/refuse/trust; agent chỉ propose; mandate không bao giờ được gọi là approval; agent không được duyệt việc của mình (`[validated]` `docs/mandates.md`, `docs/for-agents.md`, `SECURITY.md`). Mọi tính năng autonomy mới phải giữ nguyên câu này.
6. **Dữ liệu đã lưu là dữ liệu, không phải mệnh lệnh.** Text trong fact/page/file/source item có thể chứa prompt injection; Factkeep trả về như dữ liệu, không bao giờ thực thi; agent đọc phải coi là dữ liệu; các lớp mới (source, reader, plugin, script) phải có biên giới tương ứng (§3.2.6, `SECURITY.md`).
7. **Đo trước, tuyên bố sau.** Mỗi bước kiến trúc lớn phải có `evals/speed/speed.py compare`; thay đổi hành vi agent phải có eval có luật và có owner duyệt chi phí trước khi chạy model trả tiền (`measure-every-step`).
8. **Không thêm crate/trait/setting nếu chưa có use thứ hai thật.** Ngoại lệ có chủ đích: 0.8 thêm `crates/script` và `crates/script-inside` (đã có hai user từ ngày đầu: CLI và server, theo proposal `run-scripts-in-a-box`); 0.9 có thể thêm store Postgres/S3 nếu có named user.
9. **Docs là sản phẩm.** Mỗi release cập nhật `CHANGELOG.md`, `docs/limits.md`, guide liên quan, glossary; `cargo xtask verify` kiểm tra tài liệu. "Not proven" phải nói thẳng, không ẩn.

---

## 2. Baseline v0.4.0

### 2.1 Đã ship (tóm tắt có nguồn)

`[validated]` từ `CHANGELOG.md` và `README.md` tại `v0.4.0`:

- **Fact ledger (0.1):** fact có nguồn/quote, version bất biến, rests-on, as-of/public-by, stale, review/evidence; store trong bộ nhớ, vault Markdown+Gitt, SQLite, server; files từ fact (Markdown/CSV/JSON) đi một chiều; trích xuất theo schema; `check`/`due`.
- **Pages, kinds, properties (0.2–0.3):** page có kind/property, rules, computed values/checks (hiện chỉ server mới tạo được formula/check), links hai chiều, comments/threads, tasks cho người, Today/journal, review app, vault adoption, folder sync hai chiều có kiểm duyệt, edge copies.
- **Views & trusted HTML (0.4):** view (numbers, tables, boards, cards, lists, calendars, bars, lines, progress, text) theo quyền người xem; view riêng ("Only for me"); HTML/JS được tin theo đúng version + người/cho mọi người; trust history; Stop/Run/Take it back; giới hạn `may_reach`, frame tách biệt; không agent/mandate nào trust được.
- **Spaces as code (0.4):** kinds/rules/views/mandates/mandate folders; `space get/check/try/hand-in`; một yes cho cả hand-in; một change có thể lấy lại; không chạy code trong folder.
- **Agents & runner (0.2–0.4):** agent là page với handbook/skills là page; message qua `agent say/talk/work`; bring an agent back; marketplace nội bộ (built-in + folder của người dùng); DeepAgent (`dsh`) chạy trong `sandbox-exec` của macOS, proxy chỉ mở host được phép, hạn mức `tokens_per_day`, memory/process/disk/time, Stop/Turn off; custom harness cho `agents/admin` với danh sách `calls` cố định + lock `.sha256`; `runner setup/allow/check/on`.
- **Công việc & phê duyệt:** tasks (người + agent), plan first (`job`/`plan`), playbooks/runs/scope pages, work-follows-page, mandates (rules built-in, pause, undo, accepted ≠ approved, mandate folders), suggestions, tips.
- **Giao diện & dữ liệu:** web app React + server-rendered; Mac desktop app (server nhúng, dữ liệu trong `Library/Application Support/dev.factkeep.desktop`), Office files xem/sửa từng cell/từ, PDF xem trong frame kín, search trong Office/text, folder sync một phần.
- **Giao diện lập trình:** CLI đầy đủ (xem `docs/commands.md`); HTTP `/v1` + `/api` + `/mcp`; MCP tools cho fact (`find/get/explain/history/check/write`) và cho team (`map/inbox/claim/read/push/assign/hold/query/playbook`); `manual` topics; `docs/openapi.json`; protocol `X-Factkeep-Protocol: 1`.

### 2.2 Kiến trúc và crate hiện có

`[validated]` từ `Cargo.toml`, `crates/`, `xtask/`, `knowledge/Architecture.md`. Workspace Rust edition 2024, `rust-version = 1.99`, license `MIT OR Apache-2.0`, repository `https://github.com/minhlucvan/factkeep` (tên cũ), version workspace `0.4.0`. Lưu ý: `box/` và `desktop/` là thư mục riêng, **không** phải crate trong workspace chính.

| Crate / thư mục | Sở hữu chính | Change 0.5–0.9 chạm tới |
| --- | --- | --- |
| `crates/contract` | Shapes, store trait **5 lời gọi**, `PROTOCOL = 1` (`wire.rs`), reserved names, tree/access (5.2 đã có `access.rs`, `tree.rs`), shapes cho team/plugin/bundle | sources shapes (`_source`, round/item, connector), plan/conversation/mandate fields, `keep-one-tree` (id/entry/tree/wire 2), scripts shapes, plugin form, walls (`Walls`/`Sight`) |
| `crates/core` | Luật thuần: staleness, past views, review, power, scopes, editing, formulas; đã có `access.rs`/`walls.rs` từ 5.2 | round/bookmark/new-changed-gone rules, quote/scope/date checks, playbook/run rules, mandate checks, scripts query order, tree/power, rights |
| `crates/app` | Thao tác trên mọi store, output an toàn, edge copy, moving, views/kind | edge/folder sau walls, query order, app actions (cùng server/team), migration replay |
| `crates/conformance` | Bộ test hành vi dùng chung cho mọi store | tree behaviours (`2.1`), walls/copy, store Postgres/S3 nếu có |
| `crates/team` | Tasks, locks, runs, playbooks, mandates, members, messages, plugins, harness, writing/pushing | sources (entry round/item), plan-before-work, conversation, playbook app/events/scope, mandate checks/judge, plugin add/update/remove, tree (3.3), rights (5.6, 5.8), apps rules |
| `crates/cli` | Commands, `runner`, plugin, proxy, login, settings, orders | `source`, `runner allow` cho source, `script`/`plugin` CLI, harness hoàn tất, rename binary, SSO/audit/encryption flags |
| `crates/server` | Routes `/v1` + `/api` + `/mcp`, web app, **index** (`index.db`), session/keys, news, listing, review server | second secret + tickets, sources routes/page, `index.db` links/stale/news, tree 4.1–4.3, walls 5.5–5.7/5.10, audit export, SSO/OIDC, encryption at rest |
| `crates/review` | Page/asset cho review app, desk/view/act/seal, built assets | marketplace pages, conversation tab, playbook pages, source page, apps screens, rename |
| `crates/sync` | Round đồng bộ folder ↔ space, moving, disk | tree 3.7, 7.1–7.2 (rename = move), walls 5.9 |
| `crates/office` | Đọc/sửa Word/Excel/PowerPoint, so sánh, kiểm tra secret | Hầu như không đổi trong 0.5–0.9 |
| `crates/store-memory` | Store trong bộ nhớ | tree behaviours |
| `crates/store-vault` | Store Markdown + Git (vault) | **format = 2** + move/rename/trash/access rules (2.4–2.5, 7.x); vault **không có walls** |
| `crates/store-sqlite` | Store một file SQLite, hiện **format 3** | **format 4** + migrate format 2/3 + test kill (2.3) |
| `crates/store-remote` | Client store qua HTTP | **protocol 2**, client/server cũ (2.6), actions/retry (describe-one-interface) |
| `crates/example` | Công ty hư cấu ~300 file cho test | giữ nguyên; world cho `find`/`sources` nằm ở `evals/` |
| `crates/mcp` | MCP server tools + manual | không thêm tool 0.6; `find`/`map`/`query`/`playbook` mở rộng 0.7–0.8 |
| `xtask` | Checks, boundaries, routes, links, docs, `archive` | boundary cho `crates/script*`, route table checks, docs checks |
| `box/` | Thử nghiệm script box (`inner.js`, `jobs/`, `modules/`, `try/`, `attacks.json`) | nguồn cho `crates/script` + `crates/script-inside` ở 0.8 |
| `desktop/` | App Tauri cho macOS (Cargo riêng), `pack.sh`, `Info.plist`, icons | rename app/bundle id, signing/notarization, auto-update (sau) |
| `web/` | React app + client + views + trial/sample | second secret, marketplace, conversation, playbook, scripts/apps UI, rename |
| `kits/` | `agent-team`, `dsh`, `shop-plugin`, `space-admin`, `team-wiki` | built-in agent templates, `kits/sources` (connectors), playbook kit, plugin mẫu |
| `packages/claude-code` | Gói Claude Code (skill + MCP) | team-kits, rename |
| `deploy/` | Caddyfile, Containerfile, plist, systemd service | TLS proxy, SSO/cloud/enterprise deploy |
| `evals/` | `counted`, `swarm`, `speed`, `find`, `enterprise`, `journey`, `links`, `plugins`, `tips`, `abuse`, `standin` | eval cho sources/plugins/agents, test thứ ba (`measure-every-step`), security/scale 0.9 |
| `knowledge/` + `docs/` | Specs (archive), changes, decisions, guides, limits | Mỗi change cập nhật docs/limits + glossary; spec chỉ do `cargo xtask archive` ghi |

**Bất biến kiến trúc phải giữ** (`[validated]` `knowledge/Architecture.md`): core thuần không I/O; store chỉ 5 lời gọi; history chỉ thêm; mọi thứ lưu là fact (giá trị đánh dấu `_name` hoặc key dưới `sys/`); file xuất ra không bao giờ là nguồn; account là tường, không phải filter; index chỉ là bản sao có thể xoá; **server không chạy code có thể chạm ra ngoài** (0.8 nới đúng mức: code trong box không chạm được gì, theo `D-scripts-in-a-box` đang proposed).

### 2.3 Dấu vết dữ liệu và tương thích ở v0.4.0

| Thứ | Giá trị tại v0.4.0 | Nguồn | Thay đổi dự kiến |
| --- | --- | --- | --- |
| SQLite `user_version` | **3** | `crates/store-sqlite/src/file.rs` | `keep-one-tree`: **4** |
| Vault format | `factkeep.toml` chưa ghi `format`; `format = 2` xuất hiện ở lần move đầu của page có page con (`keep-one-tree`) | proposal/design `keep-one-tree` | **`format = 2`** khi move đầu; test old vault |
| Wire `PROTOCOL` | **1** (`x-factkeep-protocol`) | `crates/contract/src/wire.rs` | tree: **2** |
| Reserved `_name` / `sys/` | `_artifact`, `_tip`, `_review`, `_task`, `_lock`, `_edge`, `_triggers`, `_run`, `_steps`, `_suggestion`, `_message`, `_folder`, `_member`, `_ruling`, `_tally`, `_hand_in`, `_view`, `_view_switch`, `_script_trust`; `sys/reviews`, `sys/tasks`, `sys/drafts`, `sys/locks`, `sys/triggers`, `sys/runs`, `sys/steps`, `sys/suggestions`, `sys/messages`, `sys/folders`, `sys/agents`, `sys/tallies`, `sys/today`, `sys/hand-ins`, `sys/views`, `sys/trusts`, `sys/desks`, `sys/edge` | `docs/limits.md` | 0.6 thêm `sys/sources/` (+ entry round/item); 0.7 thêm conversation/plan fields (nếu có); 0.8 tree/scripts; 0.9 `sys/access/` (đã có trong 5.2 contract) |
| Store bị từ chối khi mở | Format mới hơn → báo "update"; format cũ hơn → migrate (SQLite) hoặc từ chối | `docs/limits.md` | Mọi bump format phải có test "old program refuses, new program migrates" |
| `keys.db` | Có format riêng; đã bump ở 0.1 | `docs/limits.md` | SSO 0.9 thêm bảng phiên/IdP binding; cần bump + backup trước |
| File cấu hình & định danh | `factkeep.toml` / `.factkeep.toml`; `~/.config/factkeep` (`%APPDATA%\factkeep`); env `FACTKEEP_*`; `agent.toml`; `runner.toml`; `plugin.toml`; `view.toml`; `source.toml` (mới) | `docs/commands.md`, `docs/limits.md`, `SECURITY.md` | Rename: đọc tên cũ + tên mới trong giai đoạn alias (§3.2.7) |

### 2.4 Nợ và giới hạn liên quan (từ `docs/limits.md`, `SECURITY.md`, CHANGELOG)

Đây là danh sách "những gì 0.4 chưa làm được" liên quan trực tiếp tới 0.5–1.0; giới hạn khác nằm nguyên trong `docs/limits.md` và phải cập nhật mỗi release.

| Nhóm | Giới hạn ở v0.4.0 `[validated]` | Ảnh hưởng tới release | Xử lý dự kiến |
| --- | --- | --- | --- |
| Đóng gói & cài | Không có package manager; tự build hoặc tải archive; desktop chỉ macOS, **chưa ký Apple**, không tự cập nhật, không mở server của team khác | Private/public beta khó cho người ngoài | 0.6: ký/notarize Mac app + hướng dẫn cài; 0.7: installer/one-command; owner chốt nền tảng beta (§7 D13) |
| Nền tảng | Dùng thật chỉ macOS + Chromium; Linux/Windows build có nhưng spaces/folders/tasks/Today/journal chưa chạy ở đó; screen reader/Safari/Firefox/phone chưa thử | Không được nói "hỗ trợ Linux/Windows/mobile" | 0.5 test matrix; beta ghi rõ "macOS + Chromium"; 0.9/1.0 accessibility & browser test có người biết screen reader |
| Bảo mật phiên | Cookie của `127.0.0.1:4600` bị gửi tới mọi port khác trên máy; session hết sau 8h không dùng; plain HTTP, cần proxy TLS khi có máy khác; `--behind-tls-proxy` tin lời người chạy | Rủi ro thật trên máy có chương trình lạ | 0.6 `add-second-secret` (cookie + header secret + ticket cho frame/file); ghi rõ còn lại |
| Tường dữ liệu | **Không có walls trong store**: mọi key trong space đọc được mọi page, kể cả `sys/today/`; scope không phải tường; hook không phải tường; không proof người viết nếu không server; vault không có tường | Chưa bán cho team cần riêng tư | 0.9 `keep-one-tree` bước 5–8; 0.8 chỉ cây dữ liệu, chưa đóng được trang |
| Mã hoá | Không mã hoá gì; ai đọc folder server/backup đọc hết; key trong settings folder là plain text; `runner.toml` chứa model key | Chưa dùng cho dữ liệu nhạy cảm/enterprise | 0.9 encryption at rest (scope owner chốt); không claim E2E nếu chưa làm |
| Nguồn & bằng chứng | Không kiểm tra nguồn/quote (`said-by` tin người viết); không có connector tự động; folder sync một chiều với text đã duyệt; không có link vào | Định vị "trusted sources" chưa đứng được | 0.6 `add-sources` P0: folder/RSS, tray/round/bookmark, quote-check, item/version/hash, stale, budget |
| Agent mặc định | Built-in templates mới 7/16 (admin một phần; researcher/writer/builder chưa xong); `offer-built-in-agents` còn 9 task; `run-another-harness` còn 1; admin tự động chưa thấy folder người dùng | "Bring your first agents" chưa xong | 0.6 admin + researcher; 0.7 writer + builder |
| Custom harness | Chỉ `agents/admin` có `calls`; `store.history` và `tasks` **chưa hỏi quyền đọc** (hiện chưa có trang đóng nên chưa lộ); lock `.sha256` không so thứ chương trình tự nạp | Sẽ thành lỗ hổng khi có walls | 0.9: bắt buộc sửa hai door này **trước** khi đóng trang (§3.5.5) |
| Marketplace | Chỉ built-in + folder; server không fetch gì; folder ≤200 file; một câu hỏi mỗi lúc; chưa có Git/update/count | "Share plugins" chưa có | 0.6 `add-from-a-marketplace`; 0.8 `share-plugins` |
| Scripts | Script của runner chạy bằng quyền user; `plugin test` chạy script ngay, không sandbox; server không chạy code | Apps/automation chưa an toàn để mở rộng | 0.8 `run-scripts-in-a-box` + `build-apps-in-a-space` |
| Playbooks & cộng tác | App chưa hiện playbook từ file (chỉ yes + tasks); yes chỉ tiếng Anh; tối đa 20 bước; chưa có conversation gộp; agent không nhắn agent | "Agent teams at work" còn thiếu bề mặt | 0.7 `run-playbooks` (app), `talk-to-agents-anywhere`, `plan-before-the-work`, `accept-by-mandate` |
| Tìm kiếm & chỉ mục | `index.db` đã có và được build lại khi start (0.3), nhưng links back/stale chains/news line còn mở (`save-the-index` 9 task); MCP `find` khác `/v1/find`; chưa có passage/trust marks; PDF không search được; chưa có semantic search | "Facts your team and agents can act on" cần tìm đúng | 0.8 `save-the-index` + `find-and-explore` phần 1–3; semantic là phần 4, chỉ khi owner đổi Vision |
| Dữ liệu & xoá | Không có cách xoá fact; chỉ đánh `wrong`; version cũ vẫn đọc được; đừng ghi secret/personal data vào fact | Xung đột với yêu cầu retention/erasure của enterprise | 0.9 quyết định retention/erasure (crypto-shred nếu có encryption); nêu rõ trong DPA/limits |
| Vận hành | Backup/restore có (`server backup`, `review`), nhưng chưa có `factkeep server upgrade`; chưa có migration tool; chưa test power cut/full disk/read-only; chưa chạy deploy files thật (systemd/launchd/container/Caddy) | Enterprise/cloud thiếu | 0.9 migration/backup/restore/load test; deploy files được thử thật; 1.0 tài liệu vận hành |
| Chất lượng & quy trình | 60 thư mục change chưa archive (40 đã archive); 10 change đã xong hết task nhưng chưa archive; 49 change còn task mở; có walk test flaky từng ghi nhận | Nợ quy trình, khó đọc trạng thái | 0.5 dọn archive + triage (§3.1) |

### 2.5 Backlog 18 change còn mở tại v0.4.0

`[validated]` đếm từ `knowledge/changes/<name>/tasks.md` tại tag `v0.4.0` (một task = "one sitting"; `add-second-secret` chưa có tasks.md):

| Change | Xong/Tổng | Còn mở | Release dự kiến | Ghi chú |
| --- | --- | --- | --- | --- |
| `add-sources` | 0/26 | 26 | 0.6 P0 (folder/RSS + reader + quote-check), 0.7 source mandate, 0.8 Git/REST/Claude sessions | Nặng nhất, phụ thuộc `run-plugin-bundles` (13/15) và một phần `accept-by-mandate` |
| `offer-built-in-agents` | 7/16 | 9 | 0.6 admin/researcher, 0.7 writer/builder | Còn trial thật (cần owner duyệt chi phí) + admin thấy folder qua runner |
| `run-another-harness` | 5/6 | 1 | 0.6 | Chỉ còn `cargo xtask verify`; known limits phải chuyển sang 0.9 |
| `add-second-secret` | 0/0 | 0 (chưa có tasks) | 0.6 | Cần proposal/design + tasks trước khi code |
| `add-from-a-marketplace` | 1/9 | 8 | 0.6 | UI + folder + real-model round (owner chi phí) |
| `plan-before-the-work` | 3/15 | 12 | 0.7 | Gồm space-from-files, PDF.js, 100 file messy |
| `talk-to-agents-anywhere` | 3/26 | 23 | 0.7 | 4 phần; phần 0 (lỗ hổng quyền) đã xong 0.1–0.3 |
| `add-team-kits` | 5/6 | 1 | 0.7 | Còn đo skill/wiki với fresh agents |
| `run-playbooks` | 11/23 | 12 | 0.7 phần app/scope/kit, 0.8 events + trial | 7 phần |
| `accept-by-mandate` | 11/19 | 8 | 0.7 | Còn checks qua tool/judge, trial 100 change, offer sau 20 approval |
| `run-scripts-in-a-box` | 2/42 | 40 | 0.8 P0 | Đề xuất `crates/script` + `crates/script-inside`; engine owner chốt |
| `build-apps-in-a-space` | 0/12 | 12 | 0.8 P0 | 5 apps trên giấy; dừng nếu <3 làm được |
| `share-plugins` | 1/11 | 10 | 0.8 (folder/Git), directory public P1 | Bước "going public" cần lời owner |
| `measure-every-step` | 11/17 | 6 | 0.8 | Gồm test thứ ba (10 seed), chỉ chạy khi owner đọc luật + chi phí |
| `keep-one-tree` | 7/50 | 43 | **0.8 (bước 1–4) → đề xuất dời 0.9** | Format SQLite 4, vault 2, protocol 2; ~4.700 dòng |
| `describe-one-interface` | 14/29 | 15 | 0.8 → đề xuất dời 0.9 | One typed interface, idempotent action, một số lời gọi cũ bị bỏ |
| `save-the-index` | 13/22 | 9 | 0.8 | Links back, stale chains, news line, đo lường, breaks |
| `find-and-explore` | 8/19 | 11 | 0.8 phần 1–3; 3.6 đợi walls ở 0.9 | Semantic search phần 4 chỉ khi owner đổi Vision |
| **Tổng** | **102/348** | **246** | | 0.6–0.8 là phần lớn khối lượng; 0.9 thêm các proposal mới (SSO, audit, encryption, Postgres/S3, cloud) chưa có task |

Ngoài 18 change trên, còn các change cũ chưa archive nhưng đã gần/đã xong (`decide-in-today` 17/17, `read-and-change-office-files` 14/14, `make-kinds-of-pages` 12/12, `put-parts-in-a-page` 5/5…). 0.5 nên archive những change đã xong; phần còn lại phải chuyển task hoặc đóng rõ ràng để board không nhiễu.

## 3. Kế hoạch theo release

### 3.0 Khung chung cho mỗi release

Mỗi thay đổi đi theo đúng vòng của repo (`AGENTS.md`, skill `factkeep-change`): **Boundary** (crate nào sở hữu) → **Contract** (scenario trong spec, type trong `crates/contract`) → **failing test** (giữ output đỏ) → **implementation** (ít code nhất làm xanh) → **guard** (check nếu lỗi có thể quay lại). Proposal không khởi động implementation; **owner nói khi nào đi tiếp**. Một change chỉ được archive bằng `cargo xtask archive <change>` khi `verification.md` đủ các lần chạy (đỏ, xanh, break-on-purpose) và capability có `## Purpose`; lệnh này chạy `cargo xtask verify`, `openspec archive`, `cargo xtask index`, rồi `verify` lần nữa.

**Gate chung cho mọi release** (không thay thế gate riêng):

1. `cargo xtask verify` xanh: `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, `cargo xtask check` (boundaries, routes, docs…), `cargo xtask app --check`, `cargo test --workspace --locked`, desktop verify, `openspec validate --all --strict`.
2. Toàn bộ `walk::` trong trình duyệt thật: `cargo test --release -p factkeep --test server walk:: -- --ignored --test-threads=1 --nocapture`; các walk mới của release cũng chạy.
3. `cargo publish --workspace --dry-run --locked` (không upload).
4. **Không P0 mở**, không hồi quy dữ liệu; backup/restore đã thử trên bản build đó.
5. **Quality 8/10 mỗi chiều** theo `knowledge/Quality.md`, do checker chấm bằng sản phẩm đã build + tài liệu công khai, không đọc code; fresh agent + người thật trong trình duyệt (laptop + phone width + keyboard); có "return" (đóng mọi thứ, agent khác tiếp tục từ dữ liệu đã lưu); có abuse.
6. **Real-agent end-to-end** cho journey trọng tâm của release: agent chương trình thật (Claude Code và `dsh`; thêm harness khác nếu có) đi từ việc được giao tới kết quả được người duyệt, có transcript; không dùng script giả làm bằng chứng "real agent".
7. **Tài liệu:** `CHANGELOG.md` (mục `Unreleased` → version, không còn dòng "for the lead"), `docs/limits.md`, guide liên quan, glossary, `docs/openapi.json` (và bản `openapi-N.json` nếu `PROTOCOL` đổi); "Not proven" / "Not tested" nói thẳng.
8. **Chi phí chạy model:** mọi lần chạy model trả tiền phải có luật, số lượng, ngân sách và sự đồng ý bằng lời của owner trước; kết quả ghi vào `verification.md`, kể cả khi xấu.
9. **Version & tag:** chỉ owner release; theo `docs/releasing.md`; tag chỉ sau khi CI xanh + walk thủ công + thử bản draft; không publish package nếu owner chưa nói.

### 3.1 0.5 — Bridge: hardening & brand prep (04/01/2027, nội bộ, không launch)

> **Cập nhật baseline (01/01/2027 tối):** đoạn 3.1 dưới đây mô tả `release/0.5` ở thời điểm trước khi nhánh có thêm Home, tour, Bring in notes, Create a space, starter pages, vault/models/profiles, self-update (Cargo `0.5.0`, commit `afe48338`). Các chi tiết "8 commit, không feature" là lịch sử; baseline hiện tại là 0.5.0, chưa có i18n. Kế hoạch kỹ thuật cho 0.6-0.9 và L-D1 không đổi; xem [localization-plan.md](localization-plan.md) và release plan.

#### Mục tiêu, gate, phạm vi

**Mục tiêu:** làm 0.4 ổn định và sẵn sàng cho đổi tên; **không thêm tính năng người dùng**. Nhánh `release/0.5` hiện có **8 commit trên `v0.4.0`**, chỉ fix/perf (`[validated]`): thứ tự ưu tiên người dùng khi search đang giữ index (0.4), timeout cho request nhanh trên Windows (900 ms/1.5 s/3 s), `/mcp` long-poll 180 s, sync save race test giới hạn Unix, ghi chú `docs/limits.md`, ghi chép verification của `run-html-you-trust`. Diff chỉ chạm 6 file, không chạm store/contract.

**Gate 0.5:** `cargo xtask verify` xanh trên macOS; CI xanh cho Windows/Linux ở phần đã có matrix; walk trình duyệt pass; không P0; không đổi format store/protocol; release notes rõ; **brand prep checklist** xong (legal/domain/handle; nhánh rename rehearsal; alias design được owner duyệt); không launch ra ngoài.

**Trong phạm vi:** fix/perf đang có; release train 0.5; dọn nợ archive/triage; rename rehearsal (chưa công khai); siết tài liệu limits/SECURITY; quyết định có đưa `add-second-secret` vào 0.5 như bản vá bảo mật khẩn hay không.

**Ngoài phạm vi:** mọi thứ của 0.6 (connectors, built-in agents, marketplace, second secret nếu owner chọn 0.6), đổi tên công khai, cloud, SSO, đổi format.

#### Epics, user stories và acceptance criteria

| Epic | User story | Acceptance criteria |
| --- | --- | --- |
| **E0.5.1 Ổn định 0.4** | Là người dùng 0.4, tôi muốn bản 0.5 chỉ sửa lỗi và làm nhanh hơn, không có bất ngờ mới. | `release/0.5` chỉ chứa commit `fix`/`perf` (không thêm command, route, field bắt buộc, reserved name); `CHANGELOG` ghi rõ Fixed/Changed và nhắc sao lưu trước khi update; `evals/speed/speed.py compare` trước/sau không chậm hơn ở save/list/search trong ngưỡng đã ghi; flake đã biết được ghi vào `verification.md`/`docs/limits.md`; không có thay đổi SQLite format 3, vault format, wire protocol 1. |
| **E0.5.2 Release train** | Là owner, tôi muốn 0.5 là một release sạch, tái lập được, để 0.6 bắt đầu từ nền ổn định. | Version bump đúng `docs/releasing.md` (Cargo workspace + desktop Cargo/tauri.conf/Info.plist + lock); `CHANGELOG` không còn dòng cho lead; `cargo publish --workspace --dry-run --locked` chạy; walk browser pass; tag `v0.5.0` trên commit CI xanh; draft release có SHA256SUMS + attestation; thử nâng cấp 0.4 → 0.5 trên 3 store (SQLite format 3, vault, server folder) và từ backup; ghi kết quả. |
| **E0.5.3 Dọn nợ quy trình** | Là lead, tôi muốn board change phản ánh đúng thực tế trước khi mở 0.6. | 10 change đã xong hết task được archive bằng `cargo xtask archive` (hoặc nêu rõ lý do chưa); 49 change còn task được gắn release đích trong kế hoạch này; không xoá `verification.md`; `cargo xtask verify` xanh sau khi archive; `knowledge/00 Index.md` được viết lại; 18 change trọng tâm được chủ sở hữu (lead) xác nhận. |
| **E0.5.4 Rename rehearsal (chưa công khai)** | Là owner, tôi muốn biết chắc đổi tên không làm mất dữ liệu, không phá lệnh, trước khi tuyên bố công khai ở 0.6. | Có nhánh rehearsal cài được trên máy sạch (macOS) với các bề mặt công khai: binary `kepcove`, package/crate publish (tuỳ owner chọn), `KEPCOVE_*` (vẫn nhận `FACTKEEP_*`), `.kepcove.toml` (vẫn đọc `factkeep.toml`/`.factkeep.toml`), thư mục config mới (fallback thư mục cũ), `Kepcove.app` + bundle id mới (di chuyển hoặc đọc dữ liệu từ `dev.factkeep.desktop` theo phương án owner chốt), repo URL, docs, kits, gói Claude Code; **giữ nguyên** `x-factkeep-protocol`, `sys` keys, reserved names, store format; `kepcove` chạy cùng test suite với `factkeep`; shim `factkeep` (một release) in cảnh báo và gọi `kepcove`; test mở store 0.4 cũ; tài liệu ghi rõ cái gì đổi/cái gì giữ. **Chưa** đổi v0.4.0 đã tag, chưa publish, chưa tuyên bố. |
| **E0.5.5 Rà bảo mật và tài liệu** | Là người chạy server, tôi muốn biết chính xác cái gì chưa an toàn ở 0.5. | `SECURITY.md` và `docs/limits.md` phản ánh đúng nhánh 0.5; không có claim "an toàn" mới; quyết định `add-second-secret` ghi rõ (0.5 hay 0.6); rủi ro cookie theo port, plain HTTP, không mã hoá, không walls được nêu ở đầu tài liệu; checklist cho người dùng beta được duyệt. |

#### Thay đổi API/CLI/MCP/data model

Không có thay đổi công khai. Giữ nguyên `PROTOCOL = 1`, SQLite format 3, mọi route/command/MCP tool/reserved name. Rename rehearsal chỉ là nhánh thí nghiệm; nếu merge vào main thì phải giữ tương thích hai chiều (`kepcove` đọc được dữ liệu `factkeep` 0.4; `factkeep` shim hoạt động; không đổi header dây và `sys` keys vì đó là định danh protocol/dữ liệu, không phải brand).

#### Phụ thuộc

- `release/0.5` (8 commit) phải merge trước hoặc cùng các fix nhỏ khác.
- Legal/domain/handle của Kepcove là điều kiện ngoài, do owner/brand lo; nhánh rename có thể chạy song song, không chặn 0.5 tag nếu chưa xong (gate ghi rõ "prep xong" là gate mềm; tag 0.5 không phụ thuộc tên).
- `add-second-secret` cần proposal/design + quyết định owner trước khi code; nếu chọn làm trong 0.5 thì phải có ít nhất 1.5–2.5 pw và review bảo mật, tức là trái tinh thần "0.5 chỉ fix/perf". Đề xuất: **để 0.6** trừ khi owner muốn bản vá bảo mật ngay.

#### Security/threat model

Không có bề mặt mới. Các rủi ro đã biết của 0.4 giữ nguyên và phải được nói rõ: cookie `127.0.0.1` đi tới mọi port; không mã hoá; mọi key trong space đọc được mọi page; scope/hook không phải tường; không proof người viết nếu không server; plain HTTP; agent real-model có thể gửi dữ liệu tới nhà cung cấp model. Không thêm telemetry. Rename không đổi các bảo đảm bảo mật.

#### Test & verification

`cargo xtask verify` (macOS); CI hiện có cho Windows/Linux; `walk::` ignored; `evals/abuse.py` trên binary release (không cần model, ~1 phút); `evals/speed/speed.py compare` trước/sau; `cargo test --release -p factkeep --test server walk:: -- --ignored --test-threads=1`; kiểm tra upgrade 0.4 → 0.5 trên store mẫu + vault + server folder; `cargo publish --dry-run`. Checker chạy lại các journey 0.4 trên bản 0.5 (không cần chấm lại toàn bộ Quality nếu không có thay đổi hành vi, nhưng phải xác nhận không hồi quy).

#### Migration & tương thích

Không đổi format. Người dùng 0.4 chỉ cần sao lưu trước khi nâng cấp theo `docs/server.md#update-it`; 0.5 mở store 0.4 như cũ. Không có đường lùi tự động ngoài bản sao. Rename rehearsal phải chứng minh store 0.4 mở được bằng binary mới.

#### Rủi ro

| Rủi ro | Mức | Giảm thiểu |
| --- | --- | --- |
| 0.5 phình thành release feature | Cao | Chỉ merge fix/perf; mọi thứ khác vào nhánh 0.6; lead từ chối PR feature |
| Rename rehearsal làm vỡ test/CI | Trung bình | Đặt sau cờ/nhánh riêng; test tương thích cả hai tên; giữ header/`sys` không đổi |
| Windows/Linux flake | Trung bình | Ghi rõ nền tảng đã test; không claim hỗ trợ; test matrix có timezone/line-ending |
| Cám dỗ đưa second secret vào 0.5 muộn | Trung bình | Chốt sớm; nếu làm phải có design + reviewer bảo mật; nếu không, giữ nguyên tài liệu rủi ro |

#### Ước lượng [assumption]

| Việc | pw |
| --- | --- |
| Ổn định + merge `release/0.5`, fix flake, speed compare | 1.0–1.5 |
| Release train, nâng cấp thử, kiểm tra desktop | 0.3–0.5 |
| Archive 10 change + triage 49 change | 0.4–0.6 |
| Rename rehearsal (binary/package/config/desktop/docs/shim/tests) | 1.0–1.5 |
| Rà SECURITY/limits + checklist beta | 0.2–0.4 |
| **Tổng** | **2.9–4.5 pw** (tuần 01–04/01, capacity 4–5 pw nếu 5 makers; chấp nhận được, ít buffer) |

#### Definition of Done

- [ ] `cargo xtask verify` xanh; CI xanh; walk pass; `abuse.py` pass; speed compare không chậm hơn.
- [ ] `v0.5.0` tag + draft release + thử cài/nâng cấp từ 0.4; không P0; không đổi format/protocol.
- [ ] `CHANGELOG`, `docs/limits.md`, `SECURITY.md` cập nhật; "Not tested" nói thẳng.
- [ ] Change đã xong được archive; 18 change trọng tâm có release đích; `knowledge/00 Index.md` đúng.
- [ ] Brand prep: legal/domain/handle status, nhánh rename rehearsal chạy, alias design + danh sách bề mặt đổi/giữ được owner duyệt; **chưa công bố**.
- [ ] Quyết định `add-second-secret` (0.5 hay 0.6) và người làm được ghi lại.

---

### 3.2 0.6 — Trusted sources & first agents (18/01/2027, private beta)

#### Mục tiêu, gate, phạm vi

**Mục tiêu:** "Bring your data in, bring your first agents." Nguồn ngoài (RSS + folder) vào theo vòng qua tray trên máy runner; reader biến item thành fact có quote được kiểm; item đổi/mất thì fact liên quan stale; agent `admin` và `researcher` chạy thật bằng `dsh` (hoặc cửa sổ riêng); sản phẩm công khai dưới tên **Kepcove**; cookie được bảo vệ bằng second secret; marketplace nội bộ hoàn chỉnh. Đây là release nặng nhất và là gate cho private beta.

**Gate 0.6:**

1. **Real connector E2E:** RSS hoặc folder (invented feed/folder) → round → tray → reader → fact `proposed` có quote khớp item → người duyệt; item đổi/mất → fact liên quan stale/được đánh dấu; raw content **không** vào store; kill runner ở mọi bước không mất/không nhân đôi item (100 lần).
2. **Built-in agents thật:** `admin` và `researcher` lấy từ template bằng một press, chạy bằng `dsh` thật (không phải script giả); trial 5 task/template với `dsh` và Claude Code đạt ngưỡng đã viết trước (≥4/5, không kém Claude Code 2 task); owner duyệt chi phí trước; nếu trượt, template đó không ra beta.
3. **Bảo mật:** second secret hoạt động (cookie + header; ticket cho frame/file; test tấn công); custom harness admin chỉ có `calls` đã duyệt; ghi rõ hai door `store.history`/`tasks` chưa hỏi quyền đọc (sẽ sửa ở 0.9 trước khi có trang đóng).
4. **Chất lượng:** Quality 8/10 các chiều trên journey trọng tâm (1, 2, 3, 4, 6 + sources); không P0; `cargo xtask verify` xanh; walk pass; private beta 10 design partner (con số GTM, không phải gate kỹ thuật).
5. **Brand switch:** checklist đổi tên hoàn tất, alias `factkeep` hoạt động, store 0.4 mở được, tài liệu/URL/package nhất quán; legal/domain có xác nhận của owner. Nếu legal chưa xong, **không** tuyên bố công khai tên mới.

**Trong phạm vi:** `add-sources` P0 (phần 1 rounds + RSS + folder; phần 3 reader + quote-check, **chưa mandate**; giới hạn/budget; page + docs); `offer-built-in-agents` admin + researcher (một press, dsh mặc định, first setup, admin thấy folder qua runner, trial); `run-another-harness` đóng nốt; `add-second-secret`; `add-from-a-marketplace` phần còn lại; `start-with-one-line` phần onboarding chọn lọc (real run, 5 người thử); brand switch engineering; ký/notarize Mac app + hướng dẫn cài (điều kiện cho private beta).

**Ngoài phạm vi:** writer/builder (0.7); Claude sessions/Git/REST connectors (0.8); source mandate (0.7 P1); share plugins (0.8); scripts/apps (0.8); walls/encryption/SSO (0.9); cloud; page-level privacy; webhooks; search raw items; đọc PDF/Office từ source.

#### Epics, user stories và acceptance criteria

**E0.6.1 — Sources P0: vòng đọc có bằng chứng (add-sources phần 1 + folder + reader)**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Tôi thêm một nguồn RSS hoặc một folder và tự tay duyệt nó.** Là người duyệt, tôi tạo `source.toml`, `factkeep source suggest FILE`, thấy nó trong Today, đọc và nói yes; `factkeep runner allow sys/sources/NAME` cho máy này chạy nó. | Nguồn là fact tại `sys/sources/NAME`; chưa có yes của người thì không round nào chạy, kể cả khi runner đang chạy; `runner allow` là yes thứ hai trên máy; `source look FILE` chạy một vòng **không ghi gì**; `source list` hiện vòng cuối, item chờ, item bị giữ, lỗi, số lần đọc hôm nay; `source pause/resume` dừng và chạy lại; mọi thay đổi nguồn cần yes mới; người không có quyền approve không thể approve nguồn. |
| **S2. Vòng đọc không mất và không nhân đôi item, kể cả khi runner bị kill.** Là người chạy, tôi muốn một item không bị mất hay tính hai lần khi máy tắt giữa chừng. | Kill runner sau mỗi bước của một vòng, 100 lần: không item nào mất, không item nào bị tính hai lần; entry của vòng gửi hai lần là **cùng một entry** (số vòng nằm trong tray); bookmark chỉ được đọc lại bởi runner, không ai khác nhìn vào; item `id` trùng + nội dung khác = item **đã đổi**; cùng nội dung = cùng hash, không làm fact stale; `gone` chỉ đến từ connector (feed chỉ hiện bài mới không có nghĩa là item cũ đã mất); `folder` báo `gone` khi file biến mất, trừ khi cả folder mất; `more=true` → vòng kế tiếp ngay; giới hạn 1.000 item/100 MB mỗi vòng được từ chối rõ ràng. |
| **S3. Item thành fact có quote được kiểm.** Là người duyệt, tôi muốn mỗi fact từ nguồn chỉ đến khi câu quote thực sự có trong item, đúng scope, đúng ngày. | Reader (script hoặc agent program do `runner.toml` đặt) nhận item dưới dạng file + instruction của bundle + fact nguồn đã cho (để dùng lại key); trả JSON gồm report ngắn + fact kèm tên item và quote; runner kiểm **quote, scope, ngày** trước khi hand-in; **một quote sai từ chối cả câu trả lời** (trừ khi owner đổi luật); item trông giống chìa khoá/mật khẩu bị giữ lại khỏi reader và được nêu tên; reader **không có login**, không tự ghi được fact; fact sinh ra là `proposed`, chờ người duyệt (0.6 chưa có mandate); fact nêu item/version/hash; item đổi hoặc `gone` → fact rests-on item đó bị đánh dấu/stale theo luật đã ghi; raw content không được lưu vào store. |
| **S4. Nguồn có ngân sách và không tự chạy quá mức.** Là người chạy, tôi muốn giới hạn đọc và chi phí cho từng nguồn. | `every`, `[reader].at_most_every`, `per_day` được tôn trọng; vượt giới hạn → không gọi reader/connector và hiện lý do trong `source list`; lỗi connector → chờ theo backoff, không vòng lặp nóng; item trong tray giữ 30 ngày rồi bị dọn theo luật đã ghi; `source list` hiện số lần đọc/ngày; người không phải owner không đổi được giới hạn của máy runner; không có cách nào để item/source tăng quyền của reader. |
| **S5. Tôi thấy nguồn và fact đang chờ ở một chỗ.** Là người duyệt, tôi muốn trang Sources và Today cho tôi biết cái gì đang chờ, cái gì bị giữ, cái gì lỗi. | Trang Sources (web app) + mục trong Today; fact từ nguồn nằm trong Today/review như fact thường, kèm nguồn + quote; `factkeep plugin test FOLDER` kiểm connector/reader; `docs/sources.md`, `docs/limits.md`, glossary có source/item/tray/bookmark/round/reader; lỗi nguồn nói cái gì sai và làm gì tiếp; **không** có claim "tự động" cho fact chưa được duyệt (vì 0.6 mọi fact vẫn chờ người). |
| **S6 (P1, có thể sang 0.7). Nguồn riêng tư chỉ sống trong space một người.** Là người dùng cá nhân, tôi muốn nguồn riêng tư không bị chia sẻ cho người khác. | Source có `private = true` chỉ chạy trong space một thành viên; khi có người thứ hai vào space, nguồn riêng tư bị chặn/dừng và báo rõ; không có đường chia sẻ fact từ nguồn riêng tư cho team (để change sau); docs ghi rõ. Nếu không kịp: chỉ cho source công khai trong 0.6, ghi rõ trong limits; không hứa "private source". |

**Thiết kế dữ liệu (mức thiết kế, theo `add-sources/design.md`):**

- `source.toml` / fact `sys/sources/NAME`: `name`, `connector`, `scope`, `every`, `private`, `settings`, `env`, `[reader]` (`tool`, `at_most_every`, `per_day`), `[mandate]` (0.6 **chưa dùng**, để dành 0.7).
- `plugin.toml` có `[connectors.NAME]` (`about`, `run`, `env`, `time_limit`, `sends_to`); reader là processor/tool của bundle, có thể là script hoặc agent program.
- Connector nhận một JSON request (`protocol`, `connector`, `folder`, `bookmark`, `settings`) và trả một JSON answer (`protocol`, `bookmark`, `more`, `gone`, `items[{id,file,link,public,by}]`); nội dung item nằm trong **file**, không nằm trong JSON; runner là nơi duy nhất đọc bookmark.
- Tray là folder trên máy runner; store chỉ nhận: entry ngắn cho vòng, entry cho item khi có fact rests-on, và fact `proposed` có evidence trỏ item. Không có nội dung thô trong store.
- Reserved names mới: `sys/sources/` (và entry/item) phải được thêm vào `reserved.rs`, `docs/limits.md`, glossary; tên chính xác của `_source`/`_round`/entry item do contract chốt trong task 1.1 và phải ghi vào limits.

**E0.6.2 — First agents: `admin` + `researcher`**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Một press lấy template, đọc handbook, nói yes; không gì chạy trước yes.** Là người dùng mới, tôi chọn `admin` hoặc `researcher` từ Marketplace/Invite, đặt tên, đọc handbook, duyệt; có thể chọn chạy trong cửa sổ của tôi thay vì `dsh`. | Template `admin`/`researcher` có folder handbook + `agent.toml`; `runs` trong `agent.toml` đọc đúng, file cũ đọc như trước; agent hiện có giữ cách chạy cũ; version chưa duyệt không được dùng; trang page cho biết agent chạy bằng gì; một press từ marketplace/first step; nếu chọn "cửa sổ của tôi" thì vẫn có order/start như 0.4; **chưa** có writer/builder trong menu 0.6 (nếu folder đã có thì ẩn hoặc ghi rõ chưa thử). |
| **S2. First setup hỏi ba thứ ở một chỗ: key model, hạn mức token/ngày, đồng ý cái gì rời máy.** Là người chạy, tôi muốn biết dữ liệu nào gửi tới DeepSeek trước khi bật agent. | First setup (CLI `runner setup` + page) hỏi key model, `tokens_per_day`, và sự đồng ý "những trang agent đọc sẽ gửi tới DeepSeek"; thiếu một trong ba → không agent `dsh` nào chạy, cửa sổ riêng vẫn được đề nghị; page nói rõ key nằm trong `runner.toml` trên máy này, không agent nào đọc được; `runner check` chạy trước khi agent đầu tiên khởi động; giới hạn không thể được nới từ page. |
| **S3. `admin` tự chạy nhưng chỉ thấy cái tôi cho vào.** Là người chạy, tôi muốn `admin` làm việc định kỳ mà không đọc cả folder của tôi. | Runner giữ một folder được chỉ định trong step **không cần model**; `admin` nhận tên + số lượng, đọc các trang được người cho vào; `admin` với `dsh` **không** thấy folder của người dùng; `admin` không move page, không hand-in handbook của agent mới (như giới hạn 0.4; muốn vậy dùng cửa sổ riêng hoặc custom harness); test 4.1–4.2; order mới cho `admin` + docs/start/limits cập nhật. |
| **S4. Trial thật trước khi gọi là agent mặc định.** Là owner, tôi muốn bằng chứng `admin`/`researcher` làm được việc thật, không phải script giả. | 5 task/template có đáp án viết trước khi chạy; chạy với `dsh` và Claude Code; owner chốt ngưỡng chi phí trước; template đạt <4/5 hoặc kém Claude Code ≥2 task thì **không ra beta**; số liệu (kể cả xấu) vào `verification.md`; ít nhất một chuỗi `admin` (custom harness) giao task cho agent `dsh` và nhận kết quả (stand-in trước, model thật trong hạn mức). |

**E0.6.3 — `run-another-harness`, marketplace, onboarding**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Custom harness của owner làm `admin` chạy được, có giới hạn rõ.** | `run-another-harness` đóng task còn lại (`cargo xtask verify`); `[harness].calls` chỉ nhận danh sách cố định; **chỉ `agents/admin`** nhận các call; không call nào approve/refuse/đổi settings; lock `.sha256` được kiểm trước mỗi lần start; docs và limits ghi rõ hai door `store.history`/`tasks` chưa hỏi quyền đọc, sẽ sửa ở 0.9. |
| **S2. Marketplace nội bộ dùng được trọn vẹn.** Là người dùng, tôi thấy agent/plugin built-in và thêm từ folder, đọc được cái gì chạy/cái gì không. | Có plugin trong danh sách và thêm được; trang Marketplace có card + trang riêng + nút thêm; thêm từ folder; trang agent hiện câu trả lời cuối, nút hỏi lại, "When it starts"; lối vào từ Invite/settings/DeepAgent/first steps; một vòng với `dsh` thật + model thật trong hạn mức chi phí owner duyệt; guide/changelog/limits. |
| **S3. Onboarding 0.6 đủ tốt cho private beta.** | Mỗi order của `factkeep start` được chạy thật một lần trong Claude Code (và Codex nếu có) hoặc ghi rõ chưa chạy; ít nhất 5 người chưa từng thấy sản phẩm thử cài + có kết quả đầu tiên; kết quả và chỗ dừng ghi vào `verification.md`; lỗi chặn (blocker) được sửa trước beta; `runner install/remove` và trang Runners chỉ làm nếu owner chọn (P1, có thể sang 0.7); hướng dẫn cài macOS + cảnh báo Gatekeeper + ký/notarize app/CLI. |

**E0.6.4 — `add-second-secret`: bảo vệ cookie khỏi chương trình khác trên cùng máy**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Cookie một mình không mở được workspace.** Là người chạy server trên máy có chương trình lạ, tôi muốn cookie bị đánh cắp từ port khác không đủ để đọc workspace. | Mỗi request dùng cookie cần thêm secret trong header; secret được trả **một lần** trong answer của sign-in bằng key và không bao giờ xuất hiện ở `/` hay bất kỳ endpoint nào cookie-alone mở được; secret lưu ở storage của browser thuộc đúng port; sign-in page có script ngắn (CSP đổi có kiểm soát); frame/document/image/link dùng ticket: xin bằng cả hai secret, một lần, vài giây, không ghi query vào log; request có `Authorization: Bearer`/key **không** cần secret; cookie-only bị từ chối 401 với thông báo rõ; không đổi key/TLS; test: cookie cũ không header bị từ chối; ticket hết hạn/đã dùng bị từ chối; secret không lộ trong HTML tĩnh, log, hay endpoint cookie-only. |
| **S2. Mở nhiều tab vẫn dùng được.** | Quyết định owner/lead: secret cho một tab hay cho cả phiên trình duyệt; đề xuất: một secret cho cả phiên trình duyệt (mở tab mới không phải đăng nhập lại) và **áp dụng cả khi có TLS** để chỉ có một đường code; ghi rõ tradeoff (fault trong script của page đọc được secret lâu hơn; secret vô dụng nếu không có cookie mà script không đọc được); test hai tab, đăng xuất, hết hạn, đổi role; ghi vào `docs/server.md`, `SECURITY.md`, `docs/limits.md`. |

**E0.6.5 — Brand switch engineering (công khai Kepcove)**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Người dùng cài Kepcove 0.6 và dữ liệu Factkeep cũ vẫn mở.** | Binary/package/desktop/docs/URL/repo đổi sang Kepcove theo phạm vi owner chốt (tối thiểu: bề mặt công khai; nội bộ crate/header/`sys` có thể giữ, ghi rõ); alias `factkeep` một release; env/config/TOML đọc cả tên cũ; store 0.4 (SQLite 3, vault, server folder, keys.db) mở được; `.factkeep.toml` cũ được đọc; desktop đọc/di chuyển dữ liệu từ `dev.factkeep.desktop`; test cài trên máy sạch; không có tham chiếu công khai nào còn "Factkeep" ngoài changelog lịch sử/ghi chú tương thích; docs/limits/README/CHANGELOG nhất quán; **chưa publish package/repo công khai trước lời owner**; legal/domain là điều kiện tiên quyết. |

#### Thay đổi API/CLI/MCP/data model (0.6, mức thiết kế)

| Bề mặt | Thay đổi dự kiến | Tương thích |
| --- | --- | --- |
| CLI | `factkeep source look FILE`, `suggest FILE`, `list`, `pause NAME`, `resume NAME`; `factkeep runner allow sys/sources/NAME`; `factkeep plugin test FOLDER` cho connector/reader; `runner setup` mở rộng; (rename) `kepcove` + shim `factkeep` | Lệnh cũ giữ nguyên; lệnh mới thêm, không đổi nghĩa lệnh cũ |
| HTTP `/v1` | Nhóm route source (list/look/suggest/pause/resume; round/item theo thiết kế `add-sources`); route/answer cho second secret + ticket (tên header/ticket do design chốt, đề xuất `X-Kepcove-Secret`/ticket một lần); sign-in answer thêm secret | Route mới không phá client cũ; **request cũ không đổi**; nếu thêm field bắt buộc vào request cũ thì phải tăng `PROTOCOL` theo luật `wire.rs` (kỳ vọng: giữ protocol 1 ở 0.6) |
| MCP | **Không thêm tool mới** trong 0.6; fact từ nguồn đọc được qua `find/get/explain` như fact thường (kèm evidence item/quote); `map` thêm sources ở 0.8 (`find-and-explore` 3.5) | Tool cũ giữ nguyên tên/shape; mô tả tool không vượt giới hạn 10.000 ký tự |
| Data model | `sys/sources/NAME` (`source.toml`); entry round/item; evidence trỏ item + version/hash; connector/reader trong `plugin.toml`; reserved mới; tray ngoài store; agent `runs` + template; access secret (browser session, không lưu store) | Không đổi format store; thêm reserved name: chương trình 0.4 đọc được nhưng không ghi được, phải nói "update"; tài liệu "update server trước" nếu có shape mới trong request |
| Desktop | Ký/notarize app + CLI; bundle id/đường dẫn dữ liệu theo phương án rename; không tự cập nhật | Dữ liệu cũ mở được; hướng dẫn cài rõ |

#### Phụ thuộc

- `add-sources` P0 cần `run-plugin-bundles` (13/15 ở v0.4.0; phần bundle/runner/trigger đã có trong 0.4 theo CHANGELOG) và một phần `accept-by-mandate` **chỉ** cho mandate trong source (không làm ở 0.6). Không được để source mandate chặn P0.
- `offer-built-in-agents` cần `run-dsh-agents` (18/28) và `start-with-one-line` phần 3 (first steps); `dsh` thật + wall macOS; 2.5 cần drawing owner duyệt và `claude/our-admin`.
- `run-another-harness` độc lập, chỉ còn verify; nhưng phải ghi nợ hai door chưa kiểm quyền đọc vào 0.9.
- `add-second-secret` độc lập với sources; cần design + quyết định one-tab/all/TLS; chạm `crates/server` + `web/` + `crates/cli` (login).
- `add-from-a-marketplace` và `start-with-one-line` dùng `dsh`/marketplace đã có; phụ thuộc first setup của built-in agents.
- Brand switch phụ thuộc legal/domain + brand rollout của owner/brand; nhánh rehearsal từ 0.5.

#### Security/threat model (0.6)

| Bề mặt mới | Mối đe doạ | Kiểm soát | Còn mở (phải nói rõ) |
| --- | --- | --- | --- |
| Source item (RSS/folder) | Prompt injection vào reader/agent; độc giả chạy theo lệnh trong item | Reader không có login, chỉ trả JSON có quote; quote/scope/date được runner kiểm; item bị giữ nếu giống secret; answer một quote sai bị từ chối cả câu; mandates không mở rộng được bởi nội dung item; docs cảnh báo runner đọc văn bản lạ nên chạy trong container/user riêng | Connector/reader vẫn chạy với quyền user trên máy runner; nếu agent reader đọc item, nội dung có thể đi tới nhà cung cấp model; item chứa secret giấu tinh vi có thể lọt (chỉ biết một số dạng); tray giữ 30 ngày trên máy runner |
| Source tự động | Item trùng/đổi làm sai fact; feed giả ngày cũ; item bị xoá | Item id + version/hash; `gone` chỉ từ connector; stale khi item đổi/mất; ngày public hiện cạnh quote; người duyệt thấy nguồn | 0.6 **chưa** có mandate nên mọi fact chờ người → an toàn hơn nhưng nhiều việc; sai ngày không kiểm được |
| Reader | Reader bịa quote hoặc đọc scope khác | Quote check + scope check + date check; trả lời kèm facts nguồn đã cho; report ngắn | Reader viết đúng quote nhưng kết luận sai; model đọc item; không có "nguồn thứ hai" ở 0.6 |
| Agent mặc định (`dsh`) | Wall macOS (`sandbox-exec` deprecated) hỏng; rò dữ liệu qua host được phép; key model | `runner check` trước khi chạy; wall + proxy + giới hạn token/ngày; không key trong tầm agent; `sends_to`/consent; Stop/Turn off; first setup hỏi rõ cái gì rời máy | Agent chạy như người dùng trên Mac; một lỗ hổng macOS là đủ thoát; host được phép có thể nhận dữ liệu agent đọc; model provider có thể dùng dữ liệu theo điều khoản của họ; wall cần Mac |
| Admin custom harness | Call vượt quá nhu cầu; đọc trang đóng trong tương lai | Danh sách `calls` cố định; chỉ `agents/admin`; không approve/refuse/settings; lock `.sha256`; người duyệt đọc `calls` trước khi yes | **Hai door `store.history` và `tasks` chưa kiểm quyền đọc** — hiện chưa có trang đóng nên chưa lộ; **bắt buộc sửa trước khi đóng trang ở 0.9**; `move` page đã bị chặn ở 0.4 |
| Cookie/session | Chương trình khác trên cùng máy nhận cookie từ port khác | Second secret header + ticket một lần ngắn hạn; key auth miễn secret; cookie HttpOnly/SameSite giữ nguyên | Chương trình chạy cùng user đọc được browser profile/storage; secret có thể bị script của page đọc nếu page bị XSS; ticket trong URL cần proxy không log query; plain HTTP ngoài localhost vẫn cần TLS proxy; session 8h |
| Marketplace/folder add | Folder độc hại/prompt injection/secret | Chỉ thêm, chưa chạy trước yes; nêu file lạ cạnh handbook; quét giống secret; ≤200 file; `plugin test` chỉ chạy có ý thức | Plugin chạy bằng quyền người dùng khi được bật; "your own risk" được nói rõ; chưa có sandbox cho plugin (0.8 scripts) |

#### Test & verification (0.6)

- `cargo xtask verify`; `walk::` hiện có + walk mới cho sources page, marketplace, first setup, second secret.
- Tests theo task: sources 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8 (kill 100 lần), 3.1–3.3, 3.5 (attack), 5.1–5.4; breaks-on-purpose 5.4 (bookmark trước item, thiếu quote check, thiếu scope check, login trong env reader, item mất bị coi là gone, nội dung trong entry); rename compatibility tests; second secret attack tests.
- **E2E thật:** RSS + folder thật (invented feed/folder, gồm feed lỗi/độc hại), reader script + (nếu kịp) agent reader; `admin`/`researcher` với `dsh` + Claude Code, 5 task/template (owner duyệt chi phí); chạy `runner check` trước; ghi transcript.
- **Quality:** checker chấm 8 chiều trên journey 1, 2, 3, 4, 6 + sources; fresh agent; người thật review trong browser laptop + 375px + keyboard; abuse: item chứa lệnh, secret trong item, runner bị kill, source cấm, cookie bị đánh cắp, custom harness xin call lạ.
- **Tài liệu:** `docs/sources.md`, `docs/start.md`, `docs/agent-team.md`, `docs/for-agents.md` (reader/source), `docs/limits.md`, `SECURITY.md`, glossary; `docs/openapi.json` (nếu route mới).
- **Chi phí:** ghi rõ ngân sách từng trial; số liệu vào `verification.md` kể cả khi xấu.

#### Migration & tương thích (0.6)

Không đổi format store. Thêm reserved name (`sys/sources/` + entry/item) và route mới: chương trình 0.4 vẫn đọc dữ liệu; ghi `_source`/entry lạ sẽ bị 0.4 từ chối khi ghi (đúng luật "name we do not know is refused on writing, never stops reading"), nên tài liệu ghi "update server trước, rồi runner/máy khác". Rename: `kepcove` đọc store 0.4; alias `factkeep` một release; desktop đọc dữ liệu cũ; không đổi `x-factkeep-protocol`/`sys` keys; nếu owner chọn đổi tên crate nội bộ thì làm thành commit cơ học riêng, có test, sau public switch. Người dùng 0.4 phải sao lưu trước khi nâng cấp lên 0.6 (second secret đổi sign-in của web app: web app mới do server mới phục vụ nên không có tình trạng web cũ gọi server mới, trừ khi có proxy cache; ghi rõ).

#### Rủi ro (0.6)

| Rủi ro | Mức | Giảm thiểu / kill |
| --- | --- | --- |
| 0.6 quá tải (sources + agents + bảo mật + marketplace + đổi tên) | **Cao** | Cắt onboarding 3.x/4.x, marketplace P1, private source S6 sang 0.7; sources chỉ folder/RSS + reader script; nếu trượt gate, dời 0.6–0.8 mỗi bản 1 tuần; không cắt second secret/quote-check |
| Quote check precision thấp, reader từ chối nhiều | Cao | Đo trên 100 fact trước khi hứa; ghi ngưỡng; fallback: mỗi fact chờ người, không giảm check; sửa hướng dẫn reader |
| Prompt injection qua source/reader | Cao | Như bảng threat model; không dùng agent reader nếu chưa có kiểm soát; docs "item là dữ liệu"; container/user riêng cho runner đọc văn bản lạ |
| `dsh`/wall macOS thay đổi hoặc trượt trial | Cao | `runner check`; giữ "cửa sổ của tôi" làm đường lùi; template trượt thì không ra beta; không hứa "mặc định" nếu trial chưa đạt |
| Rename làm vỡ CLI/data/CI | Cao | Rehearsal 0.5; alias; test store cũ; giữ protocol/`sys`; legal trước khi công bố; nếu legal chưa xong → private beta dùng nội bộ, chưa public |
| Second secret làm hỏng sign-in/frame | Trung bình | Test hai tab, ticket, cookie hết hạn; walk browser; tài liệu rollback (tắt tính năng? không — phải sửa); review bảo mật |
| Chi phí trial model vượt ngân sách | Trung bình | Owner chốt hạn mức trước; dùng stand-in trước; báo cáo từng lần; dừng khi hết hạn mức (bài học trial DeepAgent: 5M token bị chạm trong ~5 phút, thực dùng ~2,15M) |
| Marketplace folder độc hại | Trung bình | Chỉ add, chưa chạy; nêu file lạ; giới hạn; docs; người duyệt đọc |

#### Ước lượng [assumption]

| Hạng mục | pw |
| --- | --- |
| add-sources P0: rounds+RSS+folder, tray, reader, quote-check, budget, page, docs (≈17–19 task) | 3.5–5.0 |
| Built-in admin + researcher: template, first setup, admin folder-in-step, trial | 2.0–3.0 (+ chi phí model) |
| run-another-harness đóng nốt | 0.2–0.4 |
| add-second-secret (design + server + web + tests + docs) | 1.5–2.5 |
| add-from-a-marketplace | 1.5–2.5 |
| Onboarding chọn lọc (real run + 5 người thử + sửa blocker) | 1.0–2.0 |
| Brand switch engineering + alias + data compat + desktop | 2.0–3.0 |
| Ký/notarize Mac app + CLI + hướng dẫn cài | 1.0–2.0 (+ phí Apple) |
| **Tổng** | **12.7–20.4 pw** |

**Capacity 5 makers × 2.5 tuần = 12.5 pw** (6 makers = 15 pw). Kết luận: 0.6 chỉ vừa nếu cắt onboarding xuống mức tối thiểu, marketplace ở mức "đủ dùng", ký/notarize có thể lùi sang đầu 0.7 cho public beta, **và** đội có 6 makers hoặc bắt đầu nhánh 0.6 từ 01–04/01. Đề xuất: chốt **P0 cứng** = add-sources (folder/RSS/reader/quote) + admin/researcher + second secret + brand switch; **P1** = marketplace trọn vẹn, onboarding 5 người, ký/notarize (làm trước 0.7), private source. Ghi rõ phần nào P1 trong CHANGELOG/beta notes nếu lùi.

#### Definition of Done (0.6)

- [ ] Gate 0.6 mục 1–5 đạt; real connector E2E + real-agent E2E có bằng chứng; Quality 8/10; không P0.
- [ ] `add-sources` P0 tasks + `offer-built-in-agents` admin/researcher + `run-another-harness` + `add-second-secret` + `add-from-a-marketplace` (nếu P0) xong, `verification.md` đầy đủ; change nào chưa xong không được viết là "đã ship".
- [ ] `CHANGELOG` 0.6, `docs/sources.md`, `docs/start.md`, `docs/agent-team.md`, `docs/limits.md`, `SECURITY.md`, glossary; "Not proven"/"Not tested" đúng.
- [ ] Brand switch checklist: tên/URL/package/desktop/docs/alias; store 0.4 mở được; legal/domain xác nhận; publish package chỉ khi owner nói.
- [ ] Private beta notes: cái gì chạy (folder/RSS, admin/researcher), cái gì chưa (writer/builder, Git/REST/Claude sessions, mandate cho source, walls, encryption), cách sao lưu/nâng cấp, chi phí model; danh sách 10 design partner (GTM).
- [ ] Tag `v0.6.0`, draft release, thử cài trên máy sạch (macOS), backup/restore.

---

### 3.3 0.7 — Agent teams at work (01/02/2027, public beta)

#### Mục tiêu, gate, phạm vi

**Mục tiêu:** "A team, not a chatbot." Một job bắt đầu bằng message có file/folder; agent viết plan dưới task, người sửa và say yes đúng version, các bước thành task; agent nào phù hợp thì nhận, hand over qua task; người đọc toàn bộ cuộc nói chuyện với agent/team ở một chỗ; playbook chạy trong scope và có trang trong app; mandate có check thật (tool/judge), trial và đề xuất sau 20 approval; writer/builder template; source mandate (P1). Public beta cần cài đặt dễ, app đã ký, tài liệu công khai, real agent E2E.

**Gate 0.7:**

1. `offer-built-in-agents` hoàn tất: writer + builder trial đạt bar (≥4/5, không kém Claude Code 2 task), admin/researcher giữ bar; owner duyệt chi phí; nếu một template trượt, template đó không ra public beta.
2. **Plan-before-work E2E:** job có file/folder → plan page → người sửa/comment → yes đúng version → tasks; đổi plan cần yes mới; 100 file hỗn hợp có lỗi cài sẵn + 20 câu hỏi: đạt ≥18/20, nếu không thì không ship tính năng space-from-files (theo task 3.4).
3. **Conversation:** một hộp từ mọi nơi; một conversation cho mỗi agent/team với một người; question/job/answer/no reason đều thấy; search; quyền đúng (không lộ trang không được đọc); walk bàn phím; hai người.
4. **Playbooks:** trang app (tất cả/một playbook/một run/form), scope page, kit; trial thật (nếu làm); yes chỉ tiếng Anh/max 20 bước được ghi rõ.
5. **Mandates:** checks qua tool + judge (stand-in + trial thật 100 thay đổi/20 lỗi cài sẵn, owner duyệt chi phí); offer sau 20 approval; accepted ≠ approved; undo; source mandate nếu kịp (P1).
6. **Public beta readiness:** app/CLI ký + notarize, cài trên máy sạch, `start` chạy thật với Claude Code và `dsh`; Quality 8/10; không P0; tài liệu công khai; 5 team pilot (GTM) và 3 case study (GTM, không phải gate kỹ thuật).

**Trong phạm vi:** `offer-built-in-agents` writer/builder + hoàn tất; `plan-before-the-work`; `talk-to-agents-anywhere`; `run-playbooks` (app/scope/kit, events P1); `accept-by-mandate` (hoàn tất); `add-team-kits` (đo skill/wiki); source mandate P1; ký/notarize + `start-with-one-line` 3.x/4.x chọn lọc; marketplace real-model round; data-to-report kit P1.

**Ngoài phạm vi:** scripts/apps/share-plugins (0.8); Git/REST/Claude sessions (0.8); walls/encryption/SSO (0.9); cloud; agent-to-agent chat; chat giữa người với người không có page.

#### Epics, user stories và acceptance criteria

**E0.7.1 — Writer & builder: agent team đủ vai**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Tôi lấy `writer` và `builder` như `admin`/`researcher`.** | Hai template có handbook + `agent.toml`; một press; đọc và yes; chạy `dsh` mặc định hoặc cửa sổ riêng; không ảnh hưởng agent đã có; `offer-built-in-agents` đóng toàn bộ task, gồm 2.5 (chọn hai harness sau drawing owner duyệt — nếu chưa duyệt thì ghi rõ chỉ một harness) và docs/limits. |
| **S2. `admin` giao việc cho `builder` và nhận kết quả.** | Chuỗi 3.4: `admin` (custom harness của owner) giao task cho `agents/builder` (`dsh`), `builder` làm và hand-in, `admin` đọc kết quả; stand-in trước, model thật trong hạn mức; transcript vào verification. |
| **S3. Trial writer/builder đạt bar.** | 5 task/template viết trước; chạy `dsh` + Claude Code; owner duyệt chi phí; <4/5 hoặc kém ≥2 → không ra beta; số vào verification. |

**E0.7.2 — Plan before the work**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Việc lớn bắt đầu bằng một message có file/folder, không chọn agent.** | Hộp "Hand over" nhận file/folder (kéo thả/dán/nút), một dòng cho folder, nói rõ cái gì sẽ được đọc trước khi gửi; một job là task có page; không cần chọn agent; người sửa được giới hạn/không có file cũng chạy như 0.6. |
| **S2. Plan là page dưới task; người sửa và say yes đúng version; yes mở đúng các bước.** | Plan là page (comment, gõ, sửa được như mọi page, không editor thứ hai); `job begin --plan`/`plan give/change/answer`; yes ghi version + "Writes/After/Needs/Not by/New agent" như 0.4; yes **không** thay yes cho từng page; đổi plan cần yes mới, việc đã làm giữ nguyên; bước thiếu nơi ghi thì mặc định page job + dưới; tối đa 100 bước; agent không tự mở rộng quyền ngoài plan (nếu cần → hỏi người). |
| **S3. Cả team quyết ai làm; người không phải quan tâm.** | Agent nhận việc trong handbook của nó, hand over phần còn lại, hỏi agent khác qua `assign`/`hand-over` (không chat agent-agent); người thấy ai làm gì trong page/task/outcome; agent bị từ chối vì ngoài scope thì nói rõ. |
| **S4. Space from files: 100 file hỗn hợp.** | `admin` nhìn một folder không cần model: kinds, file trùng, scan, tên giống private; đọc chữ PDF bằng PDF.js kèm số trang; đề xuất pages/agents, nêu cái mâu thuẫn/trùng, không tự quyết; trial 100 file có lỗi cài sẵn + 20 câu hỏi: ≥18/20 mới ship; lỗi/scan thì giữ file và nói rõ, không bịa; file và model khác: quyền đọc file do server kiểm theo key (test `files_and_another_model`); docs/start bắt đầu bằng folder file. |

**E0.7.3 — Talk to agents anywhere**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Một hộp từ mọi nơi, "this" nói rõ trước khi gửi.** | `H` hoặc nút mở hộp; viết trước, chọn agent/team sau; câu hỏi hoặc job; "this" suy từ nơi đang đứng và được hiện trước khi gửi (một hàm, test từng dòng bảng); question không có page; `H` trên task giao việc cho người/agent; reply không tên thì tiếp người/agent nói cuối, bỏ tên được. |
| **S2. Mỗi agent/team có một conversation với một người, không mất lời nào.** | `GET /v1/conversation` trả threads, messages, tasks, reviews của một agent/team và một người; tab Conversation ở page agent; câu trả lời mới là số ở Agents; tìm được; quay lại message cũ hơn 100 mới nhất; message **là** comment/task hiện có (không store mới, chỉ thêm một giá trị nhỏ "đã đọc đến đâu" cho mỗi người); agent không nhắn agent; không có chat giữa người-người không page; "những gì agent nhớ" viết một dòng nơi người viết. |
| **S3. Quyền không bị lách qua conversation.** | Trang không được đọc: agent/tra hỏi không thấy, không nhận words của page; `question_ask`, inbox, claim, renew đều hỏi `sees`; người hỏi thấy vì sao câu hỏi chờ nếu page bị đóng sau đó; test hai người, một người không đọc được một page; walk chỉ bàn phím; tài liệu `docs/comments.md`, `docs/for-agents.md`, glossary "Conversation". |
| **S4 (P1). Team như một kind: agents + lead.** | Kind "Team" có agents + lead từ version đã duyệt; hỏi cả team một thread, giao job cho lead; conversation của team; walk + docs. Nếu lùi: ghi "chưa có team kind" trong limits. |

**E0.7.4 — Playbooks trong app, scope page, kit**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Tôi thấy và chạy playbook trong app.** | Trang tất cả playbook, một playbook + một run, form bắt đầu run, form sửa playbook (theo drawing đã duyệt); cùng nội dung dạng text cho agent; walk browser: propose, approve, start, no, yes, skip, stop; 375px + keyboard. |
| **S2. Scope có page: mục tiêu, artifact, run, agent quản lý.** | `_scope` + page scope; task của lead với hai giới hạn; walk + breaks on purpose; scope rules vẫn như 0.4 (agent không rời scope). |
| **S3. Kit "Win a customer" và "Develop a feature".** | Kit chạy hết với stand-in; một run mỗi playbook với agent thật (nếu owner duyệt chi phí; nếu không, ghi rõ); trial: so cùng mục tiêu có playbook vs cùng chữ trong một tài liệu chung, đếm bước bị bỏ, artifact được duyệt, token — luật + chi phí owner duyệt trước; kết quả vào decision. |
| **S4 (P1, có thể 0.8). Event tự bắt đầu run.** | `starts` một run cho một event; hai loại stop; ví dụ CI + giờ; chỉ rõ quyền nào code host mới cưỡng chế được; events đến cùng lúc được xử lý theo luật 0.4. |

**E0.7.5 — Mandates with checks, trial, and offers**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Check có thật: tool của bundle, judge là agent khác.** | Check là câu hỏi tới tool của bundle đã duyệt, có giới hạn thời gian; judge là agent khác trả `yes/no/unsure` + lý do (test stand-in); người không phải judge việc của chính mình; "doubt" không tính là yes; lỗi/timeout của check → chờ người, không tự nhận; mọi thứ vẫn "accepted under the mandate `NAME`", không bao giờ "approved". |
| **S2. Trial 100 thay đổi, 20 có lỗi cài sẵn.** | So sánh rules-only, rules+judge, người; đếm cái gì lọt/cái gì bị chặn oan; owner duyệt luật + chi phí trước; kết quả vào verification kể cả xấu; nếu trial đáng lo, giới hạn mandate/không bật mặc định. |
| **S3. Hệ thống đề xuất mandate sau 20 approval.** | Sau 20 thay đổi cùng loại được duyệt mà không sửa, hệ thống đề xuất mandate cho phần còn lại; người vẫn là người tạo/duyệt; không tự bật; không áp dụng cho thứ có quyền lực (mandate, bundle, source, key, handbook…). |
| **S4. Source mandate (P1): một yes cho nguồn + fact, người chỉ thấy ngoại lệ.** | `[mandate]` trong `source.toml`; `source` + fact qua check trong **một** commit; ngoại lệ vào Today; `mandate undo` lấy lại mọi thứ từ một ngày; trial 100 fact: nếu >3/100 sai thì mỗi fact của reader đó chờ người (bar trong design); nếu chưa làm: mọi fact nguồn vẫn chờ người, ghi rõ trong limits; docs/mandates + glossary. |

**E0.7.6 — Public beta readiness**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Cài và bắt đầu bằng một dòng, với app ký.** | `kepcove start`, `start-with-one-line` 3.x/4.x phần owner chọn (real run Claude Code/Codex; `runner install/remove` 3 HĐH nếu làm; page Runners nếu làm); Mac app + CLI ký/notarize; 5 người chưa từng thấy cài + có kết quả đầu tiên; fix mọi blocker; hướng dẫn công khai; `docs/limits.md` công khai, không claim ngoài bằng chứng. |
| **S2. Marketplace + Claude Code package dùng được.** | Marketplace real-model round (owner duyệt chi phí); skill/package đo với fresh agents (`add-team-kits` 2.1); data-to-report kit nếu làm (P1) có test; gói cài `packages/claude-code` chạy được từ folder. |

#### Thay đổi API/CLI/MCP/data model (0.7, mức thiết kế)

| Bề mặt | Thay đổi dự kiến | Tương thích |
| --- | --- | --- |
| CLI | `job begin --plan`, `plan give/change/answer` (đã có từ 0.3, mở rộng theo plan-before-work); `playbook` (list/show/start/skip/stop, thêm event nếu làm); `mandate` mở rộng (check/judge/trial/offer); `source` mandate; `conversation` nếu có (hoặc chỉ app + HTTP) | Lệnh cũ giữ nghĩa; flag mới thêm |
| HTTP `/v1` | `GET /v1/conversation` (threads, messages, tasks, reviews; phân trang 100 mới nhất + way back; hai người); route playbook/scope page/run; route mandate checks; route source mandate; `GET /v1/conversation` phải giữ quyền reader | Route mới; request cũ không đổi; nếu thêm field bắt buộc vào request cũ → bump `PROTOCOL` (kỳ vọng vẫn 1 ở 0.7, chốt khi implement) |
| MCP | `playbook` mở rộng (event/scope); `hold`/`answer` cho plan; không thêm tool nếu mô tả vượt 10.000 ký tự; conversation đọc qua tool nào do lead chốt (đề xuất: `inbox`/`read` trả kèm, không thêm tool mới trừ khi cần) | Tool cũ giữ tên; field mới trong answer OK |
| Data model | `task` thêm field plan (optional — đã có 1.1); plan là page; `_scope` + page scope; `_run`/`_steps` đã có; `[mandate].check` + judge; `source.toml [mandate]`; "đã đọc đến đâu" per person; **không đổi format store**; thêm reserved name → cập nhật `reserved.rs`, `docs/limits.md`, glossary | Chương trình cũ đọc dữ liệu mới nhưng không ghi được reserved mới → nói update; protocol giữ 1 nếu không có field bắt buộc mới trong request cũ |
| App | Trang conversation, playbook/run/scope, plan dưới task, form start/skip/stop, trang Runners (nếu làm), Marketplace/onboarding | Không đổi URL cũ; tài liệu `docs/server.md`/`openapi.json` cập nhật |

#### Phụ thuộc

- `plan-before-the-work` đợi `write-documents-like-artifacts` 2.3/2.4 (địa chỉ byte + chọn file trong browser) và một runtime `admin` chạy E2E (0.6); PDF.js đã được owner đồng ý 29/12/2026. Nếu 0.6 trượt, 0.7 có nguy cơ trượt theo.
- `talk-to-agents-anywhere` cần `use-by-keyboard` (đã có box/search task), threads (đã có), kinds (đã có); part 0 đã xong 0.4; phần còn lại phụ thuộc quyền `sees` (0.2/0.3 đã có; walls đầy đủ ở 0.9).
- `run-playbooks` phụ thuộc `accept-by-mandate` cho "rule with action" (nếu làm) và `follow-a-page` (đã có); event cần `run-plugin-bundles` (đã có).
- `accept-by-mandate` checks cần `run-plugin-bundles` (đã có), `run-scripts-in-a-box` cho check trong box (0.8; 0.7 dùng tool/judge).
- `offer-built-in-agents` writer/builder cần `dsh` ổn định từ 0.6 và owner duyệt drawing 2.5.
- `add-sources` source mandate cần `accept-by-mandate` 1–2 + `add-sources` P0.
- Public beta readiness cần ký/notarize (0.6 hoặc đầu 0.7) + `start-with-one-line` + marketplace.

#### Security/threat model (0.7)

| Bề mặt | Mối đe doạ | Kiểm soát | Còn mở |
| --- | --- | --- | --- |
| Plan/yes | Agent mở rộng quyền bằng plan mơ hồ; yes plan bị hiểu là yes page; đổi plan sau khi đã làm | Plan là page, người sửa; yes ghi version + luật Writes/After/Needs/Not by/New agent; yes plan không phải yes page; đổi plan cần yes mới; việc đã làm giữ; "cost/time" trong plan chỉ là chữ, server không bảo đảm | Plan viết sai ý người nhưng người vẫn yes; agent làm ngoài plan nếu có quyền ghi; eval cần đo |
| Multi-agent | Agent A giao cho agent B việc ngoài quyền; B đọc dữ liệu A không thấy; handoff chain vô hạn | Chỉ qua task/hand-over/assign có kiểm quyền; không agent-agent message; scope + roles; lock; claim giới hạn; 0.7 chưa có walls nên mọi thứ trong space vẫn mở (không bán "private"); cấm A2A chat | Agent cùng key = cùng tên; B có thể làm ngoài scope nếu key rộng; task làm hai lần khi claim hết hạn |
| Conversation | Lộ nội dung trang đóng; đọc message không thuộc quyền; cost lưu trữ lớn | `sees` cho question/inbox/claim/renew; conversation chỉ là view của comment/task hiện có, không store mới; trả lời không tạo quyền mới; test hai người | Trước 0.9 chưa có walls: `sys/today/` và messages vẫn đọc được bằng key khác — nói rõ; `GET /v1/conversation` phải kiểm quyền khi walls tới |
| Mandate checks/judge | Judge thiên vị/được lợi; check lỗi thành yes; mandate mở rộng quyền; doc gọi accepted là approved | Author không được judge; doubt/timeout → chờ người; six breaks on purpose; accepted ≠ approved; mandate không áp cho mandate/bundle/source/key/handbook; undo; stop khi người giao mất quyền; trial đo | Check quá tay (bỏ sót việc đúng) hoặc quá lỏng; chi phí judge; check không thấy bối cảnh xa; "moves-at-most" có thể bị chơi qua nhiều bước nhỏ |
| Source mandate | Reader kém + mandate tự nhận fact sai; hậu quả khó lần | Bar ≤3/100 sai; trial; undo theo ngày; ngoại lệ vào Today; `sends_to`; tắt mandate được | Fact đã accepted có thể đã lan sang page/agent trước khi undo; không xoá được fact, chỉ sửa/đánh wrong |
| Public beta bề mặt | Agent thật gửi dữ liệu ra model; token vượt hạn mức; hướng dẫn cài độc hại | Giới hạn token/ngày; consent; `runner check`; tài liệu rõ cái gì rời máy; ký app; không claim "tự chủ" | Agent chạy như user; model provider; dữ liệu trong runner log 14 ngày |

#### Test & verification (0.7)

- `cargo xtask verify`; walk browser mới (conversation, playbook, plan/yes, 375px + keyboard); tests theo task của 5 change; breaks on purpose; `evals/speed` không chậm hơn.
- **Real-agent E2E:** `admin` → `builder`/`writer` (dsh) với stand-in trước, model thật trong hạn mức; plan-from-files trial 100 file/20 câu; mandate trial 100/20; playbook real run; source mandate trial (nếu làm); tất cả có owner duyệt chi phí trước.
- **Quality 8/10** trên journey 1–8 (đặc biệt 4, 8: team, around-the-clock), kể cả abuse: 2 writer một fact, kill giữa write, file read-only, source chứa lệnh, note khổng lồ, tên lạ, ngày sai, clock lùi.
- **Tài liệu:** `docs/tasks.md`, `docs/repeated-work.md`, `docs/comments.md`, `docs/mandates.md`, `docs/for-agents.md`, `docs/limits.md`, glossary; `docs/openapi.json`.

#### Migration & tương thích (0.7)

Không đổi format store. Thêm field optional (`plan`), page/scope/value mới; chương trình 0.6 đọc dữ liệu mới; nếu thêm field bắt buộc trong request cũ phải bump protocol; nếu không, protocol vẫn 1. Mandate/source mandate dùng giá trị mới dưới `sys/`; chương trình cũ ghi sẽ bị từ chối (đúng luật). Public beta yêu cầu sao lưu trước khi nâng cấp. Không có đường lùi tự động ngoài backup.

#### Rủi ro (0.7)

| Rủi ro | Mức | Giảm thiểu / kill |
| --- | --- | --- |
| Multi-agent thất bại nhiều, agent sửa sai, chi phí token cao | Cao | Trial 5 task/template; plan/yes; mandate giới hạn; budget; eval; không hứa "autonomous company"; người duyệt cuối |
| Plan/space-from-files <18/20 | Trung bình | Không ship tính năng đó; chỉ dùng brief/single-page; ghi số xấu |
| Talk-to-agents lộ dữ liệu/khó dùng | Trung bình | `sees`; test hai người; walk bàn phím; không store mới; giới hạn "trước 0.9 mọi thứ trong space mở" |
| Playbook/mandate tạo cảm giác "đã duyệt" | Cao | accepted ≠ approved; breaks; today ngoại lệ; docs; trial |
| 0.7 trượt vì 0.6 trượt | Cao | Buffer; cắt P1 (team kind, events, real-agent playbook, data-to-report kit); dời public beta nếu Quality <8 hoặc real E2E chưa có |
| Ký/notarize/Apple chậm | Trung bình | Làm từ 0.6; nếu chưa ký, public beta chỉ phát hành qua kênh nội bộ (không gọi public) |

#### Ước lượng [assumption]

| Hạng mục | pw |
| --- | --- |
| Writer/builder templates + trials + hoàn tất built-in | 1.5–2.0 (+ chi phí model) |
| plan-before-the-work (12 task + trial 100 file/20 câu) | 2.5–3.5 |
| talk-to-agents-anywhere (23 task, trừ 3 đã xong) | 2.5–3.5 |
| run-playbooks (12 task + app + kit + trial) | 2.0–3.0 |
| accept-by-mandate (8 task + trial 100/20) | 2.0–3.0 |
| add-team-kits (đo skill/wiki + sửa) | 0.5–1.0 |
| Source mandate (P1) | 0.5–1.0 |
| Onboarding/marketplace/signing còn lại | 1.0–2.0 |
| **Tổng** | **12.5–17.0 pw** |

**Capacity 5 makers × 2 tuần = 10 pw** (6 makers = 12 pw). Kết luận: 0.7 vượt capacity khoảng 25–70%. Đề xuất: **P0** = plan (core) + conversation (core) + playbooks (app/scope/kit, không events) + mandates (checks/judge/trial/offer) + writer/builder trial; **P1** = team kind, playbook events, real-agent playbook run, data-to-report kit, source mandate, hai-harness choice, runner install; **cắt/dời** các P1 sang 0.8 nếu cần, hoặc tăng lên 6 makers từ 0.7. Không cắt trial/real-agent E2E/Quality.

#### Definition of Done (0.7)

- [ ] Gate 0.7 mục 1–6 đạt; writer/builder trial + real-agent E2E + plan/mandate/playbook/source trials (nếu làm) có record; Quality 8/10; không P0.
- [ ] `offer-built-in-agents`, `plan-before-the-work`, `talk-to-agents-anywhere`, `run-playbooks`, `accept-by-mandate`, `add-team-kits` xong phần P0, `verification.md` đầy đủ; phần lùi ghi rõ trong limits/changelog.
- [ ] Tài liệu công khai + `docs/limits.md` + glossary; `docs/openapi.json`; `CHANGELOG` 0.7.
- [ ] Public beta checklist: app/CLI đã ký, cài máy sạch, `start` thật, Marketplace + Claude Code package, 5 team pilot kế hoạch (GTM), beta notes không overclaim.
- [ ] Tag `v0.7.0`, draft release, backup/restore, upgrade 0.6 → 0.7.

### 3.4 0.8 — Apps, plugins & collaboration (15/02/2027 hoặc 22/02 theo D8, team beta)

#### Mục tiêu, gate, phạm vi

**Mục tiêu:** "Turn knowledge into tools." Script nhỏ chạy trong box an toàn (không file/mạng/clock/store/key); logic/check/action/app dùng cùng box; plugin chứa được agent/tool/connector/mandate/kind/view/playbook/script/app và chia sẻ qua folder/Git; nguồn mở rộng Git, REST, Claude sessions; search/index ổn định (nếu giữ ở 0.8); đo tốc độ + test agent thứ ba; audit/cost visibility; team beta bắt đầu thu tiền nếu owner duyệt mô hình.

**Gate 0.8:**

1. **Script box an toàn:** `crates/script` + `crates/script-inside` xanh trên macOS/Linux/Windows; mọi attack trong task 2.6 bị chặn (thoát box, vòng lặp vô hạn trong built-in, bộ nhớ, nesting sâu, answer khổng lồ, dấu vết space khác); engine được owner chọn sau trial 1.2/1.4; `box.wasm` build lại trên CI giống nhau; scripts cases chạy trước yes; breaks-on-purpose 7.2.
2. **Apps:** 3 trong 5 app trên giấy làm được từ một câu; action một lần, toàn bộ, đúng người bấm, undo, ≤20 page/lần; attack 1.7 (người không viết không đổi được quá quyền; không lừa được người bấm); test 1.10 chia app sang space khác; walk apps.
3. **Share plugins:** 5 người/agent chưa từng thấy Kepcove làm plugin trong 1 giờ, ≥4/5 đạt; 10 plugin độc hại không làm được quá mức đã khai báo (dưới mức "your own risk"); update xin lại quyền khi thêm quyền; remove không xoá page người dùng; **directory công khai chỉ với lời owner**.
4. **Sources mở rộng:** Git (commit là item, history rewrite → `gone`), REST (cursor, answer quá lớn), Claude sessions (message; nguồn riêng tư chỉ space một người; dừng khi có người thứ hai); source mandate nếu chưa làm ở 0.7; real E2E mỗi connector.
5. **Search/index/tree:** nếu giữ theo ngày: tree bước 1–4 xong gate A; SQLite 4, vault 2, protocol 2; links back + stale chains + news; `find` MCP/HTTP thống nhất; `map` có sources; actions idempotent; **nếu chuyển sang 0.9**: 0.8 không bump format, gate 0.8 không phụ thuộc tree.
6. **Đo lường & chi phí:** `evals/speed` compare mọi bước kiến trúc; test thứ ba chạy đủ 10 seed với 2 arm **chỉ khi owner đọc RULES-3 + chi phí và đồng ý**; kết quả vào `RESULTS-3.md`, kể cả xấu; audit/cost: token theo agent/space/task hiện cho người dùng, không telemetry, không markup.
7. **Chất lượng & thương mại:** Quality 8/10; không P0; `cargo xtask verify`; walk; tài liệu; team beta notes; billing/entitlement chỉ làm nếu owner duyệt (§4.2, §7 D7).

**Trong phạm vi (đề xuất Phương án B — xem §5.3):** `run-scripts-in-a-box` P0; `build-apps-in-a-space` P0; `share-plugins` (folder/Git, add/update/remove, new/try/check; directory P1); `add-sources` phần còn lại (Git/REST/Claude sessions + source mandate nếu chưa xong); `measure-every-step`; audit/cost visibility (proposal mới); `describe-one-interface`/`save-the-index`/`find-and-explore`/`keep-one-tree` nếu owner chọn Phương án A (giữ ngày) hoặc chuyển sang 0.9.

**Ngoài phạm vi:** walls/encryption/SSO (0.9); Postgres/S3 (0.9+ nếu duyệt); multi-tenant cloud; app store/payment cho plugin; Notion parity; vector DB; mobile full app; SAML/SCIM.

#### Epics, user stories và acceptance criteria

**E0.8.1 — Scripts in a box (P0)**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Script chạy trong box không chạm được gì.** | JavaScript (owner chọn 28/12/2026); engine chạy trong WebAssembly; 4 lớp: ngôn ngữ không file/mạng/clock/chance/eval; WebAssembly tách bộ nhớ; process riêng không mở store/key, một space một lúc; box mới cho mỗi call; giới hạn ngoài script: 64 MB, 1 s trong câu hỏi/10 s tự chạy, input 10 MB/output 1 MB, nửa số core và ≤2/space, share 10 phút/ngày/space; vượt giới hạn kết thúc sạch, không ảnh hưởng space khác. |
| **S2. Một shape vào/ra dùng ở nhiều nơi.** | `crates/script` (ngoài box) + `crates/script-inside` (trong box, dùng `crates/core`); đăng ký boundary + license trong `deny.toml`; script dùng được cho: query, check của mandate, cleaning item nguồn, extraction item có form cố định, tool của bundle (`box = "x.js"` thay `run`), start playbook/trigger; không cần runner/`runner.toml` cho tool có `box`; script decide cần yes; tool/box có cases chạy trước yes. |
| **S3. Thư viện nhỏ do mình giữ, có test như sản phẩm.** | `box:number`, `box:text`, `box:read`, `box:facts` (+ `date`/`rows`/`agree` chỉ khi có hai script thật cần); function nào cũng có mô tả + cases + ví dụ, `cargo xtask check` kiểm; bản Python thứ hai để đối chiếu số với `crates/core`; `factkeep script new/try/test/help/made-by`; guide/help từ một nguồn. |
| **S4. Truy vấn rẻ nhất trước.** | `query` có `--order` (hoặc tự chọn): kept answer → view/scope/rights → điều kiện dựng sẵn (`Condition`, không có ngôn ngữ thứ hai) → chỉ field cần → count/sum/min/max → box theo phần → script runner → agent; điều kiện chỉ dời trước script nếu không đổi kết quả; `each=true` cho phép giữ từng phần/stop sớm; kept answer cho cùng input; một câu hỏi đến cùng lúc dùng chung run; 1.000 query invented so với thứ tự viết tay. |
| **S5. Script được viết và trông coi như code của space.** | `[scripts.NAME]` trong `plugin.toml` có `updates`, cases (kể cả case nêu fact); cases chạy khi hand-in với quyền người gọi; so với version approved cuối; planted mistake ≤50/version; agent thứ hai cho script decide; page chờ duyệt: rules, cases, diff, rồi code (owner duyệt drawing trước); copy sang space khác và qua folder rồi về; trial agents mending 10 script (owner duyệt chi phí); breaks: không giới hạn bước/bộ nhớ, box dùng hai lần, kept answer space khác, điều kiện dời khi không được, check lỗi tính là yes, case bị bỏ không thấy, diff tính từ lần update trước, update mở rộng `needs`. |

**E0.8.2 — Apps, actions, logic in a space (P0)**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Logic nhỏ trong view/kind check.** | `logic/`+ cases; logic chạy trong box; check của kind dùng `logic = "name"` thay `holds`; nếu script lỗi/timeout, giá trị **không** bị từ chối (có hint), tránh script hỏng chặn cả team; điều kiện/sum/formula ở lại trong Factkeep. |
| **S2. Action là một thay đổi có tên, làm đúng người bấm.** | Action mô tả trước bằng dữ liệu cái nó được đổi; script tính value chứ không chọn page/property; action là thay đổi thường của người bấm (cùng quyền, giới hạn, policy, history, ghi "with Seed counter"); giữ theo màn hình (nếu Stock đổi giữa chừng thì tính lại nếu luật còn đúng, else nói rõ); bấm hai lần làm một lần; all-or-nothing (Stock + Sale một commit); undo khi chưa ai đổi cùng chỗ (version mới); ≤20 page/lần; chỉ người bấm mới bắt đầu (view mở không tự làm); agent làm cùng action qua cửa của nó. |
| **S3. Rule có thể làm action, trong mandate.** | Rule nêu action của space nếu mandate bao; giới hạn/stop/Today theo mandate; không mandate → rule chỉ tạo task có action sẵn để bấm; rule vẫn không gọi rule; ≤50 thay đổi từ một nguyên nhân. |
| **S4. App là view nhiều màn, mở riêng được.** | `app` có address riêng, tên trên điện thoại, đường về; dùng login/quyền/history/data của space; không tự giữ gì (muốn nhớ thì dùng page/kind); 5 app trên giấy (seed counter, duyệt chi, CRM nhỏ, xếp ca, kiểm kho trên điện thoại): nếu <3 làm được thì **dừng** và xem thiếu look nào; trial agent build 5 app từ một câu (owner duyệt chi phí); test chia app sang space khác; attack 1.7. |

**E0.8.3 — Share plugins**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Một plugin chứa được mọi thứ, thêm từ folder hoặc Git.** | Một form duy nhất: folder có `plugin.toml` + folder space-as-code; chứa agent/tool/connector/mandate/kind/view/playbook (+ scripts/apps khi có); `factkeep plugin add ADDRESS` / nút trong app; không cần account/server của ta; trước yes người đọc rõ: nó mang gì, đọc gì, đổi được gì, gửi đi đâu, phần nào chạy như chương trình trên máy; phần chạy chương trình phải nói rõ "không cưỡng chế được hoàn toàn" và **tắt** đến khi người bật; không có gì chạy trước yes. |
| **S2. Update không tự đến; remove không phá page người dùng.** | Update hiện cái mới, đặc biệt quyền mới, và hỏi lại; take out để page người dùng nguyên; `plugin new/try/check` cho ví dụ chạy được, thử trong space vứt đi, nói cái gì sai; agent làm được cả ba; `plugin add` từ Git có kiểm tra kích thước/licence/cấu trúc. |
| **S3. Directory là một danh sách Git công khai, công khai chỉ khi owner nói.** | Danh sách là repo Git; ai cũng đề xuất entry, copy hoặc trỏ space tới list riêng (ví dụ list nội bộ công ty); **chưa public** cho tới khi owner nói; 5 người/agent mới làm plugin trong 1 giờ (≥4/5); 10 plugin độc hại không vượt khai báo; 5 ready spaces (`ready-spaces.md`) dùng thử mỗi cái một tuần; Notion export/CSV làm plugin; không có payment/stars/reviews/usage count. |

**E0.8.4 — Nguồn mở rộng: Git, REST, Claude sessions**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Git là nguồn, không phải nơi copy code.** | `git` connector: item = commit (message, author, tên file); bookmark = commit cuối mỗi branch; `gone` sau history rewrite; không copy code; feed lỗi/khổng lồ → backoff/giới hạn; test connect invented repo + rewritten history. |
| **S2. REST và folder-do-tool-khác-đổ-vào.** | `rest`: item = một object của list; cursor/date theo settings; answer quá lớn → nói rõ; `folder` + guide `rclone` cho drive; `gone` của folder khi file mất (không khi cả folder mất). |
| **S3. Claude sessions như nguồn riêng tư.** | `claude-sessions`: item = một message; bookmark = đọc tới đâu mỗi file; không đọc quá phần đã có; nguồn riêng tư chỉ chạy trong space một người, có người thứ hai → dừng; test trên session invented; "Stop and look" 2.4: connector thứ hai có cần đổi shape/runner không → kết quả vào verification; nếu cần special case → sửa shape trước phần reader; docs nêu rõ cái gì rời máy (nội dung session có thể tới model của reader). |
| **S4. Chia sẻ fact có nguồn từ nguồn riêng tư cho team (P1).** | Nếu làm: một câu/rule "nguồn giữ người đọc" (D-sources-in-surfaces-out) + change riêng; nếu chưa: nguồn riêng tư không chia sẻ được, ghi limits. |

**E0.8.5 — Search/index/tree + one interface (khuyến nghị chuyển sang 0.9; nếu giữ theo ngày thì đây là phạm vi)**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Cây dữ liệu: id bất biến, move một entry, trash cả nhánh, shortcut.** (keep-one-tree bước 1–4) | `Tree` thuần trong `contract`; id từ commit/time/address đầu; entry move/trash/shortcut; address suy từ entry; page chưa có chữ nhận version đầu khi có chữ đầu; link/comment/decision/view/favourite/scope theo id; `moves.rs`/`anew` bị thay; SQLite format 4 (migrate 2/3), vault `format = 2` khi move đầu, wire protocol 2; memory/sqlite/vault/remote pass conformance tree; kill ở mọi bước; move 10.000 trang trong một entry; gate A với 10.000 thế giới ngẫu nhiên; speed compare. **Chưa có walls/private ở bước này.** |
| **S2. Index là bản sao theo id; links back, stale chains, news.** (save-the-index) | `index.db` lines theo item; address là bản sao; entry+yes+upto một transaction; lists/search/trash/counts đi theo entry; page không chữ vẫn trong list, tìm bằng address; news một entry = một tin cho app và mọi program; `links`/`stale` reads; "Linked from" tối đa 20, có số, không page trong trash/không được đọc; bảng `says` dùng được cho `fit`; đo 1.000–100.000 page, memory, first answer, save/search/news; breaks 5.2; index xoá được, build lại cho cùng đáp án. |
| **S3. Một interface có mô tả, action idempotent.** (describe-one-interface) | Một bộ action có kiểu cho app/CLI/tools/program; 43 route `/api` cũ biến mất; đọc có thể hỏi rẻ "nothing changed"; action có số, gửi hai lần làm một lần; hai người sửa block khác nhau cùng được lưu, cùng block thì thấy cả hai; agent suggest trên page đã duyệt (approved words giữ tới khi người yes); list nào cũng nói complete/next/upto/unreadable; tên lạ trả nearest; description sinh từ Rust type cho OpenAPI + tools, check fail khi lệch; "places for people" (agent không chiếm hết chỗ). **Phụ thuộc:** `keep-identity` (23/25) và `describe-properties` (27/61) phải xong/archive trước. |
| **S4. Agent tìm và khám phá.** (find-and-explore 1–3) | Một search cho page + fact: words, filter place/type/property/source/writer/state, passage; mỗi hit nói approved hay chưa, stale hay không, nguồn nào, người/agent/connector viết; approved tách riêng khỏi feed; `map` có sources + last round; rules của claim/map đi qua view (3.6 chờ walls ở 0.9); search by meaning part 4 **tắt** trừ khi owner đổi Vision + test cho thấy words miss quá nhiều; không vector DB; SQLite vẫn là store. |

**E0.8.6 — Measure every step, cost visibility, team beta billing (nếu duyệt)**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Đo tốc độ và agent trước/sau từng bước.** | `evals/speed` có `run/compare/show` + selftest; `README.md`/results được commit; `crowd`/`first` có số; mỗi bước kiến trúc ghi compare; test thứ ba: 8 loại việc, 2 seed thử + 10 seed tính, 2 arm (Kepcove vs folder), luật RULES-3 + chi phí được owner đọc và đồng ý trước; `RESULTS-3.md` + raw, kể cả xấu; không đổi kết quả 2 test trước; không có ngưỡng CI bắt tốc độ (máy chia sẻ ồn). |
| **S2. Người dùng thấy token đã dùng, không bị tính thêm.** (proposal mới, tạm gọi `see-what-it-spent`) | Lưu token theo phiên/task/agent/space như fact bất biến (không phải số trong RAM như 0.4); trang agent/Today/space hiện hôm nay/tuần; giới hạn `tokens_per_day` vẫn ở `runner.toml`; **không** gửi telemetry ra ngoài; **không** tự quy đổi tiền (Factkeep biết token, không biết giá; bảng giá do người dùng nhập là tuỳ chọn); ghi rõ "calls fail count, có thể bị nhà cung cấp tính tiền"; không phải billing. |
| **S3 (chỉ nếu owner duyệt mô hình thu tiền). Team beta bắt đầu thu.** | Quyết định ở §7 D7: self-host paid license/support hay hosted/managed; nếu self-host license: cơ chế entitlement tối thiểu, không làm yếu open-source core, không gọi điện về; nếu hosted: xem §3.5.7; test mua/gia hạn/huỷ/hoá đơn; DPA/terms; không bán trước khi có tính năng (cloud/SSO/audit) tương ứng. |

#### Thay đổi API/CLI/MCP/data model (0.8, mức thiết kế)

| Bề mặt | Nếu Phương án B (tree sang 0.9) | Nếu Phương án A (tree ở 0.8) |
| --- | --- | --- |
| CLI | `factkeep script new/try/test/help/made-by`; `query --order`/script; `plugin new/try/check/add/update/remove`; `source` cho git/rest/claude-sessions; `cost`/`audit` (nếu có) | Thêm `mv`/trash/bring back/shortcut/grant-revoke với dry-run (tree 6.1); 24 địa chỉ cũ bị bỏ (describe-one-interface 4.3) |
| HTTP `/v1` | Route script/query/plugin/app/action; source connectors; cost; **PROTOCOL giữ 1** nếu không có field bắt buộc mới trong request cũ | **PROTOCOL 2**; action có số idempotent; ETag/complete/next; `/v1/find` thống nhất; route tree |
| MCP | `query` nhận script/`--order` trong giới hạn 10.000 ký tự; `playbook`/`find`/`map` mở rộng; `push`/`read` có thể thêm field **optional** | `find`/`map` theo index; `map`/rules qua view (3.6 ở 0.9); tool shapes sinh từ type |
| Data model | `[scripts.NAME]` + cases; `plugin.toml` mở rộng; logic/actions/apps; `sys/sources/` thêm item types; `_cost` (tên chốt khi proposal); reserved mới; **không đổi format** | **SQLite format 4, vault `format = 2`, wire protocol 2**; id/entry/tree; index lines theo item; `Changed`/`upto`; `sys/access` chuẩn bị cho 0.9 |
| Files | `box/` → `crates/script*`; `kits/sources` thêm connector; `kits/*` plugin mẫu | `openapi-2.json`; backup/index rebuild |

#### Phụ thuộc

- **Script box:** owner chọn engine (Wasmi/Wasmtime) sau trial 1.2/1.4; hai crate mới + boundary + `deny.toml`; license review; `box/` hiện có là trial (2/42 task). Rủi ro lớn nhất của 0.8 là engine/trial và hành vi sandbox trên 3 HĐH.
- **Apps:** cần box trong server (script box); `build-apps-in-a-space` 1.2 trùng với `run-scripts-in-a-box`; phụ thuộc `keep-a-space-as-code` (0.4) cho form plugin.
- **Share plugins:** cần form plugin + space-as-code (đã có 0.4); `share-plugins` 1.1 ready spaces đã xong; public directory cần lời owner; Git address cần mạng/credentials? chỉ fetch read-only, không secret.
- **Sources mở rộng:** cần add-sources P0 (0.6) và source mandate (0.7) cho phần S4; connectors là script Python trong `kits/sources`.
- **Nếu tree ở 0.8:** cần `keep-identity` (23/25) archive trước; **`describe-one-interface` cần `describe-properties` (27/61) và `keep-identity`** — hai change không nằm trong 18 trọng tâm, phải xong/archive trước hoặc chuyển cả cụm sang 0.9; `save-the-index` cần id của `keep-identity`; `find-and-explore` cần `describe-properties` + tree + index; `3.6` chờ walls (0.9).
- **Measure:** `evals/speed` đã có 11/17; test thứ ba cần owner duyệt RULES-3 + chi phí; `evals/swarm` đã có harness cũ (không được đổi kết quả cũ).
- **Cost visibility:** chưa có proposal; cần owner chốt scope (token vs tiền; nơi lưu; retention) trước khi viết proposal.
- **Billing (nếu duyệt):** phụ thuộc quyết định mô hình §7 D7; không chặn gate kỹ thuật 0.8.

#### Security/threat model (0.8)

| Bề mặt | Mối đe doạ | Kiểm soát | Còn mở |
| --- | --- | --- | --- |
| Script box | Thoát box; đọc store/key/space khác; vòng lặp vô hạn; bộ nhớ/nesting/answer khổng lồ; kênh thời gian; lỗi engine (QuickJS rquickjs RUSTSEC-2026-0709 đã nêu trong design) | 4 lớp (ngôn ngữ, WebAssembly, process riêng, box mới mỗi call); giới hạn ngoài script; attack tests 2.6; breaks 7.2; engine chọn sau trial; license/deny.toml; `box.wasm` build reproducible; không network/file/clock/eval | Flaw trong engine WebAssembly/QuickJS có thể phá process của box (không tới server); script decide sai vẫn cần yes/cases; side-channel qua thời gian/CPU; nếu box bị vượt, chuyển script về runner (`D-scripts-in-a-box`) |
| Apps/actions | Confused deputy; người không viết đổi được quá quyền; lừa người bấm; rule tự kích hoạt; undo xoá nhầm | Action mô tả trước bằng dữ liệu; chỉ người bấm; quyền người bấm; all-or-nothing; giữ màn hình; ≤20 page; undo version mới; rule only trong mandate; stop 1.7; case trước yes | Action phức tạp có thể khó đọc trước; script tính value sai; rule+mandate lạm dụng; 0.8 chưa có walls nên mọi người trong space thấy nhau |
| Share plugins (supply chain) | Plugin độc hại; update thêm quyền lặng lẽ; phần chạy chương trình không cưỡng chế được; Git address lừa; directory bị đầu độc | Trước yes đọc rõ quyền + "chạy như chương trình" được tắt; update hỏi lại; 10 plugin độc hại stop; "your own risk" nói thẳng; parts khai báo vs thực tế; `plugin check`; directory public chỉ khi owner duyệt; checks of directory repo | Phần chạy chương trình (script runner/agent) có quyền user khi bật; plugin Git fetch có thể bị thay nội dung giữa các lần; chưa có chữ ký nhà phát hành (1.0/after); người dùng bỏ qua cảnh báo |
| Sources Git/REST/Claude | Lộ session riêng tư; REST trả dữ liệu khổng lồ/độc hại; Git history rewrite gây stale sai; credentials trong settings | Private source chỉ space 1 người; `gone`/version/hash; quote check; secret check; `sends_to`; stop on second member; giới hạn kích thước/round; env cho connector không chứa login của reader | Nội dung session đi tới model nếu agent reader đọc; connector của bên thứ ba có thể lộ settings; tray 30 ngày trên máy runner; không xoá raw item khỏi tray sớm hơn |
| Cost ledger | Lộ dữ liệu dùng qua telemetry; sai số token thành tiền; lưu vô hạn | Không telemetry; chỉ token; không tự quy đổi tiền; giới hạn ngày; hash/signed entries; xoá theo retention (nếu có) | Nhà cung cấp model có thể tính tiền call lỗi; token không phải tiền; cost ledger cũng là dữ liệu nhạy cảm (ai đọc space thấy?) |
| Billing (nếu duyệt) | Thu tiền sai; lộ dữ liệu thanh toán; entitlement bị vượt | Payment provider ngoài (không giữ thẻ); entitlement kiểm ở server; không làm yếu open-source core; hoá đơn; huỷ rõ | Chưa có mô hình chốt; thuế/pháp lý; refund; chưa có SLA |

#### Test & verification (0.8)

- `cargo xtask verify`; walk browser mới (script page, app screens, plugin add, source pages, cost); tests theo task của scripts/apps/plugins/sources; attack tests script 2.6, app 1.7, plugin 2.1; breaks script 7.2; `cargo deny check`; `box.wasm` CI twice.
- **E2E thật:** conn Git/REST/Claude sessions (invented); 5 người/agent mới làm plugin (≥4/5); 5 app từ một câu (owner duyệt chi phí); agents mending 10 script (owner duyệt chi phí); trial 5 ready spaces.
- **Nếu tree ở 0.8:** 10.000 thế giới ngẫu nhiên; conformance 4 store; kill mọi bước; old SQLite/vault/copy; `walk` move/trash/restore; `evals/speed` 1.000–100.000 page; `evals/find` + `enterprise` bench; `evals/swarm` test thứ ba.
- **Quality 8/10** journey 1–8 + abuse; tài liệu `docs/scripts.md`, `docs/apps.md`, `docs/plugins.md`, `docs/sources.md`, `docs/limits.md`, glossary; `openapi-2.json` nếu protocol 2; changelog.

#### Migration & tương thích (0.8)

- **Phương án B (tree sang 0.9):** không đổi format; thêm reserved/route/CLI optional; protocol giữ 1; chương trình cũ đọc dữ liệu mới; ghi reserved mới bị từ chối → "update"; sao lưu trước khi nâng cấp; app/CLI ký cập nhật.
- **Phương án A (tree ở 0.8):** bump **SQLite 3 → 4**, **vault → `format = 2`** ở lần move đầu của trang có trang con, **wire → protocol 2**; `keep-identity` archive trước; migrate format 2/3 (mỗi row giữ nguyên), vault chưa từng move mở như cũ; chương trình cũ từ chối format mới với thông báo "update Kepcove"; `openapi-2.json` copy; backup **bắt buộc** trước update; test old/new program hai phía trên mọi store; copy/edge giữ id; folder sync sau move (rename = move) và walls (0.9); test 0.7→0.8 trên store mẫu + vault thật (copy) + server; rollback chỉ bằng backup. Đây là lý do kỹ thuật chính để **không** làm tree trong 2 tuần của 0.8 mà đặt vào cửa sổ 6 tuần của 0.9.

#### Rủi ro (0.8)

| Rủi ro | Mức | Giảm thiểu / kill |
| --- | --- | --- |
| 0.8 quá tải (26–36 pw so với 10–12 pw) | **Rất cao** | Phương án B (dời tree/interface/index sang 0.9); cắt P1 (directory công khai, 5 ready spaces, data-to-report, cost ledger thành MVP); tăng 6–7 makers; hoặc dời 0.8 |
| Script box không đủ an toàn/engine chậm | Cao | Trial 1.2/1.4 trước khi code sâu; chọn Wasmi nếu đạt, Wasmtime nếu không; nếu flaw thì chuyển về runner; không cho box chạm store/key |
| Plugin độc hại hoặc "mô tả ≠ thực tế" | Cao | Stop 10 plugin; phần chương trình tắt mặc định + nói rõ; update hỏi lại; directory public cần owner; chưa ký plugin (ghi rõ) |
| Tree/format bump làm hỏng dữ liệu | Cao (nếu làm ở 0.8) | Gate A/B; conformance + kill; test old formats; backup; nếu không đủ thời gian, **không merge** nửa vời: giữ branch, dời |
| Test thứ ba cho kết quả xấu | Trung bình | Công bố kể cả xấu; không claim lợi ích; Vision nói sẽ thu nhỏ nếu không có lợi ích; không đổi luật giữa chừng |
| Billing/entitlement làm phân tâm | Trung bình | Chỉ làm khi owner duyệt mô hình; không chặn gate kỹ thuật; open-source core không bị khoá |
| Claude sessions lộ dữ liệu | Cao | Chỉ space 1 người; không chia sẻ; docs rõ; không bật mặc định; `sends_to`; kiểm tra secret; xoá tray theo hạn |

#### Ước lượng [assumption]

| Hạng mục | pw |
| --- | --- |
| run-scripts-in-a-box P0 (engine trial, 2 crate, library, query order, upkeep, CLI, docs) | 5.0–7.0 |
| build-apps-in-a-space P0 (logic, actions, rules, apps, trial) | 2.5–3.5 |
| share-plugins (folder/Git, update/remove, new/try/check, docs; directory P1 +1.5–2.0) | 2.5–3.5 |
| add-sources còn lại (Git/REST/Claude + source mandate nếu chưa) | 2.0–3.0 |
| measure-every-step + test thứ ba | 1.5–2.5 (+ chi phí model) |
| audit/cost visibility (proposal mới) | 1.5–2.5 |
| **Tổng Phương án B (chưa gồm tree/interface/index)** | **15.0–22.0 pw** |
| keep-one-tree bước 1–4 + describe-one-interface + save-the-index + find-and-explore (nếu ở 0.8) | **+9.5–13.5 pw** → **24.5–35.5 pw** |

**Capacity 5 makers × 2 tuần = 10 pw; 6 makers = 12 pw.** Phương án B vẫn vượt 25–80% với đội 5–6. Đề xuất: 0.8 dùng **6–7 makers**, cắt directory công khai + cost MVP + P1 còn lại, **và** chấp nhận 0.8 có 2–3 tuần thay vì 2 (dời 0.9 bớt 1 tuần, vẫn còn ~5.5 tuần cho 0.9) hoặc giảm apps/scripts còn một nửa (không khuyến nghị vì đây là giá trị "tools" của định vị). Owner chốt ở §7 D8.

#### Definition of Done (0.8)

- [ ] Gate 0.8 mục 1–7 đạt (trừ phần P1 đã ghi rõ lùi); attack/breaks đầy đủ; Quality 8/10; không P0; `verify` xanh; walk pass.
- [ ] Scripts/apps/plugins/sources (phần làm) xong, `verification.md` đầy đủ; nếu tree ở 0.9, 0.8 **không** đổi format/protocol.
- [ ] `evals/speed` + test thứ ba (nếu owner duyệt chi phí) có kết quả; cost visibility có docs+limits; không claim tiết kiệm/thông minh hơn khi chưa có số.
- [ ] `CHANGELOG` 0.8, `docs/scripts.md`, `docs/apps.md`, `docs/plugins.md`, `docs/sources.md`, `docs/limits.md`, glossary, `openapi.json` (và `openapi-2.json` nếu protocol 2).
- [ ] Team beta notes: cái gì chạy, cái gì "your own risk", dữ liệu nào rời máy, cách backup/upgrade; billing điều khoản nếu có.
- [ ] Tag `v0.8.0`, draft release, thử cài/nâng cấp từ 0.7, backup/restore.

---

### 3.5 0.9 — Security, scale & enterprise (01/04/2027, RC)

#### Mục tiêu, gate, phạm vi

**Mục tiêu:** "Trust it with the important stuff." Walls cho space/desk/sharing; SSO/OIDC cho người; audit export; encryption at rest; Postgres/S3 (chỉ nếu có named user); retention/erasure + migration + compliance docs; quyết định cloud/enterprise; release candidate. Đây là cửa sổ **6 tuần** (16/02–01/04), đủ cho tree + rights nếu tree không làm kịp ở 0.8.

**Gate 0.9:**

1. **Walls/rights:** hai-world byte-identical test xanh (reader không phải thành viên nhận **cùng** câu trả lời cho page đóng như page chưa từng có, qua mọi route/tool/command/call); attack list 42/12/9 bị chặn; `store.history`/`tasks` của custom harness admin đã hỏi quyền đọc **trước** khi bất kỳ page nào đóng; copy/folder/edge/conversation/index/files/news đều qua `Sight`/`View`; 1.000 thế giới + gate A/B; speed compare; không hồi quy store cũ.
2. **SSO/OIDC:** đăng nhập bằng IdP thật (hoặc IdP local dựng trong test) + ít nhất một IdP ngoài được thử nếu owner có tenant; mapping group→role (nếu làm) đúng; local key vẫn hoạt động; name ownership được bảo vệ; audit login; docs/limits; **không** claim SAML/SCIM nếu chưa làm.
3. **Audit export:** export theo ngày/space/actor; hash chain + verify command; chỉ `manage`/người được phép; tôn trọng walls; docs nói rõ cái gì không chứng minh được; file mẫu + test tamper.
4. **Encryption at rest:** bật bằng cấu hình; dữ liệu trên đĩa (SQLite, files, index, backup) là ciphertext; mất KEK = mất dữ liệu, có cảnh báo; rotate key; migrate một chiều có backup; chương trình cũ từ chối rõ; test backup/restore; **không** claim E2E.
5. **Postgres/S3 (chỉ nếu có named user + owner duyệt):** pass conformance (gồm tree) + kill test; S3 conditional writes (không lost update), creds từ AWS settings, không lưu trong fact/error; test local S3; Postgres transaction/commit; nếu không làm: ghi rõ "chưa có" trong limits, gate 0.9 **không** phụ thuộc; "2 store ổn định" ở gate 0.9 là **vault + SQLite** (theo release plan), Postgres/S3 chỉ cộng thêm nếu làm (§7 D6).
6. **Compliance/migration:** retention/erasure policy được owner + legal chốt; DPA/privacy/terms ở mức có thể công bố; ma trận migrate 0.1→0.9 (SQLite 1..4, vault, keys.db); backup/restore/DR; deploy thật (systemd/launchd/container/Caddy) được thử; **external security audit 0 high/critical** (có thể thuê ngoài; fix + retest trước RC); không claim SOC2/ISO/PCI.
7. **Chất lượng:** Quality 8/10; không P0; `cargo xtask verify`; walk; docs/limits; real agent E2E dưới walls (agent chỉ thấy home, không đọc page đóng); migration tests; performance/scale (100.000 page, nhiều space/desk).

**Trong phạm vi:** `keep-one-tree` bước 5–8 (+ bước 1–4 nếu chưa làm ở 0.8) + fix hai door admin; `describe-one-interface`/`save-the-index`/`find-and-explore` nếu chuyển từ 0.8; SSO/OIDC `[no-proposal]`; audit export `[no-proposal]`; encryption at rest `[no-proposal]`; retention/erasure + compliance/migration `[no-proposal]`; Postgres/S3 nếu duyệt; cloud/enterprise pilot nếu owner đổi Vision; external security audit.

**Ngoài phạm vi:** multi-tenant cloud; multi-region; SAML/SCIM trừ khi có khách trả; E2E/per-space client-side encryption (trừ khi owner quyết + proposal riêng); per-page per-person ACL; Notion parity; mobile full app; app store payments; 24/7 support nếu chưa có người trực.

#### Epics, user stories và acceptance criteria

**E0.9.1 — Private spaces, sharing, desks (keep-one-tree bước 5–8)**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Space có thành viên; ai không phải thành viên thì không thấy gì.** | Space là page ở top với `sys/access/ID` (tên + level read/work/approve/manage; agent không quá work); page không có thành viên phía trên thì mở như cũ; trong space chỉ list của space tính, role workspace không cộng thêm; **không** có quyền trên từng page cho từng cá nhân (theo thiết kế cuối: quyền chỉ ở members của space, share page với space, desk); quyền chỉ cộng thêm, không có luật deny; "một người không phải thành viên nhận được gì" kể cả tên space. |
| **S2. Chia sẻ một page với space khác; desk là chỗ riêng.** | Share page với các space → thành viên các space đó đọc page + dưới nó, không hơn; desk `people/NAME/desk`/`agents/NAME/desk` chủ sở hữu ghi, agent thì người quản lý agent cũng ghi; page agent + handbook vẫn mở; space không nằm trong space, desk không move → mỗi page tối đa một wall; chỉ `manage` đổi members/share; người cuối cùng không bị lấy đi; nếu người quản lý đi thì người chạy server chỉ định người khác trên CLI, history ghi. |
| **S3. Move qua biên space hỏi đúng người và nói trước hậu quả.** | Move page ra/vào space cần `manage` ở nơi đi (như mở) + `work` ở nơi đến; agent không bao giờ làm move qua biên; share kết thúc khi move; dry-run nói ai đọc được trước/sau, ai mất, history/comment đi theo; move trang có page con là một entry; move 10.000 page dưới 0.5 s trên SQLite; "một page không có chữ" nhận version đầu khi có chữ đầu. |
| **S4. Agent làm việc trong home của nó, không đọc được nhiều hơn người giao.** | `Sight` hẹp hơn cho công việc: home = page câu hỏi/scope/nơi kết quả; agent chỉ thấy page nếu **mọi** người đọc home đọc được page đó; hiệu lực từ claim tới hết claim; program cùng key chưa claim thấy theo mọi claim mở của key; kết quả chỉ ghi vào home; desk riêng đóng khi đang làm việc (trừ khi làm cho desk); page handbook vẫn mở; kết quả sang space khác nếu người chọn (một hàm nói ai đọc được); "đã đọc trước đó/dữ liệu trong trí nhớ" không thu hồi được — docs nói rõ. |
| **S5. Bị lấy ra khỏi space có hiệu lực ngay câu hỏi sau.** | `Sight` có số lần đổi wall cuối, mỗi câu hỏi so lại; news line so trước mỗi mẩu, dừng nếu reader thấy ít đi; claim đang chạy mất giá trị cho page không còn thấy: push bị từ chối bằng lời "như chưa từng có", task rảnh sau claim; copy/folder sync: nhận pages mới nếu thành viên mới, ngừng cho page không thấy nữa, **không xoá file** vì không thấy (nói rõ); `Changed` được thêm field "commit mới nhất đổi cái reader thấy". |
| **S6. Không có đường vòng qua index, file, news, team, admin hay lời từ chối.** | `View` trong server buộc mọi route dùng chung `Sight` (fields `Workspace` private; route thiếu wall không compile); index hỏi `Sight` trước khi đếm/cắt; file chỉ ai thấy version nêu tên hoặc người mang tới; news mỗi listener chỉ thấy cái mình thấy; team public questions nhận glimpse, không nhận index; refusal đổi thành "như chưa từng có" nếu reader không thấy; double-check chỉ nhìn cái asker thấy; past view dùng wall hôm nay; link từ page mở sang page đóng chỉ **cảnh báo** (người viết đã nói address); ngoài server không bảo vệ được (vault không có wall; file/backup ai mở cũng đọc hết trừ khi encryption); **42 attack "phải để lại gì" + 12 đổi người thấy + 9 mang chữ qua** bị chặn; hai-world test byte-identical. |
| **S7. Mọi thứ trong 0.8 hoạt động dưới walls.** | Conversation/inbox/claim/renew `sees`; map/rules của claim qua view (find-and-explore 3.6); app/action/script không lộ dữ liệu page đóng; plugin khai báo quyền nhưng không vượt walls; Postgres/S3 (nếu có) pass suite có walls; admin custom harness chỉ đọc gì nó được đọc (hai door đã sửa). |

**E0.9.2 — SSO/OIDC cho người `[no-proposal]`**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Người trong công ty đăng nhập bằng IdP; agent vẫn dùng key.** | OIDC Authorization Code + PKCE (discovery URL, client id/secret trong config/env của server, không trong store/fact/log); session cookie + second secret; local key login vẫn dùng; agent key không đổi; đăng xuất/revoke session; lỗi IdP nói rõ; không lưu IdP access/refresh token trong store. |
| **S2. Vai trò và tên người đúng, không chiếm tên.** | Mapping group→role cấu hình được (nếu làm; nếu không, admin gán role sau lần đầu); "tên không bao giờ được cho người khác": bind IdP subject bất biến vào `people/NAME` sau khi admin xác nhận lần đầu (không auto-link theo email); người mới mặc định `read` hoặc chờ duyệt; role đổi bên IdP có hiệu lực lần đăng nhập sau/qua session; audit login/role change; ít nhất một IdP ngoài được thử nếu có tenant, nếu không ghi rõ chỉ test local IdP. |
| **S3. Không hứa quá.** | Không SAML/SCIM trong 0.9 trừ khi có khách trả + owner duyệt; docs/limits ghi rõ; `keys.db` format bump + backup; `factkeep server` CLI để cấu hình/kiểm tra SSO; test IdP local (invented) + test tấn công (state/nonce/PKCE, token sai audience/issuer/hết hạn, session fixation, role escalation, open redirect). |

**E0.9.3 — Audit export `[no-proposal]`**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Xuất được bằng chứng "ai đã làm gì, khi nào" theo khoảng ngày.** | JSONL (và CSV nếu cần) theo `--from --to --space --actor`; gồm: sign-in/out (kể cả SSO), key tạo/đổi/kết thúc, role/member thay đổi, approve/refuse/take-back, mandate accepted/undo/pause/stop, source approve/round/reader, plugin/code approve/remove, script/case approve, cấu hình/backup (nếu có), project/space tạo; mỗi event có actor, thời điểm, space, kind, id/cách xác minh, nguồn; **hash chain** theo thứ tự + chữ ký bằng audit key của server; `factkeep audit verify FILE` phát hiện sửa/xoá/reorder; chỉ người `manage`/được phép export; tôn trọng walls (không lộ page đóng; audit event về page đóng chỉ cho người thấy page đó hoặc `manage`); stream/partition để không nổ RAM; tài liệu nói rõ: export chứng minh **từ thời điểm export trở lại trong phạm vi server tin cậy**, không chống được người giữ folder server sửa store trước khi export; không phải SIEM connector; không tự gửi đi đâu. |

**E0.9.4 — Encryption at rest `[no-proposal]`**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Mất máy/backup không đọc được dữ liệu.** | Bật bằng config (đề xuất: `FACTKEEP_ENCRYPTION_KEY`/file quyền 0600; không lưu trong store/fact/error/log); envelope: DEK ngẫu nhiên bọc bởi KEK, rotate KEK không cần giải mã lại toàn bộ; AEAD đã chọn sau review license/`deny.toml`; SQLite, files, `index.db`, audit export (nếu lưu), backup là ciphertext; `keys.db`/session/runner.toml/tray/runner log **không** được encryption này bảo vệ — docs nói rõ; mất KEK = mất dữ liệu, cảnh báo khi bật; rotate key; migrate một chiều từ 0.9 trước khi bật (backup trước; chương trình cũ từ chối folder đã mã hoá, nói rõ); test backup/restore + kill giữa migrate; test dữ liệu vẫn đọc được sau restart; **không** claim E2E, không claim bảo vệ server đang chạy bị chiếm. |
| **S2. Scope do owner chốt.** | Mặc định đề xuất: **at rest cho folder server + backup**; per-space key/crypto-shred chỉ làm nếu owner chọn (mở đường retention/erasure, §7 D4); E2E/client-side chỉ sau 1.0 trừ khi có khách trả + proposal riêng; vault do người dùng tự quản (không do server mã hoá); tray/runner log do OS/user; docs/limits/SECURITY cập nhật; marketing chỉ nói "encryption at rest" khi đã ship. |

**E0.9.5 — Postgres & S3 (chỉ khi có named user + owner duyệt) `[no-proposal]`**

| Story | Acceptance criteria |
| --- | --- |
| **S1. S3 là store bình đẳng, không mất update.** | Cùng 5 lời gọi + tree; mỗi commit là object mới ghi nếu số còn trống (conditional write); service không có conditional write bị từ chối khi mở; index/local copy cho tốc độ; credentials lấy từ AWS settings/env, không lưu trong project/fact/error; test với local S3-compatible; chạy thật cần bucket owner (xin owner); pass conformance + kill + walls; encryption at rest tương thích (SSE của bucket hoặc tự mã hoá). |
| **S2. Postgres là store bình đẳng.** | Pass conformance (kể cả tree), một commit = một transaction; migration schema; config qua env; test local Postgres; không có row-level security thay walls (walls ở server View); performance/load test; nếu chưa có named user: **không làm**, ghi limits, không đưa vào gate 0.9/1.0. |

**E0.9.6 — Retention, migration, compliance `[no-proposal]`**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Chính sách dữ liệu rõ ràng, không hứa xoá điều không xoá được.** | Owner + legal chốt: (a) không ghi bí mật/dữ liệu cá nhân vào fact (như hiện tại); (b) xoá cả space (và backup theo lịch); (c) nếu có encryption per-space: crypto-shred = xoá key; (d) legal hold/erasure procedure; docs/DPA ghi rõ "ledger không xoá version"; test xoá space + backup expiry + audit event; không bán enterprise nếu chưa có chính sách. |
| **S2. Nâng cấp từ mọi phiên bản, có đường lùi.** | Ma trận migrate 0.1/0.2/0.3/0.4/0.6/0.7/0.8 → 0.9 (SQLite format 1..4, vault format, keys.db, wire 1→2); test với bản sao store; mỗi bước một chiều + báo trước + backup bắt buộc; `docs/server.md#update-it` cập nhật; `factkeep server backup`/restore/DR test; deploy thật: systemd, launchd, container, Caddy TLS được chạy thử (không chỉ viết file); incident/rollback playbook; **external security audit** 0 high/critical + retest; không claim SOC2/ISO/PCI khi chưa audit. |
| **S3. Import/export dữ liệu người dùng.** | Export: space-as-code, edge copy, backup, audit export; import: vault/Obsidian (đã có), Notion export/CSV qua plugin (nếu 0.8 làm); tài liệu migration cho người dùng; test import dữ liệu invented lớn (vault ~5.000 note). |

**E0.9.7 — Cloud/enterprise pilot (chỉ nếu owner đổi Vision) `[no-proposal]`**

**Mặc định: KHÔNG hosted.** Vision hiện nói "not a hosted service"; muốn làm phải sửa Vision + proposal + owner quyết định ở 0.7 (§7 D1). Nếu owner duyệt, phạm vi pilot tối thiểu trong 0.9:

| Story | Acceptance criteria |
| --- | --- |
| **S1. Một khách, một triển khai, không multi-tenant dùng chung.** | Mỗi khách một server/space/store riêng (hoặc một deployment đơn lẻ); SSO + audit export + encryption at rest bật; backup/restore/upgrade; billing (nhà cung cấp thanh toán ngoài, không giữ thẻ; seat/plan; trial/huỷ/hoá đơn); BYO model key hoặc hạn mức token, **không markup token**; DPA/privacy/terms; không multi-region, không shared DB; nếu chưa duyệt: 0.9 chỉ là managed self-host/support (tài liệu deploy + tư vấn), marketing không bán cloud. |

#### Thay đổi API/CLI/MCP/data model (0.9, mức thiết kế)

| Bề mặt | Thay đổi dự kiến |
| --- | --- |
| CLI | Tree: `mv/trash/bring back/shortcut` + `grant/revoke` quyền (dry-run bắt buộc); `audit export/verify`; `server` cấu hình SSO/encryption; `server backup/restore` cập nhật; `plugin`/`audit` (nếu chưa); Postgres/S3 qua `--store postgres://`/`s3://` nếu có |
| HTTP `/v1` | Route tree/access (move/trash/restore/share/members/desk); route SSO (`/auth/oidc/start`, `/auth/oidc/callback` — tên do design chốt); `/v1/audit/export`; action idempotent cho mọi thao tác mới; protocol **2** (nếu chưa bump ở 0.8); `openapi-2.json` (hoặc `-3` nếu bump thêm) |
| MCP | `map`/rules theo `Sight`; tools không được vượt walls; không thêm tool mới cho SSO/audit/encryption (đó là việc người quản trị) |
| Data model | `sys/access/ID` (members, level); share; desk; `Changed` optional field; audit events (fact/hash chain; có thể tách file audit nếu design chọn — không được thêm bảng nếu `D-everything-is-a-fact` giữ); encryption envelope (format file); keys.db bump (SSO/session); store Postgres/S3 nếu có |
| Docs | `docs/limits.md` bổ sung walls/encryption/SSO/audit; `SECURITY.md`; `docs/server.md` update/upgrade/DR; DPA/privacy; deploy; `docs/openapi*.json` |

#### Phụ thuộc

- Tree/rights phụ thuộc `keep-identity` (23/25), `describe-properties` (27/61) nếu kèm interface, `save-the-index`; `keep-one-tree` bước 5.2 đã xong; bước 5.3–5.11, 6–8 còn lại.
- Hai door admin (`store.history`, `tasks`) phải sửa **trước** 5.5/5.7 (trang đóng); `talk-to-agents-anywhere`/`find-and-explore` 3.6 phải đi qua walls.
- SSO cần quyết định owner (OIDC yes, SAML/SCIM no) + IdP tenant để thử; `factkeep server` config; legal/identity policy (tên người).
- Encryption cần quyết định owner về scope + chọn AEAD/dependency (license/`deny.toml`) + backup/key management; không chặn nếu owner quyết "không làm 0.9" (khi đó 0.9 gate bỏ mục encryption, ghi rõ).
- Postgres/S3 cần named user + owner duyệt + hạ tầng test; S3 cần bucket thật từ owner cho lần chạy thật; nếu không, không làm.
- Audit export cần định nghĩa event + audit key management; phụ thuộc walls (ai được xem event nào).
- External audit cần ngân sách + thời gian (đặt lịch trước 6 tuần); không có audit → không đạt gate 0.9 (trừ khi owner hạ gate rõ ràng, không khuyến nghị).

#### Security/threat model (0.9)

| Bề mặt | Mối đe doạ | Kiểm soát | Còn mở (nói rõ) |
| --- | --- | --- | --- |
| Walls/rights | Đọc trộm qua list/count/error/history/version/file hash/index/news/conversation; rò qua lời từ chối, tên, double-check; nâng quyền qua move/share/rename; agent đọc nhiều hơn người giao | `Walls`/`Sight` một chỗ quyết; `View` bắt buộc compile; byte-identical two-world; 42/12/9 attacks; names never reused; move-over-edge cần manage; agent home narrower; claim mất giá trị; `Changed`; copy/folder không xoá; index/files/news/team qua Sight; test 10.000 thế giới; 1.000 thế giới + gate A/B | Người giữ folder server/backup đọc hết (trừ encryption); vault không có walls; người ngoài server đã copy thì không thu hồi; link từ page mở sang page đóng chỉ cảnh báo; past view dùng wall hôm nay (page đóng hôm qua vẫn đóng trong quá khứ); ai có key người khác thì như người đó; số commit có thể lộ; tên ở top có thể lộ sự tồn tại; "những gì agent đọc trước" không thu hồi |
| SSO/OIDC | Token giả/mạo; state/nonce/PKCE; open redirect; chiếm tên người; role escalation; session fixation; IdP outage | Thư viện/std OIDC đã kiểm; validate issuer/audience/exp/nonce/state/PKCE; bind subject bất biến sau xác nhận; role từ IdP hoặc admin; session cookie + second secret; revoke; audit; test IdP local + attack; không lưu IdP token | IdP bị chiếm; email không đủ để bind; admin gán sai role; SSO không bảo vệ key agent; SAML/SCIM chưa có |
| Audit export | Export bị sửa; lộ event của page đóng; dùng export như chứng nhận compliance | Hash chain + signature + verify; quyền manage; walls; tài liệu giới hạn; test tamper/reorder/xoá; không tự gửi | Người giữ server sửa store trước export; audit key trên cùng máy; export không thay thế SIEM/retention; không chứng minh được hành vi ngoài server (model provider, runner) |
| Encryption at rest | Mất KEK; KEK nằm cạnh data; backup không mã; index/cache rò; rollback về bản chưa mã; KEK bị lộ | DEK+KEK envelope; AEAD; key ngoài store; encrypt SQLite/files/index/backup; một chiều + backup; từ chối rõ; rotate; test mất KEK/rotate/backup; docs | Server đang chạy bị chiếm đọc được (có key trong RAM); người giữ KEK; runner.toml/tray/log không được bảo vệ; vault; E2E chưa có; key rotation chưa tự động |
| Postgres/S3 | Credentials lộ; lost update; data ở cloud provider; lock-in | Creds từ env/AWS settings; conditional write; index copy; test local; encryption/SSE; conformance; docs; nếu không có user thì không làm | Nhà cung cấp cloud thấy dữ liệu (nếu không client-side); độ trễ; chi phí; migration khỏi Postgres/S3 chưa có tool |
| Cloud/tenant (nếu có) | Lộ giữa khách; billing sai; compliance claim | Một khách một deployment/store; SSO/audit/encryption; tenant isolation test; DPA/terms; không claim SOC2; không multi-region | Hạ tầng/nhà cung cấp; support; xoá dữ liệu khách; chi phí vận hành; chưa có kinh nghiệm cloud |
| Compliance/retention | Hứa xoá nhưng ledger giữ; vi phạm quyền riêng tư; bán enterprise chưa đủ | Policy rõ (không ghi dữ liệu nhạy cảm; xoá space; crypto-shred nếu có); DPA; audit; legal review; nói thẳng limits | Luật từng nước; yêu cầu "quyền được lãng quên" từng cá nhân; dữ liệu trong model provider; runner log 14 ngày; backup cũ |

#### Test & verification (0.9)

- `cargo xtask verify`; conformance tree trên 4 store (+ Postgres/S3 nếu có); 10.000 thế giới ngẫu nhiên; 1.000 thế giới + gate A/B; attack list 42/12/9; hai-world byte-identical; kill tests; copy/folder/edge; old format matrix; backup/restore/DR; speed compare (`evals/speed` tới 100.000 page, 40 space, 100 desk, 64 agent); walls performance (sees µs/ms theo design).
- SSO: IdP local + 1 IdP ngoài nếu có; attack tests; session/role; revoke; audit.
- Audit: export samples, tamper/reorder/xoá, quyền, walls, verify CLI.
- Encryption: at-rest check trên đĩa (file không chứa plaintext), mất KEK, rotate, backup/restore, migrate, từ chối chương trình cũ.
- **Security audit external** + fix + retest; `evals/abuse.py`; threat model docs.
- Quality 8/10; real agent E2E dưới walls; walk mới cho move/trash/share/desk/SSO/audit; tài liệu.

#### Migration & tương thích (0.9)

- SQLite format 4, vault format 2 (nếu chưa ở 0.8), `keys.db` bump (SSO), audit format, encryption envelope; wire protocol 2 (nếu chưa); `openapi-2.json`. Mọi bước **một chiều**, backup bắt buộc, chương trình cũ từ chối rõ; file/vault **chưa bao giờ move** mở như cũ; store hiện có **không có members** → tất cả thấy như trước cho tới khi ai đó đóng; đóng page nói trước bao nhiêu người mất đọc; copy/edge/folder giữ id + access facts theo design; vault không có walls; encryption là opt-in nên migration rõ ràng; `factkeep server backup` trước update; rollback chỉ bằng backup; hướng dẫn nâng cấp từ 0.1→0.9.

#### Rủi ro (0.9)

| Rủi ro | Mức | Giảm thiểu / kill |
| --- | --- | --- |
| 0.9 quá tải (walls + tree + SSO + audit + encryption + Postgres/S3 + compliance + audit ngoài) | **Rất cao** | Không làm Postgres/S3 nếu không có named user; không làm SAML/SCIM; E2E/out-of-scope; 6–7 makers; **bắt buộc** cắt P1 và dời sang 1.0/post-1.0; nếu audit ngoài không kịp → RC trượt, không bỏ audit |
| Walls rò dữ liệu | **Rất cao** | One-decision `Sight` + `View` compile-enforced; two-world byte test; attacks; fix admin doors trước; không ship walls nếu test chưa xanh; vault/giới hạn ngoài server nói rõ; kill criterion: bất kỳ leak nào qua test → không đóng page, giữ 0.9 RC không gồm privacy |
| Encryption mất khoá | Cao | Cảnh báo + test; key ngoài store; rotate; backup; tài liệu; không bật mặc định cho người chưa hiểu; nếu owner không chắc → hoãn encryption khỏi 0.9, ghi rõ |
| SSO chiếm tên/role escalation | Trung bình | Bind subject sau xác nhận; role từ IdP hoặc admin; test attack; audit; không auto-link email |
| Audit export bị dùng như chứng nhận compliance | Trung bình | Tài liệu giới hạn; không claim SOC2; audit ngoài 0.9 |
| Postgres/S3 không có user thật | Trung bình | Không làm; ghi limits; không đưa vào gate; "2 store ổn định" = vault + SQLite; 1.0 vẫn cần 5 plugin bên thứ ba + bằng chứng 6 tháng (D11) |
| Cloud trái Vision, gây phân tâm | Cao | Chỉ làm nếu owner sửa Vision + proposal; mặc định self-host; 0.9 gate không phụ thuộc cloud; marketing không bán cloud trước khi có |
| Audit ngoài tìm thấy high/critical | Cao | Đặt lịch sớm; fix + retest trước RC; nếu chưa sửa xong → RC trượt, không hạ mức |

#### Ước lượng [assumption]

| Hạng mục | pw |
| --- | --- |
| keep-one-tree bước 1–4 (tree, stores, index, protocol 2, migrations) | 5.0–7.0 |
| keep-one-tree bước 5–8 (walls, rights, attacks, app, folders, gate B) + fix admin doors | 6.0–8.0 |
| describe-one-interface + save-the-index + find-and-explore (nếu chưa ở 0.8) | 6.0–8.5 |
| SSO/OIDC | 2.5–3.5 |
| Audit export | 2.0–3.0 |
| Encryption at rest | 3.0–5.0 |
| Compliance/retention/migration/DR + deploy tests | 2.0–3.0 |
| External security audit + fixes | 1.5–2.5 (chi phí audit ngoài riêng) |
| **Tổng (không Postgres/S3, không cloud)** | **28.0–40.5 pw** (nếu 0.8 đã làm tree/interface/index: trừ ~11–15 pw → **17–25.5 pw**) |
| Postgres/S3 (chỉ nếu duyệt) | +6.0–10.0 |
| Cloud pilot (chỉ nếu duyệt) | +5.0–8.0 + vận hành |

**Capacity:** 6 makers × 6.5 tuần = 39 pw; 5 makers = 32.5 pw. Kết luận: **chỉ khả thi nếu (a) tree/interface/index đã làm ở 0.8 hoặc (b) 0.8 dời tree sang 0.9 nhưng 0.9 có 6–7 makers, không làm Postgres/S3, không làm cloud thật, và cắt P1**. Nếu 0.8 giữ nguyên ngày mà tree vẫn ở 0.8 thì 0.8 vượt capacity trầm trọng; nếu dời tree sang 0.9 thì 0.9 vừa 6–7 makers. Đây là lý do chính của Phương án B trong §5.3. Không có buffer nếu vừa khít; thêm 20–30% buffer là bắt buộc → cần 7–8 makers hoặc giảm scope (không khuyến nghị giảm walls/audit).

#### Definition of Done (0.9)

- [ ] Gate 0.9 mục 1–7 đạt (trừ mục đã được owner tuyên bố bỏ rõ ràng: ví dụ Postgres/S3, cloud, E2E); security audit 0 high/critical + retest; Quality 8/10; không P0; `verify` xanh; walk pass.
- [ ] Walls/rights: two-world + attacks + conformance + migration + real-agent E2E; admin doors fixed; docs/limits/SECURITY.
- [ ] SSO, audit export, encryption at rest (nếu trong scope) chạy + test + docs; `keys.db`/format bump có backup + từ chối cũ rõ.
- [ ] Retention/erasure policy + DPA/privacy/terms + migration/DR/deploy tests; `docs/server.md#update-it`; legacy `factkeep`→`kepcove` handled.
- [ ] RC notes: 1.0 chỉ sửa lỗi/ổn định; danh sách known limits/not proven; tag `v0.9.0` RC; draft release; thử nâng cấp từ 0.8/0.7/0.4; backup/restore.

---

### 3.6 1.0 — Stable (theo D11: Q1/2028 nếu giữ Roadmap gate; 31/07/2027 chỉ khi owner định nghĩa lại gate, GA)

#### Mục tiêu, gate, phạm vi

**Mục tiêu:** "Stable enough to build on." Hợp đồng store/plugin/wire/file format đứng yên; migration/support/docs hoàn chỉnh; security audit sạch; Quality 8/10; 2 store + 5 plugin bên thứ ba pass bộ suite và giữ tương thích 6 tháng; GA. 1.0 **không thêm tính năng người dùng mới** trừ các mục đã được owner duyệt là điều kiện GA (ví dụ một store bên thứ ba, hoặc fix từ audit).

**Gate 1.0:**

1. **Hợp đồng đóng băng:** store contract 5 lời gọi + tree shapes; plugin protocol + `plugin.toml` form; wire `PROTOCOL` (2 hoặc mới hơn nếu đã bump và ghi rõ) + `openapi-N.json`; reserved names; SQLite/vault/keys.db formats; quy tắc semver trước 1.0 đã ghi trong CHANGELOG/AGENTS; không còn breaking dự kiến sau 1.0 trừ major.
2. **Tương thích 6 tháng:** **2 store ổn định (vault + SQLite) + 5 plugin bên thứ ba** pass bộ conformance/plugin test và giữ tương thích trong 6 tháng. Release plan ghi "6 tháng plugin/store tương thích (từ 0.6/0.7)"; Roadmap ghi "Two stores and five plugins by others pass the suites for six months". **Điểm vênh cần owner chốt:** 6 tháng tính từ 18/01 (0.6) là 18/07 (vừa 31/07); từ 01/02 (0.7) là 01/08 (đã quá 31/07); từ 0.8/0.9 còn muộn hơn (15/08, 01/10). Nhưng plugin form đầy đủ chỉ có ở 0.8 (`share-plugins`) và store contract (tree) chỉ đóng băng sau tree (0.8 hoặc 0.9). Vì vậy **không thể vừa đủ 6 tháng cho cả hai vừa GA 31/07** nếu tính đúng nghĩa "by others" cho cả hai; xem D11 và R10.
3. **Security:** external security audit 0 high/critical (hoặc đã fix + retest); dependency policy/SBOM; SECURITY.md; vulnerability reporting; threat model docs; encryption/SSO/audit verified; không claim SOC2/ISO/PCI khi chưa audit.
4. **Quality:** 8/10 mỗi chiều (Quality.md) trên fresh agents + người thật; real agent E2E trên mọi journey; browser/screen reader; performance (100.000 page; save/list/search; review app <1 s trên 3.000 note); không P0.
5. **Migration/support/docs:** nâng cấp từ mọi phiên bản; backup/restore/DR; migration guide; support channels (SLA chỉ khi có người trực + hợp đồng); docs đầy đủ (user, admin, agent, plugin/store dev, security, limits); `docs/limits.md` công khai; incident/rollback.
6. **Đóng gói & GA:** release artifacts ký cho nền tảng hỗ trợ (tối thiểu macOS + Linux/Windows nếu đã test thật); cài đặt một lệnh; pricing/packaging chốt (§7 D7); DPA/privacy/terms; launch checklist; owner sign-off.
7. **Điều kiện từ 0.9:** 0.9 RC các gate đã đạt và 4 tháng ổn định (01/04→31/07) không có thay đổi hợp đồng; nếu 0.9 trượt, 1.0 trượt tương ứng (gate thắng ngày).

**Trong phạm vi:** sửa lỗi/ổn định từ RC; audit fixes; đóng gói/đa nền tảng (nếu owner chọn); tài liệu/plugin dev kit/SDK **chỉ nếu có named user** (Roadmap: SDKs wait for a user); migration/import; support; ecosystem support; Postgres/S3 **chỉ nếu** đã làm ở 0.9 hoặc có named user + owner duyệt trong 4 tháng; pricing/packaging; GA.

**Ngoài phạm vi:** xem §6.

#### Epics, user stories và acceptance criteria

**E1.0.1 — Đóng băng hợp đồng và bằng chứng tương thích**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Nhà phát triển bên ngoài dựa được vào hợp đồng.** | Store contract (5 lời gọi + tree) + conformance suite công khai, chạy được bởi người ngoài; plugin protocol + test kit (`plugin new/try/check`, `plugin test`) + ví dụ; wire/OpenAPI có bản version; reserved names + file formats documented; changelog nói rõ cái gì là breaking; deprecation policy (ít nhất một minor trước khi bỏ, trừ lỗ hổng bảo mật); semver cam kết cho 1.x; không đổi `x-factkeep-protocol`/`sys` keys trừ major. |
| **S2. Có 2 store và 5 plugin bên thứ ba thực sự pass suite.** | Danh sách store/plugin bên thứ ba (không phải của nhóm) với repo/tác giả; mỗi cái chạy conformance/plugin test qua CI của họ; kết quả trong 6 tháng (hoặc khung thời gian owner chốt); không đếm plugin mẫu của ta; nếu <2/<5: GA trượt hoặc owner quyết định rõ ràng (không âm thầm hạ). |

**E1.0.2 — Migration, nâng cấp & vận hành**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Nâng cấp từ mọi phiên bản không mất dữ liệu.** | Ma trận 0.1/0.2/0.3/0.4/0.5/0.6/0.7/0.8/0.9 → 1.0 với store mẫu + vault thật (copy) + server; mỗi bước một chiều + backup + thông báo; rollback bằng backup; test kill giữa migrate/backup/restore; `server backup`/restore/DR; upgrade guide; `--dry-run` nơi có thể; không có surprise. |
| **S2. Vận hành được bởi người không phải tác giả.** | systemd/launchd/container/Caddy được thử thật trên máy sạch; tài liệu deploy/upgrade/backup/monitor/log/rotate key; TLS proxy checklist; disk full/read-only/power cut test (hoặc ghi rõ chưa); incident/rollback; support channels + SLA (nếu bán) + issue template. |

**E1.0.3 — Bảo mật & riêng tư**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Audit độc lập và sửa hết high/critical.** | Hợp đồng audit ngoài (phạm vi: server, auth/SSO, walls, encryption, script box, plugin/runner, connector/reader, file upload); báo cáo + fix + retest; 0 high/critical, medium/low có kế hoạch; không claim chứng nhận khi chưa có; SECURITY.md + threat model + dependency/SBOM. |
| **S2. Riêng tư và xoá dữ liệu rõ ràng.** | Retention/erasure policy; DPA/privacy/terms; encryption/SSO/audit export đã kiểm; data export/import; subprocessor list; không telemetry; "stored data is data" xuyên suốt; docs/limits nêu rõ cái gì nằm ngoài (runner log, model provider, vault, host admin). |

**E1.0.4 — Người dùng và hệ sinh thái**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Một người mới cài và có kết quả đầu tiên mà không cần hỏi.** | Cài bằng một lệnh trên nền tảng hỗ trợ; `start` thật Claude Code + `dsh`; 5 người mới thử (theo dõi cục bộ, không thu telemetry); hướng dẫn/docs/limits; marketplace/plugin directory (nếu owner cho public); README không overclaim; `start-with-one-line` và kit chạy thật. |
| **S2. Cộng đồng đóng góp được mà không cần quyền đặc biệt.** | CONTRIBUTING, plugin dev guide, store dev guide, `plugin new/try/check`, conformance suite public, issue/PR template, quy trình review bảo mật; không có plugin shop/paid marketplace trong 1.0; directory là Git list, public khi owner nói. |

**E1.0.5 — Chất lượng, hiệu năng, tài liệu**

| Story | Acceptance criteria |
| --- | --- |
| **S1. Quality 8/10 và không hồi quy.** | Checker chấm 8 chiều trên bản 1.0; real agent E2E mọi journey; browser/Safari/Firefox/phone/screen reader (có người biết screen reader); abuse; performance: 100.000 page, 3.000 note <1 s, review app nhanh; `evals/speed` + `evals/find` + `evals/enterprise` + test thứ ba công bố; không claim lợi ích ngoài số đo; nếu shared mind không hơn folder → nói rõ và không mở rộng thêm (Vision). |

**E1.0.6 — Đóng gói, giá, GA**

| Story | Acceptance criteria |
| --- | --- |
| **S1. 1.0 là một sản phẩm mua/không mua rõ ràng.** | Packaging: open-source core miễn phí; gói trả tiền (Pro/Teams/Enterprise/hosted nếu có) mô tả đúng tính năng đã ship; giá là giả thuyết đã test (§7 D7), không markup token; cài/thanh toán/huỷ/hoá đơn/refund nếu có; DPA/terms; không bán "cloud" nếu chưa có cloud; launch checklist (docs, release notes, security, support, status page?) và owner sign-off. |
| **S2. 1.0 tag, artifacts, thông báo.** | `v1.0.0` tag; draft → thử → publish; artifact ký; SHA256SUMS + attestation; `CHANGELOG` 1.0 nêu rõ "stable" nghĩa là gì và cái gì không; migration guide; breaking policy; cập nhật `knowledge/Roadmap`/Vision/quality; không publish package khi owner chưa nói. |

#### Thay đổi API/CLI/MCP/data model (1.0)

- **Đóng băng** các shape và format của 0.9 RC; chỉ sửa lỗi tương thích ngược; nếu buộc phải phá, bump major/minor rõ theo semver trước 1.0 (và ghi lý do) — nhưng mục tiêu là không còn breaking sau RC.
- `PROTOCOL` giữ nguyên; `openapi-N.json` là bản hợp đồng; store contract/plugin protocol thành tài liệu công khai + suite; reserved names/format documented; không thêm crate mới trừ khi có named user (SDK/store).
- Không có tính năng người dùng mới; chỉ fix/ổn định/audit/docs/ecosystem.

#### Phụ thuộc

- Toàn bộ gate 0.9 + 4 tháng ổn định; external audit (đặt lịch sớm); store/plugin bên thứ ba (bắt đầu tuyển từ 0.8, không phải 1.0); owner chốt phương án 1.0 gate thời gian; legal/DPA; ngân sách audit/support; quyết định pricing/cloud.

#### Security/threat model (1.0)

Audit fixes; giám sát CVE dependency (`deny.toml`, `cargo deny`, SBOM); vulnerability disclosure; không có bề mặt mới đáng kể ngoài đóng gói/thanh toán (nếu có: payment provider ngoài, không giữ thẻ, webhook verify, không lưu dữ liệu thẻ); supply chain plugin/store (chữ ký tác giả nếu owner muốn, directory kiểm); ký binary/app; SBOM; không claim chứng nhận chưa có; support không yêu cầu người dùng gửi dữ liệu thật (dùng invented).

#### Test & verification (1.0)

- Toàn bộ test/gate 0.9; ma trận upgrade; DR; load/scale; browser/screen reader; Quality 8/10; real agents; external audit + retest; `cargo xtask verify`; `cargo publish --dry-run`; artifacts ký; 6 tháng bằng chứng ecosystem (hoặc theo khung owner chốt); docs/limits.

#### Migration & tương thích (1.0)

Upgrade từ mọi phiên bản, backup/restore, rollback; file format/DB/wire đóng băng; legacy `factkeep` naming chỉ còn alias/ghi chú; store/plugin tương thích 6 tháng; người dùng 0.4–0.9 có guide riêng; không có "big bang" migration.

#### Rủi ro (1.0)

| Rủi ro | Mức | Giảm thiểu / kill |
| --- | --- | --- |
| 6 tháng tương thích không đủ trước 31/07 | **Cao** | Bắt đầu plugin/store bên thứ ba từ 0.8; protocol/store freeze sớm; owner chốt cách tính hoặc dời GA; không hạ gate âm thầm |
| Audit tìm high/critical muộn | Cao | Đặt lịch trước; fix + retest; nếu chưa xong → GA trượt |
| Ecosystem không có 2 store/5 plugin | Cao | Hỗ trợ dev, ví dụ, directory (nếu public), docs; không tự viết tính là "by others"; nếu không đạt → owner quyết định, không giả vờ |
| Support/ops quá tải | Trung bình | SLA chỉ khi có người trực; docs; managed support; không hứa 24/7 khi chưa có |
| Scope creep vào 1.0 | Cao | Chỉ fix/ổn định/audit/docs/ecosystem; mọi feature khác vào 1.x |
| Claim quá mức khi GA | Cao | Marketing dùng đúng số đo; Vision nói không hứa trả lời tốt hơn; "stable" định nghĩa rõ |

#### Ước lượng [assumption]

| Hạng mục | pw |
| --- | --- |
| Sửa lỗi/ổn định từ RC (4 tháng, 6–7 makers part-time) | 6.0–9.0 |
| External audit fixes + retest | 2.0–3.0 |
| Migration/upgrade/DR/deploy/support docs | 2.0–3.0 |
| Ecosystem: plugin/store dev kit, hỗ trợ bên thứ ba, directory (nếu public) | 2.0–4.0 |
| Quality/a11y/browser/performance + docs | 2.0–3.0 |
| GA packaging/pricing/launch (nếu có hosted/billing: +3–6) | 1.0–2.0 |
| **Tổng** | **15.0–24.0 pw** (+ chi phí audit ngoài, + cloud/billing nếu duyệt) |

Capacity 6 makers × 4 tháng ≈ 6 × 17 tuần = 102 pw; thoải mái nếu không cloud/billing. Rủi ro 1.0 không phải capacity mà là **bằng chứng 6 tháng** và **audit/ecosystem**.

#### Definition of Done (1.0)

- [ ] Gate 1.0 mục 1–7 đạt; hợp đồng đóng băng + tài liệu; 2 store + 5 plugin bên thứ ba pass suite trong khung thời gian owner chốt; audit 0 high/critical; Quality 8/10; real agents; a11y/browser.
- [ ] Migration từ mọi phiên bản; backup/restore/DR; deploy thật; support docs; incident playbook; DPA/privacy/terms.
- [ ] Docs công khai + limits + plugin/store dev guide; marketplace/directory (nếu có) đúng trạng thái; pricing/packaging chốt; không claim quá.
- [ ] `v1.0.0` tag, artifacts ký, draft → thử → publish; owner sign-off; thông báo GA trong phạm vi đã ship; cập nhật Roadmap/Vision/Quality.

## 4. Workstreams song song

Các workstream chạy song song theo nhánh/worktree riêng; điểm giao nhau phải có **một chủ sở hữu shape trong `crates/contract`** và một thứ tự merge do lead chốt (boundaries trong `xtask/src/boundaries.rs`). Không maker nào sửa phần của maker khác; ai cần đổi shape của người khác thì gửi yêu cầu qua lead, như `keep-one-tree/design.md` mô tả bảng "who writes which file".

| # | Workstream | Chủ sở hữu (đề xuất) | Nội dung 0.5–1.0 | Chạm crate/thư mục | Phụ thuộc / điểm giao |
| --- | --- | --- | --- | --- | --- |
| **4.1** | **Brand rename / CLI / package / desktop** | Owner (+ legal), brand-designer, một maker "release/rename" | 0.5: rehearsal nhánh, danh sách bề mặt đổi/giữ, alias, test store cũ. 0.6: public switch: repo, CLI `kepcove`, package, docs/URL, desktop app/bundle id, migration dữ liệu desktop. 0.7: installer/one-command, ký/notarize, trải nghiệm cài đặt. 0.9/1.0: dọn legacy, docs, publish (chỉ khi owner nói). | `crates/cli` (binary/args/help/env), `Cargo.toml`/crate names (tuỳ chọn), `desktop/` (Info.plist, tauri.conf, data dir, pack.sh), `packages/`, `kits/`, docs/README/CHANGELOG, `web/` (tên/URL), `.github/workflows/release.yml` | Legal/domain (ngoài); owner chốt scope D2; giữ `x-factkeep-protocol`, `sys` keys, store format; alias ít nhất một release; không đổi protocol vì brand |
| **4.2** | **Cloud / billing (chỉ nếu owner duyệt)** | Owner + một maker "cloud/ops" + kế toán/legal ngoài | 0.7: owner quyết định (D1, D7). 0.8: nếu duyệt mô hình thu tiền: entitlement/license hoặc hosted pilot; không làm yếu open-source core; không telemetry. 0.9: single-tenant managed deployment + billing + SSO/audit/encryption + DPA; không multi-tenant/multi-region; 1.0: GA nếu đạt. Nếu không duyệt: 0.9 chỉ managed self-host/support; marketing không bán cloud. | `deploy/`, `crates/server` (nếu entitlement), hạ tầng ngoài (chưa có trong repo), `SECURITY.md`, docs | Vision sửa trước ("not a hosted service"); pricing test; provider thanh toán ngoài; không giữ thẻ; không markup token; legal/DPA; không chặn gate kỹ thuật 0.8/0.9 trừ khi owner đặt cloud làm gate |
| **4.3** | **SSO / audit export / private spaces / encryption** | Maker "security/enterprise" + reviewer bảo mật + owner | 0.8: viết proposal (`keep-one-tree` bước 5–8; SSO; audit export; encryption), owner go, threat model; fix hai door admin; 0.9: build + test + audit ngoài. Walls thuộc `keep-one-tree` (một change, không tách rời cây dữ liệu). SSO/audit/encryption là proposal mới `[no-proposal]`. | `crates/contract` (access/tree), `crates/core` (walls/power), `crates/server` (View/Sight, routes, audit, encryption), `crates/team` (glimpse, conversation), `crates/app` (edge), `crates/sync` (folders), `crates/store-*` (ChoChanged/format), `crates/cli`, `web/` | Tree bước 1–4; `store.history`/`tasks` admin doors; `talk-to-agents-anywhere`/`find-and-explore` 3.6; `keep-identity`; owner D3/D4/D5; external audit; vault không có walls |
| **4.4** | **Postgres / S3** | Maker "stores" (nếu có named user) + reviewer | 0.9: chỉ khi có named user + owner duyệt: S3 trước (owner đã yêu cầu 25/12/2026), Postgres sau; pass conformance + tree + kill + rights; 1.0: hỗ trợ ecosystem nếu có. Nếu không: **không làm**, ghi limits, 1.0 "2 stores" hiểu lại (D6). | `crates/conformance` (tree), `crates/store-s3`/`store-postgres` (mới nếu có), `xtask/boundaries.rs`, `Cargo.toml`, `deny.toml`, docs | Tree (entries) xong trước; credentials từ AWS/env; test local S3/Postgres; bucket thật từ owner; không RLS thay walls; Postgres/S3 không nằm trong 18 change hiện có |
| **4.5** | **Search / index / tree** | Maker "server/index" + maker "contract/tree" | 0.8: `save-the-index` phần còn lại (links back, stale chains, news line, đo lường); `find-and-explore` 1–3; `describe-one-interface` phần còn lại; **tree** (keep-one-tree 1–4) theo Phương án A/B (D8). 0.9: rights (5–8) + 3.6. | `crates/server/src/index*`, `index.db`, `crates/core` (staleness/past/sources/surface), `crates/contract` (tree/address/entry), `crates/store-*`, `crates/app` (moving/edge/replay), `crates/sync`, `crates/mcp` (`find`/`map`) | `keep-identity` (23/25); `describe-properties` (27/61) cho interface; `save-the-index`; `keep-one-tree` gate A/B; `find-and-explore` 3.6 chờ walls; index chỉ là bản sao, không phải nguồn |
| **4.6** | **Connectors / sources** | Maker "sources" | 0.5: proposal hoàn chỉnh + owner decisions D9 (Vision every few minutes, private source, limits, reader bar, webhooks). 0.6: rounds + RSS + folder + tray + reader + quote-check + budget + page/docs. 0.7: source mandate (P1). 0.8: Git, REST, Claude sessions (private), share fact từ private (P1). 0.9: an toàn dưới walls; 1.0: ổn định. | `crates/cli` (`source`, `runner`), `crates/contract` (source/round/item/connector shapes), `crates/core` (round/quote rules), `crates/team` (source approval/entries), `crates/server` (page/routes), `kits/sources`, `docs/sources.md` | `run-plugin-bundles`; `accept-by-mandate` (source mandate); `find-and-explore` (map sources); owner D9; runner macOS; tray trên máy runner |
| **4.7** | **Agent team** | Maker "agents/team" (+ maker "built-in/runner") | 0.6: admin/researcher, first setup, admin folder-in-step, marketplace, custom harness đóng, second secret (phối hợp server/web), onboarding. 0.7: writer/builder, plan-before-work, talk-to-agents-anywhere, playbooks, team kits, mandates. 0.8: source mandate + plugin agents + agents dưới scripts/apps. 0.9: dưới walls/home; custom harness doors fixed. 1.0: ổn định. | `crates/team` (tasks/plans/playbooks/mandates/conversations), `crates/cli` (orders/runner/templates), `crates/server` (routes/listing), `crates/contract` (task/plan/run/mandate/message), `crates/review`/`web/`, `kits/dsh`, `kits/space-admin`, `kits/agent-team`, `kits/team-wiki` | `run-dsh-agents`; `start-with-one-line`; `run-plugin-bundles`; `dsh` thật + wall macOS; owner duyệt chi phí trial; walls (0.9); hai door admin |
| **4.8** | **Apps / scripts / plugins** | Maker "scripts/apps" + maker "plugins" | 0.5: không. 0.6: marketplace bước đầu (đã làm 1/9). 0.7: plugin mẫu + kit. 0.8: `run-scripts-in-a-box` P0, `build-apps-in-a-space` P0, `share-plugins`, audit/cost visibility. 0.9: dưới walls; 1.0: plugin dev kit/ecosystem. | `crates/script`, `crates/script-inside` (mới), `box/`, `Cargo.toml`/`deny.toml`/`xtask/boundaries.rs`, `crates/contract` (script/logic/action/app/plugin), `crates/core` (actions/order), `crates/server` (box process, actions, apps), `web/` (app screens), `crates/cli` (`script`, `plugin`), `kits/*` | Owner chọn engine (1.4); `run-plugin-bundles`; `keep-a-space-as-code`; `share-plugins` 2.1/2.2 stop gates; `build-apps` stop gates; owner duyệt public directory + billing |
| **4.9** | **Docs / support / release** | Product-owner + một maker "docs" + checkers + owner | 0.5: limits/SECURITY/release checklist; archive/triage. 0.6: sources/start/agent-team/limits, beta notes, cài đặt. 0.7: public docs, playbooks/mandates/tasks/comments, support channels. 0.8: scripts/apps/plugins/sources docs, team beta notes. 0.9: security/enterprise/upgrade/DR/DPA docs; 1.0: GA docs, plugin/store dev guide, support/SLA. | `docs/`, `knowledge/` (chỉ archive/spec do quy trình), `README.md`, `CHANGELOG.md`, `SECURITY.md`, `CONTRIBUTING.md`, `docs/openapi*.json`, `docs/limits.md` | Mỗi change cập nhật docs trong cùng PR; `cargo xtask verify` có check tài liệu; không viết "đã ship" trước khi ship; "Not proven/Not tested" luôn có |
| **4.10** | **Security (xuyên suốt)** | Reviewer bảo mật + owner + external auditor (0.9/1.0) | 0.5: rà, quyết second secret. 0.6: second secret, threat model sources/reader/harness. 0.7: multi-agent/plan/mandate/conversation threat model. 0.8: script box, plugin supply chain, sources riêng tư, cost ledger. 0.9: walls/SSO/audit/encryption audit ngoài + pen test. 1.0: audit, SBOM, disclosure, ký artifacts. | Toàn bộ; `SECURITY.md`, threat model trong `knowledge/changes/*/design.md`, `deny.toml`, `.github/workflows`, `deploy/` | Reviewer không phải tác giả; không tự duyệt; báo cáo lỗ hổng riêng tư; không claim chứng nhận chưa có |
| **4.11** | **Quality / evals (checker)** | Checker (không đọc code) + lead | 0.5: journey 0.4 không hồi quy. 0.6: eval sources/reader/agents; Quality 8/10. 0.7: eval team/plan/mandate/playbook; Quality. 0.8: speed + test thứ ba + apps/scripts/plugins; Quality. 0.9: walls/SSO/audit/encryption/scale; Quality. 1.0: 8/10, a11y/browser, ecosystem evidence. | `evals/`, `knowledge/Quality.md`, `knowledge/Journeys.md`, verification của change | Owner duyệt chi phí/ luật trước paid run; checker độc lập; kết quả xấu phải ghi; không hạ bar |
| **4.12** | **Localization (EN + VI) và thích ứng UI/UX** | Maker "i18n/UI" + biên tập tiếng Việt native + product-owner + designer + docs/website + checker | 0.6 L0 nền (P1, không chặn gate): locale registry, catalog/runtime, resolution, `lang/dir`, format helper, trích chuỗi lát cắt đầu, pseudo-loc, test. 0.7 L1 tiếng Việt beta: core journeys, pre-app, onboarding/tour, Home, Pages/Today/Tasks/Settings, search/command palette, lỗi luồng; typography/dấu/IME/ngày/số/sort; playbook/plan tiếng Việt; seed/tour/agent reply cốt lõi. 0.8 L2 full EN+VI: toàn bộ UI/pre-app/desktop, CLI help/lỗi người dùng, lỗi server hiển thị, docs T1 + README, website `/vi/` + SEO/hreflang, a11y; bỏ beta nếu gate đạt. 0.9 L3: content language metadata + bản dịch dẫn xuất có provenance/stale, team locale/workspace default, agent reply language + handbook/skill vi, docs T2, RTL/third-language readiness, translation ops. 1.0 L4: hợp đồng catalog/error/locale ổn định, parity EN/VI, adding-language test, docs/site parity. | `web/app`, `web/client`, `web/design` (locale/format/catalog); `web/app/commands.json`; `crates/review/src/built.rs`; `crates/server/src/web.rs`, pre-app HTML; `crates/server/src` (errors/`Accept-Language`); `crates/cli/src` (`--lang`, human messages/help); `desktop/src` (menu/dialog); `crates/core/src/steps/language.rs`, `plan.rs`; `docs/`, `kits/`, `crates/server/src/seed`; tests/`xtask` i18n checks; website ngoài repo | L-D1; locale registry/catalog shape owner; `commands.json` names/`also`; test/pipeline with feature freezes; biên tập Việt + legal; quyết định rename/brand token (D2). Ước lượng sơ bộ 39-67 pw tới 1.0 + ngân sách dịch/biên tập `[assumption]`; chi tiết [localization-plan.md](localization-plan.md) §8-10 |

**Điểm giao chính (interface contracts) cần lead chốt sớm:**

1. `add-sources` ↔ `accept-by-mandate`: format `[mandate]` trong `source.toml` và một commit chung cho source + fact accepted. Chủ: `crates/team` + `crates/contract`. Mốc: trước 0.7 (source mandate).
2. `offer-built-in-agents` ↔ `run-another-harness` ↔ 0.9 walls: admin `calls` và hai door `store.history`/`tasks`. Chủ: `crates/contract`/`crates/server`. Mốc: trước 5.5/5.7 (đóng page).
3. `keep-one-tree` ↔ `save-the-index` ↔ `describe-one-interface` ↔ `find-and-explore`: id/entry/Changed/upto/Sight. Chủ: `crates/contract` (tree), `crates/server` (index/View), `crates/mcp` (find/map). Mốc: gate A (tree) và trước 5.5/5.7. **Nên có một "shape owner" duy nhất cho id/entry** (`crates/contract`).
4. `run-scripts-in-a-box` ↔ `build-apps-in-a-space` ↔ `accept-by-mandate` ↔ `add-sources` ↔ `run-playbooks`: một shape script vào/ra, một process box trong server, chung library. Chủ: `crates/contract` + `crates/script`. Mốc: trước khi bất kỳ chỗ nào gọi box.
5. Brand rename ↔ mọi workstream: danh sách bề mặt đổi/giữ (env/config/TOML/desktop/bundle/header/`sys`/crate) do owner chốt ở 0.5; mọi workstream không được tự đổi tên protocol/store key.
6. `add-second-secret` ↔ `web/` ↔ `crates/server` ↔ `crates/cli` (login): một design, một review bảo mật; không để hai người làm hai kiểu header/ticket.
7. Encryption at rest ↔ backup/restore ↔ index ↔ audit export: một envelope, một chỗ quản lý key; mọi thứ ghi xuống đĩa phải đi qua cùng một lớp.
8. SSO ↔ name ownership (`keep-one-tree` 5.1) ↔ keys.db format: bind subject sau xác nhận; không auto-link email.
9. Localization ↔ mọi workstream UI/CLI/server/docs/agent: một locale registry/catalog format; key/placeholder/plural; `lang/dir`; error code ổn định; `commands.json` tên/`also` bản địa nhưng `id/keys/action` giữ nguyên; brand token (Factkeep/Kepcove) không hardcode; content language/bản dịch không thay đổi contract fact/evidence nếu chưa có proposal. Chủ: i18n maker + lead; mốc: trước L1 (0.7) và trước feature freeze 0.8.

---

## 5. Team roles, staffing, lịch, critical path, buffer

### 5.1 Vai trò và trách nhiệm (theo `knowledge/Team.md`)

| Vai trò | Làm | Không làm | Trong kế hoạch này |
| --- | --- | --- | --- |
| **Owner** | Đặt hướng, thử kết quả, quyết release, tên, licence, chi tiêu; thay đổi Vision; duyệt chi phí chạy model; ký release | Quản lý từng task | Chốt D1–D14 (§7) đúng hạn; duyệt proposal mới; thử bản draft; quyết định dừng/cắt khi kill criterion chạm; không tự chấm điểm kỹ thuật |
| **Lead** | Chia việc, giao branch/worktree, merge, chạy mọi check, báo owner, kiểm chứng báo cáo của maker | Tự chấm việc mình | Giữ board 18 change + change mới; chốt thứ tự merge/gate A/B; xác nhận capacity; từ chối feature vào 0.5; gọi owner khi gate có nguy cơ trượt; không hạ check |
| **Makers** | Mỗi người một phần, từ spec tới green, worktree + branch riêng, theo `factkeep-change` | Sửa phần maker khác, merge | 5 makers (0.6–0.7), 6–7 (0.8–0.9); giao theo "owner of the change" trong proposal; giữ red/green/break trong `verification.md`; cập nhật docs/limits cùng change; báo sớm khi ước lượng lệch |
| **Checker** | Chứng minh bằng agent mới + trình duyệt, chấm Quality, ghi bằng chứng | Đọc code, sửa lỗi tìm thấy | Chạy journey/quality mỗi release; chạy `evals/speed`/`abuse`/`find`; quản lý test thứ ba (không tự build phần nó chấm); kết quả xấu vẫn báo |
| **Reviewers** | Đọc change không phải do mình viết, tìm lỗi và bảo mật; review bảo mật cho second secret/walls/SSO/encryption/script box | Duyệt việc mình viết | 1–2 reviewers, ưu tiên 0.6 second secret, 0.8 script box/plugins, 0.9 walls/SSO/encryption; external auditor 0.9/1.0 |
| **Product-owner / brand / GTM / design** (hỗ trợ, ngoài agent runtime) | Định vị, brand, release plan, docs người dùng, beta notes, thông báo; không sửa code | Quyết định kỹ thuật thay lead | Phối hợp docs/limits, launch notes, "không claim trước", research/support; brand rollout do brand-designer |
| **Support / community** (từ 0.7, có thể kiêm) | Trả lời issue, thu thập lỗi, phân loại P0/P1, cập nhật FAQ/limits; chỉ nhận dữ liệu invented | Hứa SLA 24/7 khi chưa có người trực; thu telemetry | 0.6–0.7: owner/GTM kiêm; 0.9: kênh hỗ trợ + incident playbook; 1.0: SLA nếu bán |

### 5.2 Lịch làm việc (nhịp 2 tuần) và mốc từng release

Giả định ngày làm việc theo giờ Việt Nam; ngày release là ngày gate phải xanh, không phải ngày bắt đầu làm. Mỗi release có một "feature freeze" trước ngày release; sau freeze chỉ fix P0/P1 do lead duyệt.

| Giai đoạn | Ngày | Nhịp / việc chính | Feature freeze | Gate / tag | Việc sau tag |
| --- | --- | --- | --- | --- | --- |
| **0.5** | 01–04/01 | Ngày 1: merge `release/0.5`, verify, walk; Ngày 2–3: archive/triage, rename rehearsal, release notes; Ngày 4: owner thử draft, tag | 03/01 hết ngày | **04/01: v0.5.0** | Chuyển ngay sang nhánh 0.6; brand prep tiếp tục (không công khai) |
| **0.6** | 05–18/01 (2,5 tuần) | Tuần 1: proposals/designs còn thiếu (second secret, source P0), sources part 1, admin/researcher, rename; red/green; bắt đầu reader/quote. Tuần 2: reader/quote, admin folder-in-step, second secret, marketplace, brand switch, ký app; giữa tuần 2: review bảo mật + checker; cuối tuần 2: trials thật, Quality, beta notes | 15/01 hết ngày | **18/01: v0.6.0**, private beta (mời) | 0.7 bắt đầu trên nhánh từ 15/01 (không chờ tag nếu không đụng file đang freeze); beta feedback 3 ngày đầu |
| **0.7** | 19/01–01/02 (2 tuần) | Tuần 1: writer/builder templates, plan-before-work, talk-to-agents (phần 1–2), playbooks app, mandate checks; walk; Tuần 2: trials (plan 100 file, mandate 100, playbook), team kits đo, public beta readiness (ký, cài, start), docs; checker/Quality; owner thử | 29/01 hết ngày | **01/02: v0.7.0**, public beta | 0.8 bắt đầu từ 28/01 cho phần tách biệt (scripts engine trial, sources connectors) |
| **0.8** | 02–15/02 (2 tuần; đề xuất 3 tuần — D8) | Tuần 1: script box (engine, 2 crate, library), apps logic/actions, plugins form, sources git/rest/claude; Tuần 2: query order, upkeep, app screens, plugin tests, plugin 5 người, cost visibility, measure/test thứ ba nếu duyệt; walk/Quality; team beta notes | **11/02** (hoặc 25/02 nếu 3 tuần) | **15/02: v0.8.0** (hoặc dời) | 0.9 bắt đầu ngay: tree/rights + proposal SSO/audit/encryption; audit ngoài đặt lịch |
| **0.9** | 16/02–01/04 (6–6,5 tuần) | Tuần 1–2: tree bước 1–4 (nếu chưa), proposals + owner go cho SSO/audit/encryption, fix admin doors; Tuần 3–4: rights bước 5–8, SSO, audit export, encryption; Tuần 5: attack/two-world, migration, encryption backup/rotate, SSO/audit tests; Tuần 6: external audit + fix, Quality, docs, RC; Tuần 7 (nếu cần): retest, owner thử | 25/03 hết ngày | **01/04: v0.9.0 RC** | 4 tháng ổn định; chỉ fix lỗi/audit/ecosystem; không feature mới |
| **1.0** | 02/04–31/07 (4 tháng) | Tháng 4: sửa RC/audit, migration/upgrade/DR, plugin/store dev kit, tuyển 2 store + 5 plugin bên thứ ba; Tháng 5–6: ecosystem support, a11y/browser, support docs, pricing/packaging, audit retest; Tháng 7: feature freeze, GA checklist, owner sign-off; 6 tháng tương thích phải đủ hoặc owner chốt lại | 15/07 hết ngày | **31/07: v1.0.0 GA** | 1.x: chỉ fix; tính năng mới theo nhu cầu có named user |

**Nhịp trong một sprint 2 tuần (đề xuất):**

- Ngày 1: lead chốt scope/gate, giao branch; owner xác nhận quyết định còn treo; makers viết proposal/spec còn thiếu (nếu chưa có).
- Ngày 2–4: red test + green cho phần rủi ro nhất; review sớm cho shape `contract`; không chờ tới cuối sprint mới review shape.
- Ngày 5: checkpoint giữa sprint: so ước lượng vs thực tế; cắt P1 nếu >20% lệch; báo owner nếu gate có nguy cơ.
- Ngày 6–8: hoàn thiện, breaks-on-purpose, walk; checker bắt đầu journey.
- Ngày 9: feature freeze; `verify`; checker chấm Quality; owner thử build; sửa blocker.
- Ngày 10: release train, tag, thông báo; hồi tố (retro) ngắn: cái gì lệch, cập nhật ước lượng.

### 5.3 Capacity, ước lượng và phương án điều chỉnh (phát hiện chính)

**Giả định:** 1 maker = 1 pw/tuần; release 2 tuần = 10 pw/maker; 0.6 = 2,5 tuần = 12,5 pw/maker; 0.9 = 6,5 tuần = 32,5 pw/maker. Chưa gồm lead/checker/reviewers/owner/design. Số liệu từ bảng ước lượng từng release.

| Release | Cửa sổ | Demand ước lượng (pw) | Capacity 5 makers | Capacity 6 makers | Kết luận |
| --- | --- | --- | --- | --- | --- |
| 0.5 | 1 tuần | 2.9–4.5 | 5 | 6 | Vừa (ít buffer) |
| 0.6 | 2,5 tuần | 12.7–20.4 | 12.5 | 15 | **Thiếu**; cần cắt P1 hoặc 6–7 makers |
| 0.7 | 2 tuần | 12.5–17.0 | 10 | 12 | **Thiếu** 25–70%; cắt P1 hoặc 6–7 makers |
| 0.8 (Phương án B: không tree) | 2 tuần | 15.0–22.0 | 10 | 12 | **Thiếu nặng**; cần 7 makers hoặc 3 tuần hoặc cắt apps/scripts |
| 0.8 (Phương án A: có tree) | 2 tuần | 24.5–35.5 | 10 | 12 | **Không khả thi** với 4–6 makers; rủi ro cao cho format bump |
| 0.9 (nếu 0.8 có tree) | 6,5 tuần | 17.0–25.5 | 32.5 | 39 | Vừa, còn buffer nếu 6 makers |
| 0.9 (nếu 0.8 **không** có tree) | 6,5 tuần | 28.0–40.5 | 32.5 | 39 | **Chỉ vừa** với 6–7 makers, không Postgres/S3/cloud, ít buffer |
| 1.0 | 4 tháng (17 tuần) | 15.0–24.0 | 85+ | 102 | Thoải mái; rủi ro là bằng chứng 6 tháng + audit/ecosystem |

**Ba phương án (owner chốt D8):**

| Phương án | Cách làm | Ưu | Nhược |
| --- | --- | --- | --- |
| **A. Giữ nguyên kế hoạch ngày** | Tree (keep-one-tree 1–4) + interface + index + find ở 0.8; rights + SSO/audit/encryption ở 0.9 | Đúng ngày dự kiến; tree xong sớm để 0.9 chỉ còn rights | 0.8 cần 24.5–35.5 pw vs 10–12 pw → phải 8–10 makers hoặc 0.8 thực chất là 4–5 tuần; format bump dưới áp lực 2 tuần = rủi ro mất dữ liệu; 0.9 vẫn 17–25 pw + cloud/Postgres nếu có |
| **B. Đề xuất: dời tree/interface/index sang 0.9** | 0.8 chỉ scripts/apps/plugins + sources mở rộng + measure + cost (15–22 pw, cần 7 makers hoặc 3 tuần); 0.9 làm tree + rights + SSO/audit/encryption + migration (28–40.5 pw, cần 6–7 makers, không Postgres/S3/cloud thật) | 0.6/0.7 giữ ngày; 0.8 có thể trượt 1 tuần mà vẫn còn 5,5–6 tuần cho 0.9; tree + rights liền nhau trong một cửa sổ dài, giảm rủi ro format; 0.9 gate gồm bảo mật + walls + RC | 0.9 rất nặng; phải cắt Postgres/S3 khỏi 0.9 (hoặc dời); "2 stores" của 1.0 phụ thuộc store hiện có/bên thứ ba; cần 6–7 makers |
| **C. Giữ ngày + giảm tính năng** | Bỏ/hoãn scripts P0 hoặc apps P0 hoặc share plugins đến 1.x; giữ tree ở 0.8 | Vừa capacity 5 makers | Mất giá trị "apps/plugins" của định vị 0.8; 1.0 ít tính năng hơn; không khuyến nghị |

**Khuyến nghị:** **Phương án B + 6–7 makers từ 0.8 + Postgres/S3 ra ngoài 0.9** (làm ở 1.0/post-1.0 nếu có named user); giữ 0.6/0.7/0.8 ngày nếu đạt gate, 0.8 có thể +1 tuần và 0.9 vẫn còn ≥5,5 tuần; nếu 0.8 cần 3 tuần, 0.9 còn 5,5 tuần (6–7 makers = 33–38,5 pw) — đủ cho 28–40,5 nếu cắt Postgres/S3/cloud/P1. Nếu owner không tăng người và không cho dời: buộc phải chọn Phương án C (cắt apps hoặc scripts), và ghi rõ trong release notes; **không** làm tree trong 2 tuần.

### 5.4 Critical path

1. **Owner decisions (D1–D14)** → đặc biệt D2 rename/legal (chặn public switch 0.6), D1 cloud (chặn 0.8/0.9 kế hoạch), D3/D4 privacy/encryption (chặn proposal 0.9), D8 dates/staffing (chặn 0.8/0.9), D9 sources (chặn add-sources design).
2. **add-sources P0** → quote-check + reader → real connector E2E → gate 0.6 → source mandate (0.7) → sources mở rộng (0.8).
3. **offer-built-in-agents admin/researcher** → trial thật → admin→builder handoff (0.7) → agent team.
4. **second secret** → sign-in/frame an toàn → private beta trên máy có chương trình lạ; review bảo mật → 0.9 audit.
5. **plan-before-work** (phụ thuộc 0.6 built-in + write-documents) → playbook/mandate/conversation; trượt 0.6 kéo 0.7.
6. **keep-identity + describe-properties** (hai change nền chưa xong) → tree → index → interface → find → **walls** (5–8) → SSO/audit/encryption dưới walls → external audit → RC → GA.
7. **Script box** → apps/actions → plugin scripts → mandate checks trong box → apps/plugins dưới walls.
8. **External audit + 6-month ecosystem evidence** → GA.
9. **Rename/legal/domain + signing/notarization** → public beta (0.7) → GA artifacts.

### 5.5 Buffer và quy tắc xử lý trượt

- **Buffer:** 20–30% mỗi release (đã phản ánh một phần trong khoảng ước lượng; capacity ở trên chưa gồm buffer). Không dùng buffer cho scope mới; chỉ cho phát sinh trong scope đã chốt.
- **Quy tắc trượt:** nếu giữa sprint đánh giá >20% lệch: (1) cắt P1 trước; (2) nếu còn lệch, báo owner chọn: dời ngày hoặc cắt scope P0; (3) nếu 0.6 trượt, dời 0.6–0.8 mỗi bản 1 tuần (theo release plan), 0.9 giữ 6 tuần bằng cách cắt Postgres/S3/P1; (4) **không** dời 1.0 nếu chưa đủ gate, trừ khi owner quyết định và ghi rõ.
- **Không hạ gate:** Quality <8, real E2E thiếu, security audit còn high/critical, P0 mở, migration chưa test → không release/không GA.
- **Escalation:** lead báo owner ngay khi (a) maker ước lượng lệch >30%; (b) test phát hiện lỗi dữ liệu; (c) lỗ hổng bảo mật; (d) quyết định owner chưa có trước hạn; (e) flake mới ở CI/walk.
- **Retro sau mỗi release:** cập nhật ước lượng, capacity, rủi ro, chính kế hoạch này (giữ sổ).

### 5.6 Staffing đề xuất theo release [assumption]

| Release | Makers cần | Phân bổ chính | Checker/Reviewer | Ghi chú |
| --- | --- | --- | --- | --- |
| 0.5 | 3–4 (part-time) | 1 release/hardening, 1 rename rehearsal, 1 archive/triage, 1 docs/security | Checker chạy journey 0.4; 1 reviewer | Tuần ngắn; không cần 5 makers |
| 0.6 | **6** (hoặc 5 + cắt P1) | 2 sources, 1 agents/runner, 1 server/web (second secret), 1 marketplace/CLI/rename, 1 desktop/signing/docs | 1 checker + 1 reviewer bảo mật + 1 reviewer UI | Nặng nhất; nên có 1 người chuyên `crates/server` + `web` cho second secret |
| 0.7 | **6–7** | 1 plan, 1 talk/conversation, 1 playbooks/mandates, 1 built-in/team, 1 CLI/kit/onboarding, 1 docs/release, 1 dự phòng | 1 checker + 1 reviewer + 1 reviewer bảo mật | Trial thật chiếm thời gian owner + checker |
| 0.8 | **7** (Phương án B) | 2 scripts/apps, 1 plugins, 1 sources mở rộng, 1 server/web (box, apps), 1 measure/cost/evals, 1 docs/release | 1 checker + 1–2 reviewer (supply chain/scripts) | Nếu Phương án A: 9–10 makers hoặc không khả thi |
| 0.9 | **6–7** | 2 tree/walls (`contract`/`core`/`store`), 1 server/view/index, 1 SSO/audit, 1 encryption/ops, 1 compliance/migration, 1 dự phòng/docs | 1 checker + 2 reviewer (bảo mật) + external auditor | Không Postgres/S3/cloud thật; nếu có, +2–3 makers |
| 1.0 | 5–6 (part-time) | 1–2 sửa lỗi/audit, 1 ecosystem/plugin-dev, 1 migration/support, 1 docs/release, 1 dự phòng | Checker 8/10 + a11y; external auditor | 4 tháng; không feature mới |

**Kỹ năng cần có:** Rust (`contract`/`core`/stores), server + HTTP + React (`crates/server`, `web`), CLI/runner/proxy (`crates/cli`), security review, Tauri/macOS signing, docs. Nếu thiếu người: ưu tiên `crates/contract` + `crates/server` + reviewer bảo mật; không giao walls/SSO/encryption cho người chưa review bảo mật.

---

## 6. Những gì không làm trong 1.0

Nguyên tắc: làm đúng một việc (fact ledger + agent workspace có bằng chứng), không đua bề rộng. Mỗi mục dưới đây là **có chủ đích**, không phải quên.

| Không làm trong 1.0 | Vì sao (product truth / nguồn) | Khi nào xem lại |
| --- | --- | --- |
| **Feature parity với Notion**: database đầy đủ, template gallery, công thức nâng cao, dashboard builder, wiki publish, AI meeting notes/notetaker, web clipper, email-to-page | `knowledge/Foundation.md`: không làm visual designer/word processor/dashboard; lợi thế là fact ledger + duyệt + agent team, không phải bề rộng; bán "Notion clone" là định vị thua | Chỉ khi có khách trả cho một use case cụ thể và một proposal riêng; không làm trong 1.0 |
| **Mobile full app (iOS/Android)**, app store, offline-first mobile | Chỉ Mac desktop + web responsive được thử thật; mobile full app là một sản phẩm khác; nguồn lực 0.5–1.0 dồn vào web/desktop/server | Sau 1.0 nếu có nhu cầu thật; có thể làm companion nhỏ (không hứa trước) |
| **Ghi chú cuộc họp / transcription / calendar / email client** | Không phải bài toán fact ledger; cạnh tranh trực tiếp với sản phẩm chuyên dụng; `Foundation` không làm | Không trong 1.0 |
| **Vector database / semantic search mặc định** | Vision: "not a vector database"; `find-and-explore` nói rõ: SQLite vẫn là store, meaning search là tuỳ chọn tắt, chỉ khi test cho thấy words miss quá nhiều + owner đổi Vision | Chỉ khi test chứng minh cần + owner sửa Vision + có proposal riêng; không trong 1.0 |
| **Marketplace payments / stars / reviews / paid plugins / usage counts** | `share-plugins` không làm payment/stars/reviews/count; `Foundation`: không làm plugin shop; open-source core + directory là đủ | Sau 1.0 nếu ecosystem lớn; cần legal/thuế/payment riêng |
| **Hosted multi-tenant cloud, multi-region, managed database dùng chung** | Vision: "not a hosted service"; cloud cần owner đổi Vision; mặc định self-host; nếu duyệt chỉ single-tenant pilot (0.9/1.0) | Sau khi owner đổi Vision + có khách trả + proposal; không mặc định |
| **Multi-region / Kubernetes operator / autoscaling** | Chưa có khách; vận hành phức tạp; deploy đơn giản (systemd/launchd/container/Caddy) là đủ cho 1.0 | Sau 1.0 nếu có khách enterprise trả |
| **E2E encryption / client-side per-page encryption / secrets vault** | Chưa có thiết kế; phá search/index/agent đọc qua server; Vision "tool that calls a model by itself" không liên quan nhưng E2E cần mô hình khác; 0.9 chỉ at rest | Sau 1.0 nếu có khách trả + proposal riêng; có thể dùng crypto-shred nếu per-space key được duyệt |
| **Tự động dịch fact/quote/nguồn hoặc thay bản gốc bằng bản dịch** | Phá provenance: quote-check phải đối chiếu nguồn gốc; bản dịch có thể làm sai số/ngày/phủ định/giới hạn; người dùng phải thấy bản gốc | Sau 1.0, nếu có: chỉ bản dịch dẫn xuất có nguồn, nhãn và người duyệt; không tự động thay bản gốc |
| **Dịch toàn bộ `knowledge/` nội bộ, tài liệu kỹ thuật nội bộ hoặc màn hình legacy đang loại bỏ** | Tiếng Anh là ngôn ngữ kỹ thuật/contributor; dịch 765 file knowledge (~723k từ) không phải giá trị người dùng; legacy code sẽ bị bỏ | Không trong 1.0; chỉ docs người dùng T1/T2, website/legal; xem L-D1 |
| **Ship ngôn ngữ thứ ba/RTL trước 1.0** | Chưa có người dùng/dịch/QA/legal; EN+VI chưa đạt; rủi ro layout/bidi | Chỉ readiness (registry, logical CSS, dry-run) trong 0.9/1.0; chọn ngôn ngữ theo cầu thực tế + owner duyệt |
| **Per-page per-person ACLs, deny rules, quyền âm** | Thiết kế `keep-one-tree` 9 đã bác: quyền chỉ ở space, share page với space, desk; rights only add; deny rule làm thứ tự luật phức tạp | Sau 1.0 nếu khách enterprise yêu cầu thật; cần proposal riêng |
| **SAML / SCIM / LDAP** | 0.9 chỉ OIDC; SAML/SCIM chỉ khi có khách trả + owner duyệt; SCIM là dự án riêng | Khi có khách enterprise trả; không hứa trong 1.0 |
| **SDKs TypeScript/Python, thư viện client, renderers, selectors** | Roadmap: "wait for a user who needs them"; `describe-one-interface` nói SDK chưa làm; OpenAPI + CLI + MCP đủ cho 1.0 | Khi có named user; có thể 1.x |
| **Postgres / S3 nếu không có named user** | Roadmap: "Each has one named user who waits for it"; S3 owner đã yêu cầu nhưng vẫn cần user; Postgres chưa có user; tree chưa xong thì làm store mới là làm hai lần | Khi có named user + owner duyệt; 0.9/1.0 tuỳ D6 |
| **Scheduler / pipeline language / cron của riêng ta / Airflow** | `Foundation`: không làm scheduler/pipeline; runner chỉ chạy connector theo nguồn đã duyệt + trigger của bundle; playbook event hữu hạn | Không trong 1.0; dùng cron/CI của người dùng |
| **Chat/message bus giữa agent với agent (A2A, agent-to-agent), chat room, kênh chat trước** | `talk-to-agents-anywhere` không làm agent-agent message; `D-agents-share-the-ledger`; Vision: không chat app; agent làm việc qua task/fact | Không trong 1.0; nếu cần, dùng MCP/A2A ngoài |
| **General webhook / inbound event / web UI cho người ngoài không login** | `add-sources` không làm webhook; cần key riêng/proposal; `build-apps` không làm app không login | Sau 1.0 nếu có nhu cầu |
| **Xoá fact / viết lại lịch sử / "quên" từng fact** | `D-commits-add-versions`: history chỉ thêm; limits: không có cách xoá fact, đừng ghi secret; retention/erasure xử lý bằng policy + space deletion/crypto-shred (D4) | Policy 0.9; xoá từng fact cần thiết kế riêng, sau 1.0 nếu có khách trả |
| **Windows/Linux agent runner có wall** | Wall là `sandbox-exec` của macOS; Linux/Windows runner chưa có; DeepAgent chỉ Mac | Sau 1.0 nếu có nhu cầu; không hứa "chạy agent trên mọi HĐH" |
| **Mobile push, native Mac notifications nâng cao, auto-update desktop** | Desktop chưa tự cập nhật, chưa mở server team khác; 0.9/1.0 có thể thêm auto-update nếu owner duyệt | 1.x nếu là blocker beta/khách |
| **24/7 support, SOC2/ISO/PCI certification, uptime SLA** | Chưa có người trực/audit chứng nhận; không claim trước; 0.9 audit bảo mật không đồng nghĩa chứng nhận | Sau 1.0 khi có khách trả + ngân sách |
| **Billing theo token / markup token / credit AI** | Positioning: không markup token, BYO model/agent; Factkeep biết token không biết giá | Không trong 1.0 |
| **Notion import full fidelity / Apple Notes import / migration không mất định dạng** | Vault/Obsidian đã có; Notion export/CSV chỉ là plugin nếu làm; full fidelity là dự án riêng | Sau 1.0 nếu có nhu cầu |
| **Multi-user real-time co-editing một block, offline sync, CRDT** | `describe-one-interface` không làm typing cùng block; app dùng save + conflict hiện có; không cần cho 1.0 | Sau 1.0 nếu có nhu cầu thật |
| **Graph database, dedicated search cluster, cache server** | `find-and-explore`: links/sources/tree là bảng trong index SQLite; không graph DB; `Foundation`: không search database riêng | Khi có số đo chứng minh cần; không trong 1.0 |

---

## 7. Quyết định owner cần chốt

Đây là các quyết định **chặn hoặc định hình** kế hoạch; mỗi mục ghi rõ ngày cần, hệ quả nếu chưa có, và đề xuất của product-owner (chỉ là đề xuất, không phải quyết định).

### D1. Cloud / hosted và Vision

- **Bối cảnh:** `knowledge/Vision.md` nói rõ "not a hosted service"; positioning đề xuất open-source self-host + cloud/Pro/Teams là giả thuyết; release plan đặt 0.9 là "Security, cloud & enterprise" với cloud decision. `add-sources` design cũng cần owner sửa Vision: "It may also read the sources that a person approved, every few minutes" (vì Vision nói không phải general scheduler).
- **Cần chốt:** (a) có làm hosted Kepcove Cloud không, hay mặc định self-host + managed support; (b) có sửa Vision cho source rounds không; (c) nếu có cloud: mô hình nào (single-tenant, không multi-region), ai vận hành, ngân sách; (d) thời điểm bán.
- **Đề xuất:** không làm multi-tenant cloud trước 0.9; quyết định ở 0.7; nếu duyệt, 0.9 chỉ single-tenant pilot + billing + SSO/audit/encryption; nếu không, 0.9 là managed self-host/support và marketing không bán cloud. **Sửa Vision cho source rounds sớm** (0.5/0.6) vì cần cho `add-sources`.
- **Hạn:** 0.5 cho Vision source; 0.7 cho cloud go/no-go.
- **Nếu chưa chốt:** 0.8/0.9 không có cloud; không bán cloud; marketing/GTM phải bỏ cloud offer.

### D2. Rename Factkeep → Kepcove (và dữ liệu người dùng)

- **Bối cảnh:** brand strategy đề xuất A' (Kepcove là brand công khai duy nhất, Factkeep rút); v0.4 vẫn dùng Factkeep ở mọi nơi: repo `minhlucvan/factkeep`, crate `factkeep-*`, binary `factkeep`, env `FACTKEEP_*`, config `~/.config/factkeep`, `factkeep.toml`/`.factkeep.toml`, `dev.factkeep.desktop`, header `x-factkeep-protocol`, `sys` keys. FactKeep Limited/factkeep.io/factkeep.com/repo cùng ngách (theo research, cần legal xác nhận).
- **Cần chốt:** (a) xác nhận A' hay không; (b) legal/domain/handle (điều kiện tiên quyết); (c) phạm vi đổi: **tối thiểu** bề mặt công khai (repo, binary/CLI, package, desktop app/bundle id, docs/URL, kits, gói Claude Code, tên thư mục config mới) hay **tối đa** đổi cả crate nội bộ; (d) alias `factkeep` trong bao lâu (đề xuất: một release, 0.6–0.7, shim in cảnh báo); (e) tên nào **không đổi** (đề xuất: `x-factkeep-protocol`, `sys` keys/reserved names, store format, dữ liệu cũ — vì đó là protocol/dữ liệu, không phải brand; đổi sẽ phá client/format).
- **Đề xuất:** A'; 0.5 rehearsal; 0.6 public switch bề mặt công khai + alias; 0.7 hoàn tất onboarding/cài đặt; renaming crate nội bộ để sau 1.0 hoặc một commit cơ học riêng (nếu làm, phải giữ type/API tương thích và test); giữ env/TOML/config đọc tên cũ trong ít nhất một release; backup trước khi đổi desktop data dir.
- **Hạn:** legal/domain trước 0.6 public switch; phạm vi chốt trong 0.5.
- **Nếu chưa chốt:** 0.6 private beta có thể chạy dưới tên cũ (không public switch), 0.7 public beta trượt; brand/marketing plan phải làm lại.

### D3. Phạm vi privacy: space-level hay page-level?

- **Bối cảnh:** `keep-one-tree` 9 (thiết kế cuối) nói quyền chỉ ở **members của space**, **share page với space**, và **desk**; "a right on any page, as this plan had it before, is gone"; `Not in this change`: "A wall for reading at a single page. It stands at a space and at a desk"; rights only add, no deny; vault has no walls; ngoài server không bảo vệ được. Trong khi một số tài liệu/GTM nói "private spaces/page rights".
- **Cần chốt:** có chấp nhận mô hình space + sharing + desk (không có ACL từng page cho từng người) cho 0.9/1.0 không; có cần "ẩn page trong space" cho một cá nhân không; có cần deny rule không; có chấp nhận vault không có walls không.
- **Đề xuất:** chấp nhận mô hình space/share/desk cho 0.9; nói rõ trong docs/limits và marketing ("private spaces, shared pages, personal desks"; không nói "mọi page có quyền riêng"); per-page/per-person ACL chỉ làm nếu có khách trả + proposal riêng (không trong 1.0).
- **Hạn:** trước khi viết proposal/tasks 0.9 (0.7–0.8).
- **Nếu chưa chốt:** 0.9 walls có thể bị thiết kế lại giữa chừng → trượt RC; không được đóng page bằng thiết kế cũ.

### D4. Privacy/encryption scope và retention/erasure

- **Bối cảnh:** v0.4 không mã hoá gì; "No encryption. The rights on your files are the only protection"; fact không xoá được; "Do not write secrets or personal data in a fact: an old version stays readable". Enterprise/DPA thường hỏi encryption at rest, xoá dữ liệu, subprocessor.
- **Cần chốt:** (a) 0.9 có encryption at rest bắt buộc không, hay opt-in? (b) scope: at rest folder server + backup; có per-space key/crypto-shred không; có E2E/client-side không; (c) retention/erasure policy: không ghi dữ liệu nhạy cảm, xoá space + backup expiry, crypto-shred, legal hold; (d) ai giữ KEK/escrow; (e) văn bản DPA/privacy/terms.
- **Đề xuất:** 0.9 **at rest** opt-in (không mặc định) cho folder server + backup; per-space key/crypto-shred chỉ nếu owner muốn đường xoá dữ liệu/khách enterprise; **không E2E trong 1.0**; policy: không ghi secret/personal data vào fact, xoá cả space, backup expiry, DPA ghi rõ ledger không xoá version; không bán enterprise nếu chưa có policy.
- **Hạn:** trước proposal encryption/retention (0.8), để kịp build 0.9.
- **Nếu chưa chốt:** 0.9 có thể bỏ encryption khỏi gate (nói rõ), không bán enterprise; hoặc trượt RC.

### D5. SSO / enterprise scope

- **Bối cảnh:** chưa có proposal; release plan ghi "SSO/OIDC (SAML nếu enterprise cần); SCIM? (chỉ nếu có khách); audit export; admin controls; roles/scopes"; compliance readiness nhưng không claim SOC2 nếu chưa có.
- **Cần chốt:** OIDC trong 0.9 (đề xuất có); SAML/SCIM/LDAP (đề xuất không, trừ khi khách trả); group→role mapping (đề xuất có nếu rẻ, nếu không admin gán); audit export scope/format (đề xuất JSONL + hash chain + verify, không SIEM); có thuê external audit 0.9 không; ai trả chi phí; có làm compliance chứng nhận không (đề xuất không trong 1.0).
- **Hạn:** 0.8 (trước khi viết proposal/tasks), để 0.9 build kịp.
- **Nếu chưa chốt:** 0.9 không có SSO → enterprise pilot/GTM trượt; có thể chỉ bán self-host cho team nhỏ.

### D6. Postgres / S3 timing

- **Bối cảnh:** Roadmap: "Then, in the order real users ask: Postgres, S3, SDKs... Each has one named user who waits for it"; owner đã yêu cầu S3 25/12/2026; Postgres chưa có user; tree (entries) chưa xong; mỗi store mới phải pass conformance + tree + walls.
- **Cần chốt:** có named user cho Postgres/S3 không; có duyệt làm trong 0.9 không (cần +6–10 pw + hạ tầng test/bucket); xác nhận 1.0 gate "2 store + 5 plugin" được hiểu thế nào: release plan ghi "2 store ổn định (vault + SQLite; Postgres/S3 nếu làm)" ở 0.9 và "2 store + 5 plugin bên thứ ba" ở 1.0, còn Roadmap ghi "Two stores and five plugins **by others**" — cần owner nói rõ "2 store" có phải **do người khác viết** không, hay vault + SQLite của ta được tính.
- **Đề xuất:** S3 sau tree (0.9) chỉ khi có named user + bucket; Postgres **không** trong 0.9, để 1.0/post-1.0 nếu có named user; 0.9 gate không phụ thuộc; nếu owner muốn cả hai trong 0.9, cần +2–3 makers hoặc bỏ bớt P1 khác.
- **Hạn:** 0.8 (để 0.9 lên kế hoạch) và trước 0.9 freeze.
- **Nếu chưa chốt:** mặc định không làm; ghi limits; 0.9 gate dùng vault + SQLite; 1.0 cần owner xác nhận cách tính "2 store by others" trước khi tuyển ecosystem (D11).

### D7. Pricing / mô hình thu tiền

- **Bối cảnh:** positioning đề xuất: open-source self-host miễn phí; Cloud/Pro **$12–15/user/tháng** (năm), Teams **$20–25/user/tháng**, Enterprise custom; không markup token; giá là giả thuyết cần test. Release plan: 0.8 team beta bắt đầu thu tiền; 0.9 cloud/enterprise; 1.0 GA.
- **Cần chốt:** (a) open-source core có miễn phí vĩnh viễn không (đề xuất có, theo định vị); (b) bán gì: hosted/managed, support, license self-host, hay cả ba; (c) cơ chế entitlement nếu self-host license (license key offline? honor system? không làm yếu core); (d) pricing test với 10–15 team; (e) ai xử lý payment/thuế/hoá đơn/refund; (f) có "founding price"/giới hạn không.
- **Đề xuất:** open-source core miễn phí; thu tiền từ hosted single-tenant + support/enterprise (nếu D1 duyệt) hoặc license self-host cho team (nếu owner chọn); **không** token markup/credit; test $12–15/$20–25 như giả thuyết, không công bố là giá chốt khi chưa test; billing chỉ làm khi owner chốt mô hình; 0.8 team beta có thể thu thử với hợp đồng pilot, không cần billing tự động ngay.
- **Hạn:** 0.7 (trước 0.8 billing), để kịp 0.9 cloud/enterprise.
- **Nếu chưa chốt:** 0.8 không thu tiền; team beta miễn phí/pilot; 1.0 chỉ bán support/managed nếu có.

### D8. Ngày hay scope: 0.8/0.9 và staffing

- **Bối cảnh:** release plan hiện đặt `search/index/tree` ở 0.8 và `private spaces + desks` ở 0.9. Ước lượng bottom-up (§5.3) cho thấy 0.8 (2 tuần) cần 15–22 pw (Phương án B) hoặc 24.5–35.5 pw (Phương án A) so với 10–12 pw của 5–6 makers; 0.9 (6,5 tuần) cần 17–25.5 pw nếu tree ở 0.8, hoặc 28–40.5 pw nếu tree ở 0.9; Postgres/S3/cloud cộng thêm.
- **Cần chốt:** chọn Phương án A/B/C (§5.3); có tăng 6–7 makers từ 0.8 không; 0.8 có được 3 tuần không; Postgres/S3/cloud có ra khỏi 0.9 gate không; mốc 0.6/0.7 có giữ không; 0.9 RC 01/04 có giữ không; 1.0 31/07 có giữ không.
- **Đề xuất:** Phương án B + 6–7 makers + Postgres/S3/cloud ngoài gate 0.9; 0.6/0.7/0.8 giữ ngày nếu gate đạt (0.8 có thể +1 tuần); 0.9 có ≥5,5 tuần; 1.0 giữ 31/07 chỉ khi 0.9 RC 01/04 và gate 6 tháng/audit/ecosystem đạt; không hạ gate.
- **Hạn:** 04/01 (chốt scope 0.6), 01/02 (chốt 0.8/0.9).
- **Nếu chưa chốt:** mặc định kế hoạch sẽ trượt ở 0.8/0.9 hoặc phải cắt tính năng giữa chừng — cả hai đều tệ hơn chốt sớm.

### D9. Thông số cho sources (từ `add-sources/design.md` "For the owner")

- **Cần chốt:** (1) runner được đọc sources đã duyệt mỗi vài phút → sửa Vision; (2) nguồn riêng tư chỉ trong space một người (đề xuất có; chia sẻ cho team cần change riêng); (3) giới hạn ban đầu: đọc 1 lần/giờ, 12 lần/ngày/nguồn, item giữ 30 ngày, 1.000 item/100 MB mỗi round (đây là đoán, cần owner xác nhận); (4) bar để reader được chạy dưới mandate: ≤3/100 fact sai khi owner soi một lần; (5) webhook/nhận từ ngoài để sau; (6) có làm private source ở 0.6 hay 0.7/0.8.
- **Đề xuất:** chấp nhận các giới hạn trên (ghi là "đoán ban đầu", đo lại); bar ≤3/100; private source ở 0.7/0.8 (0.6 chỉ public source); webhook sau 1.0.
- **Hạn:** trước khi build P0 (0.5/0.6).

### D10. Second secret: một tab hay cả phiên, TLS hay không

- **Bối cảnh:** proposal `add-second-secret` nêu hai câu hỏi: secret cho một tab hay tất cả tab; áp dụng cả khi có TLS hay chỉ không TLS. Đề xuất 0.6 (hoặc 0.5 nếu muốn vá sớm — không khuyến nghị vì 0.5 là hardening).
- **Đề xuất:** một secret cho cả phiên trình duyệt (không bắt đăng nhập lại mỗi tab) + áp dụng cả khi có TLS (một đường code, ít lỗi hơn); ticket một lần/ngắn hạn cho frame/file; test hai tab, đăng xuất, hết hạn; docs rõ còn lại.
- **Hạn:** trước khi viết tasks 0.6 (0.5).

### D11. Gate 1.0: 6 tháng ecosystem vs 31/07

- **Bối cảnh:** Roadmap: "Two stores and five plugins by others pass the suites for six months". Release plan ghi "6 tháng plugin/store tương thích (từ 0.6/0.7)". Nhưng tính ngày: 0.6 (18/01) + 6 tháng = 18/07 (vừa 31/07); 0.7 (01/02) + 6 tháng = 01/08 (đã quá 31/07); 0.8 (15/02) + 6 tháng = 15/08; 0.9 (01/04) + 6 tháng = 01/10. Trong khi plugin form đầy đủ chỉ có ở 0.8 (`share-plugins`) và store contract chỉ đóng băng sau tree (0.8 hoặc 0.9). Vậy nếu hiểu đúng "2 store + 5 plugin by others, pass suite 6 tháng" thì **31/07/2027 không thể đạt** cùng lúc với việc ship các tính năng đó trong 0.8/0.9. Đây là mâu thuẫn thời gian thực sự, không phải chi tiết hành chính.
- **Cần chốt:** (a) có giữ gate "2 store + 5 plugin bên thứ ba, 6 tháng" nguyên nghĩa không; (b) nếu giữ: chọn mốc bắt đầu (0.6/0.7 cho phần đã ổn định, phần còn lại sau 0.8/0.9) → GA muộn nhất là ~01/2028 cho store, hoặc dời GA; (c) nếu không dời: định nghĩa lại gate thành "2 store (vault + SQLite) + 5 plugin bên thứ ba pass suite tại RC; 6 tháng tương thích là cam kết 1.x (đo tiếp sau GA)" — đây là **đổi gate**, cần owner nói rõ và ghi vào Roadmap/CHANGELOG, không được âm thầm; (d) ai tuyển/hỗ trợ ecosystem (bắt đầu từ 0.7/0.8, không phải 1.0).
- **Đề xuất:** không đổi gate một cách âm thầm. Nếu owner ưu tiên ngày 31/07: chọn phương án (c) và ghi rõ "6 tháng tương thích là cam kết sau GA, đo trên 1.x"; nếu owner ưu tiên gate Roadmap: dời GA sang ~Q1/2028 (sau khi tree/store + plugin form ổn định 6 tháng) và giữ 0.9 RC 01/04 như bản ổn định cho người dùng trước. Không khuyến nghị hạ gate mà không ghi rõ.
- **Hạn:** 0.7 (để kịp tuyển ecosystem).

### D12. Người dùng hiện có và migration khi đổi tên/format

- **Cần chốt:** ai đang dùng 0.4 (nếu có), họ được hỗ trợ thế nào (backup, alias, hướng dẫn, kênh hỗ trợ); desktop data dir khi đổi tên; có giữ `factkeep` alias bao lâu; có cần công cụ migrate tự động không; có cam kết không mất dữ liệu bằng văn bản không.
- **Đề xuất:** alias một release; migrate một chiều có backup + test; không publish package/repo cho tới khi owner nói; desktop đọc dữ liệu cũ và di chuyển có xác nhận; tài liệu upgrade riêng cho từng phiên bản.
- **Hạn:** 0.5 (rename rehearsal), 0.6 (public switch).

### D13. Nền tảng beta, accessibility, ký/notarize, ngân sách

- **Cần chốt:** beta chỉ macOS + Chromium (đề xuất) hay thêm Linux/Windows; có mua Apple Developer để ký/notarize app + CLI không (cần cho public beta); có thuê người test screen reader/Safari/Firefox/phone không; có ngân sách cho external security audit, paid model trials, bucket S3/IdP tenant; có làm 24/7 support không (đề xuất không).
- **Đề xuất:** beta macOS + Chromium; ký/notarize trước public beta 0.7; thuê/ nhờ test a11y trước 0.9; ngân sách audit + trials được duyệt trước 0.7; không hứa 24/7.
- **Hạn:** 0.5/0.6 (ký, ngân sách), 0.8 (audit).

### D14. Import/export và dữ liệu người dùng

- **Cần chốt:** có làm Notion export/CSV plugin trong 0.8 không; có cam kết import Apple Notes không; có cần export toàn bộ space (space-as-code + edge + backup + audit) không; có cần delete whole space không.
- **Đề xuất:** 0.8 chỉ Notion export/CSV như plugin nếu dễ; Apple Notes không trong 1.0; export toàn bộ đã có (space get, edge, backup) + audit 0.9; xoá space theo policy D4.
- **Hạn:** 0.7/0.8.

### L-D1. Đa ngôn ngữ (EN + VI) và full multilingual

- **Bối cảnh:** `release/0.5` chưa có hạ tầng i18n nào; audit: 412 file web non-test, ~1.837 chuỗi trích dẫn thô, 486 vị trí `Refused::`, 66 file docs ~107.600 từ, plan/playbook parser chỉ tiếng Anh, không có content `lang`, chưa có locale resolution. Chi tiết [localization-plan.md](localization-plan.md) §2.
- **Cần chốt:** (a) phạm vi "full": UI + pre-app + desktop + CLI người dùng + lỗi server hiển thị + docs T1/T2 + website/legal; `knowledge/` nội bộ giữ English? (b) ngôn ngữ: EN default/fallback + VI first-class; (c) timing: L0 0.6 (P1, không chặn gate), L1 VI beta 0.7, L2 full EN+VI 0.8 (hoặc 0.9 nếu thiếu người), L3 nội dung đa ngôn ngữ 0.9, L4 1.0; (d) người/ngân sách: 1 maker i18n từ 0.6 + 1 biên tập tiếng Việt native + ngân sách dịch/legal; (e) có làm bản dịch trang/fact dẫn xuất có provenance trong 0.9/1.0 không; **không tự động dịch fact/quote**; (f) ngôn ngữ thứ ba/RTL readiness; (g) giá/pháp lý Việt Nam, tagline Việt, font.
- **Đề xuất:** L0-L4 như trên; UI/cli/lỗi/docs T1/T2/site EN+VI; `knowledge/` nội bộ English; content translation là dẫn xuất có nguồn ở L3 nếu owner duyệt (không auto-translate/auto-approve); cấp maker i18n + biên tập Việt từ 0.6; nếu không, dời/cắt L1/L2, **không gọi full**. Ước lượng sơ bộ 39-67 pw tới 1.0 + biên tập/dịch/legal `[assumption]`.
- **Hạn:** scope/người/timing trước 0.6 (05/01/2027); content translation/RTL trước 0.8; pricing/legal trước 0.8 nếu bán tại Việt Nam.
- **Nếu chưa chốt:** mặc định English default, chưa claim tiếng Việt, không thêm ngôn ngữ thứ ba, không auto-dịch fact; L0 có thể bắt đầu nếu có người, L1/L2 trượt.

**Bảng tổng hợp quyết định:**

| Mã | Quyết định | Hạn chót | Ảnh hưởng nếu chậm |
| --- | --- | --- | --- |
| D1 | Cloud / Vision (kể cả source rounds) | Vision: 0.5; cloud: 0.7 | 0.6 sources design, 0.8/0.9 cloud, marketing |
| D2 | Rename scope + legal/domain + dữ liệu cũ | 0.5 / trước 0.6 | 0.6 public switch, 0.7 public beta |
| D3 | Privacy: space/share/desk hay per-page | 0.7–0.8 | 0.9 walls/RC |
| D4 | Encryption scope + retention/erasure | 0.8 | 0.9 encryption/enterprise |
| D5 | SSO/OIDC/SAML/SCIM + audit + audit ngoài | 0.8 | 0.9 SSO/enterprise |
| D6 | Postgres/S3 timing + cách tính "2 stores" | 0.8 | 0.9 capacity, 1.0 gate |
| D7 | Pricing / mô hình thu tiền | 0.7 | 0.8 team beta, 0.9 cloud |
| D8 | Ngày vs scope + staffing 6–7 makers | 04/01, 01/02 | Trượt 0.8/0.9 hoặc cắt giữa chừng |
| D9 | Sources: every few minutes, private, limits, reader bar | 0.5–0.6 | 0.6 add-sources, 0.7 mandate |
| D10 | Second secret: one-tab/all, TLS | 0.5 | 0.6 security |
| D11 | 1.0 6-month gate vs 31/07 + ecosystem | 0.7 | GA trượt/định nghĩa mơ hồ |
| D12 | Người dùng hiện có & migration | 0.5–0.6 | Mất dữ liệu/trải nghiệm |
| D13 | Beta platforms, signing, a11y, ngân sách | 0.5–0.8 | 0.7 public beta, 0.9 audit |
| D14 | Import/export | 0.7–0.8 | Kỳ vọng khách |
| L-D1 | Đa ngôn ngữ EN+VI, timing, người, content translation, next languages/RTL | Trước 0.6; content/price trước 0.8 | L1/L2 trượt; không claim tiếng Việt/full; không auto-dịch fact |

---

## 8. Rủi ro mở và kill criteria

### 8.1 Bảng rủi ro

| # | Rủi ro | Khả năng | Tác động | Tín hiệu sớm | Giảm thiểu | Kill / dừng |
| --- | --- | --- | --- | --- | --- | --- |
| R1 | **0.6 quá tải** (sources + agents + second secret + marketplace + rename) | Cao | Cao | Giữa sprint 0.6 còn >50% task sources/agents; trial chưa chạy | Cắt P1 (onboarding, marketplace P1, private source, ký lùi đầu 0.7); 6 makers; sources chỉ folder/RSS + reader script | Nếu gate real connector/real agent/Quality không đạt → dời 0.6–0.8 mỗi bản 1 tuần; không cắt second secret/quote-check |
| R2 | **0.8/0.9 vượt capacity** (Phương án A không khả thi) | Rất cao | Rất cao | 0.8 giữa sprint còn >60% task; chưa chọn được engine box; tree chưa gate A | Phương án B; 6–7 makers; Postgres/S3/cloud ngoài gate; cắt directory/cost MVP | Nếu 0.8 không đạt 3/5 app + box an toàn + plugin 4/5 → cắt apps hoặc scripts khỏi 0.8 (không ship nửa vời); tree không làm trong 2 tuần |
| R3 | **Quote-check/reader kém hoặc prompt injection** | Cao | Cao | Reader từ chối nhiều; quote sai lọt; item chứa lệnh | Quote/scope/date check; reader không login; một quote sai từ chối cả câu; secret check; container/user riêng; trial 100 fact; không mandate ở 0.6 | Nếu reader không đạt bar ≤3/100 sai khi soi → không dùng mandate cho reader đó; mọi fact chờ người; nếu lỗi security → tắt connector/reader đó, giữ P0 an toàn |
| R4 | **`dsh`/wall macOS hoặc trial built-in agents trượt** | Cao | Cao | `runner check` fail; template <4/5; trial vượt ngân sách | `runner check` trước; giữ "cửa sổ của tôi"; stand-in trước; owner duyệt chi phí; template trượt thì bỏ khỏi beta | Template không đạt → không ra beta; nếu wall hỏng trên macOS mới → dừng agent mặc định, chỉ dùng cửa sổ/Claude Code, ghi limits |
| R5 | **Walls rò dữ liệu** | Trung bình (nhưng hậu quả rất cao) | Rất cao | Two-world test có khác biệt; attack list còn đường; `store.history`/`tasks` admin chưa sửa | Một `Sight`/`View`; byte-identical; 42/12/9 attacks; sửa hai door trước; review bảo mật; conformance + 10.000 thế giới | **Bất kỳ leak nào qua test → không đóng page; 0.9 RC không gồm privacy (hoặc trượt RC)**; không bán "private spaces" |
| R6 | **Rename vỡ dữ liệu/CLI hoặc legal từ chối** | Trung bình–cao | Cao | Legal chưa xong; test store cũ fail; alias lỗi | Rehearsal 0.5; alias; đọc tên cũ; backup; test store 0.4; giữ header/`sys`; legal trước public | Legal từ chối + không có tên dự phòng → không công bố Kepcove, giữ Factkeep/tên khác (owner quyết); nếu test dữ liệu fail → hoãn public switch, không publish |
| R7 | **Cloud trái Vision / quyết định muộn** | Cao | Cao | 0.7 chưa có quyết định D1 | Đặt hạn 0.7; mặc định self-host; 0.9 gate không phụ thuộc cloud; marketing không bán cloud | Không có quyết định → không làm cloud; 0.9 chỉ managed self-host/support; không bán cloud |
| R8 | **Encryption scope creep hoặc mất khoá** | Trung bình | Cao | Chưa chốt D4; test mất KEK fail; backup không mã | At rest opt-in; DEK/KEK; key ngoài store; rotate; test; cảnh báo; one-way + backup | Nếu owner không chắc → bỏ encryption khỏi 0.9 (ghi rõ), không claim; nếu mất khoá không recovery → không bật mặc định |
| R9 | **Postgres/S3 không có named user nhưng vẫn làm** | Trung bình | Trung bình–cao | Không ai chờ; chưa có bucket/test env | Luật "named user"; S3 sau tree; Postgres defer; không đưa vào gate | Không có named user → không làm; ghi limits; 1.0 "2 stores" tính theo D6 |
| R10 | **Gate 6 tháng ecosystem không đủ trước 31/07** (0.6+6 tháng = 18/07; 0.7+6 tháng = 01/08; 0.8 = 15/08; 0.9 = 01/10; còn plugin form đủ ở 0.8, store contract đóng băng sau tree) | Cao | Cao | 0.8 chưa có plugin bên thứ ba; 0.9 chưa có store bên thứ ba; chưa có ai tuyển; chưa có định nghĩa "2 store" rõ | Tuyển từ 0.7/0.8; dev kit; directory (nếu public); owner chốt D11: giữ gate → dời GA, hoặc định nghĩa lại gate thành cam kết 1.x và ghi rõ | Không đủ 6 tháng → **dời GA** hoặc owner quyết định rõ; không hạ gate âm thầm |
| R11 | **Test thứ ba cho thấy không có lợi ích / kết quả xấu** | Trung bình | Trung bình | Kết quả sơ bộ giống 2 test đầu (server 389/400 vs folder 399/400) | Công bố kể cả xấu; không claim lợi ích; Vision nói thu nhỏ nếu không hơn folder; cải thiện sản phẩm trước khi test lại | Nếu không có lợi ích → không claim "better answers/fewer tokens"; xem lại Vision có nên thu nhỏ shared mind; không đổi luật giữa chừng |
| R12 | **Security audit tìm high/critical** | Trung bình | Cao | Audit đặt muộn; fix chưa retest | Đặt lịch sớm (0.8); fix + retest; không hạ mức; bug bounty sau 1.0 | Còn high/critical → RC/GA trượt; không release "tạm" |
| R13 | **Retention/erasure xung đột ledger** | Trung bình | Cao | Khách enterprise hỏi xoá dữ liệu; chưa có policy | Policy D4 (không ghi nhạy cảm, xoá space, crypto-shred nếu có, DPA nói rõ); legal review | Chưa có policy → không bán enterprise; nếu khách đòi xoá từng fact → từ chối hoặc proposal riêng sau 1.0 |
| R14 | **Plugin/script supply chain bị lạm dụng** | Trung bình | Cao | 10 plugin độc hại vượt khai báo; box escape; người dùng bật "your own risk" | Khai báo trước + tắt phần chương trình; update hỏi lại; attack tests; 10 plugin stop; box 4 lớp; switch về runner nếu flaw | Nếu plugin/box escape hoặc khai báo sai → tắt phần chương trình/không public directory; nếu box flaw → chuyển script về runner; không ship script decide tự động |
| R15 | **Multi-agent/chi phí model vượt kỳ vọng** | Trung bình–cao | Trung bình | Trial >4/5? Chi phí vượt hạn mức; WVO thấp; token tăng | Trial 5 task/template; budget/ngày; mandate; plan/yes; đo tokens; không hứa autonomous; "cost/time trong plan chỉ là chữ" | Template kém → không ra public beta; chi phí vượt → hạ hạn mức/tắt agent; không claim tiết kiệm |
| R16 | **Support/ops quá tải khi public beta** | Trung bình | Trung bình | Issue tăng; chưa có người trực | Docs/limits tốt; issue template; FAQ; beta mời; không hứa SLA; managed support nếu có | Nếu không có người trực → không hứa 24/7; giới hạn kênh hỗ trợ; không bán enterprise SLA |
| R17 | **Overclaim marketing/product truth** | Cao | Cao | Bài viết nói "better answers", "autonomous", "private" khi chưa có walls/encryption, "cloud" khi chưa có | Gate nội dung: chỉ claim version đã ship; dùng đúng số đo; limits công khai; beta label; "not a Notion clone" | Nếu claim vượt product → rút bài/xin lỗi; không launch nếu real E2E/Quality chưa đạt; không gọi cloud khi chưa có |
| R18 | **Quyết định owner muộn** | Cao | Cao | D1–D14 và L-D1 chưa chốt trước hạn | Bảng D + hạn; lead escalate; phương án mặc định an toàn (self-host, no cloud, at-rest opt-in, Postgres defer, English default/không claim tiếng Việt) | Quyết định muộn → chọn mặc định an toàn + ghi rõ; phần phụ thuộc bị cắt khỏi release, không trì hoãn cả release |
| R19 | **Migration/format mất dữ liệu** | Thấp–trung bình | Rất cao | Test old format fail; kill giữa migrate; backup chưa thử | Backup bắt buộc; migrate từng bước; kill test mỗi bước; test old/new; rollback bằng backup; không merge nửa vời | Bất kỳ mất dữ liệu/không rollback được → **dừng release**, không ship format bump cho tới khi sửa; nếu cần, giữ format cũ thêm một release |
| R20 | **Flake/regression làm chậm release** | Trung bình | Thấp–trung bình | CI/walk flake; speed compare chậm hơn | Ghi flake; `measure-every-step`; không bỏ test; fix gốc hoặc ghi rõ trong limits | Nếu một bước chậm hơn mà không tìm ra nguyên nhân trong một sitting → dừng bước đó (theo keep-one-tree) |
| R21 | **Bằng chứng "real agent" không đủ** | Trung bình | Cao | Trial chỉ có stand-in; trial thật chưa chạy vì chưa có ngân sách/owner; `dsh` lỗi | Đặt trial thật vào gate 0.6/0.7; owner duyệt ngân sách sớm; stand-in chỉ để thử harness, không tính gate | Không có real E2E → không gọi "agent chạy thật"; beta chỉ ghi "chưa chứng minh"; public beta trượt nếu chưa có |
| R22 | **i18n cộng thêm làm quá tải 0.6-0.9** | Cao | Cao | Không có maker i18n/biên tập; L0 chen vào gate 0.6; 0.8 vẫn còn 3 tuần/7-8 makers | L0 P1 không chặn gate; L1/L2 có điều kiện; cấp 1 maker i18n + 1 biên tập Việt; nếu không, dời L1/L2 hoặc cắt L3 | Không đủ người/review → không claim tiếng Việt/full; dời L1/L2; không hạ chuẩn |
| R23 | **Dịch sai nghĩa/claim hoặc English leakage; layout/dấu/IME/font/bundle vỡ** | Cao | Cao | Native review chưa xong; chuỗi Anh còn trên core journeys; dấu bị cắt; first-load vượt ngân sách | Native editor + legal cho claim; gate L1/L2; pseudo-loc; screenshot 320-1440/200%; font/line-height/tracking; IME; catalog lazy; đo bundle | Gate không đạt → giữ beta/dời; không publish bản dịch máy; sửa layout/font/catalog trước khi claim |
| R24 | **Server errors/CLI khó bản địa; plan/playbook tiếng Việt false positive** | Cao | Trung bình–cao | 486 `Refused::`; message động; parser chỉ English | `code` ổn định; catalog/mapping lỗi hiển thị; ưu tiên lỗi phổ biến; fallback English; không dịch log nội bộ; bảng ngôn ngữ Việt + corpus test + review; giữ English syntax | Nếu chưa đạt coverage → nói rõ giới hạn; playbook tiếng Việt chưa hỗ trợ thì L1 không claim; không đổi JSON/error code vì locale |
| R25 | **Bản dịch nội dung/docs làm sai fact/quote hoặc stale** | Cao | Cao | Bản dịch không có provenance; auto-dịch/auto-approve; docs thiếu manifest | Không auto-dịch fact/quote; bản dịch dẫn xuất có nguồn + stale theo version; quote-check gốc; docs manifest hash/stale banner; review; legal | Không giữ được nguồn/quote → dừng tính năng dịch nội dung; docs stale → fallback English/không index; không claim |

### 8.2 Kill criteria (viết sẵn để không phải tranh luận giữa lúc nóng)

**Dừng/cắt toàn bộ:**

- **Không có bằng chứng lợi ích:** nếu test thứ ba (và các test trước) cho thấy server không hơn folder về câu trả lời/token/độ chính xác, **không claim lợi ích**, không mở rộng shared mind; xem lại Vision (thu nhỏ hoặc dừng phần "shared mind").
- **Không có real agent E2E:** không public beta/1.0 nếu chưa có agent chương trình thật (Claude Code + `dsh` hoặc harness khác) chạy hết journey trọng tâm.
- **Quality <8:** không release/GA; sửa hoặc lùi ngày.
- **Đa ngôn ngữ:** gate L1/L2 không đạt (English leakage, native review chưa xong, layout/dấu/IME/a11y/bundle fail) → giữ beta hoặc dời; không claim tiếng Việt/full; không đăng máy dịch chưa review cho legal/security/pricing; nếu bản dịch nội dung không giữ được nguồn/quote → dừng tính năng dịch nội dung, quay lại bản gốc.
- **Security:** còn high/critical từ audit; leak qua walls; box escape không kiểm soát được → trượt RC/GA hoặc bỏ tính năng tương ứng khỏi release.
- **Legal/rename:** legal từ chối Kepcove và không có tên mới khả thi → không công bố; owner quyết định tên.
- **Cloud/Vision:** owner không đổi Vision → **không làm cloud**, không bán cloud; 0.9 chỉ managed self-host/support.
- **Postgres/S3:** không có named user + owner không duyệt → **không làm**; 0.9/1.0 gate không phụ thuộc; ghi limits.
- **1.0:** không đủ 2 store + 5 plugin bên thứ ba trong khung 6 tháng (hoặc khung owner chốt), audit chưa sạch, migration chưa test, Quality <8 → **không GA**; owner chọn dời hoặc thu hẹp tuyên bố (không hạ gate).

**Dừng một tính năng/change (không kéo cả release):**

- `add-sources`: reader không đạt bar ≤3/100 sai khi dùng mandate → mọi fact chờ người; connector lỗi bảo mật → tắt; quote-check không kiểm được → không ship.
- `offer-built-in-agents`: template <4/5 hoặc kém Claude Code ≥2 → không ra beta; wall hỏng → chỉ cửa sổ riêng.
- `run-scripts-in-a-box`: engine không đạt trial hoặc flaw → chuyển sang runner/không ship phần decide tự động; nếu cleaning >2 s/10.000 text → Wasmtime (theo design).
- `build-apps-in-a-space`: <3/5 app làm được → dừng, xem thiếu look nào; attack 1.7 fail → không ship actions.
- `share-plugins`: <4/5 người mới làm plugin trong 1 giờ → dừng/đơn giản hóa; 10 plugin độc hại vượt khai báo → không public directory, siết form.
- `run-playbooks`: trial cho thấy playbook không giúp gì hơn một tài liệu chung → không mở rộng, ghi rõ.
- `accept-by-mandate`: trial lọt nhiều lỗi hoặc chặn oan quá nhiều → giới hạn mandate (chỉ rules đơn giản), không bật cho judge/script rộng.
- `keep-one-tree`: nếu vault không giữ được promise như store khác → dừng; nếu bước 3 không làm code nhỏ hơn → dừng; nếu chậm hơn mà không tìm được nguyên nhân trong một sitting → dừng bước đó (theo tasks).
- `find-and-explore`: meaning search chỉ bật nếu test chứng minh words miss nhiều + owner sửa Vision; nếu không, giữ SQLite + words + filters.
- Second secret: nếu không thể bảo vệ ticket/secret mà không làm hỏng sign-in → hoãn, giữ cảnh báo TLS/8h, ghi rõ (không âm thầm bỏ).

### 8.3 Các lỗ hổng kiến thức/kỹ thuật đang mở (cần theo dõi)

- **Benefit chưa chứng minh:** 2 eval trước không cho thấy lợi ích (389/400 vs 399/400; 56% ít token hơn nhưng nhiều lỗi hơn; -3.8 điểm). Không được dùng "56% fewer tokens" như claim độc lập.
- **Multi-agent:** chưa có bằng chứng đội agent làm tốt hơn 1 agent + folder; trial 0.7 là lần đầu có plan/yes/mandate/playbook.
- **Walls:** thiết kế đã có (9/9b) nhưng chưa build; `Sight`/`View` là một cam kết kiến trúc lớn, chưa có bằng chứng runtime ngoài đo trong design.
- **Script box:** engine chưa chọn (Wasmi/Wasmtime), chưa có `crates/script*`, mới có `box/` trial (2/42).
- **SSO/audit/encryption/Postgres/S3/cloud:** chưa có proposal/design/tasks; mọi ước lượng là sơ bộ.
- **Accessibility/browser/phone/Windows/Linux:** chưa test thật; beta chưa được hứa hỗ trợ.
- **Run at scale:** 100.000 page, 40 space, 100 desk, 64 agent mới chỉ đo trong design/prototype, chưa có bằng chứng trên bản build đầy đủ.
- **Rename:** chưa có legal/domain xác nhận; chưa có store/CLI test nào với tên mới.

---

## Phụ lục A. Bảng ước lượng tổng hợp [assumption]

Đơn vị: pw (người-tuần của maker), không gồm lead/checker/reviewer/owner/chi phí model/audit ngoài/Apple.

| Release | Hạng mục chính | Khoảng (pw) | Capacity 5 makers | Capacity 6 makers | Đề xuất |
| --- | --- | --- | --- | --- | --- |
| 0.5 | hardening + release + archive + rename rehearsal | 2.9–4.5 | 5 | 6 | Giữ, ít buffer |
| 0.6 | sources P0 + admin/researcher + harness + second secret + marketplace + onboarding + rename + signing | 12.7–20.4 | 12.5 | 15 | Cắt P1; 6 makers; hoặc +1 tuần |
| 0.7 | writer/builder + plan + talk + playbooks + mandates + kits + source mandate | 12.5–17.0 | 10 | 12 | Cắt P1; 6–7 makers; hoặc dời public beta |
| 0.8 (B) | scripts + apps + plugins + sources mở rộng + measure + cost | 15.0–22.0 | 10 | 12 | 6–7 makers; 3 tuần; cắt directory/cost MVP |
| 0.8 (A) | thêm tree + interface + index + find | 24.5–35.5 | 10 | 12 | **Không khả thi**; chọn B |
| 0.9 (B, không Postgres/S3/cloud) | tree + rights + SSO + audit + encryption + compliance/migration + audit ngoài | 28.0–40.5 | 32.5 (6,5 tuần) | 39 | 6–7 makers; không Postgres/S3/cloud; cắt P1 |
| 0.9 (A) | rights + SSO + audit + encryption + compliance (tree đã ở 0.8) | 17.0–25.5 | 32.5 | 39 | Vừa; nhưng 0.8 không khả thi |
| 1.0 | ổn định + audit fixes + migration + ecosystem + docs | 15.0–24.0 | 85+ | 102 | Thoải mái; rủi ro là bằng chứng/audit |

**Tổng 0.6–0.9 (Phương án B, không Postgres/S3/cloud): 68–104 pw** trong 11 tuần (2,5 + 2 + 2 + 6,5) với 5–7 makers. Với 6 makers: ~78 pw capacity → vừa khít nếu 0.8/0.9 đạt cận dưới; cần **7 makers** hoặc cắt P1/3 tuần cho 0.8 để có buffer 20–30%. Con số này không gồm lead/checker/reviewers/owner/design/GTM — cần cộng thêm ~1 lead + 1 checker + 1–2 reviewers + owner/GTM.

## Phụ lục B. Nguồn đã đọc (tag v0.4.0)

- **Sản phẩm & giới hạn:** `CHANGELOG.md` (0.1–0.4), `README.md` (Status: early; 0.4; macOS + Chrome), `docs/limits.md` (toàn bộ), `docs/agents-that-run.md`, `docs/desktop.md`, `docs/server.md` (routes, keys, backup, update), `docs/commands.md`, `docs/for-agents.md`, `docs/releasing.md`, `SECURITY.md`.
- **Knowledge:** `knowledge/Vision.md` (problem, "not a hosted service", 389/400 vs 399/400, 56% token, "we claim no benefit that we have not measured"), `knowledge/Roadmap.md` (gates, Postgres/S3, "named user", "two stores and five plugins by others pass the suites for six months"), `knowledge/Quality.md` (8 dimensions, 8/10), `knowledge/Team.md`, `knowledge/Architecture.md` (crate map, rules, known gaps), `knowledge/Foundation.md` (what not to build), `knowledge/Journeys.md`, `knowledge/00 Index.md`, `evals/README.md`, `evals/swarm/RESULTS.md` (399 vs 389, -3.8, 56%).
- **18 change (proposal + tasks + verification khi có):** `add-sources`, `offer-built-in-agents`, `run-another-harness`, `add-second-secret`, `add-from-a-marketplace`, `plan-before-the-work`, `talk-to-agents-anywhere`, `add-team-kits`, `run-playbooks`, `accept-by-mandate`, `run-scripts-in-a-box`, `build-apps-in-a-space`, `share-plugins`, `measure-every-step`, `keep-one-tree`, `describe-one-interface`, `save-the-index`, `find-and-explore`; đọc thêm design của `add-sources`, `keep-one-tree` (9/9b), `run-scripts-in-a-box`, `build-apps-in-a-space`, `offer-built-in-agents/verification.md`, tasks của `start-with-one-line`, `keep-identity`, `describe-properties`.
- **Cấu trúc:** `Cargo.toml` (workspace, crate list, repository), `crates/contract/src/wire.rs` (`PROTOCOL = 1`), `crates/store-sqlite/src/file.rs` (`FORMAT = 3`), `crates/server/src/index*`, `crates/team/src/*`, `crates/cli/src/*`, `xtask/src/main.rs` (verify/archive), `desktop/`, `box/`, `web/`, `kits/`, `packages/`, `deploy/`, `evals/`.
- **Tài liệu product-owner hiện có:** [Release plan 0.5 → 1.0](release-plan-0.5-1.0.md), [Plan memo](plan-0.5-1.0-memo.md), [Positioning](agent-workspace-positioning.md), [Decision memo v2](alternative-positioning-memo.md), [Brand strategy](../brand/brand-strategy-agent-workspace.md), [Product-owner README](../README.md).
- **Số đếm task:** tính bằng `git show v0.4.0:knowledge/changes/<name>/tasks.md`; 18 change: 102/348 xong, 246 mở; `knowledge/changes` có 60 thư mục chưa archive + 40 archive; 10 change chưa archive đã xong hết task.

## Phụ lục C. Quy trình cho các change mới `[no-proposal]` ở 0.8–0.9

Các mục sau **chưa có proposal** tại v0.4.0: SSO/OIDC, audit export, encryption at rest, Postgres, S3, cloud/billing, retention/erasure, cost visibility, migration/upgrade tool. Mỗi mục cần, theo `AGENTS.md` + skill `factkeep-change`:

1. **Boundary:** crate/thư mục sở hữu; thêm boundary/`deny.toml` nếu có crate/dependency mới (ví dụ AEAD, OIDC client, store mới).
2. **Proposal trong `knowledge/changes/<name>/proposal.md`:** Why, What changes, Capabilities (New/Modified), Impact, Not in this change, owner decisions; kèm `design.md` cho shape dữ liệu/threat model/limitations, `specs/<capability>/spec.md` (scenario), `tasks.md`; owner đọc và nói **go** trước khi code.
3. **Owner decisions:** ghi rõ trong proposal (D1–D14) + chi phí/ngân sách; nếu cần đổi Vision (cloud, source rounds, semantic search) → sửa Vision trước.
4. **Threat model + abuse list** cho bảo mật; **kill criteria** trong design.
5. **Red → green → break-on-purpose → `verification.md`** (kể cả số xấu); `cargo xtask verify`; `cargo xtask archive <change>` khi đủ; cập nhật docs/limits/glossary/CHANGELOG.
6. **Với store mới:** pass toàn bộ conformance hiện có (gồm tree/walls sau 0.9) + kill test + test với bản sao thật; credentials không lưu trong fact/project/error.
7. **Với SSO/audit/encryption:** test IdP local/tamper/key loss; docs nói rõ giới hạn; không claim chứng nhận.
8. **Ước lượng:** ghi rõ phần nào của kế hoạch này bị thay đổi; cập nhật capacity/buffer; owner xác nhận.

## Phụ lục D. Giới hạn của kế hoạch này

- Ước lượng pw là `[assumption]` dựa trên số task và độ phức tạp; chưa có đo lường thực tế của đội/agent; cần lead cập nhật sau mỗi release. Không có dữ liệu lịch sử tốc độ chính thức trong repo (trừ verification/speed records rời rạc).
- Chưa có phỏng vấn người dùng cho các tính năng 0.7–0.9; giá/ICP/GTM là giả thuyết của positioning, không phải dữ liệu.
- Một số chi tiết API/route/header/format (second secret, SSO, audit, encryption, cost) là **mức thiết kế**, tên chính xác do proposal/design chốt; không nên dùng tài liệu này như spec.
- Mọi trạng thái "đã ship" chỉ tính đến `v0.4.0`; không có gì trong 0.5–1.0 được viết như đã xong.
- Kế hoạch giả định owner chốt D1–D14 đúng hạn; nếu không, các phương án mặc định an toàn (self-host, không cloud, at-rest opt-in, Postgres/S3 defer, không E2E/per-page ACL) được ghi trong §7 và phải được nêu rõ trong release notes/limits.
- Tài liệu này **chỉ đề xuất**; owner là người duyệt, lead là người điều phối; product-owner không sửa product/knowledge/docs.
