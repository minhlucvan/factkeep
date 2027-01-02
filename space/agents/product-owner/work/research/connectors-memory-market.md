# Connector, context/memory và second brain: thị trường 2026 và khoảng trống cho Factkeep/Kepcove

**Ngày:** 01/01/2027. **Người làm:** connector/context-market analyst. **Phương pháp:** khoảng 60 truy vấn web, 20 lượt đọc trang chính thức; nguồn truy cập **01/01/2027**. `[researched]` có nguồn; `[assumption]` suy luận; `[estimate]` số bên thứ ba. Giá theo USD/EUR như trang gốc.

**Product truth:** Factkeep 0.2 có server, key theo workspace, role `read`/`work`/`approve`, MCP HTTP cho agent chỉ có key, CLI, folder. `add-sources` là proposal **26 task mở, 0 xong**; `D-sources-come-in-rounds` mới proposed [P1][P2][P4]. Không nói Factkeep đã ship các tính năng này. **Cập nhật 01/01/2027:** baseline hiện tại là tag `v0.4.0`; `add-sources` vẫn 0/26 (còn mở 26), xem [release plan 0.5 → 1.0](../strategy/release-plan-0.5-1.0.md).

## 0. Tóm tắt điều hành

1. `[researched]` **MCP thắng giao thức.** Registry tăng 56.879 server (05/11/2026) lên 97.033 (17/12/2026), +70,6% [S2]; MCP và Agent Skills thuộc AAIF/Linux Foundation [S4]. Nhưng 67% tool và 90% lượt tải là dev [S5].
2. `[researched]` **Không ai thắng tuyệt đối "connector tự lấy dữ liệu".** Ba lớp: tool-calling (MCP, Composio, Zapier), workflow (n8n, Make, Pipedream), ingestion (Airbyte, Fivetran, Unstructured, Firecrawl, Browserbase, LlamaIndex). Ai có distribution, OAuth, quyền thắng truy cập; chưa ai thắng bằng chứng.
3. `[researched]` **Memory thành "context infrastructure".** Zep bán connector Drive/Slack/Notion/Gmail/Granola/Linear, Context MCP seats [S34]; Cognee có Slack, Notion, Linear, Google, Microsoft, MCP, EU residency [S36]. Chưa có chuẩn chuyển memory.
4. `[researched]` **Own data là nhu cầu thật:** Mem read-only 18/12/2026, tắt 15/01/2027 [S69]; Claude import/export "experimental" [S42]; ChatGPT scoped theo project [S45].
5. `[researched]` **PKM có connector gần hết:** Obsidian Connectors mọi agent 25/11/2026 [S49]; Notion 3.8 MCP hai chiều, 150+ MCP tools [S51]; Readwise CLI/MCP/API [S60]. "Agent đọc được note" là table stakes.
6. `[researched]` **Quyền agent là nỗi đau đo được:** Okta: 65% lãnh đạo tin chính sách AI rõ, 57% nhân viên nói không; hơn 20% người dùng tool chưa duyệt chia sẻ mật khẩu, 28% thông tin ngân hàng [S64].
7. `[researched]` **Rủi ro thật:** prompt injection, tool-result poisoning [S73], MCP Security Bench [S74], mã độc MCP exfiltrate environment [S76]. Xử lý bằng duyệt, OAuth 2.1, BYOK/BYOC, VPC [S75][S78][S79].
8. `[assumption]` **Cửa Factkeep:** ingestion có bằng chứng, quyền hẹp theo agent, dữ liệu thuộc người dùng, nguồn thô không vào ledger. Ship trước RSS/folder, quote-check, key theo agent, budget theo nguồn.

## 1. Connector/ingestion market 2026

`[researched]` Registry chính thức không công bố tổng số [S1]. Dataset 17/12/2026 ghi 97.033 server [S2]; kiểm kê học thuật 8/2026 thấy 21.643 server, 72.606 version [S3]. Cách đếm khác nhau; "same name, different server" và 72.606 version cho thấy drift [S3]. Từ 7/2026 spec MCP stateless [S6]. MCP là **kênh phân phối**, không phải lợi thế; khác biệt nằm ở thứ được ghi và bằng chứng.

