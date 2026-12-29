// All that stands in the demo space, in plain words. Everything here is invented. `make.mjs` puts it into a new server.

/** Who works there. The first one makes the space, and is whoever opens the demo. */
export const PEOPLE = [
  { name: 'Ana', role: 'manage' },
  { name: 'Ines', role: 'approve' },
  { name: 'Ruta', role: 'approve' },
  { name: 'Tobias', role: 'work' },
];

const handbook = (name, { job, alone, first, never }) => `# ${name}

## Role

${job}

## What I decide alone

${alone}

## What I ask first

${first}

## What I never do

${never}
`;

/** The agents in the team. */
export const AGENTS = {
  reporter: handbook('reporter', {
    job: 'I write the weekly report from the beds, and hand in new prices of our suppliers.',
    alone: '- The words and the order of the report.',
    first: '- Before I say that a variety failed, I ask Ines.',
    never: '- I never write a weight that nobody weighed.',
  }),
  stock: handbook('stock', {
    job: 'I answer questions about seed in the cold room, and check the numbers of others.',
    alone: '- Which page I look into.',
    first: '- Before I guess, I ask.',
    never: '- I never take a number from an old list.',
  }),
  penna: handbook('penna', {
    job: 'I write the first draft of the newsletter. A person changes it and sends it.',
    alone: '- Which story, and which variety.',
    first: '- If a story is about a person, I ask that person.',
    never: '- I send nothing, and I name no price.',
  }),
};

/** An agent that nobody said yes to yet. */
export const NEW_AGENT = ['labels', handbook('labels', {
  job: 'I prepare the labels for a lot: name, year, and the date until which we promise 70 percent.',
  alone: '- The order in which the labels are printed.',
  first: '- If a lot has no test, I ask Ines before I make a label.',
  never: '- I never print a date that no test supports.',
})];

/** The page that every space begins with, filled in. */
export const HOW_WE_WORK = `# How we work here

This page holds for every person and every agent in this space. Only people change it.

- **Say where it comes from.** A number names the page or the test behind it.
- **Say what you do not know.** "Not weighed" is better than a guess.
- **A person says yes** to new agents, to the handbook and to what customers read.
- **Keep secrets out.** No password and nothing private about a customer stands on a page.

## What we want to reach

Old varieties that people can grow again, and seed that comes up.

## Who decides

See [Who does what](who-does-what.md).

## What must never happen

We send out the wrong seed. It happened once, with 300 bags of beans.
`;

