// The two invented teams. `folder` has files that are laid over the example, or that are all there is.
const LARKMOOR = {
  person: 'Ana', space: 'Larkmoor Seeds', folder: 'larkmoor', example: true, suggest: 'larkmoor',
  // The folders of the company that come in, and the name of each in the space.
  parts: { 'how we work': 'how-we-work', notes: 'notes', trials: 'trials', varieties: 'varieties', suppliers: 'suppliers' },
  agents: {
    reporter: 'It writes the weekly report from the beds, and hands in what was measured.',
    penna: 'It writes first drafts: guides, the newsletter, and what people ask for.',
    stock: 'It answers questions about stock, and checks numbers.',
  },
  asks: 'Before I change a number that people sell by, I ask Ana.', never: 'I never write a number that nobody measured.',
};

/** Sam and five agents that write code. They work in windows, so each logs in by itself, and the script holds no key of them. */
const FERNHILL = {
  person: 'Sam', space: 'Fernhill', folder: 'fernhill', suggest: 'fernhill', windows: true,
  parts: { product: 'product', releases: 'releases', decisions: 'decisions' },
  agents: Object.fromEntries(['rio', 'kit', 'wren', 'moss', 'juno'].map(name => [name, 'It writes code for our program, and sends out a version when it is its turn.'])),
  asks: 'Before I delete something that others use, I ask Sam.', never: 'I never write a password into a file.',
};

export const teams = { larkmoor: LARKMOOR, fernhill: FERNHILL };
