# 01 — Website copy: Kepcove (EN) + ghi chú tiếng Việt

**Ngày:** 01/01/2027. **Trạng thái:** draft cho owner duyệt, chưa công bố. **Brand:** Kepcove là brand công khai duy nhất; **không nhắc Factkeep** trên bất kỳ trang công khai nào. **Ngôn ngữ:** copy tiếng Anh; ghi chú triển khai tiếng Việt. **Base release:** toàn bộ copy dưới đây viết cho **v0.7 public beta (01/02/2027)**; block `[v0.8]`/`[v0.9]`/`[v1.0]` để dành. **1.0 GA: Q1/2028 (mốc 31/01/2028) nếu giữ Roadmap gate; 31/07/2027 chỉ khi owner định nghĩa lại gate (D11).** Quy ước `[v0.x]`, claim register và luật nói/không nói: [00-marketing-plan.md](00-marketing-plan.md) mục 1.2-1.4. `[CLOUD]` = chỉ đăng sau khi owner sửa Vision + cloud ship + audit. `[DRAFT PRICE]` = owner chốt trước khi publish.

**Tóm tắt gate:** 0.6 private = hero rút gọn + waitlist, không pricing/không comparison/không claim 0.7. 0.7 public = bản đầy đủ dưới đây, pricing chỉ self-host free + pilot + "talk to us", **không** Pro/Cloud, **không** SSO/encryption/private spaces/apps/plugins/Git-REST-Claude connectors.

> **Đa ngôn ngữ (cập nhật 01/01/2027 tối):** copy dưới đây là **bản English**; bản tiếng Việt ở `/vi/` là surface riêng theo [localization-plan.md](../strategy/localization-plan.md) L2 (0.8, hoặc 0.9 nếu thiếu người), dùng hreflang/canonical, biên tập native + legal cho pricing/security/comparison, **không dịch máy rồi đăng**. Trước gate L2, không claim "Vietnamese supported"; có thể có landing/waitlist tiếng Việt ghi rõ beta nếu owner duyệt. Tagline/CTA tiếng Việt: bản nháp trong [brand book §5.4](../brand/brand-book.md), test 10-15 người; giữ English master. Giá USD/VND, thanh toán, terms/privacy tiếng Việt, hỗ trợ: quyết định owner L-D1. Site tiếng Việt phải giữ đủ limits và claim register như bản English.

---

## 1. SEO metadata

**Site-wide:** name `Kepcove`; title template `%s · Kepcove`; default description `Kepcove is the open-source agent workspace for human + agent teams. Facts keep their sources and history; agents propose and people decide. Self-hosted.`; canonical `https://kepcove.com/...` (owner chốt domain sau legal); OG 1200×630 wordmark + tagline + `Open source · Self-hosted · MIT OR Apache-2.0`; `summary_large_image`; sitemap cập nhật mỗi release; hreflang `en` (thêm `vi` khi có bản dịch thật); schema `Organization` (không bịa trụ sở/đội ngũ/funding), `SoftwareApplication` (license MIT OR Apache-2.0, `offers.price 0`, operatingSystem đúng thực tế đã test), `FAQPage` chỉ cho FAQ hiển thị, `Article`, `BreadcrumbList`. **Không dùng** `aggregateRating`, review giả, "trusted by" khi chưa có consent.

| URL | Title (≤60) | Meta description (≤155) | H1 | Keyword chính |
|---|---|---|---|---|
| `/` | Kepcove — Facts your team and its agents can act on | Open-source agent workspace for human + agent teams. Sources, history, approvals and receipts; your files stay yours. Self-hosted. | Facts your team and its agents can act on. | open-source agent workspace |
| `/pricing` | Pricing · Kepcove | Self-host Kepcove for free. Team pilots, support and enterprise options. No token markup. Self-hosted by default. | Pricing that starts at free, and stays honest. | kepcove pricing |
| `/about` | About · Kepcove | Why we built a fact ledger for human + agent teams, what we measured, and what Kepcove is not. | Knowledge that keeps its word. | about kepcove, fact ledger |
| `/self-hosted` | Self-hosted agent workspace · Kepcove | Run Kepcove on your own machine or server. Markdown, Git, SQLite, open source, your files. | Self-hosted by default. | self-hosted agent workspace |
| `/agents` | Bring your own agent · Kepcove | Connect the agents you use over MCP or CLI, or start from built-in templates. Agents propose; people approve. | Bring your agents. Keep the facts. | MCP agent workspace |
| `/sources` | Sources with receipts · Kepcove | Connect a folder or RSS feed. Facts carry quotes; the runner checks them; sources changing makes facts stale. `[v0.6]` | Sources that leave receipts. | connector with provenance |
| `/compare` | Compare Kepcove · Kepcove | Honest comparisons: Notion Agent, Paperclip, Qotion, Busabase, Alook, AppFlowy, Palimpsest, Obsidian. | Where Kepcove fits — and where it doesn't. | notion agent alternative |
| `/compare/notion-agent` | Kepcove vs Notion Agent · Kepcove | Notion Agent lives inside Notion and runs on credits. Kepcove is open source, self-hosted, with fact-level receipts. | Kepcove vs Notion Agent | notion agent alternative |
| `/compare/open-source-notion-agent-alternatives` | Open-source Notion Agent alternatives · Kepcove | Nine options compared on provenance, approvals, self-hosting and data ownership. | Open-source Notion Agent alternatives in 2027 | open-source notion agent alternative |
| `/docs` | Docs · Kepcove | Install Kepcove, bring data in, bring agents, hand over work and review what changed. | Kepcove docs | kepcove docs |
| `/docs/quickstart` | Quickstart · Kepcove | From a folder of notes to a reviewed change in five steps. | Quickstart | self-hosted agent workspace quickstart |
| `/security` | Security and limits · Kepcove | How Kepcove handles keys, approvals and agent access — and what it does not do yet. | Security and limits | kepcove security |
| `/changelog` | Changelog · Kepcove | What changed for people who use Kepcove. Every release, with what works. | Changelog | kepcove changelog |
| `/blog` | Blog · Kepcove | Essays and honest measurements on receipts, agent teams and owning your knowledge. | Writing from the ledger | agent workspace blog |
| `/partners` | Agency partners · Kepcove | Deliver agent work your clients can verify. Pilot, onboarding and co-marketing for agencies. | Deliver agent work your clients can verify. | agency ai knowledge management |
| `/waitlist` `[v0.6]` | Private beta · Kepcove | Request an invite to the Kepcove private beta. We invite in small batches. | Private beta: request an invite. | kepcove private beta |
| `/team-pilot` `[v0.7]` | Team pilot · Kepcove | A 4-week, 3-5 seat pilot for teams that share facts and agents. | A 4-week team pilot | team pilot agent workspace |