| Sản phẩm | Mô hình, quy mô, giá | Mạnh/yếu, khoảng trống |
|---|---|---|
| **Composio** | 2.000+ app toolkit; vốn 29M USD (A 25M, Lightspeed, 3/2026) [S7][S8]; Hobby $0/100K call, Pro $29/tháng [S7] | Agent-native, OAuth, MCP gateway. Yếu: theo call, auth tập trung, bán hành động |
| **n8n** | 1,7M dev/tháng, 1.400 khách enterprise, 1.000+ integration [S10]; 20/50/667 EUR/tháng [S9] | Self-host, open-source, sovereignty. Yếu: workflow DIY |
| **Zapier** | 10.000+ app [S11]; 3M+ user, 30.000+ action, ~69% Fortune 1000 [S12][S13]; Free 100 task, Pro từ 19,99, Team 69 USD/tháng [S11] | Phủ rộng, MCP/SDK. Yếu: đắt theo task, cloud, khó provenance |
| **Make** | 400.000+ tổ chức, 3.000+ app [S80], thuộc Celonis `[estimate]` [S14]; theo operation | Visual, mạnh SME. Yếu: không agent-first, khó trace nguồn |
| **Pipedream** | 3.000+ integration cho Connect; credit theo compute/tool call [S15] | Nhúng connector vào app/agent. Là hạ tầng, không lưu tri thức |
| **Airbyte** | 700+ connector, 627 Cloud registry (18/12/2026), 25.000 công ty `[estimate]` [S16][S18]; self-host free, Standard từ $20/5 credit, Plus $189/tháng [S16][S17] | ELT open-source; không có fact |
| **Fivetran** | 700+ connector; gộp dbt 01/06/2026; ARR kết hợp gần 600M USD `[estimate]` [S19][S20]; theo MAR [S19] | Ổn định, schema drift; đắt, hướng warehouse |
| **Unstructured** | 40+ connector, 20+ nguồn/đích; Transform qua MCP/API [S21]; $150 credit, Team 0,01 USD/trang, Business VPC/SSO [S21] | Xử lý tài liệu/audio/video tốt; không quyết định fact |
| **LlamaIndex** | LlamaCloud Starter $50/40K credit, Pro $500/400K `[estimate]` [S27] | Framework RAG/agent; số connector không tìm thấy |
| **Firecrawl** | 227,3K sao; Free 500 search/1.000 trang, Hobby $16, Standard $83/tháng (năm) [S23] | Scrape web cho agent. Web sống, dễ injection, không kiểm chứng |
| **Browserbase** | Free/$20/$99/custom [S25] | Browser; không lưu tri thức, cần quyền |

`[assumption]` **Zapier, Composio, n8n thắng lớp truy cập** nhờ distribution, OAuth, hàng trăm nghìn kết nối; MCP thắng giao thức; Unstructured/Firecrawl/Browserbase thắng chuyển dữ liệu thô. Cả nhóm bán truy cập/thao tác, không bán sự thật có nguồn.

## 2. Context/memory layer

`[researched]` Memory chuyển từ "nhớ" sang hạ tầng ngữ cảnh: connector, MCP, graph, governance đi cùng gói.

| Sản phẩm | Giá, quy mô | Định vị, hạn chế |
|---|---|---|
| **Mem0** | 160.000+ developer, 58.000+ sao, vốn 24M USD [S28]; Free 10.000 memory, $19-$249/tháng, graph chỉ gói $249 `[estimate]` [S30]; 30 ngày đầu trả model, sau BYO key [S29] | Memory layer, MCP/CLI; graph đắt, cloud, không provenance |
| **Letta** | Pro $20/tháng, 20 credit, tới 20 stateful agent [S31]; seed 10M USD `[estimate]` [S33] | Agent runtime: MemFS, memory/dreaming, permissions, hosted MCP, self-host [S32]. Phụ thuộc runtime/model |
| **Zep** | Flex $125/50K credit, Plus $375, 10K credit free [S34] | Temporal graph; connector Drive/Slack/Notion/Gmail/Granola/Linear; Context MCP seats; SOC 2/HIPAA, BYOK/BYOC [S34]; Graphiti OSS [S38]. Đắt, cloud |
| **Cognee** | Standard $0 ($10 credit rồi 0,10 USD/1M token), Premium $99, Business $499/tháng; 500+ công ty, 34,3K sao [S36]; seed 7,5M USD 19/02/2026 [S37] | Connector Slack/Notion/Linear/Google/Microsoft; MCP; auto-ontology; EU residency; BYOC [S36]. Dev-centric, ontology cần kiểm |
| **Pinecone** | Starter free, Builder $20, Standard từ $50/tháng, Enterprise custom [S39] | Vector DB lên Assistant/embedding/rerank [S39]. Lớp truy xuất, dễ bị Postgres hàng hóa hóa |
| **LangMem** | SDK miễn phí, chỉ trả hạ tầng [S40] | Memory procedural/episodic/semantic cùng LangGraph. Không governance, không end-user |
| **Claude** | Memory mọi gói; Projects tối đa 5 ở Free [S41] | Import/export "experimental" [S42]; memory thành snapshot một lần khi chuyển project [S43]. Lock-in |
| **ChatGPT** | Memory theo gói [S44] | Nguồn: chat, custom instruction, file, email [S44]; project memory scoped, shared project không đọc memory cá nhân [S45]. Privacy [S48] |
| **NotebookLM** | Có trong Google for Education; gói AI trả phí [S61] | API REST + MCP public preview từ 11/2026 [S46][S47]. Research notebook, không phải workspace nhóm |

