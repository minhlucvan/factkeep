# Phân khúc, nỗi đau và kênh GTM: note app agent-native cho Mac + iPhone

**Ngày:** 31/12/2026. Nghiên cứu thị trường và hành vi, không tuyên bố Factkeep đã ship note app. Factkeep hiện là fact ledger/agent workspace mã nguồn mở, macOS + web; mobile mới ở lab. Mọi link truy cập 31/12/2026. `[researched]` = có nguồn công khai; `[assumption]` = cần phỏng vấn. Bảng có link mặc định là `[researched]`; giá và đề xuất là `[assumption]`. Không dùng em-dash.

## 0. Tóm tắt điều hành

- `[researched]` Nỗi đau lớn nhất không phải thiếu app ghi chú mà là **agent không biết ngữ cảnh** và **không ai kiểm soát thứ agent viết**. [State of Obsidian 2026](https://obsidian.md/2026/) (3.785 người, 1-28/10/2026): 2/5 dùng AI với vault, 1/5 dùng vault làm agent memory hoặc LLM wiki. "Memory" thành mặc định: [Notion 3.0 Agents](https://www.notion.com/releases/2025-09-18), [Obsidian Connectors](https://www.notebookcheck.net/Obsidian-now-works-with-AI-agents-What-they-can-do-in-your-notes.1462162.0.html) (25/11/2026). Khác biệt còn lại là **tin cậy, phê duyệt, nguồn gốc, dữ liệu mang đi được**.
- `[researched]` [NBER 10/2026](https://www.nber.org/papers/w35953): chỉ 2,9% người Mỹ trả cho dịch vụ AI lớn (4/2026), gần như tất cả ≤30 USD/tháng, retention 20-45%. Tiền phải đến từ team hoặc giá trị khác biệt rõ.
- `[assumption]` Đề xuất: **beachhead là solo builder dùng agent hằng ngày**, **expansion là AI adopters knowledge worker**, **monetization là team 2-50**. Kênh hiệu quả là nội dung kỹ thuật + open source + cộng đồng agent/Obsidian + design partners; Product Hunt và newsletter chỉ khuếch đại.
- Ba bất ngờ: người dùng Obsidian đã dùng vault làm agent memory trước khi có sản phẩm bán điều đó; Apple Notes là đối thủ mặc định mạnh; [Mem](https://get.mem.ai/blog/mem-is-shutting-down) (OpenAI dẫn vốn 23,5 triệu USD) đóng cửa 15/1/2027 dù có Agent và MCP.

## 1. Ba phân khúc

| Tiêu chí | Solo builders | AI adopters | Teams 2-50 |
|---|---|---|---|
| Định nghĩa | Indie hacker, freelancer, consultant, creator, one-person studio; 1-3 người | Knowledge worker dùng ChatGPT/Claude hằng ngày: consultant, researcher, operator, founder | Agency, studio, startup, research team; nhiều người cùng viết và bàn giao |
| Quy mô | `[researched]` 28% knowledge worker Mỹ freelance, hơn 20 triệu người ([Upwork, 23/4/2025](https://www.upwork.com/press/releases/upwork-study-finds-1-in-4-u-s-skilled-knowledge-workers-now-work-independently-generating-1-5-trillion-in-earnings)); gần 30 triệu solopreneur, 89% dùng hoặc sẽ dùng AI (khảo sát 603 người, [Forbes, 17/9/2026](https://www.forbes.com/councils/forbesbusinesscouncil/2026/09/17/one-person-business-no-longer-means-small/)) | `[researched]` 75% knowledge worker dùng AI ([Microsoft WTI 2025](https://www.microsoft.com/en-us/worklab/work-trend-index/2025-the-year-the-frontier-firm-is-born)); ChatGPT 1,2 tỷ người dùng tuần, hơn 100 triệu trả tiền ([2/12/2026](https://www.199it.com/archives/1867154.html)) | `[researched]` Không tìm thấy số liệu riêng cho 2-50 người. Proxy: khoảng 10% doanh nghiệp Mỹ dùng AI cuối 2025 ([Minneapolis Fed](https://www.minneapolisfed.org/article/2026/ai-adoption-in-business-grows-steadily-but-unevenly)) |
| Việc hằng ngày | Ship, viết, bán, giao khách; ghi chú rải rác Apple Notes, Notion, Obsidian, chat AI | Hỏi AI, dán ngữ cảnh, viết lại yêu cầu mỗi session, tìm quyết định, họp và tóm tắt | Brief khách, họp, handoff, onboarding, quản lý quyết định và nguồn |
| Công cụ | Apple Notes, Obsidian, Notion, ChatGPT/Claude, Claude Code/Codex/Cursor, Granola/Fathom, Shortcuts | ChatGPT/Claude + Projects/Memory, Apple Notes, Notion, Obsidian, Granola/Fathom | Notion (Business 20 USD/người/tháng cho AI), Slack, Google Workspace, Obsidian, Granola/Fathom |
| Ngân sách | `[researched]` AI cá nhân ≤30 USD/tháng; chỉ 2,9% người Mỹ trả tiền (NBER). `[assumption]` Sẵn sàng 5-15 USD/tháng, thích lifetime | `[researched]` Notion AI 20 USD/seat. `[assumption]` 10-30 USD/tháng | `[researched]` Benchmark 15-20 USD/seat. `[assumption]` Ngân sách thực tế chưa kiểm chứng |
| Quyết định | `[assumption]` Giờ đến ngày, tự mua, bỏ nhanh | `[assumption]` Ngày đến tuần; hơn một nửa tự mang AI vào công việc (Microsoft) | `[assumption]` Tuần đến tháng, có security review |
| Nơi tụ tập | r/ClaudeCode, r/ObsidianMD, Indie Hackers, X, Product Hunt | r/ClaudeCode, r/ClaudeAI, r/ChatGPT, r/ObsidianMD, HN, newsletter AI | MicroConf, consultant Notion/Obsidian, r/Notion |
| Mua vì | Agent đọc notes thật, giữ corrections, nhanh, sở hữu dữ liệu | AI nhớ ngữ cảnh, giảm re-explain, có nguồn, private | Shared memory có duyệt, audit, phân quyền |
| Từ chối vì | "Đã có Notes/Obsidian", ghét subscription, app thứ 6 | AI bloat, sợ riêng tư, "ChatGPT đã nhớ rồi" | Change management, lock-in, thiếu SOC2/SSO, compliance (#16) |

## 2. Nỗi đau bằng ngôn ngữ thật

16 trích dẫn công khai (Reddit, Hacker News, App Store Mỹ). Ngày là ngày đăng; ngày Reddit tra qua PullPush vì Reddit chặn truy cập trực tiếp.

| # | Trích dẫn (nguyên văn, rút gọn) | Nơi | Ngày | Link |
|---|---|---|---|---|
| 1 | "Every time I try to use a new tool, I end up going back to Notes." | Hacker News | 25/07/2025 | [link](https://news.ycombinator.com/item?id=44684247) |
| 2 | "Too many tools: I'm constantly switching between apps for tasks, notes, and reminders." | r/ProductivityApps | 16/01/2025 | [link](https://www.reddit.com/r/ProductivityApps/comments/1i2m0cq/) |
| 3 | "I love Granola on desktop, but for iPhone, the UX is terrible. It never records calls." | App Store, Granola | 15/12/2026 | [link](https://apps.apple.com/us/app/granola-ai-meeting-notes/id6739429409) |
| 4 | "every method messes something up"; "knowing no one but you has access to your stuff is kinda nice" | r/Notion | 31/07/2024 | [link](https://www.reddit.com/comments/1efubn2/comment/lfrlmut/) |
| 5 | "really difficult and complex to use. The plug-ins, search things, etc" | r/ObsidianMD | 29/05/2024 | [link](https://www.reddit.com/r/ObsidianMD/comments/1d387xg/) |
| 6 | "Super hard to use... If you're looking for a simple Apple Notes replacement, look elsewhere." | App Store, Obsidian | 28/12/2026 | [link](https://apps.apple.com/us/app/obsidian-connected-notes/id1557175442) |
| 7 | "I ask for a short note with the current goal, what was already tried, which decisions are settled... I paste it back at the start of the next session." | r/ClaudeCode | 05/10/2026 | [link](https://www.reddit.com/comments/1wy932a/comment/pe1kva6/) |
| 8 | "Claude hits a limit mid-task, I open Codex, and spend ten minutes re-explaining." | r/ClaudeCode | 05/10/2026 | [link](https://www.reddit.com/comments/1wxyjn3/comment/pdz16c1/) |
| 9 | "I prefer the durable structure of a project to live outside the assistant." | r/ChatGPT | 08/10/2026 | [link](https://www.reddit.com/comments/1wwvh49/comment/pemnlzc/) |
| 10 | "open up your vault folder in the 'work' tab of chatgpt or the 'cowork' folder of claude" | r/ObsidianMD | 05/10/2026 | [link](https://www.reddit.com/comments/1wy5cn4/comment/pdzo10f/) |
| 11 | "Terrible Experience with Claude Code - Lost My Work Completely" | r/ClaudeAI | 31/12/2025 | [link](https://www.reddit.com/r/ClaudeAI/comments/1q0124f/) |
| 12 | "UNSAFE: Plan mode does NOT prevent Claude from making edits" | r/ClaudeAI | 11/11/2025 | [link](https://www.reddit.com/r/ClaudeAI/comments/1ou9x6i/) |
| 13 | "you have to upgrade to a Business plan to use AI features, otherwise you're locked out" | r/Notion | 01/10/2026 | [link](https://www.reddit.com/comments/1wtxt0o/comment/pd4azds/) |
| 14 | "AI overload... inundated with AI features I don't want or need." | App Store, Notion | 26/12/2026 | [link](https://apps.apple.com/us/app/notion-notes-docs-tasks/id1232780281) |
| 15 | "as much as I hate subscriptions, expecting a one time purchase for an AI app just isn't realistic." | r/ProductivityApps | 01/08/2026 | [link](https://www.reddit.com/comments/1w4fz4i/comment/p77xtf6/) |
| 16 | "Activation energy to get a 3rd party AI approved in my org for compliance is enormous." | Hacker News | 31/01/2026 | [link](https://news.ycombinator.com/item?id=46835507) |

Bổ sung: [Notion xác nhận](https://www.notion.com/security/advisories/security-incident-involving-a-third-party-ai-vendor) sự cố Fireworks AI ngày 3/11/2026 làm lộ transcript Notion AI ở một số workspace (dưới 1%). `[researched]` Đây là khoảng trống niềm tin, không chỉ tính năng.

## 3. Nơi ICP tụ tập, xếp theo độ phù hợp

Quy mô theo tracker; "Chưa rõ" là không tìm thấy số liệu.

| Hạng | Venue | Link | Quy mô | Self-promo | Bằng chứng ICP bàn đúng vấn đề |
|---|---|---|---|---|---|
| 1 | r/ClaudeCode | [link](https://www.reddit.com/r/ClaudeCode/) | 436.099 (Prowlo, 6/10/2026) | Chưa rõ | #7, #8, #11; re-explain, handoff note, mất việc do agent |
| 2 | r/ObsidianMD | [link](https://www.reddit.com/r/ObsidianMD/) | 370.047 (Prowlo, 12/10/2026) | Luật subreddit chưa rõ; [quy tắc Obsidian](https://help.obsidian.md/community-guidelines) cấm self-promo thuần túy | MCP, agent memory, privacy, mobile; 1/5 dùng vault làm agent memory |
| 3 | Hacker News | [link](https://news.ycombinator.com/) | Không có số thành viên; thread 100-400 điểm | [Show HN](https://news.ycombinator.com/showhn.html) cho thứ chơi được, không phải quảng cáo | Anytype 414 điểm, Reflect 152, Mem đóng cửa 79 điểm/127 bình luận |
| 4 | r/ClaudeAI | [link](https://www.reddit.com/r/ClaudeAI/) | Khoảng 1,29 triệu (LaunchList, 17/11/2026) | Có điều kiện (tổng hợp bên thứ ba) | #11, #12; memory, context, agent sửa file |
| 5 | r/ChatGPT | [link](https://www.reddit.com/r/ChatGPT/) | 11,7 triệu (Prowlo, 6/10/2026) | Quảng cáo phải liên quan ChatGPT; self-promo vào mega thread tuần | #9; Codex + Obsidian, cấu trúc bền ngoài assistant |
| 6 | r/Notion | [link](https://www.reddit.com/r/Notion/) | 476.490 (LaunchList, 11/2026) | Self-promo chỉ trong thread ghim định kỳ (LaunchList) | #4, #13; khóa AI vào Business, chuyển sang Apple Notes |
| 7 | r/macapps | [link](https://www.reddit.com/r/macapps/) | 262.542 (LaunchList, 11/2026) | Dev đăng feed chính hoặc "The App Pile" | Kênh phân phối app Mac; chưa thấy thảo luận sâu về agent |
| 8 | r/AppleNotesGang | [link](https://www.reddit.com/r/AppleNotesGang/) | Chưa rõ | Chưa rõ | Người dùng Apple Notes trung thành |
| 9 | r/ProductivityApps | [link](https://www.reddit.com/r/ProductivityApps/) | 194.936 (Prowlo, 17/9/2026) | Chưa rõ | #2, #15; tool fatigue, subscription, agent trong file |
| 10 | Indie Hackers, r/indiehackers, MicroConf, X | [Indie Hackers](https://www.indiehackers.com/), [r/indiehackers](https://www.reddit.com/r/indiehackers/), [MicroConf](https://microconf.com/connect) | r/indiehackers ~143K (ước tính); MicroConf 300+ founder; X: chưa rõ | r/indiehackers: self-promo có nội dung, phải công bố; MicroConf là cộng đồng kín | Launch, doanh thu, giá; X build-in-public |
| 11 | Product Hunt | [link](https://www.producthunt.com/) | Khoảng 17,28 triệu lượt/tháng ([Crunchbase/Semrush, 11/12/2026](https://www.crunchbase.com/organization/product-hunt/tech_details)) | Không mua upvote (eChai, 16/11/2026) | Tana 1.683 upvote #1 ngày; Granola iOS 454 upvote #5 ngày |
| 12 | Newsletter AI | [The Neuron](https://www.theneurondaily.com/), [Ben's Bites](https://www.bensbites.com/), [Latent Space](https://www.latent.space/), [Lenny's](https://www.lennysnewsletter.com/) | The Neuron 700K+; Ben's Bites 100K+; Latent Space 80K; Lenny's 1,2 triệu | Trả tiền để được feature | The Neuron đưa tin Granola; Lenny's có Granola trong product pass; Latent Space bàn context engineering, memory, MCP |

**Bổ trợ.** YouTube [Tool Finder](https://vidiq.com/youtube-stats/compare/?channels=%40toolfinderhq) 456K, [Thomas Frank](https://vidiq.com/youtube-stats/channel/@thomasfrankexplains/videos/) 301K; podcast [Mac Power Users](https://www.relay.fm/mpu), [MacStories](https://www.macstories.net/); [Setapp](https://setapp.com/tech-talks/distribute-app-on-setapp) và [MCP Registry](https://registry.modelcontextprotocol.io/) là kênh phân phối; Discord/Slack của Obsidian, Tana, Capacities, Reflect để nghiên cứu, không spam.

## 4. Cách các sản phẩm tương tự launch 2023-2026

| Case | Launch và kết quả | Bài học |
|---|---|---|
| **Granola** | Beta kín một năm, 150 người dùng; Series A 20 triệu USD (10/2024) khi mới 5.000 người dùng/tuần; Series C 125 triệu USD, định giá 1,5 tỷ USD (25/3/2026) ([TNW](https://thenextweb.com/news/granola-series-c-meeting-ai-enterprise-context)); PH iOS 454 upvote #5 ([hunted.space](https://hunted.space/dashboard/granola/launches/granola-2-0)) | Design partner và sản phẩm đơn giản; PH chỉ khuếch đại |
| **Tana** | Waitlist 160.000; gọi 25 triệu USD và launch 3/2/2025 ([TMCnet](https://www.tmcnet.com/usubmit/2025/02/03/10140009.htm)); PH 1.683 upvote, 569 comment, #1 ngày, Product of the Year 2025 ([hunted.space](https://hunted.space/dashboard/tana/launches/tana-2)) | Waitlist + cộng đồng + PH tạo cú nổ; phải giữ được người dùng sau đó |
| **Reflect** | PH #1 tuần 11/4/2022; 5 tháng sau launch có 1.371 khách trả tiền, 18.255 USD MRR ([SEC, 15/9/2022](https://www.sec.gov/Archives/edgar/data/1949524/000167025422001054/document_2.pdf)); HN 152 điểm (25/3/2023); 7/2026 chuyển sang [Reflect Open](https://reflect.app/blog/reflect-open): local-first, open source, Mac + iPhone | Trả tiền sớm là có; app note AI độc quyền khó đi xa; người dùng muốn Markdown và agent dùng được |
| **Anytype** | HN 414 điểm, 273 bình luận (20/7/2023); Series A 13,3 triệu USD do Balderton dẫn (23/8/2023) ([cộng đồng](https://community.anytype.io/t/balderton-capital-vcware-and-anytype-s-future/29542/13)) | Local-first, open source lên HN tốt; cộng đồng không tự thành doanh thu |
| **Heptabase** | Bootstrapped; PH Golden Kitty 2023 hạng mục Personal Productivity ([wiki](https://wiki.heptabase.com/newsletters/2024-01-25)); khoảng 200.000 USD/tháng (1/2025, [Starter Story](https://www.starterstory.com/heptabase-breakdown)) | Ngách hẹp (người học trực quan) sẵn sàng trả upfront |
| **Mem** | Gọi 23,5 triệu USD do OpenAI dẫn (11/2022, [TechCrunch](https://techcrunch.com/2022/11/10/ai-powered-note-taking-app-mem-raises-23-5m-openai/)); Agent (7/2026), MCP, app ChatGPT; đóng cửa 15/1/2027 ([Mem, 16/11/2026](https://get.mem.ai/blog/mem-is-shutting-down)) | Vốn lớn và tính năng AI không cứu được nếu retention và giá trị bền không đủ |
| **Bear** | App Store 11/2016, #1 Product Hunt, Mac App of the Year và Apple Design Award trong năm đầu ([Bear](https://blog.bear.app/2026/11/bear-turns-10-and-it-still-feels-like-day-one/)) | App Store editorial và native craft là kênh dài hạn; nhưng không agent-native |

**Pattern.** Design partner trước, launch sau (Granola); waitlist + cộng đồng + PH hiệu quả với AI workspace (Tana); open source/local-first mua thiện cảm trên HN nhưng không đủ thành doanh nghiệp (Anytype); Apple editorial là kênh riêng của Mac/iPhone (Bear); ngách hẹp trả tiền tốt hơn đại chúng (Heptabase); AI memory là nghĩa địa (Mem đóng cửa, Reflect tái cấu trúc, Capacities kẹt vì feature parity ([5/11/2025](https://capacities.io/blog/challenges/))).

## 5. Bằng chứng agent/MCP/AI adoption 2025-2026

- `[researched]` **Đông người dùng, mỏng người trả tiền.** ChatGPT 1,2 tỷ người dùng tuần, hơn 100 triệu trả tiền ([2/12/2026](https://www.199it.com/archives/1867154.html)); Claude app 103,9 triệu MAU ([Similarweb](https://aisearch.similarweb.com/blog/claude-vs-chatgpt/)); [Anthropic S-1/A](https://www.sec.gov/Archives/edgar/data/2130357/000162828026068676/anthropicpbc-sx1ax1.htm) (2/11/2026) nói hơn 50% Fortune 500 nhưng khoảng 40 triệu khách hàng doanh thu dưới 100.000 USD. NBER: 2,9% trả tiền, gần như tất cả ≤30 USD/tháng.
- `[researched]` **Agent và MCP thành hạ tầng.** OpenAI thêm MCP vào Agents SDK (26/3/2025, [Simon Willison](https://simonwillison.net/2025/mar/26/openaidevs/)); Notion có MCP server từ đầu 4/2025 ([Notion](https://www.notion.com/nl/blog/notions-hosted-mcp-server-an-inside-look)); Anthropic [tặng MCP cho Agentic AI Foundation](https://www.anthropic.com/news/donating-the-model-context-protocol-and-establishing-of-the-agentic-ai-foundation); registry có 44.121 remote MCP server (12/2026, [dataset](https://zenodo-rdm.web.cern.ch/records/25600850)); [Snyk](https://snyk.io/news/snyk-2026-state-of-agentic-ai-adoption-volume-ii/): 33% tổ chức chạy agentic, 50% nhóm adopt dùng cả agent và MCP.
- `[researched]` **App ghi chú đều agent hóa.** Obsidian connector cho Claude, ChatGPT, Cursor, Copilot (25/11/2026, [Notebookcheck](https://www.notebookcheck.net/Obsidian-now-works-with-AI-agents-What-they-can-do-in-your-notes.1462162.0.html)); Craft có AI, MCP, API ([27/11/2025](https://www.craft.do/pt-BR/blog/craft-update-3-3-0)); Reflect cho coding agent sửa note qua MCP ([28/4/2026](https://reflect.app/blog/edit-notes-with-coding-agents)); Granola, Fathom, Agenda, Bear có MCP hoặc Siri AI. Lợi thế "có MCP" đã hết hiếm.
- `[researched]` **Notion Agents và memory là chuẩn mực mới.** [Notion 3.0](https://www.notion.com/releases/2025-09-18) có agent, memory, instruction; Notion AI nằm trong [Business 20 USD/người/tháng](https://www.notion.com/pricing); ChatGPT Projects (13/12/2024), Memory (29/4/2024) ([OpenAI](https://help.openai.com/en/articles/6825453-chatgpt-release-notes)); Claude Projects (25/6/2024, [Anthropic](https://www.anthropic.com/news/projects)) và memory bật mặc định ([Claude Help](https://support.claude.com/en/articles/11817273-use-claude-s-chat-search-and-memory-to-build-on-previous-context)). 94% người khảo sát Obsidian dùng plugin; plugin AI như [Copilot](https://github.com/logancyang/obsidian-copilot) có hàng triệu lượt cài theo bảng tổng hợp cộng đồng (chưa đối chiếu). Người dùng tự nối agent. Không tìm thấy số liệu adoption Notion Agents công bố.
- `[researched]` **Sản phẩm mới vẫn đang thử.** Mem đóng cửa; Reflect Open tách hướng; Saner.AI đẩy ngách ADHD ([PH 5/6/2025](https://www.producthunt.com/products/saner-ai)); Poly Mind biến file system thành second brain ([9/2026](https://docs.poly.app/releases/all-releases/2026-09-08-v0-beta-09-08)).
- `[researched]` **Teams mua vì tin cậy, và tin cậy đang bị thử.** Sự cố Fireworks AI của Notion (3/11/2026) cho thấy rủi ro khi tri thức nhạy cảm đi qua nhà cung cấp AI; Fathom về [Superhuman](https://blog.superhuman.com/superhuman-acquires-fathom/) (14/9/2026) cho thấy thị trường đang hợp nhất. `[assumption]` Đây là cơ hội cho fact ledger: mỗi điều agent nói có nguồn, ngày, phiên bản, người duyệt.

## 6. Đề xuất chiến lược phân khúc

**Thứ tự.** (1) **Beachhead: solo builder dùng agent hằng ngày, Mac + iPhone.** Indie hacker, freelance dev/designer, consultant, creator một người, đã trả tiền cho ChatGPT Plus/Claude Pro, dùng Claude Code/Codex/Cursor, notes nằm trong Apple Notes + Obsidian/Notion. Họ có đúng nỗi đau #7-#12, đúng kỹ năng để thử MCP/CLI, quyết định trong ngày và chịu được beta. `[researched]` Nhóm này tập trung ở r/ClaudeCode, r/ObsidianMD, HN; `[assumption]` sẵn sàng trả 5-15 USD/tháng hoặc mua lifetime. (2) **Expansion: AI adopters knowledge worker.** Consultant, researcher, operator, founder dùng ChatGPT/Claude hằng ngày, muốn "AI nhớ ngữ cảnh của tôi" nhưng không muốn tự dựng MCP. Mở khi đã có capture iPhone, import Apple Notes/Markdown và onboarding không cần terminal. (3) **Monetization: team 2-50.** Agency, studio, startup, research team cần shared memory có duyệt, audit, phân quyền. Bán theo seat 15-20 USD/người/tháng, pilot 3-5 seat, 2-6 tuần. Không lấy "mọi solo builder" làm beachhead vì nhóm không dùng agent sẽ so sánh với Apple Notes/Obsidian ở giá 0.

**Offer (đề xuất, chưa chốt giá).**

| Phân khúc | Offer |
|---|---|
| Solo builder dùng agent | "Notes your agent can read, and you can trust. Open source, Markdown, Mac first." Free self-host; Pro có sync + iPhone + hosting, khoảng 8 USD/tháng hoặc lifetime 99 USD |
| AI adopter | "Bring your own AI. Give it your context. Keep the receipts." Mac miễn phí; Pro 8-10 USD/tháng; notes private không gửi AI; mọi thay đổi có nguồn, lịch sử |
| Team 2-50 | "Shared facts for people and agents. Approve what agents write." 15-20 USD/seat/tháng; pilot 3-5 seat; audit, permission, export; migration từ Notion/Obsidian |

**Kênh, nội dung, đối tác.** Ưu tiên 1 là r/ClaudeCode, r/ObsidianMD, Hacker News: trả lời kỹ thuật và bài "tôi nối agent vào notes và đây là chỗ vỡ", không phải link bán hàng. Nội dung: fact ledger khác vector store; duyệt thay đổi của agent; so sánh trung thực với Obsidian Connectors, Reflect Open, Notion Agents; khai báo tác giả. Ưu tiên 2: MCP Registry, GitHub, Show HN, Product Hunt, Setapp, Raycast, Shortcuts. Ưu tiên 3: Ben's Bites, The Neuron, Latent Space, Lenny's; Tool Finder, Thomas Frank; Mac Power Users, MacStories. Ưu tiên 4: Indie Hackers, r/indiehackers, MicroConf, X. Ưu tiên 5: founder-led sales; đối tác agency AI, consultant Notion/Obsidian, studio Mac/iOS. **Không nên:** ads rộng; chỉ dựa Product Hunt; spam r/Notion, r/ObsidianMD; hứa thay Apple Notes; bán enterprise khi chưa có SSO/compliance.

## 7. Điều đã kiểm chứng và điều còn là giả định

| Chủ đề | Đã kiểm chứng `[researched]` | Còn là giả định `[assumption]` |
|---|---|---|
| Agent context, kiểm soát | Tự nối Claude Code/Codex vào vault, tự làm handoff note; 2/5 Obsidian dùng AI; mất việc, plan mode vẫn sửa file | Có trả cho memory riêng; mức duyệt nào đủ |
| Apple Notes, mobile, AI adopters | Quay lại Notes; Granola/Obsidian iOS bị chê; 75% dùng AI, 2,9% trả tiền | Ai trả đầu tiên; capture iPhone có đủ đổi hành vi không |
| Team, kênh, giá | Notion AI 20 USD/seat; sự cố dữ liệu; r/ClaudeCode, r/ObsidianMD, HN sôi động; gói AI ≤30 USD | Team có trả cho audit; kênh nào ra first 50; giá nào chuyển free được |

**4 câu hỏi phỏng vấn để xác nhận (hỏi người thật, không phải bạn bè).**

1. Lần gần nhất bạn mất một quyết định hoặc sự thật trong notes? Kể lại từng bước.
2. Bạn đưa ngữ cảnh cho AI bằng cách nào, việc gì hay hỏng? Agent từng sửa sai note của bạn chưa?
3. Note nào bạn không cho AI đọc? Duyệt mỗi lần sửa có phiền? Stack tốn bao nhiêu, cắt app nào trước? Điều gì khiến bạn rời Notes/Obsidian/Notion?
4. Với team: ai sở hữu tri thức, mua 5 seat cần gì, có cần security review không? Ở mức 8, 15, 20 USD/tháng, bạn mong đợi và từ chối vì điều gì?

**Giới hạn.** Không có phỏng vấn người dùng, không có dữ liệu nội bộ Factkeep hay số liệu chính thức cho Apple Notes, indie hacker, team 2-50. Ngày Reddit tra qua PullPush vì Reddit chặn truy cập. Đây là đề xuất để chủ sản phẩm quyết và phỏng vấn kiểm chứng, không phải tuyên bố Factkeep đã có tính năng note app.