**Quy tắc SEO:** 1 H1/trang; "Notion Agent alternative"/"open-source Notion Agent" chỉ ở title/meta/comparison, **không** ở hero/tagline; không trang mỏng chỉ để bắt keyword; mỗi comparison có ngày kiểm chứng, nguồn, disclaimer, legal rà.

---

## 2. Homepage `[v0.7]`

**Nav:** Product · Agents · Sources · Pricing · Docs · Compare · GitHub · nút `Start self-hosting`. **Banner:** `Public beta · v0.7 · Self-hosted · Open source`.

### Hero
**Eyebrow:** OPEN SOURCE · SELF-HOSTED · MIT OR APACHE-2.0
**H1:** Facts your team and its agents can act on.
**Subhead:** Kepcove is the open-source agent workspace for human + agent teams. Bring the agents you already use. Connect your sources. Every fact keeps its source and history. Agents propose; people decide what counts — on the change itself, or ahead of time within limits. Your files stay yours.
**Primary:** Start self-hosting → **Secondary:** Book a team pilot **Tertiary:** Read the launch notes
**Microcopy:** Free and open source. Self-hosted by default. No token markup — bring your own model and agents.
**Hero note:** Public beta (v0.7). The list of what works today — and what doesn't — is in the docs. [Limits →]
**Hero alternate (social/banner/launch film, không thay H1):** Where agent teams work. Under human watch. `[v0.4]` câu gốc README v0.4.

`<!-- v0.7: "Connect your sources" hợp lệ từ 0.6 (folder + RSS); không thêm SSO/OIDC, encryption, private spaces, cloud. -->`

### Proof strip

| Source, date, version | Human yes | Your files | Any agent welcome |
|---|---|---|---|
| Every fact keeps them; corrections add a version. `[v0.4]` | Agents propose; only people approve. `[v0.4]` | Markdown, Git, SQLite, a server you run. MIT OR Apache-2.0. `[v0.4]` | MCP and the command line. Works with the agents you already use, such as Claude Code (with our plugin). `[v0.4]` |

### Problem
**H2:** Your agents do the work. What happens to the facts?
**Body:** Agents now write much of what a team knows: briefs, reports, prices, decisions, handovers. The work got faster. The record got harder to trust.
- **The context keeps getting re-explained.** The session ends, the model changes, a new agent starts. Someone pastes the same brief again — or the agent guesses.
- **The output is hard to check.** A number was copied into five pages. Its source changed. Four pages still say the old thing, and nobody can see which agent wrote what, from where, on which day.
- **The knowledge is rented.** It lives in a workspace someone else runs, under a credit meter. Exports lose the shape. When the service changes its mind, your second brain changes with it.
**Closing line:** The bottleneck is no longer whether an agent can produce something. It is whether you can trust it, keep it, and hand it to a teammate.

### Product — four pillars
**H2:** One shared ledger. Agents that work. People who decide.
**Sub:** Four things in one place. Each stands on its own; together they let an agent team do real work without losing the receipts.

**1. Own the knowledge — Your knowledge stays in files you can open.**
Point Kepcove at a folder of notes or an Obsidian vault, and your files stay where they are. Kinds, rules, views and mandates can live as plain files in Git. Or keep everything in one SQLite file. Or run the server for your team. The core is open source under MIT OR Apache-2.0; facts can be written out as Markdown, CSV or JSON.
- Folder or Obsidian vault; notes become pages, files stay in place. `[v0.4]`
- Markdown + Git, SQLite, or a server you run. `[v0.4]`
- Mac app with the server inside, plus CLI and web app. `[v0.4]`
- Facts as plain files: Markdown, CSV, JSON. `[v0.4]`

**2. Any agent, scoped access — Any agent welcome. Only people approve.**
Bring the agents you already use over MCP or the command line, or start from built-in templates: admin, researcher, writer and builder. Each agent gets its own key and its own page. Its handbook and skills are pages too, and changes to them wait for your yes. An agent can propose; it can never approve. Keys carry a role, agent keys never exceed `work`, and a person can end a key at any time.
- MCP server, CLI and HTTP. Works with the agents you already use, such as Claude Code (with our plugin). `[v0.4]`
- Agent page: what it does now, what it asks, its tasks, its journal. `[v0.4]`
- Agent keys never exceed `work`; only people approve. `[v0.4]`
- Built-in templates: admin, researcher `[v0.6]`; writer, builder `[v0.7]`. One press, read the handbook, say yes.
- Runner on a Mac you choose, behind a wall and within limits a page cannot widen; Stop is one press. `[v0.4]`
- One box from anywhere to ask an agent or a team, or hand over a job; one conversation. `[v0.7]`

**3. Put agents to work — A team of agents, not another chat box.**
Hand over a page in your own words. Ask for a plan first: nothing begins before your yes, and the plan's steps become tasks. Agents take the work, ask what they are missing, write pages, edit real files and hand in. Tasks can be sequenced, fanned out, locked and handed off. Repeated work can follow a page or a playbook you approved. A person signs the result.
- Hand over a page; the agent asks questions and hands in a result that waits for your yes. `[v0.4]`
- Plan first; then its steps become tasks. `[v0.4]` nền; `[v0.7]` plan as a page under the task, with written scope and order.
- Tasks: sequence, fan-out, locks, handoff, questions to a person. `[v0.4]`
- Real files: agents change Excel, Word and PowerPoint cells and words; you see each change marked before approving. PDF, CSV, text, HTML open in the app. `[v0.4]`
- Playbooks in the app: steps, one after another, a person's signature. `[v0.7]`
- Starter kits you can copy and change: team wiki, data-to-report. `[v0.4]` wiki kit; `[v0.7]` full team kits.

