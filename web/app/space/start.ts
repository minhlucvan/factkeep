/** `GET /api/start`: the ways in which an agent can begin, each with the text that a person pastes. */
export type StartWays = { ways: { name: string; title: string; about: string; text: string }[] };

/** The text with what only the browser knows for sure, and with words that a person puts their own in place of. */
export const filled = (text: string, address: string): string =>
  text.replace(/\{server\}|\{agent\}|\{task\}/g, (found) => ({ "{server}": address, "{agent}": "agents/helper", "{task}": "WHAT YOU WANT DONE" })[found] ?? found);
