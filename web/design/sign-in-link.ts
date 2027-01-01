/** Where a person signs in: the link the owner sends. The secret stands behind `#`, so a browser sends it to no server on the way. */
export const signInLinkOf = (origin: string, secret: string): string => `${origin}/sign-in#${secret}`;

/** What stands above the sign-in link of a person. */
export const signInLinkTitle = (name: string): string => `The sign-in link for ${name}`;

/** How a sign-in link is sent, what opening it does, and that nobody can see it again. */
export const signInLinkWords = (name: string, origin: string): string =>
  `Send it to ${name} in private, such as by email or a message. Opening it signs them in at ${origin}. Nobody can see it again, also not here.`;