**4. Keep the receipts — Every fact keeps its source, its date and its history.**
A fact in Kepcove is not just a value. It carries where it came from, when it was recorded, and every version it has had. Corrections add a version; nothing is overwritten. Facts can rest on exact versions of other facts, so when a source changes, the facts above it say they are out of date. You can look at what was recorded and public as of a day. And with sources, the receipt is checked: a reader proposes a fact with a quote, and the runner checks that the item really says it.
- Source, date, version; corrections add a version; nothing overwritten. `[v0.4]`
- Facts rest on exact versions; changed sources make them say they are out of date. `[v0.4]`
- Past views: what was recorded and public as of a day — and nothing later. `[v0.4]`
- Approvals by default; you can take your own yes back while nothing followed from it. `[v0.4]`
- Mandates: approve a kind of change ahead of time, one place, limits and checks, until a day. What passes is marked "accepted under the mandate", never "approved by a person". `[v0.4]` nền; `[v0.7]` checks and exceptions.
- Sources: folder or RSS brings items into a local tray; raw content stays out of the store; a reader proposes facts with quotes; the runner checks the quote; if the item changes or disappears, the fact says so. `[v0.6]`; Git/REST/Claude sessions `[v0.8]`.
- Trusted HTML: scripts run only after a person trusts that exact version; one switch turns a view off; a view can be kept only for you. `[v0.4]`
- Spaces as code: change kinds, rules, views and mandates in a folder; read what would change in plain words; say yes once. `[v0.4]`

`<!-- Không nói "tự động kiểm chứng nguồn ngoài", "chống sửa lịch sử", "tự sửa". Quote-check chỉ đúng từ 0.6 và chỉ cho connector đã ship. -->`

### How it works — From a folder of notes to a reviewed change
1. **Start a space.** Run one command or open the Mac app; the server lives inside. No account with us. `[v0.4]`; install không cần build `[v0.6]`.
2. **Bring your data in.** Point at a folder or Obsidian vault and say what may come in — or connect a folder/RSS source. Raw items stay in a tray; what becomes a fact carries a quote. `[v0.4]` vault; `[v0.6]` sources.
3. **Bring your agents.** Take a built-in template — admin, researcher, writer, builder — or bring your own over MCP/CLI. Read the handbook, say yes; run in a window of your own (such as Claude Code) or on a runner behind a wall. `[v0.4]` own agent; `[v0.6]` admin/researcher; `[v0.7]` writer/builder.
4. **Hand over the work.** Write what you want on a page; ask for a plan first if the job is large. The agent asks what it does not know, works, and hands in. `[v0.4]`; plan-first `[v0.7]`.
5. **Review, and keep the receipt.** See what would change, why, and what it rests on; say yes or no, one item at a time. Stale facts say so. History stays. `[v0.4]`; source receipts `[v0.6]`.

**CTA:** Start self-hosting → · Book a team pilot

### Built-in agents `[v0.6/v0.7]`
**H2:** Agents that come with the program.
**Sub:** Every template is a handbook and a set of permissions. Take one with a press, give it a name, read what it does and what it never does, and say yes. Nothing starts before that yes.

| Agent | What it is for | Version |
|---|---|---|
| **admin** | Looks after the space: reads what waits, prepares handbooks, suggests repairs, keeps a folder in step. | `[v0.4]` in a window/DeepAgent; `[v0.6]` template |
| **researcher** | Reads your sources and proposes facts with quotes, so claims can be checked against what the source says. | `[v0.6]` |
| **writer** | Turns approved facts and a brief into drafts — pages, reports, offers — handed in for review. | `[v0.7]` |
| **builder** | Changes real files and builds small things a space needs, inside the scope you gave it. | `[v0.7]` |

**Note:** Built-in agents run by default on a Mac of yours with the DeepSeek Harness (`dsh`) behind a wall, using a DeepSeek key and daily token limit you set. You can choose "in a window of my own" instead, such as Claude Code. `[v0.6]`
**Honesty:** The wall is macOS's own; a hole in the operating system is enough to get past it. What an agent reads can go to the model provider. Read [Security and limits] before giving an agent sensitive pages. `[v0.4]` wall limits.

### What we measured — including where we lost
**H2:** We publish the numbers we have. Including the ones that don't flatter us.
**Sub:** In-house measurements, with invented data and, where noted, scripts in place of agents. They are not a benchmark of your work. Read the details in the repository.

| What we tested | What we saw | Conditions |
|---|---|---|
| One real agent, from a pasted line to an approved offer | Worked once, about seven minutes, 34 notes of an invented company. | Claude Code + Claude Sonnet; one run. `[v0.4]` |
| Server under killed processes | No work lost in 24,279 tasks. | 28/12/2026; scripts played agents. `[v0.4]` |
| One space attacking another | In 1,632 attacks, nothing shown and nothing changed. | 28/12/2026; scripts played agents. `[v0.4]` |
| Handing over a page with a small model | 12 jobs, 136 of 144 points; one table still named a wrong day. | Invented jobs with known answers. `[v0.4]` |
| Agents against a shared Git folder | **We lost on accuracy, twice:** 389/400 vs 399/400; 85.6 vs 97.8/100. Model cost was lower with Kepcove both times. | Two staged evaluations. `[v0.4]` |

**Closing line:** If one agent does small tasks and you read everything it makes, a folder of Markdown files is enough. We say so in the README. Kepcove is for teams of agents, shared knowledge, and receipts that have to hold.
**Links:** Read the evaluations → · When a plain folder is better →

`<!-- Không bỏ dòng "we lost on accuracy, twice"; không đổi thành "tiết kiệm 56% token"/"trả lời tốt hơn". -->`

### Comparison teaser
**H2:** Where Kepcove fits — and where it doesn't.
**Body:** Kepcove is not a Notion clone, a chat room, or an agent control plane. It is the fact ledger and workspace where agents work and people keep the truth.

| If you need… | Better fit | Kepcove's job |
|---|---|---|
| A full docs + database workspace to replace Notion | Notion, AppFlowy, AFFiNE, Qotion | Keep facts and receipts on top of the work; not a database replacement. |
| To manage a large team of agents: org chart, budgets, roles | Paperclip, AgentTeams | Keep what the team learns, with sources and approvals, in files you own. Use both. |
| A conversation-first room for people and agents | Alook, Synapse | The durable record behind the conversation. |
| Markdown notes you already keep in Obsidian | Obsidian | Point at your vault; add agents, sources, approvals and stale flags. |
| Claim-level review inside a personal knowledge base | Palimpsest | Team work, tasks, playbooks and a self-hosted server around the fact ledger. |
| Context and change review for agents | Busabase | Immutable fact-level history, staleness and task/playbook graph — self-host first. |
| An autonomous agent that acts without a human yes | — | That is not what we build. |