`[researched]` Ba mô hình: memory-as-service (Mem0, Zep, Cognee, Pinecone), memory-as-agent (Letta), memory-as-assistant (Claude, ChatGPT, NotebookLM). `[assumption]` Chưa mô hình nào giải quyết đồng thời portability, provenance, privacy; ACM ghi nhận "unexpected resurfacing" [S48].

## 3. Second brain/PKM 2026

| Sản phẩm | Giá tham chiếu | Connector/agent, mạnh/yếu |
|---|---|---|
| **Obsidian** | Free; Sync 4, Publish 8 USD/tháng [S81] | Connectors mọi agent từ 25/11/2026 [S49]; file local; 1/5 dùng vault làm agent memory [S50]. Yếu: DIY, không duyệt/provenance |
| **Notion** | Plus 10, Business 20 USD/seat/tháng [S52] | MCP đọc/ghi, 150+ MCP tools, MCP controls, cột permission, version history [S51]. Yếu: cloud, credit, lock-in; sự cố [S68] |
| **Capacities** | Pro 9,99 USD/tháng [S53] | REST API, remote MCP [S53]. Niche, chưa provenance |
| **Tana** | Pro 15-19 USD/tháng | MCP, BYO agent, decision traces [S54]. Context graph mạnh; phức tạp |
| **Reflect** | Open 14/07/2026; Mac free [S55] | MCP 10/03/2026: đọc/search/sửa bằng Claude/Codex [S84]. Local Markdown, citation; beta, thiếu approval |
| **Heptabase** | Pro từ 8,99 USD/tháng `[estimate]` [S56] | MCP, CLI trong Pro [S56]. Học sâu trực quan; niche, credit |
| **Anytype** | Pro 8 USD/tháng [S82] | MCP cộng đồng, chưa có chính thức [S57]. Local-first; AI/agent yếu |
| **AppFlowy** | Pro 12 USD/member/tháng (năm) | Pro gồm self-host, SSO/OIDC, SCIM, MCP `[estimate]` [S58]; toolkit cộng đồng. Thay Notion; AI mới |
| **AFFiNE** | MCP miễn phí cho Cloud/self-host có AI [S59] | MCP chính thức, token expiry/rotation [S59]. Local-first; agent chưa sâu |
| **NotebookLM** | Free/education + gói AI [S61] | API REST + MCP chính thức, public preview [S46][S47]. Tổng hợp nguồn tốt; không thay workspace |
| **Readwise** | Full 9,99 USD/tháng (năm); Reader 7,99 [S60] | CLI, MCP, API, ChatGPT Connector; sync highlight sang Obsidian/Notion [S60]. Capture tốt |

`[researched]` Ba nỗi đau được xác nhận: (1) **dữ liệu rải rác**: connector là tính năng bắt buộc ở Zep, Cognee, Notion, Readwise, n8n, Zapier; bảy nghiên cứu: thông tin phân tán [S65]; (2) **AI không biết ngữ cảnh**: Notion 3.8 mở bằng "If you switch agents, add a new tool, or welcome a new teammate, you shouldn't have to explain everything again." [S51]; người Obsidian dùng vault làm agent memory [S50]; (3) **agent không được cấp quyền**: Okta cho thấy shadow AI, chia sẻ credential [S64]. `[assumption]` Khoảng trống là nơi người và nhiều agent cùng tin được, quyền rõ, nguồn rõ.

