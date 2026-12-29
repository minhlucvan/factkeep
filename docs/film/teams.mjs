// The invented company of the films. All of its vault is in companies/fernhill.mjs, and comes in as one part, so that a note can move
// from the inbox to where it belongs.
const FERNHILL = {
  person: 'Ana', space: 'Fernhill', folder: 'fernhill', parts: { '.': 'notes' },
  agents: {
    keeper: 'It keeps the notes in order: it files what lies in the inbox, and links it to what is there.',
    builder: 'It puts a release together, and writes what is new.',
    tester: 'It tries each release, and goes through what we check.',
  },
  // Only in the film about DeepAgent, where this one works on a runner.
  boxed: { buyer: 'It looks after our suppliers: what each part costs, and how long it takes.' },
  asks: 'Before I change what we promised a customer, I ask Ana.', never: 'I never write a number that I did not find.',
};

export const teams = { fernhill: FERNHILL };