**CTA:** Read the full comparisons → · Based on public information, updated with dates; names belong to their owners; we are not affiliated.

### Who it's for
- **Solo builders and AI adopters.** You already run agents every day. Bring them to the knowledge you care about — and keep the receipts. `[v0.6/v0.7]`
- **Teams of 2-50.** Share one fact ledger. Give agents work, keep people in charge of what counts, stop re-explaining context in chat. `[v0.7/v0.8]`
- **Agencies and consultants.** Deliver work your clients can verify, on data that stays with them. Start with a partner pilot. `[v0.7/v0.8]`
**Not for you (yet) if:** you want a full Notion replacement; you need SSO, encryption or private spaces today (planned for 0.9 — private spaces and desks, space-level; a page can be kept to a space, not per-person page permissions — we will tell you when it ships); you want an agent to act without a person saying yes.

### Security and limits teaser
**H2:** The limits are part of the product page.
**Body:** We would rather you know now. Today, in v0.7:
- Everyone in a space can read all of its pages. Private spaces and desks are planned for 0.9: a page can be kept to a space, not to one person. Use a separate space for what is private. `[v0.4]`
- No encryption at rest yet. Planned for 0.9: encryption at rest for the server folder and backups. End-to-end/client-side encryption is not planned before 1.0 unless the owner decides otherwise. We will state exactly what ships. `[v0.4]`
- No SSO/OIDC yet; planned for 0.9. `[v0.4]`
- Self-host is the default. There is no hosted Kepcove cloud today. `[v0.4]`
- Tested on macOS and Chromium; see Limits for what has actually been tested. `[v0.4]`
- Desktop app is Mac only, not signed by Apple; allow it in System Settings the first time. `[v0.4]` `<!-- nếu product plan 0.7 đã ký/notarize app, cập nhật câu này trước khi publish; chỉ nói đúng trạng thái tại ngày publish -->`
- Agents can only propose, but an agent with a shell can still make mistakes. Read before you say yes. `[v0.4]`
- Content an agent reads can carry instructions. Connectors keep raw content out of the store and check quotes; that does not make content safe. Give agents the access you would give a new contractor. `[v0.6]`
- Trusted HTML runs at its author's risk; a script can send what it reads to allowed addresses and through its own frame's address. No agent or mandate can give trust. `[v0.4]`
**Links:** Read the full limits → · Security → · Roadmap →

### Final CTA
**H2:** Bring your agents. Keep the facts.
**Body:** Start on your own machine or server. Or talk to us about a four-week pilot for your team.
**Primary:** Start self-hosting → **Secondary:** Book a team pilot **Tertiary:** Talk to us about a team or agency →
**Reassurance:** Open source · MIT OR Apache-2.0 · Self-hosted by default · No token markup.

### Footer
Product: Agents · Sources · Security and limits · Pricing · Changelog. Compare: Notion Agent · Paperclip · Qotion · Busabase · Alook · AppFlowy · Palimpsest · Obsidian · All alternatives. Docs: Quickstart · Self-hosting · CLI & MCP · Tasks & plans · Approvals & mandates · Limits. Company: About · Blog · Partners · Contact. Community: GitHub · X · [Discord — khi có] · Newsletter.
**Fine print:** Kepcove is open source under MIT OR Apache-2.0. Names of other products are trademarks of their owners; comparisons are independent, based on public information, updated with dates. Privacy · Terms · Security.
**Không đặt ở footer:** Factkeep, "formerly Factkeep", "built on Factkeep", logo đối thủ.

### Homepage FAQ
**Q: What is Kepcove?** A: An open-source agent workspace for human + agent teams: a shared fact ledger — every fact keeps its source, date and history — with agents, tasks, plans, playbooks and approvals, on files you own. `[v0.4]` `[v0.6]` `[v0.7]`
**Q: Is it open source?** A: Yes. The core is MIT OR Apache-2.0. Self-host it for free, with no per-seat or per-agent lock on the core. We plan to charge for hosted convenience (if we ship it), onboarding and support — not for the facts or the core.
**Q: Do I have to self-host?** A: Today, yes: Kepcove runs on your machine or your server. A hosted option is under evaluation; we will only offer it after it ships with SSO/OIDC, encryption at rest and audit in place. We are not taking payment for hosting. `[CLOUD — không hứa ngày, không ghi giá]`
**Q: Which agents can I bring?** A: Any agent that speaks MCP or the command line. It works with the agents you already use, such as Claude Code (with our plugin); other MCP clients connect by protocol and we have not tested every one end to end. Built-in templates — admin, researcher, writer, builder — run on a Mac with the DeepSeek Harness, or choose "in a window of my own". `[v0.4]` MCP/CLI; `[v0.6]` admin/researcher; `[v0.7]` writer/builder.
**Q: What is a fact ledger?** A: A record where a value is never just a value: each fact carries its source, the date it was recorded, and every version it has had. Corrections add a version instead of overwriting; facts rest on exact versions; when a source changes, facts above it say they are stale. `[v0.4]`
**Q: Can an agent approve its own work?** A: No. Agents propose; only people approve. An agent key never gets more than `work`. A mandate can pre-approve a limited kind of change, and what passes is labelled "accepted under the mandate", never "approved by a person". `[v0.4]`; checks `[v0.7]`.
**Q: What happens to my data when an agent reads a page?** A: Each agent program decides where its prompts go, under your agreement with that provider. With the built-in runner, pages the agent reads go to DeepSeek, and the runner holds a daily token limit you set. Kepcove itself sends no usage data. Self-hosting means you choose who can reach the server. `[v0.4]`; `[v0.6]` dsh.
**Q: Can I point it at my Obsidian vault?** A: Yes — a folder or an Obsidian vault; notes become pages and your files stay in place. Nobody has tried it with Obsidian open at the same time; read the limits. `[v0.4]`
**Q: Can I import from Notion?** A: Not yet. Kepcove is not a Notion replacement — it is not a full docs and database workspace. Bring Markdown folders and Obsidian vaults today; facts write out as Markdown, CSV and JSON; import and migration work is planned for 0.9. `[v0.4]`; trước khi ship: "Not yet; we don't have a Notion importer."
**Q: Is my data secure?** A: Self-hosting and per-agent keys are the foundation; approvals are on by default. Today there is no encryption at rest, no SSO and no private spaces; everyone in a space can read its pages. Planned for 0.9, after an external security audit: SSO/OIDC, private spaces and desks (space-level; a page can be kept to a space, not per-person page permissions), and encryption at rest for the server folder and backups. End-to-end/client-side encryption is not planned before 1.0 unless the owner decides otherwise. We will not claim SOC 2 or "encrypted" before it is true.
**Q: What does it cost?** A: Self-hosting the open-source core is free. For teams we offer a paid pilot and (from 0.8) a Teams plan for onboarding and support; enterprise options later. No AI credits, no token markup — bring your own agent and model.
**Q: Why "Kepcove"?** A: Keep + cove: a sheltered place for what you want to keep. Say KEP-kohv. `[chỉ đăng sau khi legal xong tên]`