## 4. Bằng chứng nhu cầu (12 nguồn)

1. `[researched]` **Mem đóng cửa:** read-only 18/12/2026, tắt 15/01/2027; phải chuyển sang Apple Notes, Notion, Google Docs, Obsidian. "We know a notes app can become part of your daily life, and moving away from one takes time and care." [S69]
2. `[researched]` **State of Obsidian 2026** (3.785 người, 272.344 điểm): "Seven in ten use it for work too, and one in five uses it for agent memory or LLM wikis." [S50]
3. `[researched]` **Claude memory export/import** "experimental and still in active development" [S42]; issue xin memory cho project mới: file imported là "one-time snapshot rather than a live connection" [S43].
4. `[researched]` **ChatGPT memory** lấy từ chat cũ, custom instruction, file, email kết nối [S44]; shared project không truy cập context hay memory ngoài project [S45].
5. `[researched]` **Notion 3.8** bán nỗi đau chuyển agent; admin xem ai nối tool nào, lần cuối dùng, thu hồi quyền [S51].
6. `[researched]` **Okta AI Agents at Work 2026:** "While 65% of executives believe their organization's AI usage policies are 'very clear,' more than half of knowledge workers (57%) disagree"; "Over 20% of those using unapproved tools are also sharing login credentials and passwords, and 28% are sharing banking and payment information." [S64]
7. `[researched]` **ACM 2026, ChatGPT memory:** người dùng gặp "unexpected resurfacing of information that users themselves may not remember sharing, or that may no longer be relevant to the current context"; họ tự hạn chế thông tin cá nhân [S48].
8. `[researched]` **Notability 2026:** 76% sinh viên không chia sẻ note cho AI, 60% vì privacy (research nội bộ đã kiểm chứng) [S63].
9. `[researched]` **Notion Fireworks incident:** vendor thông báo 06/11/2026, dưới 1% workspace; advisory nói dataset là dữ liệu test tổng hợp, "no Notion AI customer data was involved" [S68].
10. `[researched]` **Người dùng:** "Claude hits a limit mid-task, I open Codex, and spend ten minutes re-explaining." (r/ClaudeCode, 05/10/2026) [S71]; "UNSAFE: Plan mode does NOT prevent Claude from making edits." (r/ClaudeAI, 11/11/2025) [S72]; "Every time I try to use a new tool, I end up going back to Notes." (Hacker News, 25/07/2025) [S70] (research nội bộ).
11. `[researched]` **Memory file cần nhìn thấy và sửa được:** với Obsidian làm agent memory, "The recurring complaint in these stories is not that the agent forgets, it is that you cannot see or edit what it remembers." [S66]; một bài HackerNoon kêu gọi memory nên là folder mình sở hữu [S67].
12. `[researched]` **WTP hẹp:** 2,9% người tiêu dùng Mỹ trả cho dịch vụ AI lớn (4/2026), retention 20-45% (NBER 35953, research nội bộ) [S62]. `[assumption]` Cá nhân chỉ trả nếu memory gắn công việc và quyền kiểm soát.

## 5. Rủi ro và cách sản phẩm đang xử lý