/** Key, title, text. The folders come out of the keys. */
export const PAGES = [
  ['welcome', 'Welcome', `---
icon: sun
color: green
cover: field
---

Larkmoor Seeds grows, tests and packs seed of old vegetable varieties. Four people and three agents, two tunnels and one cold room.

| To find out | Go to |
| --- | --- |
| What we sell, and how much of it we have | [Varieties](varieties.md) |
| Who we buy from | [Suppliers](suppliers.md) |
| What we work on now | [Spring catalogue](projects/spring-catalogue.md) |
| How we do things here | [Handbook](handbook/how-we-work.md) |

> [!tip] New here?
> Read [Who does what](handbook/who-does-what.md) first. It takes two minutes.
`],

  // ---- Company ----
  ['handbook', 'Handbook', '---\nicon: book\ncolor: blue\n---\n\nHow we do things here. Read [How we work here](handbook/how-we-work.md) first.\n'],
  ['handbook/who-does-what', 'Who does what', `---
icon: people
---

| Task | Who | Who decides |
| --- | --- | --- |
| The money, and the space here | Ana | Ana |
| Beds, trials and tests | Ines | Ines |
| Catalogue, suppliers and prices | Ruta | Ruta |
| Orders and packing | Tobias | Tobias |
| Weekly report | reporter, checked by stock | Ana signs it |
| Newsletter | penna writes the draft | Ruta changes it and sends it |
| Questions about seed we have | stock | Nobody, it only answers |
`],
  ['handbook/weekly-report', 'The weekly report', `---
icon: sheet
---

One page for the meeting on Tuesday: what was done, what worries us, what to decide. If nobody weighed something, it says so.

- Writer: reporter
- Checker: stock
- Owner: Ana

1. The writer writes the report, and puts it into [Reports](../reports.md).
2. The checker compares each number with the varieties.
3. The owner reads it and signs it.
`],
  ['handbook/germination-test', 'Germination test', `---
icon: leaf
---

Every lot is tested before it is packed, and again after twelve months.

1. Count 50 seeds.
2. Put them on damp paper in a box with a lid. Write the lot and the date on the lid.
3. Keep the box warm: 24 °C for tomatoes, squash and beans, 16 °C for lettuce and peas, 20 °C for all others.
4. Count on day 7 and on day 14.
5. Write the share into the page of the variety, as **Germination in %**.

Between 70 and 80 percent we put more seeds into the bag. What is lower than that, we do not sell.
`],
  ['handbook/packing', 'Packing', `---
icon: box
---

- One variety on the table at a time.
- Weigh the lot before and after, and write the difference into the page of the variety.
- Set the small scale to zero every morning.
- Bags with a crooked seal go back. Do not tape them.
`],
  ['handbook/cold-room', 'Cold room', `---
icon: drop
---

4 °C and 35 percent humidity. If the red light is on, call Tobias first, then open the door.

Shelves A to C are for sale, D is for our own seed, E waits for a test. **Nothing leaves E without a number.**
`],
  ['handbook/a-new-variety', 'A new variety', `---
icon: leaf
---

It takes two summers before we sell something new.

1. Ines grows ten plants and writes about them in the weekly report.
2. We taste it with everybody who is there. No scores, only words.
3. Second summer: a full row, and seed from the best third of the plants.
4. Ruta makes its page, with the state **Trial**.
5. Ines and Ruta say yes together. Then it is **For sale**.
`],
  ['handbook/buying-seed', 'Buying seed', `---
icon: cart
---

- At least two suppliers for whatever we sell more than 2 kg of.
- Ask for the year of harvest. "Fresh" is not an answer.
- A new supplier starts with a small order, and we test it before we order more.
- Beans go into the freezer for five days when they come in.
`],
  ['policies/seventy-percent', 'Nothing is sold with less than 70 percent germination', `## What we want, in one sentence

A lot of which fewer than 70 of 100 seeds come up is not sold, whatever it cost us.

## Why

People wait a whole year for the next try.
`],
  ['policies/prices', 'Only Ruta sets a price for customers', `## What we want, in one sentence

No agent writes a price where a customer can read it, unless Ruta gave it.
`],

  // ---- Work ----
  ['projects', 'Projects', '---\nicon: flag\ncolor: yellow\n---\n\nWhat has an end, and who looks after it.\n'],
  ['projects/spring-catalogue', 'Spring catalogue', `---
looked_after_by: people/ruta
project_until: {in 45}
icon: flag
color: yellow
cover: shelf
---

## What we want

A catalogue of 32 pages that is in every letter box before people begin to sow.

## Done means

- Each variety in it has at least 100 g in the cold room.
- Each photo is from our own beds.
- Ruta has checked every price.

## Tasks <!-- tab -->

[Tasks](# "part: tasks; whole")

## Notes <!-- tab -->

We print 1,200, because 90 were left over last year. See [We print on paper again](../decisions/print-on-paper.md).
`],
  ['decisions', 'Decisions', '---\nicon: bulb\ncolor: yellow\n---\n\nWhat we decided and why, so that nobody has to ask again.\n'],
  ['decisions/print-on-paper', 'We print on paper again', `---
decided_by: people/ana
decided_on: {in -21}
decided_about: "[[projects/spring-catalogue]]"
---

## What we decided

The spring catalogue is printed again, and is not only a file.

## Why

Two of three orders last spring came from people who had it on their kitchen table.

## What would change our mind

Fewer than one order for three catalogues.
`],
  ['decisions/two-suppliers-for-beans', 'Two suppliers for beans', `---
decided_by: people/ruta
decided_on: {in -48}
---

## What we decided

Beans come from [Oststrand Saaten](../suppliers/oststrand-saaten.md) and from [Upland Pulses](../suppliers/upland-pulses.md), never from one alone.

## Why

One lot had weevils in May, and we had no other beans for three weeks.

## What would change our mind

Our own beds give us more than 10 kg a year.
`],
  ['meetings', 'Meetings', '---\nicon: people\ncolor: blue\n---\n\nTuesdays at nine, in the packing room.\n'],
  ['meetings/photos-and-paper', 'Photos and paper for the catalogue', `---
met_on: {in -7}
met_who: people/ruta
met_about: "[[projects/spring-catalogue]]"
---

## What we talked about

Ruta and Tobias went through the list. Nine photos are missing, and the printer needs three weeks.

## What we decided

- Tobias asks for the price of recycled paper.
- What has no photo by the end of the month gets a drawing.
`],
  ['reports', 'Reports', '---\nicon: sheet\ncolor: teal\n---\n\nOne page for each week in the beds. [The weekly report](handbook/weekly-report.md) says how it is made.\n'],
  ['reports/in-the-making', 'Reports in the making', '---\nicon: list\ncolor: teal\n---\n\nWho is at which step of a report. The finished ones stand in [Reports](../reports.md).\n'],
  ['reports/{week -2}', 'Week {no -2}', `## What was done

- The last carrots are out, and 14 kg are in sand.
- Tunnel 1 is swept and closed.

## What worries us

- The door of tunnel 2 does not shut in the wind.

## To decide on Tuesday

- Who mends the door.
`],
  ['reports/{week -1}', 'Week {no -1}', `## What was done

- The door of tunnel 2 is mended.
- Twelve lots are on damp paper for their test.

## What worries us

- Nobody weighed the peas, so there is no number for them.

## To decide on Tuesday

- Nothing this week.
`],
  ['newsletter', 'Newsletter', '---\nicon: pen\ncolor: pink\n---\n\nOne letter each month: one story, one variety, one thing to do in the garden.\n'],
  ['newsletter/the-wrong-beans', 'The wrong beans', `In spring we packed two beans on one table, and 300 bags had the wrong one in them. If you got one of these: write to us, and the right one comes on the same day.

**The variety of the month** is [Blue Lake](../varieties/blue-lake.md), the one that you did not get.

**To do now:** wash your pots, before the first warm day makes you forget it.
`],
];