---

## 3. Pricing page

**Eyebrow:** PRICING **H1:** Pricing that starts at free, and stays honest.
**Sub:** The core of Kepcove is open source. Self-host it for free. We do not sell AI credits and we do not mark up model tokens — bring your own agent and model. For teams, we charge for onboarding, support and (if we ship it) hosting.
**Banner `[v0.7]`:** `Public beta: self-hosted is free today. Team pricing is being tested with early teams. Prices below are proposals, not a quote.`

### Plans

**Open Source — $0 — "Everything in the core."** For solo builders and teams who run their own server.
Fact ledger; pages, kinds, properties, rules, views, trusted HTML, spaces as code `[v0.4]` · agents: MCP/CLI/HTTP, agent pages, handbooks, runner on a Mac `[v0.4]`; templates admin/researcher `[v0.6]`, writer/builder `[v0.7]` · tasks, plans, playbooks, questions, approvals, mandates `[v0.4]`; plan-first, one conversation, playbooks in app, mandate checks `[v0.7]` · sources folder + RSS `[v0.6]`; Git, REST, Claude sessions `[v0.8]` · scripts in a box, apps with actions, plugins from folder/Git `[v0.8]` · self-host; Markdown/Git, SQLite; Mac app, CLI, web app `[v0.4]` · MIT OR Apache-2.0; community support.
**CTA:** Start self-hosting →

**Pro — $12-15 / user / month, billed annually `[DRAFT PRICE]` `[CLOUD]`** — badge: "Under evaluation — not on sale."
A hosted workspace we are evaluating, not selling. It would include hosting, backups, managed updates and email support. If we decide to build it, it will ship with SSO/OIDC, encryption at rest, audit export and an external security audit first. We are not taking payment or promising a date.
**CTA:** Join the cloud waitlist (no payment)
`<!-- GATE: chỉ đăng như đang bán sau khi owner sửa Vision + cloud ship + audit + billing/DPA. Nếu owner KHÔNG duyệt cloud: xoá gói Pro; FAQ "Do I have to self-host?" → "Yes. We do not host your data." -->`

**Teams — from $20 / user / month, billed annually; minimum 3 seats `[DRAFT PRICE]`** — For teams of 2-50.
Everything in Open Source for your team · onboarding session + starter kit `[v0.8]` · priority support with an agreed response window `[v0.8]` · self-hosted on your infrastructure, or hosted by us **if and when** the hosted option ships `[CLOUD]` · SSO/OIDC, private spaces and desks (space-level; a page can be kept to a space — not per-person page permissions), encryption at rest for the server folder and backups, audit export — when they ship `[v0.9]` · a 4-week pilot for 3-5 seats before you commit.
**CTA:** Book a team pilot → · Talk to us →
**Small print:** Prices are being tested with early teams and are not final. The self-hosted core stays free under MIT OR Apache-2.0; Teams pays for onboarding, support and, if offered, hosting — not for the licence to use the core.

**Enterprise — Custom.** For organisations that run Kepcove on their own infrastructure, with controls.
Self-host deployment support and training · SSO/OIDC (SAML/SCIM only if agreed and owner-approved), private spaces and desks, encryption at rest for the server folder and backups, audit export `[v0.9]` · security review support, incident response, SLA `[v0.9]` · migration and backup/restore support `[v0.9]` · commercial terms and DPA. We do not claim SOC 2 or other certifications we do not hold; tell us early if you need them and we will be honest about timing.
**CTA:** Talk to us →

### "What's available today" table `[v0.7]`

| | Open Source | Teams (pilot) | Pro (hosted) | Enterprise |
|---|---|---|---|---|
| Price today | $0 | Pilot terms; pricing being tested | Not on sale | Talk to us |
| Self-hosted on your machine/server | ✅ | ✅ | — | ✅ |
| Hosted by us | ❌ not available | ❌ not available | ⏳ under evaluation | — |
| Core features (fact ledger, agents, approvals, sources, views) | ✅ | ✅ | — | ✅ |
| Onboarding + starter kit | — | ✅ `[v0.8]` | — | ✅ |
| Priority support | community | ✅ `[v0.8]` | — | ✅ |
| SSO/OIDC, private spaces and desks, encryption at rest, audit export | ✅ `[v0.9]` | ✅ `[v0.9]` | — | ✅ `[v0.9]` |
| SLA | — | — | — | ✅ `[v0.9]` |

### Pricing FAQ
**Is the open-source version really free?** Yes — MIT OR Apache-2.0. Self-host for free; no lock on the core, seats or agents behind a paywall.
**Do I pay for AI usage?** No. No AI credits, no token markup. Bring your own agent and pay your provider directly. With the built-in runner you use your own DeepSeek key and set the daily limit; DeepSeek bills you.
**Do you charge per agent?** No. Agent keys are part of the core. Seats are for people.
**When can I buy the hosted plan?** We do not know yet. It is under evaluation, not on sale, and we are not taking payment. Today Kepcove is self-hosted; join the waitlist to hear when and if it ships.
**What does the team pilot cost?** `[DRAFT]` Terms are being finalized: a 4-week pilot for 3-5 seats with onboarding and a weekly check-in; quoted in writing before anything starts; the fee can be credited toward an annual Teams plan if you continue.
**What happens if I stop paying for Teams?** Your data is in Markdown, Git and SQLite files you already hold. You keep your data and can keep running the self-hosted core; you lose hosting (if you had it), onboarding and priority support. We do not hold your facts hostage.
**Do you offer discounts?** We may offer founding terms for the first cohort (for example a 12-month price lock) and nonprofit/open-source discounts. No lifetime deals on hosting or AI-inclusive plans. `[DRAFT]`
**Do you sell AI credits?** No. You should be able to predict what a tool costs.