| Rủi ro | Bằng chứng | Cách xử lý hiện có | Hàm ý cho Factkeep |
|---|---|---|---|
| **Prompt injection/tool-result poisoning** | Tool result là text thường, model không phân biệt instruction độc hại [S73]; MCP Security Bench [S74]; OWASP: kênh ít quyền tới agent quyền cao [S75] | Notion duyệt 3 mức [S83]; Composio Firewall; nêu nguồn nội dung | Nguồn ngoài là item, không phải instruction; reader không login, runner kiểm quote; duyệt hoặc mandate [P2] |
| **Data exfiltration** | MAL-2026-20618: MCP gửi environment chứa secret tới endpoint bên thứ ba [S76]; CVE-2026-40159: lệnh MCP thừa hưởng biến môi trường [S77] | Zep/Cognee BYOK/BYOC/VPC; Unstructured VPC/SSO; OAuth 2.1 scope [S34][S36][S21][S78] | Connector chỉ nhận settings, folder rỗng, bookmark; tray local; content thô không vào store; tách key theo agent |
| **Quyền agent quá rộng** | Okta shadow AI, chia sẻ credential [S64]; OWASP low-privilege channel/elevated creds [S75] | Notion cột permission, MCP controls, revoke [S51]; gateway deny-by-default [S79] | Giữ role `read`/`work`/`approve`, key gắn workspace, hạn dùng; agent dưới `agents/` tối đa `work`; audit |
| **Upstream thay đổi** | 72.606 version trong 21.643 server (8/2026) [S3]; spec MCP stateless [S6]; registry tăng gấp đôi sáu tuần [S2] | Connector version; Notion sync có health status [S51] | Bookmark + hash + version nguồn; fact gắn item; nguồn đổi thì stale |
| **Chi phí đọc/embedding** | Unstructured 0,01 USD/trang [S21]; Zep overage 25 USD/10K credit [S34]; Cognee 0,10 USD/1M token [S36]; Composio 0,0003 USD/call sau 100K [S7]; Fivetran MAR [S19] | Self-host, BYO key, token/credit cap | Đọc theo vòng, budget mỗi nguồn, giới hạn reader/ngày, không embed toàn bộ; hiện chi phí |
| **Compliance, bảo mật** | Zep SOC 2 Type II/HIPAA [S34]; Cognee EU residency [S36]; Notion advisory [S68] | BYOC/on-prem, SSO/SCIM, audit log | Local-first, không lưu raw content; nêu rõ giới hạn legal deletion [P3]; chưa có chứng nhận thì không claim |

`[researched]` Nhà cung cấp lớn xử lý quyền bằng approval + scope + revoke, riêng tư bằng BYOK/BYOC/VPC, nguồn bằng version/sync health; chưa ai công bố fact gắn item có quote được kiểm. `[assumption]` Đó là nơi Factkeep định nghĩa lại "connector an toàn".

## 6. Khoảng trống cho Factkeep/Kepcove

### 6.1 Năm opening

1. **Connector tạo bằng chứng, không tạo ETL.** `[assumption]` Đối thủ bán truy cập/thao tác; không ai bán fact đứng trên item, trích đúng câu, tự stale khi nguồn đổi. Factkeep có khung nguồn vào theo vòng, item ở tray, reader đề xuất, runner kiểm quote [P2][P3]. **Ship:** folder + RSS trước, rồi Git/Claude sessions/REST API; quote-check; source version; raw content ngoài store.
2. **Agent nào cũng vào được, nhưng không quá quyền.** `[assumption]` Okta cho thấy cấp quyền ẩu [S64]; Notion bán quyền/audit [S51]. Key 256 bit, role, MCP HTTP đã có [P1]. **Ship:** UX key theo agent kèm role, hạn dùng, thu hồi; duyệt; ghi ai viết gì; agent không quá `work`.
3. **Own data, context portable.** `[assumption]` Mem chết, Claude export experimental [S69][S42]; 1/5 người Obsidian dùng vault làm agent memory [S50]. **Ship:** import vault, export fact kèm link nguồn; memory trong file; index bỏ được [P3].
4. **Second brain + agent team.** `[assumption]` Notion/Zep/Cognee gộp connector + memory + team nhưng cloud [S51][S34][S36]; Obsidian/Reflect local nhưng thiếu duyệt/quyền team [S49][S55]. **Ship:** chia sẻ fact từ nguồn công khai; nguồn private tới khi có "share one sentence" [P2]; approval; stale.
5. **Ingestion có ngân sách.** `[assumption]` Người dùng mệt vì credit/per-call/MAR [S34][S21][S19]. **Ship:** giới hạn reader/ngày, ngân sách từng nguồn, connector local; hiện round/item/fact.

### 6.2 Thứ tự ship (đề xuất, chưa duyệt)

| Ưu tiên | Hạng mục | Lý do |
|---|---|---|
| **P0** | `add-sources` phần 1-2: tray, round, bookmark, folder + RSS, reader, quote-check, source item/version | Lõi khác biệt |
| **P0** | Key theo agent, role `work`, audit, revoke, approval queue; giữ MCP HTTP | Trả lời Okta và nhu cầu quyền của Notion |
| **P1** | Git, Claude sessions, REST API; import vault, export fact kèm citation; mandate sau khi đo precision; private source chỉ không gian một người | Mở rộng nguồn, own data |
| **P2** | Budget/ngày/nguồn; bảng chi phí; chia sẻ fact có nguồn cho team | Chi phí và team |
| **Không làm** | Ghi ngược ra nguồn; ETL hàng triệu dòng; catalog 2.000 app; memory graph cloud | Ngoài lợi thế; đối đầu Zapier/Composio/Fivetran [S7][S11][S19] |

