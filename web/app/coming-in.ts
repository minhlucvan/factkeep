/** What a person pastes into a terminal to bring a computer in. It names the space, because a computer logs in to one. */
export const loginLine = (origin: string, space: string): string => `factkeep login ${origin}/s/${space}`;

/** What a person pastes into an agent program that they use already. */
export const agentLine = (origin: string, space: string): string => `Work with our Factkeep: run \`${loginLine(origin, space)}\`, tell me the code that it shows, and wait until I let you in. Then run \`factkeep init --skills\` and read the skills.`;