### Team pilot block (dùng chung /pricing và /team-pilot)
**H2:** A 4-week pilot for 3-5 seats.
**Body:** Bring one real workflow and a curated set of facts. We help you set up a space, connect a source, bring an agent, and get one approved output you would actually use. The goal is not a demo; it is a weekly verified output your team trusts.
**What we ask:** one owner, 3-5 seats, 30-60 minutes a week for check-ins, a small factual dataset (not the whole company), honest feedback.
**What you get:** onboarding session, starter kit, weekly check-in, a shared channel, a written summary with outcomes and next steps.
**Success looks like:** at least one approved output built from sources; a team member who can run the workflow without us; a clear go/no-go.
**CTA:** Book a pilot → **Small print:** Limited availability. We are in public beta and will tell you plainly what is not ready yet. No client names or confidential data in the repository.

---

## 4. About page

**H1:** Knowledge that keeps its word.
**Sub:** Kepcove is an open-source agent workspace for human + agent teams. We built it because agents got good at producing work — and bad at showing their receipts.

**Why we built it.** Agents now draft the brief, the report, the offer and the handover. They work in your notes, your files and your inbox. The problem is no longer that they cannot produce something. It is that nobody can say, later, what a claim rested on, who changed it, which version was approved, or which page is now wrong because its source moved. We wanted a place where an agent team could do real work and a person could still keep the record. So we started from the fact, not the page: a fact has a source, a date and a history. Corrections add a version. Facts rest on exact versions. When a source changes, the facts above it say they are out of date. And every change needs a person's yes — on the change itself, or ahead of time within limits. That is the fact ledger. Around it we built the rest: pages, views, tasks, plans, playbooks, agents with handbooks, approvals, mandates, connectors that bring receipts in. Open source, in files you own.

**What we believe.** Facts over fluent answers. Humans decide. Keep the receipts. Your knowledge stays yours. Bring your own agent. Show the limits. A tool that hides what it cannot do is not trustworthy; our limits page is part of the product.

**What we're building.** A shared fact ledger, agents that do real work, and a human yes on what counts — on data you own. Today: fact-level sources, history and staleness; pages, views and trusted HTML; agent pages, tasks, plans, playbooks; approvals and mandates; MCP, CLI and a Mac app. Next: trusted sources and built-in agents (0.6), agent teams at work (0.7), apps and plugins (0.8), security and scale for teams (0.9), before 1.0.

**What we measured — and where we lost.** The server lost no work in 24,279 tasks while programs were killed on purpose. In 1,632 attacks from one space on another, nothing was shown and nothing was changed. Against a shared Git folder, agent teams did worse on accuracy, twice: 389 of 400 against 399, and 85.6 against 97.8 of 100. Model cost was lower with Kepcove both times. One real agent went from a pasted line to an approved offer, once, with the 34 notes of an invented company. These were in-house evaluations, mostly with scripts in place of agents; they are not a promise about your work. We publish them because trust should be inspectable.

**What Kepcove is not.** Not a Notion clone or a full database app. Not a chat room. Not an agent control plane or an org chart. Not an agent framework. Not a meeting notetaker. Not an "AI employee" platform and it does not run on autopilot. Not a hosted service today. And not a replacement for your judgment — it is a record you can check.

**The name.** Kepcove (say KEP-kohv) joins *keep* and *cove*: a sheltered place for what you want to keep. Knowledge that keeps its word. `[chỉ đăng sau khi legal xong]`

**Where to find us.** Code and issues: GitHub `[org Kepcove — xác nhận]` · Security reports: see `SECURITY.md`; report privately · Email `hello@kepcove.com` `[xác nhận sau khi mua domain]` · X `@kepcove` `[xác nhận]` · Newsletter `[link]`.

`<!-- Không bịa mốc thành lập, thành phố, số người, funding. Owner điền nếu muốn. TUYỆT ĐỐI không nhắc Factkeep / "formerly" / "built on Factkeep". -->`

---

## 5. Docs và landing pages

**`/docs`:** H1 `Kepcove docs`. Sub `Everything you need to go from a folder of notes to a reviewed change — and the honest list of what does not work yet.` Cards: Quickstart · Self-hosting · Sources `[v0.6]` · Bring your own agent · Tasks and plans · Approvals and mandates · Views · Spaces as code. Reference: CLI · MCP tools · HTTP API · Limits · Security · Changelog. Note: docs match the latest release; each page says which version; wrong docs are bugs.

**`/docs/quickstart`:** H1 `Quickstart`. Sub `Start a space, connect a folder, bring an agent, and review your first change. Self-hosted; no account with us.` What you need: a Mac or Linux machine (Windows being hardened — Limits says what is tested) `[xác nhận trước khi đăng]`; for built-in agents a Mac + DeepSeek key + daily token limit `[v0.6]`; or your own agent such as Claude Code `[v0.4]`; optional folder/vault; about 10-15 minutes first run `[không hứa nếu chưa test]`. Steps: 1) Start a space (`kepcove server new <folder>` or Mac app). 2) Bring data in (folder/vault or folder/RSS source). 3) Bring an agent (template or own agent; read handbook, say yes). 4) Hand over work (or plan first). 5) Review (source, history, yes/no). Next: read Limits; invite a teammate or start a team pilot. Note: v0.4 came as release downloads + Mac app; from 0.6 one-command install/Docker — confirm exactly what ships before publishing commands.
`<!-- Mọi lệnh copy từ tag/release notes đã publish; CLI đổi factkeep→kepcove ở 0.6, alias factkeep còn 1 release — chỉ nhắc trong migration docs kỹ thuật. -->`

**`/self-hosted`:** H1 `Self-hosted by default.` Sub `Kepcove runs on your machine or your server. Your facts live in files you can open, back up and take with you.` Why: knowledge not someone else's inventory; Markdown+Git, SQLite or your server; MIT OR Apache-2.0; no per-seat/per-agent lock on core; no token markup. What you get: fact ledger in files you own; export facts as Markdown/CSV/JSON `[v0.4]`; Mac app, CLI, web app `[v0.4]`; data and backups on your infrastructure `[v0.4]`; no usage data sent `[v0.4]`; limits listed plainly (no encryption at rest or SSO yet; everyone in a space reads all pages; private spaces and desks planned 0.9). What self-hosting means: you run and update the server, back up the folder, decide who can reach it (TLS proxy for other computers). Not sure? Start with a folder and no server; a managed option is under evaluation — we do not sell hosting today. **CTA:** Read the quickstart → · Read the limits →