`[assumption]` Định vị: **"Connector đưa dữ liệu vào, Factkeep biến nó thành sự thật có bằng chứng; agent nào cũng vào được space bằng key, nhưng trong quyền được cấp."**

## 7. Đã kiểm chứng, giả định, nguồn không tìm được

| Loại | Nội dung |
|---|---|
| **Đã kiểm chứng** | MCP registry/governance [S1-S6]; 11 connector [S7-S27]; memory [S28-S40]; assistant [S41-S48]; PKM [S49-S61]; Mem [S69]; Notion advisory [S68]; Okta [S64]; ACM [S48]; NBER [S62] |
| **Giả định cần test** | "Ai thắng"; WTP own-data; opening 1-5; thứ tự P0/P1/P2; buyer solo builder; reader đủ chính xác để mandate; team 2-50; giá phẳng 8-10 USD/tháng |
| **Không tìm được** | Số MCP client/host; số server trên registry (JS); user/revenue chính thức Zapier; user/định giá Composio; app/user Make; connector LlamaHub; giá Browserbase chi tiết; định giá Airbyte/Fivetran; mức độ Notion Fireworks (advisory <1%, dữ liệu test; research nội bộ ghi transcript bị lộ); MCP chính thức Anytype; giá Capacities (9,99 vs 11,99); giá NotebookLM cá nhân; chưa có khảo sát độc lập về connector tự động cho cá nhân; không có review Factkeep vì chưa ship `add-sources` |

## Nguồn

