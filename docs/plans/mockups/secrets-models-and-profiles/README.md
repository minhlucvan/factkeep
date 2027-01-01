# Mockup note: things this first pass does differently

These screens show the target of [the concept](../../secrets-models-and-profiles.md). The first pass, the change [secrets-models-and-profiles](../../../../knowledge/changes/archive/2027-01-01-secrets-models-and-profiles/proposal.md), builds the same pages and flows, with five differences to keep in mind while reading them:

| The mockup shows | The first pass does |
| --- | --- |
| **Through Factkeep** for a known service (GitHub, Stripe, Slack, Notion) | The service is given to the agent as an environment variable, or only to its tool scripts. Adding its header to calls needs TLS termination in the wall proxy, which is its own change |
| Prices and a cost in USD | Tokens and calls for today, per route and profile; no price table |
| **Open Claude Code** in the window | The dialog and the profile page copy `factkeep launch <profile> -- claude`; the command opens the program, and the button says it copies the command |
| A daily limit on a window agent | A window agent launched with a profile is uncapped on a free desktop; runner agents keep `tokens_per_day` |
| A cloud account, hosted models, billing, sync and a shared space vault | The vault is server-side and sealed, so a self-hosted or future cloud server can use it. Accounts, hosted models, billing, sync and a shared space vault are not in this pass |

The desktop app updater is its own change, [update-the-desktop-app](../../../../knowledge/changes/archive/2027-01-01-update-the-desktop-app/proposal.md), built and archived after this pass; it is not part of the secrets, models and profiles change. The Vault card of a cloud account ([07-vault-cloud.png](07-vault-cloud.png)) is a target screen, not a screen that ships now.

Open [mockup.html](mockup.html) to click through the screens: `?screen=vault`, `models`, `profiles`, `profile`, `add-service`, `launch` and `vault-cloud`.