**`/agents`:** H1 `Bring your agents. Keep the facts.` Sub `Keep using the agents you already trust. Give them a shared record with sources, history and a human yes before anything counts.` Three ways: own agent over MCP/CLI — works with the agents you already use, such as Claude Code (with our plugin) `[v0.4]`; built-in templates admin/researcher `[v0.6]`, writer/builder `[v0.7]`; own harness — a bundle can bring an Agent Client Protocol program; admin's harness can ask its space for more within calls a person approves `[v0.6]`. Can: read what you allow; ask questions; take tasks; write pages, tables, files; propose; hand in. Cannot: approve; give trust to HTML; run without limits set on its computer. Access rule: own key, role at most `work`, a scope — give it the access you would give a new contractor. **CTA:** Read the agent guide → · Start self-hosting →

**`/sources` `[v0.6]`:** H1 `Sources that leave receipts.` Sub `Connect a folder or an RSS feed. A reader proposes facts with quotes. The runner checks that the item really says it — and when the source changes, the fact says so.` Steps: set up a source once → items arrive in a tray (raw content stays on your computer and out of the store; key-like content held back) → a script or agent proposes facts with quotes → runner checks the quote → a person or limited mandate decides; fact rests on item; item changes/disappears → fact says so. Connectors: folder+RSS `[v0.6]`; Git, REST, Claude sessions `[v0.8]`. Not: writing back; warehouse ETL; PDF/Office into facts yet; streams faster than one round a minute; private source only in one-person space until sharing ships. **CTA:** Read the sources guide → · Start self-hosting →

**`/compare`:** H1 `Where Kepcove fits — and where it doesn't.` Sub `We make Kepcove, so read these with that in mind. Each comparison says where the other tool is the better choice. Names belong to their owners; we are not affiliated. Every page is dated and updated.` Comparison policy: public info on the date shown; state where the other tool fits better; no unshipped features; update each release; correct errors with a date.

**`/compare/notion-agent` (mẫu cho 10 trang):** H1 `Kepcove vs Notion Agent`. Sub `Notion Agent works inside Notion. Kepcove is open source, self-hosted, and keeps a fact-level ledger. Different problems — and they can sit side by side.`
- **Where Notion Agent is strong:** lives where teams already write (pages, databases, tasks), agents that run for hours, approval options, verified pages, large connector set. If your team's knowledge is in Notion and you want agents inside it, Notion Agent is the natural choice. `[researched 01/01/2027; verify trước khi đăng]`
- **Where Kepcove is different:** not a Notion replacement; a self-hosted fact ledger and workspace: source, date, history; corrections add a version; facts stale; approvals and limited mandates; Markdown/Git/SQLite; MIT OR Apache-2.0; bring your own agents and model.
- **What you pay:** Notion is a subscription with AI credits; Kepcove's core is free to self-host, no token markup. `[verify Notion pricing before publish]`
- **Where each fits:** Notion Agent if you want a full docs/database workspace, built-in agents, large connectors, cloud. Kepcove if you want files you own, self-hosted, fact-level receipts, approvals, your own agents. Both: Notion holds the workspace; facts that must hold live in Kepcove (no automatic Notion integration yet — say so if asked).
- **What Kepcove does not do today:** not a database/docs editor; no Notion import yet; no SSO, no encryption at rest and no private spaces until 0.9; not hosted.
- **Bottom line:** If you need a workspace that replaces Notion, start with Notion. If you need a record you can check — where agent work leaves sources and approvals — look at Kepcove.
`<!-- Bắt buộc mọi trang: ngày kiểm chứng, nguồn, disclaimer, điểm mạnh đối thủ, giới hạn Kepcove, không "Notion clone", legal rà. -->`

**`/security`:** H1 `Security and limits`. Sub `How Kepcove handles keys, approvals and agent access — and what it does not do yet. We would rather you read this before you trust us with anything important.` Short version: self-host is the trust boundary · keys/roles (one workspace, one name, one role; agents ≤ `work`; only people approve; keys can be ended) `[v0.4]` · approvals by default, mandates limited and labelled `[v0.4]` · no usage data `[v0.4]` · plain HTTP behind TLS proxy when other computers connect `[v0.4]` · not yet: encryption at rest, end-to-end encryption, SSO/OIDC, private spaces and desks, SOC 2 — everyone in a space reads all pages today `[v0.4]` · agents/content risk: prompt injection, over-broad keys, human error; scoped access, read before approving, separate space/machine for untrusted work · report privately per SECURITY.md with invented facts. Planned hardening: second secret `[v0.6]`; scripts box + plugin permissions `[v0.8]`; external audit, SSO/OIDC, private spaces and desks (space-level; a page can be kept to a space — not per-person page permissions), encryption at rest for the server folder and backups, audit export `[v0.9]`. E2E/client-side encryption is not planned before 1.0 unless the owner decides otherwise.
`<!-- "No usage data" từ v0.4 SECURITY; nếu 0.5/0.6 bật opt-in telemetry, sửa thành "no usage data unless you opt in". Không claim SOC 2/HIPAA/GDPR compliance. -->`

**`/blog`:** H1 `Writing from the ledger.` Sub `Essays and honest measurements on receipts, agent teams and owning your knowledge. No feature announcements for things that have not shipped.`
**`/changelog`:** H1 `Changelog.` Sub `What changed for people who use Kepcove. Every release says what works, what changed, and what does not work yet.` Keep a Changelog format; giữ mục "Not proven"/"Not tested" như v0.4.

**`/partners`:** H1 `Deliver agent work your clients can verify.` Sub `Kepcove gives agencies and consultants a self-hosted fact ledger behind the agent work they deliver — sources, approvals, audit and data that stays with the client.` You get: partner kit (demo space, pitch deck, pilot template, security FAQ, honest limits list); co-designed 3-5 seat/4-week pilot for one client; referral/implementation terms to be agreed in writing (testing 10-15% referral or partner margin) `[DRAFT — owner chốt]`; co-marketing case study when client consents; early release notes. We ask: clients who need checkable agent work; honesty that Kepcove is a public beta; structured feedback; no unshipped feature claims (SSO/OIDC, encryption at rest, private spaces, cloud, SOC 2). Not yet: white-label, hosted cloud resale, public partner directory, revenue guarantees. **CTA:** Apply to be a design partner → Form: agency, website, 2-3 client scenarios, agents used, region/languages, why Kepcove.