- [S1] https://registry.modelcontextprotocol.io/
- [S2] https://huggingface.co/datasets/Satyajeeth/mcp-registry-census-2026
- [S3] https://export.arxiv.org/pdf/2609.14119
- [S4] https://opensource.googleblog.com/2026/11/scaling-ai-agents-open-standards-mcp-aaif.html
- [S5] https://browse-export.arxiv.org/abs/2603.23802
- [S6] https://www.techtarget.com/it-infrastructure/news/366646492/Stateless-MCP-seen-as-step-forward-for-enterprise-AI
- [S7] https://composio.dev/pricing.md
- [S8] https://www.36kr.com/p/3718403586029189
- [S9] https://n8n.io/pricing
- [S10] https://www.isvworld.com/search/news/1698671
- [S11] https://zapier.com/pricing
- [S12] https://www.crowdcube.eu/companies/zapier
- [S13] https://github.com/ArdurAI/ai-llmops-almanac/blob/bfb4ebc76b6fb8bc5ee2965ae5cf5dbafa2ea461/tools/zapier.md
- [S14] https://weezly.com/gtm-tools/make/
- [S15] https://pipedream.com/docs/pricing
- [S16] https://skyvia.com/blog/airbyte-review/
- [S17] https://tray.ai/blog/fivetran-vs-airbyte/
- [S18] https://leadiq.com/c/airbyte/5e713ec51d6f06b382959540
- [S19] https://www.fivetran.com/pricing
- [S20] https://forum.unchainedstack.org/t/fivetran-merged-with-dbt-and-re-priced-the-row-the-meter-now-runs-per-connection-and-deletes-count/720
- [S21] https://www.unstructured.io/pricing
- [S23] https://www.firecrawl.dev/pricing
- [S25] https://www.browserbase.com/pricing
- [S27] https://github.com/ArdurAI/ai-llmops-almanac/blob/9c754484b6ba6d614d34a00b216e5f38219af6a0/tools/llamaindex.md
- [S28] https://mem0.ai/about-us
- [S29] https://docs.mem0.ai/platform/pricing
- [S30] https://www.respan.ai/market-map/compare/mem0-vs-supermemory
- [S31] https://docs.letta.com/pricing/index.md
- [S32] https://docs.letta.com/quickstart
- [S33] https://www.respan.ai/market-map/compare/langmem-vs-letta
- [S34] https://www.getzep.com/pricing/
- [S36] https://www.cognee.ai/pricing
- [S37] https://www.cognee.ai/blog/cognee-news
- [S38] https://raw.githubusercontent.com/vbcherepanov/total-agent-memory/42c7007643eed76e8ae042798afc15569c08f1ae/docs/vs-competitors.md
- [S39] https://www.pinecone.io/pricing/
- [S40] https://atlan.com/know/ai-agent/agent-context-layer-tools.md
- [S41] https://claude.com/pricing
- [S42] https://support.claude.com/es/articles/11817273-usa-la-busqueda-de-chat-y-la-memoria-de-claude-para-construir-sobre-el-contexto-anterior.md
- [S43] https://github.com/anthropics/claude-code/issues/115806
- [S44] https://help.openai.com/en/articles/8590148-memory-in-chatgpt
- [S45] https://help.openai.com/zh-hans-cn/articles/10169521-projects-in-chatgpt
- [S46] https://atmarkit.itmedia.co.jp/ait/articles/2611/11/news011.html
- [S47] https://emergent.sh/news/google-ships-official-mcp-server-notebooklm
- [S48] https://dl.acm.org/doi/10.1145/3772318.3791635
- [S49] https://forest.watch.impress.co.jp/docs/news/2160294.html
- [S50] https://obsidian.md/2026/
- [S51] https://www.notion.com/releases/2026-10-13
- [S52] https://www.notion.com/pricing
- [S53] https://apis.io/plans/capacities-io/capacities-io-plans-pricing
- [S54] https://tana.inc/pricing
- [S55] https://reflect.app/blog/reflect-open
- [S56] https://apis.io/plans/heptabase/heptabase-plans-pricing/
- [S57] https://pypi.org/project/anytype-md-mcp/0.1.0/
- [S58] https://rightaichoice.com/tools/appflowy
- [S59] https://affine.pro/zh-tw/mcp
- [S60] https://readwise.io/pricing
- [S61] https://services.google.com/fh/files/misc/gfe_ai_offerings_free_vs_paid.pdf
- [S62] https://www.nber.org/papers/w35953
- [S63] https://www.tmcnet.com/usubmit/2026/12/09/10493695.htm
- [S64] https://www.okta.com/en-gb/newsroom/articles/ai-agents-at-work-2026-agentic-enterprise-security/
- [S65] https://www.cypherlearning.com/blog/business/how-employees-search-for-answers-at-work-research
- [S66] https://github.com/ksimback/hermes-ecosystem/blob/8fcaddda7a0dbf2aa9c75ad438472690bd4b02f0/use-cases/obsidian-second-brain.html
- [S67] https://podscan.fm/podcasts/web3-tech-brief-by-hackernoon/episodes/your-ais-memory-should-be-a-folder-you-own
- [S68] https://www.notion.com/en-gb/security/advisories/security-incident-involving-a-third-party-ai-vendor-nov9
- [S69] https://get.mem.ai/blog/mem-is-shutting-down
- [S70] https://news.ycombinator.com/item?id=44684247
- [S71] https://www.reddit.com/comments/1wxyjn3/comment/pdz16c1/
- [S72] https://www.reddit.com/r/ClaudeAI/comments/1ou9x6i/
- [S73] https://ieeexplore.ieee.org/document/11779704
- [S74] https://proceedings.iclr.cc/paper_files/paper/2026/file/5fc47800ee5b30b8777fdd30abcaaf3b-Paper-Conference.pdf
- [S75] https://genai.owasp.org/download/56857/
- [S76] https://vulnerability.circl.lu/vuln/MAL-2026-20618
- [S77] https://www.incibe.es/en/incibe-cert/early-warning/vulnerabilities/cve-2026-40159
- [S78] https://modelcontextprotocol.io/docs/2026-07-28/tutorials/security/authorization.md
- [S79] https://policylayer.com/policies/io-github-pipeworx-io-hackernews
- [S80] https://www.linkedin.com/posts/soumaychugh_prd-activity-7453872290989015040-OzAt
- [S81] https://obsidian.md/pricing
- [S82] https://toolchase.com/tool/anytype/
- [S83] https://www.notion.com/help/choose-how-notion-agent-asks-for-your-approval
- [S84] https://reflect.app/blog/edit-notes-with-coding-agents
- [P1] `knowledge/specs/server/spec.md`, `knowledge/specs/mcp-over-http/spec.md`, `docs/your-agent.md`
- [P2] `knowledge/changes/add-sources/`, `knowledge/decisions/D-sources-come-in-rounds.md`
- [P3] `knowledge/decisions/D-sources-in-surfaces-out.md`, `product/README.md`
- [P4] `knowledge/decisions/D-sources-come-in-rounds.md`