/** Name, town, days until it comes, what we say about it. */
export const SUPPLIERS = [
  ['Oststrand Saaten', 'Oststrand', 9, 'Beans and flowers. They took a bad lot back without a word.'],
  ['Upland Pulses', 'Hexley', 6, 'Peas and beans from the hills. Small lots, always with the year of harvest.'],
  ['Cooperativa Terrarossa', 'Terrarossa', 16, 'Tomatoes and peppers. They answer in the evening, never by day.'],
  ['Hillfoot Heritage', 'Hillfoot', 5, 'Squash and beet. They keep 400 m between two squashes, and show it on a map.'],
  ['Mill End Seeds', 'Mill End', 4, 'Lettuce, carrots, onions. Next door, so we fetch it ourselves.'],
  ['Our own beds', 'Larkmoor', 0, 'What Ines grows for seed. Best third of the plants, never the first fruit.'],
];

/** What stands before the name of a variety. */
export const SIGNS = { Tomato: '🍅', Bean: '🫘', Pea: '🫛', Squash: '🎃', Beet: '🍠', Lettuce: '🥬', Carrot: '🥕', Onion: '🧅' };

/** Name, sort, state, grams, germination, supplier, when to sow, what we say about it. */
export const VARIETIES = [
  ['Black Krim', 'Tomato', 'For sale', 340, 94, 'Our own beds', 'March, inside', 'Dark, a bit salty. Splits after heavy rain, so pick it early.'],
  ['Green Zebra', 'Tomato', 'For sale', 210, 91, 'Cooperativa Terrarossa', 'March, inside', 'Ripe when it is a little yellow and soft. People throw it away before that.'],
  ['Matina', 'Tomato', 'For sale', 480, 96, 'Cooperativa Terrarossa', 'March, inside', 'The first one in the open bed, most years in the middle of July.'],
  ['Evening Ember', 'Tomato', 'Trial', 15, 88, 'Our own beds', 'March, inside', 'Orange with a red heart. Second summer, and everybody took one home.'],
  ['Blue Lake', 'Bean', 'For sale', 2600, 88, 'Oststrand Saaten', 'May, outside', 'The one everybody asks for.'],
  ['Cherokee Trail', 'Bean', 'For sale', 1900, 90, 'Upland Pulses', 'May, outside', 'Black seed. Keeps for years in a jar.'],
  ['Painted Lady', 'Bean', 'For sale', 1450, 85, 'Upland Pulses', 'May, outside', 'Red and white flowers. Half of the buyers never eat it.'],
  ['Kentish Blue', 'Pea', 'For sale', 1200, 87, 'Upland Pulses', 'March, outside', 'Purple pods, grey peas. Tobias eats them raw while he packs.'],
  ['Telephone', 'Pea', 'For sale', 980, 83, 'Upland Pulses', 'March, outside', 'Two metres high. Wants a fence, not a string.'],
  ['Red Kuri', 'Squash', 'For sale', 310, 92, 'Hillfoot Heritage', 'April, inside', 'Sweet, and the skin can stay on. Keeps until January.'],
  ['Delicata', 'Squash', 'For sale', 260, 93, 'Hillfoot Heritage', 'April, inside', 'You can eat the skin.'],
  ['Golden Marrow', 'Squash', 'Gone', 0, 52, 'Hillfoot Heritage', 'April, inside', 'Mild and watery. It failed two tests in a row, so we do not sell it any more.'],
  ['Chioggia', 'Beet', 'For sale', 720, 79, 'Hillfoot Heritage', 'April, outside', 'Rings inside. They go away when it is cooked.'],
  ['Little Gem', 'Lettuce', 'For sale', 95, 86, 'Mill End Seeds', 'All summer', 'One head for one person.'],
  ['Bronze Arrowhead', 'Lettuce', 'For sale', 130, 89, 'Our own beds', 'All summer', 'Slow to go to seed. Ines wants more of it.'],
  ['Purple Haze', 'Carrot', 'For sale', 540, 77, 'Mill End Seeds', 'April, outside', 'Purple outside, orange inside.'],
  ['Autumn King', 'Carrot', 'For sale', 610, 81, 'Mill End Seeds', 'May, outside', 'Stays in the ground until Christmas.'],
  ['Ishikura', 'Onion', 'For sale', 420, 84, 'Mill End Seeds', 'March, outside', 'Thin and mild. Sow it every three weeks.'],
];