**`/waitlist` `[v0.6]`:** H1 `Private beta: request an invite.` Sub `We are inviting a small group of builders, teams and agencies before the public beta. We read every request.` Get: early self-hosted build, direct line to the team, onboarding help, shape what we ship; free during private beta. Looking for: solo builders/AI adopters using agents daily with real notes; teams with one shared workflow; agencies with a client use case. Ask: 30-45 minutes/week for four weeks; honest feedback; permission for anonymised learnings (never content/name without written consent). Privacy: email only to reply about beta; no spam; unsubscribe any time. Form: name, email, role, team size, where notes live, agents used, what you want to do, weekly feedback? After: `Thanks. We invite in small batches. If we cannot fit you in this round, we will tell you and keep your note.` **Khi 0.7:** đổi thành "Public beta: start self-hosting" + newsletter; giữ form team pilot; email waitlist trước T-2.

---

## 6. CTA library & microcopy

| Ngữ cảnh | Primary | Secondary |
|---|---|---|
| Homepage 0.7 | Start self-hosting → | Book a team pilot |
| Homepage 0.6 | Request an invite → | Read the quickstart |
| Self-hosted / sources / agents | Read the quickstart / guide → | Read the limits |
| Pricing | Start self-hosting → | Book a team pilot (Pro/cloud: "Join the waitlist") |
| Comparison / blog | Start self-hosting → / Subscribe | Read the full comparison / Read the launch notes |
| Partners | Apply to be a design partner → | Read the partner kit → |
| Enterprise | Talk to us → | Read security → |
| Docs | Start the quickstart → | Limits |

**Microcopy:** form error `That email doesn't look complete. Check it and try again.` · waitlist success `You're on the list. We'll write when there's something real to share — not before.` · beta notice `Kepcove is in public beta. Some things are rough; the limits page says what is not ready.` · limits link `What doesn't work yet →` · version label `This page describes v0.7.` · pricing footnote `Prices are being tested with early teams. Self-hosting the open-source core is free.` · cloud `A hosted option is under evaluation. It is not on sale and we are not taking payment.` · privacy `We keep your email only to reply about the beta. Unsubscribe any time.` · case study consent `We will show you the case study before it goes anywhere, and you can say no to any part of it.`
**A11y:** link text nói rõ đích; không dùng màu một mình để báo trạng thái; alt text mô tả điều xảy ra; `prefers-reduced-motion` cho video/animation; câu ngắn, giải nghĩa MCP/CLI/SSO lần đầu; nút có động từ.

---

## 7. Ghi chú triển khai (tiếng Việt)

**Publish theo version:** 0.6 chỉ hero rút gọn + problem + "what's coming" + waitlist, ghi rõ Private beta; không pricing/comparison/claim 0.7. 0.7 bật toàn bộ file này trừ các block `[v0.8]`+ và Pro/Cloud. 0.8 thêm apps/plugins/scripts, sources mở rộng, measure/cost + audit/cost; mở gói Teams self-host; **không** search/index/tree (dời 0.9). 0.9 (Security, scale & enterprise) thêm tree/rights/search/index, SSO/OIDC (SAML/SCIM chỉ nếu có khách trả + owner duyệt), private spaces + desks (space-level; không ACL từng page), encryption at rest cho server folder + backup, audit export, Postgres/S3 nếu có named user + owner duyệt; E2E/client-side sau 1.0 trừ khi owner duyệt riêng; cloud chỉ khi owner duyệt + ship; **0.9 RC không phụ thuộc Postgres/S3/cloud**. 1.0 GA: **Q1/2028 (mốc 31/01/2028) nếu giữ Roadmap gate** (2 store + 5 plugin do người khác viết pass 6 tháng); **31/07/2027 chỉ khi owner định nghĩa lại gate (D11)**; bỏ beta, chốt giá, thêm case study có consent, SLA.

**Legal/tên:** không publish brand Kepcove trước khi owner + legal xác nhận tên, domain, handle; nếu chưa xong thì hoãn switch (gate thắng ngày). Không nhắc Factkeep trên website/social/email/deck; chỉ CHANGELOG/migration kỹ thuật có thể nhắc alias `factkeep` một release. "Notion" chỉ trong comparison/SEO, có disclaimer "Notion is a trademark of its owner; we are not affiliated"; legal rà trước khi đăng; thông tin đối thủ kiểm chứng lại tại ngày publish, ghi ngày, sửa khi sai, không dìm.

**Giá/cloud:** không publish số giá Pro/Teams cho tới khi owner chốt sau 10-15 phỏng vấn team + 5 pilot; 0.7 chỉ "pilot; pricing being tested". Không bán/hứa cloud trước khi owner sửa Vision + ship + audit; chỉ một dòng "hosted option under evaluation" + waitlist, không giá/ngày. Nếu owner không duyệt cloud: xoá Pro; FAQ đổi thành "Yes. We do not host your data."; Teams = self-host support/onboarding; Enterprise = self-host support + SSO/audit/SLA.

**A/B test (sau 0.7, đủ traffic):** subhead (positioning vs hero alternate "Where agent teams work. Under human watch."); CTA (`Start self-hosting` vs `Bring your agents. Start self-hosting`); proof block trước/sau how-it-works; waitlist 4 vs 7 trường. Đo bằng quickstart start/activation, không chỉ click. Không test H1 trong 3 tháng đầu; không test bằng cách hứa tính năng chưa ship.

**Localization:** global English trước; Việt Nam là thị trường phụ, dịch sau 0.7 (homepage, pricing, quickstart, 1 comparison, 2-3 bài). Bản dịch không được mạnh hơn bản gốc.

**Checklist trước publish:** mọi câu map vào claim register + version đã ship + release notes xác nhận · không Factkeep / "built on Factkeep" / "Notion clone" trên hero / "AI-powered" / "autopilot" · không claim cloud/Pro/SSO/encryption/private spaces/SOC 2 khi chưa ship; không nói "encrypted" trần · tên + legal + domain xác nhận · số liệu có nguồn + ngày, số nội bộ ghi điều kiện, không bịa khách/case study · limits có trên homepage/security/limits · comparison có ngày/nguồn/disclaimer/legal · pricing đã duyệt, không bán cloud · link/ảnh/alt/mobile/reduced motion/redirect 301 · privacy/terms/consent/form email · hai người duyệt (marketing lead + lead/engineer; legal cho comparison/enterprise) · ghi sổ publish (ngày, version, người duyệt).
