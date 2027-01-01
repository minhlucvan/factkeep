# Agent team và autonomous work 2026: bản đồ và khoảng trống cho Factkeep

**Ngày:** 01/01/2027. **Cách làm:** khoảng 65 truy vấn web, ưu tiên trang chính thức; mọi URL truy cập 01/01/2027. `[researched]` = có link; `[assumption]` = suy luận cần kiểm chứng. **Không tuyên bố Factkeep đã có tính năng dưới đây.** Factkeep 0.2 theo brief: fact ledger mã nguồn mở, CLI/MCP, spaces/keys/roles, tasks sequence/fan-out/locks, handbook, playbooks, approvals/mandates, DeepAgent runner một phần; chưa có built-in agents, chưa có connector tự động. Chưa đối chiếu trực tiếp repo trong phiên này. **Cập nhật 01/01/2027:** baseline hiện tại là tag `v0.4.0` (xem [release plan 0.5 → 1.0](../strategy/release-plan-0.5-1.0.md)); các nhận định "0.2" trong báo cáo là snapshot lịch sử của nghiên cứu.

## 0. Tóm tắt điều hành

1. `[researched]` Ba tầng: workspace (Notion, Tana, ClickUp, Asana, monday, Motion, Lindy), framework (CrewAI, AG2, LangGraph, OpenAI SDK, Claude Agent Teams), worker (Devin, Manus, Replit, Lovable, v0, Cursor, Jules, Factory, Artisan, Sierra, 11x). Người mua quay lại "ghế cho assistant, đồng hồ cho agent work" ([Futurum](https://trial.futurumgroup.com/insights/agentic-workflows-shipped-in-2026-and-ai-buyers-went-back-to-seats/)).
2. `[researched]` Notion xa nhất ở workspace: agent hơn 24 giờ, computer/browser, Custom Agents, "Review for me", hạn mức chi, MCP; nhưng cloud, trả credit, credit gây phản ứng. Tana nghiêng meeting context, BYO agent, decision traces từ Business 30 USD; ClickUp, Asana, monday vẫn gói AI trong gói việc với quota request ([Notion](https://www.notion.com/blog/notion-ai-more-for-less); [Yahoo](https://tech.yahoo.com/ai/deals/articles/notion-confirms-itll-ai-token-060000326.html); [Tana](https://tana.inc/pricing); [Asana](https://asana.com/pricing)).
3. `[researched]` Framework nắm điều phối, tiền chảy về governance: CrewAI Enterprise có SSO, RBAC, PII, VPC/on-prem; LangChain gọi 300 triệu USD ở định giá 3 tỷ USD. Chưa framework nào có sẵn workspace/approval ([CrewAI](https://crewai.com/pricing); [LangChain](https://www.langchain.com/blog/series-c)).
4. `[researched]` Worker có doanh thu thật: Devin run rate 1,4 tỷ USD, định giá 78 tỷ USD+; Lovable 600 triệu USD; Replit kỳ vọng khoảng 1 tỷ ARR; Sierra 30 tỷ USD; Manus gọi hơn 500 triệu USD ([Dealroom](https://dealroom.co/news/talk-y-Z2YeXnMWw-scott-wu-cognition-triples-to-a-1-4b-run-rate-and-capital-wins-after-agi/); [NDTV](https://www.ndtvprofit.com/business/vibe-coding-platform-lovable-crosses-600-million-annual-run-rate-revenue-12094284); [BMA](https://businessmodelanalyst.com/sierra-30-billion-outcome-pricing-vs-fin/); [CLS](https://www.163.com/dy/article/L8O5H0R905198CJN.html)). Output: code, app, slide, email, ticket, không phải page/task chung.
5. `[researched]` Nút thắt là tin cậy: EY khảo sát 1.754 lãnh đạo, 99% tổ chức gặp sự cố hoặc near miss trong 12 tháng, chỉ 6% có chuỗi monitor, detect, recover; 55% xếp độ tin cậy vào ba rào cản đầu ([EY](https://en.yna.co.kr/view/RPR20261204000600353)).
6. `[assumption]` Chưa ai sở hữu "mã nguồn mở + dữ liệu của người dùng + agent team + phê duyệt + second brain dùng chung". Đó là khoảng trống của Factkeep, nhưng 0.2 mới có hạt nhân, chưa có built-in agent/connector; phải định vị là lộ trình kiểm chứng.

## 1. Bản đồ sản phẩm 2026

Bảng: mọi ô là `[researched]` trừ khi ghi `[assumption]`; giá theo năm, chưa thuế.

### 1.1 Workspace: agent sống trong nơi công việc diễn ra

| Sản phẩm | Giá và thực tế agent team, quyền, dữ liệu | Nguồn |
|---|---|---|
| **Notion** | Business 20 USD; 1.500 Standard + 500 Select credit; agent hơn 24 giờ, computer/browser, Custom Agents, duyệt, hạn mức chi; MCP allowlist | [giá](https://www.notion.com/pricing) [blog](https://www.notion.com/blog/notion-ai-more-for-less) [MCP](https://developers.notion.com/guides/mcp/overview) |
| **Tana** | Pro 15, Business 30 USD; meeting context, BYO agent, decision traces từ Business; admin agent/space, audit log | [giá](https://tana.inc/pricing) |
| **ClickUp** | Core 9 USD; Brain đầy đủ từ Business khoảng 17 USD (thứ cấp); AI task/doc; chưa có đội agent tự chủ | [giá](https://clickup.com/pricing) [review](https://theaiagentindex.com/agents/clickup-brain) |
| **Asana** | Advanced 24,99 USD; AI Teammates 5 request/người/tháng, tối đa 50; assistant theo yêu cầu | [giá](https://asana.com/pricing) |
| **monday** | Seat + AI credit; 58% kỳ vọng nhiều agent hơn người, 52% lo data access; governance mỏng | [báo cáo](https://monday.com/blog/project-management/monday-ai-report-2026/) [support](https://support.monday.com/hc/en-us/articles/35277848309394-The-pricing-model-for-monday-AI-portfolio) |
| **Motion** | Pro AI 19 USD, 7.500 credit; lập kế hoạch task, calendar, docs; credit khó đoán | [giá](https://www.usemotion.com/pricing) |
| **Lindy** | Team 49,99 USD/5.000 credit; 3.000+ tích hợp, MCP; hành động ra ngoài chờ duyệt; SSO/audit/HIPAA Enterprise | [giá](https://www.lindy.ai/pricing) |
| **Zapier** | Free 100 task, Pro 19,99, Team 69 USD; agent qua 10.000+ app/MCP; app/action restriction; approval Enterprise beta | [pricing.md](https://zapier.com/pricing.md) |
| **n8n** | Starter 20 EUR, Pro 50 EUR, tính execution; agent/MCP; tự host, IAM/audit tự làm | [giá](https://n8n.io/pricing) |
| **Composio** | Hobby 0, Pro 29 USD; OAuth/toolkit/MCP/sandbox; Enterprise SSO/SCIM, customer-managed key | [giá](https://composio.dev/pricing.md) |

### 1.2 Framework: orchestration, governance và "agent team như code"

| Sản phẩm | Giá và thực tế agent team, quyền, dữ liệu | Nguồn |
|---|---|---|
| **CrewAI** | Free 50 execution; Enterprise custom; crew/handoff bằng code; không workspace/approval; SSO, RBAC, PII, VPC/on-prem; 65% Fortune 500 | [giá](https://crewai.com/pricing) |
| **AutoGen/AG2** | Mã nguồn mở; nhóm agent hội thoại, handoff; tự xây state/quyền/audit; AG2 1.0 ra 7/2026 | [guide](https://www.promptise.com/guides/view/autogen-alternatives-migration) |
| **LangGraph/LangChain** | Platform tính deployment + uptime; LangSmith; graph state, handoff, HITL; LangChain 300 triệu USD, định giá 3 tỷ USD | [pricing](https://www.truefoundry.io/blog/langgraph-pricing) [Series C](https://www.langchain.com/blog/series-c) |
| **OpenAI SDK/AgentKit** | AgentKit trả API usage; Agent Builder, guardrail, eval; Frontier điều hành agent toàn công ty; ít minh bạch | [AgentKit](https://openai.com/index/introducing-agentkit/) [Frontier](https://openai.com/index/next-phase-of-enterprise-ai/) [Sim](https://www.sim.ai/comparisons/openai-agentkit) |
| **Claude Agent Teams/Code/Cowork** | Pro 20, Max 100, Ultra 200 USD; Agent Teams: lead giao task, teammate độc lập, messaging; review PR/diff; file local; Cowork safety check | [docs](https://code.claude.com/docs/en/agent-teams) [Cowork](https://support.claude.com/fr/articles/13345190-commencer-avec-claude-cowork) [Morph](https://www.morphllm.com/claude-code-pricing) |

### 1.3 Autonomous worker: thuê một "nhân viên" tạo output thật

| Sản phẩm | Giá và thực tế output, tự chủ, dữ liệu, tín hiệu | Nguồn |
|---|---|---|
| **Devin** | Pro 20, Max 200, Teams tối thiểu 80 USD; task code, PR; review manual/on PR/every commit; run rate 1,4 tỷ USD | [giá](https://cognition.com/blog/new-self-serve-plans-for-devin) [Dealroom](https://dealroom.co/news/talk-y-Z2YeXnMWw-scott-wu-cognition-triples-to-a-1-4b-run-rate-and-capital-wins-after-agi/) |
| **Manus** | Free 300 credit/ngày; Pro từ 20, Team từ 20 USD/seat; report, slide, site; 20 task đồng thời; SSO, opt-out training; gọi hơn 500 triệu USD | [help](https://help.manus.im/en/articles/11711111-what-is-the-current-membership-pricing-for-manus) [CLS](https://www.163.com/dy/article/L8O5H0R905198CJN.html) |
| **Replit** | Credit 100 đến 4.000 USD/tháng; Economy/Power chênh khoảng 6 lần; app, deploy; 400 triệu USD, định giá 9 tỷ USD | [blog](https://replit.com/blog/pro-plan) [Georgian](https://georgian.io/posts/why-georgian-invested-in-replit-again) |
| **Lovable** | Pro từ 25 USD/100 credit; app, site, backend; connector, Git sync; run rate 600 triệu USD | [Shattered](https://shattered.io/pt/lovable-criar-app-com-ia-tutorial-2026/) [ARR](https://www.ndtvprofit.com/business/vibe-coding-platform-lovable-crosses-600-million-annual-run-rate-revenue-12094284) |
| **Bolt** | Free 0 (1 triệu token/tháng), Pro 25 USD; app full-stack, host | [giá](https://bolt.new/pricing) |
| **v0** | Premium 20, Plus 30/user, Business 100 USD/user; giao diện, app; Vercel | [docs](https://v0.app/docs/pricing.md) |
| **Cursor** | "The X Subscription", pool usage theo tuần; coding agent, background agents; review PR/diff; định giá 50 tỷ USD | [docs](https://cursor.com/docs/models-and-pricing) [Dealroom](https://dealroom.co/news/138472-cursor-hits-50b-valuation-in-quick-re-raise/) |
| **Jules** | Free 15 task/ngày, Pro 19,99, Ultra 124,99 USD (thứ cấp); async coding, tạo PR; cloud Google | [index](https://theaiagentindex.com/compare/jules-vs-ovren) |
| **Factory** | Pro 20, Teams 60 + 40 USD/seat; Droids desktop/CLI/cloud; SSO, ZDR, audit, autonomy level; Enterprise on-prem, data residency | [giá](https://factory.com/pricing) |
| **Artisan** | Ava 2.0 từ 250 USD, khoảng 20 credit/người liên hệ; AI BDR reply, qualify, đặt meeting; 35 triệu USD vốn | [CEO](https://www.linkedin.com/posts/jaspar-carmichael-jack_after-raising-35m-we-spent-the-past-year-ugcPost-7447731416177672192-ki0P/) [review](https://theaiagentindex.com/agents/artisan-ava) |
| **Sierra** | Theo outcome; agent CS xử lý hội thoại; định giá 30 tỷ USD (11/2026) | [Quiq](https://quiq.com/blog/sierra-ai-pricing/) [BMA](https://businessmodelanalyst.com/sierra-30-billion-outcome-pricing-vs-fin/) |
| **11x** | Custom khoảng 3.750 đến 5.000 USD/tháng (thứ cấp); agent SDR outreach; 76 triệu USD vốn | [Common Room](https://www.commonroom.io/compare/11x-ai/ai/md/) |

## 2. Ba tầng: ai chiếm gì và ai gần "human + agent team trong một knowledge space" nhất

`[researched]` Workspace: Notion mạnh bề mặt, quyền admin; Tana mạnh meeting context, BYO agent; ClickUp/Asana/monday giữ task nhưng AI kèm quota; Motion/Lindy bán nhân viên AI theo credit; Zapier/n8n/Composio là connector, automation. Framework: CrewAI, AG2, LangGraph, OpenAI SDK/AgentKit, Claude Agent Teams. Worker: Devin, Manus, Replit, Lovable, Bolt, v0, Cursor, Jules, Factory, Artisan, Sierra, 11x tạo code, app, docs, email, ticket.

`[assumption]` Chưa ai đủ "người và đội agent trong một không gian tri thức, có duyệt và nguồn". Notion gần bề mặt nhưng thiếu đội agent ngang hàng với role/space/task/locks và dữ liệu người dùng. Tana gần decision traces và BYO agent nhưng nghiêng meeting context. Claude Agent Teams gần "đội agent thật" nhưng trong code. CrewAI/LangGraph gần orchestration nhưng thiếu workspace và approval. Ba nhóm lợi ích giữ ba tầng.

## 3. "Agent team tự động phát triển pages, tasks, outputs thực sự": bằng chứng, giới hạn, điều kiện tin cậy

`[researched]` Notion công bố agent hơn 24 giờ, computer/browser, sửa page/database, Custom Agents, hạn mức chi (chưa có audit độc lập). Tana có decision traces từ Business. Lindy làm research, triage, dashboard, email nhưng chờ duyệt. Devin mở PR; Replit/Lovable tạo app; Manus làm report/slide; Artisan/Sierra xử lý sales/CS. Output thật nhưng ngoài không gian tri thức chung: PR ở repo, app ở vendor, email ở hộp thư.

`[researched]` "Đội agent" workspace thường là nhiều agent do người dùng tạo, không có lead, lock, handoff. Claude Agent Teams có lead/teammate thật nhưng tốt nhất khi teammate độc lập; cộng đồng báo merge conflict, token cost. CrewAI chỉ 50 execution/tháng ở Free; Asana 5 request/người/tháng. IAR 2026 nêu lỗi multi-agent lan; IEEE 2026 dẫn nghiên cứu 40% đến 60% task thực tế thất bại ([IAR](https://internationalaisafetyreport.org/sites/default/files/2026-02/international-ai-safety-report-2026.pdf); [IEEE](https://ieeexplore.ieee.org/document/11666599)); EY 99% sự cố hoặc near miss.

`[researched]` Điều kiện tin cậy, đối chiếu Factkeep:

- **Handoff:** IETF nói quyền giao việc không tự động cho phép truyền mọi dataset ([IETF](https://www.ietf.org/ietf-ftp/internet-drafts/draft-das-agent-delegation-composite-00.html)); Factkeep (handbook, playbook, task, role) cần ghi người giao, scope, tiêu chí xong.
- **Locks:** code dùng branch/PR; workspace không có lock ngang hàng; Factkeep task sequence/fan-out/locks nên thành "task ledger an toàn".
- **Review:** Notion "Review for me" không thay người ([Anima](https://animaapp.com/blog/ai-en/notion-agents/)); Lindy, Factory, Devin có gate; Factkeep approvals/mandates nên chặn ghi page, gửi message.
- **Audit/provenance:** Tana decision traces, Notion verified page; worker không có provenance cấp fact; Factkeep ledger cần thêm agent, model, nguồn, người duyệt.
- **Rollback:** Zapier version/rollback, git revert; multi-agent chưa first-class; Factkeep không ghi đè version cần restore theo task.
- **Cost:** Notion spend limits, Replit Economy/Power, Lindy pause, Devin quota USD; Gartner nói AI FinOps non trẻ ([Gartner](https://www.gartner.com/en/newsroom/press-releases/2026-09-16-gartner-forecasts-worldwide-ai-spending-to-grow-49-point-5-percent-in-2026)); Factkeep cần budget, hard stop theo agent, task, space.
- **Observability:** LangSmith, AgentKit eval, CrewAI; workspace thiếu trace công khai; Factkeep nên xuất trace/task log.

## 4. Connector và quyền: ai cho agent nào vào space nào, cấp quyền gì, rủi ro gì

`[researched]` Notion cho owner quản lý MCP client, Admin API liệt kê/thu hồi kết nối, allowlist; admin thấy ai kết nối AI nào, lần dùng cuối, thu hồi theo người ([MCP docs](https://developers.notion.com/guides/mcp/overview)). Tana có admin controls cho agent, connection, space ở Enterprise, audit log, SSO, data residency; agent ngoài vẫn chịu quyền space Tana. Lindy duyệt hành động ra ngoài, SSO/SCIM, audit log. Zapier kiểm soát app và action agent, bắt dùng app connection công ty, approval ở Enterprise beta; app login nằm ở Zapier, agent không thấy token ([Zapier](https://zapier.com/pricing.md)). Composio bán OAuth, toolkit, shared connection, customer-managed key; n8n tự host nhưng IAM/audit tự làm.

`[researched]` MCP 2026-07-28 mô tả authorization OAuth 2.0/OIDC, kiểm token audience/issuer ([MCP spec](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization.md)). Nhưng chuẩn không giải quyết prompt injection hay tool poisoning. IETF draft 12/2026 mô tả threat model prompt injection, MCP tool poisoning, hành động trái phép; đề xuất execution-boundary authorization và delegation chain ([IETF](https://www.ietf.org/ietf-ftp/internet-drafts/draft-das-ai-agent-mcp-threat-defense-00.html)). Rủi ro trực tiếp nếu agent Factkeep đọc nguồn ngoài rồi ghi ledger.

`[researched]` Bốn rủi ro. **Prompt injection/exfiltration:** nội dung email, web, file, ticket có thể chứa chỉ dẫn độc; allowlist, approval chỉ giảm thiểu. **Agency cost:** Notion bị phản ứng credit; Replit Power đắt khoảng 6 lần Economy; Artisan tính credit theo người liên hệ; Zapier có pause ceiling khi vượt 3 lần gói. **Confused deputy:** A giao việc cho B, người dùng khó thấy quyền nào được chuyển; IETF nói cần tách quyền giao việc và quyền truyền dữ liệu; Factkeep phải thiết kế theo task, không chỉ API key. **Vendor lock-in:** Notion, Tana, Lindy, Manus, Artisan, Sierra là cloud kín; credit, model gắn vendor; export không đồng nghĩa chuyển được agent, approval, audit.

`[researched]` "Own data" là một phổ: Notion/Tana có export, data residency, BYOK alpha (Notion), EU inference (Tana) nhưng vẫn cloud; Claude Code chạy file local; CrewAI Enterprise VPC/on-prem; Factory on-prem, data residency; n8n tự host; Composio customer-managed key. `[assumption]` Với team giữ dữ liệu nhạy cảm, "self-host + BYO key + audit xuất được" bán tốt hơn "nhiều connector". Factkeep nên chọn vài connector chiến lược (email, calendar, docs/issue) qua permission broker.

## 5. Giá và mô hình kinh doanh: seat, credit, usage, outcome, self-host

`[researched]` Bốn mô hình. **Seat + agent:** Notion, Tana, Asana, Motion, Manus Team, Factory Teams, Claude Team bán ghế kèm quota agent (giá bảng 1). **Credit/usage:** Notion 1.500 Standard + 500 Select mỗi seat/tháng; Tana top-up; Lindy 5.000 credit/seat, top-up 10 USD/1.000; Manus 300/ngày hoặc 4.000/8.000; Motion, Replit, Zapier, n8n, Composio tính credit/usage. **Outcome:** Sierra tính theo kết quả, ví dụ hội thoại CS được giải quyết không cần người; Devin, Artisan nghiêng usage/credit. **Mã nguồn mở/self-host:** CrewAI, AG2, LangGraph/LangSmith, OpenAI Agents SDK, n8n có bản mở/tự host; tiền đến từ governance, cloud, hỗ trợ, VPC/on-prem. LangChain gọi 300 triệu USD; CrewAI bán Enterprise onboarding; Factory bán on-prem, ZDR; Composio customer-managed key.

`[researched]` WTP mạnh ở team/doanh nghiệp, yếu và hẹp ở cá nhân. NBER 35953: chỉ 2,9% người tiêu dùng Mỹ trả cho ít nhất một dịch vụ generative AI lớn, gần như tất cả dưới 30 USD/tháng ([NBER](https://www.nber.org/papers/w35953)). EY: 83% tổ chức dùng agent cho việc nội bộ rủi ro thấp, 60% cho việc khách hàng, 41% cho agent ra quyết định hoặc duyệt việc quan trọng. Doanh thu Devin, Lovable, Replit, Sierra, Cursor và vốn Manus/LangChain xác nhận WTP. Nhưng chưa có bằng chứng công khai rằng team sẽ trả riêng cho "một không gian agent team" kiểu Factkeep; đó vẫn là `[assumption]` cần phỏng vấn và beta trả tiền.

`[assumption]` Hàm ý giá: phần mã nguồn mở/local nên miễn phí; gói cá nhân trả phẳng, không credit; gói team thu theo seat cho governance (space, role, approval, audit, connector) và cho phép BYO key hoặc hard budget theo agent. Tránh credit làm mô hình chính vì cạnh tranh với Notion/Tana và gây cảm giác bị bào tiền. Giá neo để thử: 15 đến 25 USD/seat/tháng cho team nhỏ; kiểm chứng bằng 10 đến 15 cuộc phỏng vấn.

## 6. Khoảng trống cho Factkeep

`[researched]` Theo brief và [báo cáo hiện có](market-research.md), Factkeep 0.2 chưa có built-in agents đầy đủ, chưa có connector tự động, chưa phải note app Mac/iPhone (iOS còn ở lab, chưa offline). Cơ hội dưới đây là đề xuất roadmap.

1. **Open-source, own-data agent team workspace, approval by default.** Workspace agent kín và credit; framework thiếu không gian; worker tạo ngoài workspace. Factkeep đã có ledger, space, role, task sequence/fan-out/locks, approval, playbook, MCP/CLI. Bằng chứng: EY 99% sự cố, 6% có chuỗi kiểm soát; LangChain gọi 300 triệu USD; CrewAI bán VPC/on-prem. `[assumption]` Opening mạnh nhất, nhưng phải chứng minh agent chạy thật.
2. **Fact ledger làm lớp tin cậy cho output agent.** Không đối thủ phổ thông có provenance cấp fact, as-of, correction không ghi đè, approval, lịch sử. Tana có decision traces; Notion verified page cấp trang; worker không có provenance. Factkeep có thể là "receipt layer": mỗi output chỉ ra nguồn, ngày, phiên bản, người duyệt. `[assumption]` Khác biệt bền nhất, nhưng phải chứng minh người dùng trả tiền cho bằng chứng.
3. **Task, lock, handoff, approval là first-class.** Code agent dùng branch/PR như lock; workspace có task nhưng không lock ngang hàng; không ai có "task ledger" nơi agent và người cùng nhận việc, khóa ghi, chờ duyệt. Factkeep đã có task sequence/fan-out/locks. `[assumption]` Đóng gói thành "agent-safe task ledger": owner, scope, lock, tiêu chí xong, người duyệt, chi phí, trace.
4. **Connector permission broker nhỏ nhưng sâu.** Composio/Zapier mạnh số lượng connector; Notion mạnh MCP admin; Lindy mạnh approval; chưa ai làm lớp quyền mở, gắn fact/task/role, cấp key theo agent, space, hành động, audit, thu hồi. Bắt đầu bằng MCP và 3 connector (email, calendar, docs), approval từng hành động. Bằng chứng: admin controls đều ở gói cao; IETF nhấn mạnh delegation.
5. **Second brain cho người + agent, ưu tiên Mac/iPhone.** Notion/Tana cloud, seat + credit; Obsidian local-first nhưng agent DIY, không approval/provenance/agent team; Apple Notes miễn phí, nhưng không API mở, provenance, agent ghi có duyệt; Bear/Agenda mở MCP nhưng giới hạn Mac. Factkeep có thể là "nơi ghi chú thành sự thật có nguồn, agent làm việc trên đó", Mac/iPhone là bề mặt capture, agent team qua MCP/CLI. `[assumption]` Hấp dẫn, nhưng chưa gọi là note app cho đến khi có iOS, offline, import, editor.
6. **Giá phẳng, BYO key, không credit casino.** Notion bị phản ứng credit; Motion/Lindy/Replit chi phí khó đoán; NBER cho thấy WTP cá nhân hẹp; Futurum cho thấy team mua seat và meter. Factkeep có thể bán "team seat + ngân sách agent + BYO key + self-host" cho team kiểm soát dữ liệu, chi phí. `[assumption]` Thử 15 đến 25 USD/seat/tháng và gói self-host; đừng chốt trước khi phỏng vấn.

`[assumption]` Thứ tự đề xuất: (1) chứng minh agent team + approval + task lock + provenance với 1 team nội bộ hoặc 5 đến 10 design partner; (2) bổ sung connector permission broker tối thiểu; (3) mở Mac/iPhone capture và gọi là note app khi đủ điều kiện. Định vị thử: "Không gian làm việc mã nguồn mở cho người và đội agent, có việc, khóa, duyệt, nguồn, trên dữ liệu bạn sở hữu."

## 7. Đã kiểm chứng, giả định và nguồn không tìm được

| Chủ đề | Đã kiểm chứng `[researched]` | Còn là giả định `[assumption]` | Không tìm được |
|---|---|---|---|
| Workspace agents | Giá, tính năng Notion/Tana; quota Asana; credit monday/Motion/Lindy | Team trả riêng cho "agent team workspace"; approval là lý do mua chính | Adoption, success rate, churn, số người trả tiền của Tana/ClickUp/Asana/monday |
| Frameworks | CrewAI VPC/on-prem; LangChain 300 triệu USD; AgentKit; Claude Agent Teams; AG2 1.0 | Người mua trả cho governance; teammate độc lập đủ tốt | ARR/người dùng CrewAI, AG2, LangGraph; lỗi Claude Agent Teams; giá Frontier |
| Worker | Giá, funding, run rate; quyền admin/on-prem của Factory | WTP cho code/app/docs chuyển sang tri thức đội nhóm; self-host quan trọng với team 2 đến 50 | Giá Cursor hiện tại (docs redirect), giá Jules (thứ cấp); lợi nhuận, retention, lỗi độc lập của Devin/Manus/Artisan/Sierra/11x; doanh thu Notion/Tana |
| Tin cậy | EY 99% sự cố, 6% chuỗi kiểm soát; Gartner FinOps non trẻ; IETF prompt injection; MCP OAuth | Locks, approval, provenance giảm sự cố; audit xuất được là yếu tố mua | Thất bại độc lập của workspace agent; false negative của "Review for me"; sự cố prompt injection |
| Factkeep | 0.2 theo brief: ledger, space, role, task lock, approval, CLI/MCP; chưa có built-in agent, connector tự động | Open-source + own data + agent team + approval có cầu; giá 15 đến 25 USD/seat/tháng; thứ tự roadmap | Người dùng, doanh thu, retention, NPS; kết quả phỏng vấn team 2 đến 50; nhu cầu note app khi chưa có iOS |

`[researched]` Ghi chú: Gartner (403), monday AI credits (403), Asana AI Teammates (404), Claude pricing (timeout) không truy cập trực tiếp; số liệu từ snippet/nguồn thứ cấp. Nguồn thứ cấp (Morph, BenchLM, AI Agent Index, Common Room, Shattered, CLS/163) cần kiểm lại.