/** What a kilo costs us, before and now. All but one move a little. */
export const PRICES = [
  ['Blue Lake', 38, 39], ['Cherokee Trail', 44, 43], ['Painted Lady', 41, 42], ['Kentish Blue', 29, 30], ['Telephone', 27, 27.5], ['Chioggia', 50, 70],
];

export const ORDER = ['projects/order-for-spring', 'Order for spring', `---
looked_after_by: people/ruta
project_until: {in 20}
icon: cart
---

What we have to buy before the catalogue goes out.

| Variety | We have | We buy | From |
| --- | --- | --- | --- |
| [Little Gem](../varieties/little-gem.md) | 95 g | 400 g | Mill End Seeds |
| [Red Kuri](../varieties/red-kuri.md) | 310 g | 200 g | Hillfoot Heritage |
| [Blue Lake](../varieties/blue-lake.md) | 2,600 g | 3,000 g | Oststrand Saaten |
`];

/** What has to be done for the catalogue: name, title, words, whom, days until then, and how it stands. */
export const TASKS = [
  ['photos', 'Take the nine photos that are missing', 'In daylight, on the grey table. The list is in the notes of the meeting.', 'people/tobias', 6, 'in_work'],
  ['paper', 'Ask for the price of recycled paper', 'For 1,200 catalogues with 32 pages.', 'people/tobias', 3, 'done'],
  ['order', 'Choose the order of the pages', 'What is sown first comes first.', 'people/ana', 2, 'to_do'],
  ['printer', 'Tell the printer when we send the pages', 'They need three weeks, and one day more for recycled paper.', 'people/ana', 0, 'to_do'],
  ['prices', 'Check every price', 'Against the list of this year, and not of the last one.', 'people/ruta', 24, 'to_do'],
];

export const LETTER = `One lettuce, one person, one plate. That is the whole idea of Little Gem, and it is why we have sown it every three weeks since April.

This year we were late once. The seed lay on a warm shelf, and lettuce sleeps when it is warmer than 20 °C. Nothing came up for two weeks. We put the box into the cold room for one night, and three days later it was green.

**The variety of the month** is [Little Gem](../varieties/little-gem.md).

**To do now:** put your lettuce seed where it is cool. Not beside the stove.
`;

export const REPORT = `## What was done

- Beds 2 and 3 are covered against frost.
- Twelve tests are counted.

## What worries us

- [Little Gem](../varieties/little-gem.md) is down to 95 g.

## To decide on Tuesday

- Do we cover bed 5 too?
`;
