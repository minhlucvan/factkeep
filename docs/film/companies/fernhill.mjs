// The vault of Fernhill, an invented company. Each entry is a note at its path in the folder. It is one file, because the checks of
// this repository read each `.md` in it as a note of ours, and these link to each other. `world.mjs` writes them out.

export default {
  'Customers/Brackwater Ferries.md': `---
since: 2026
sensors: 6
person: Imke Sand
---

# Brackwater Ferries

Three ferries, two sensors in each. The sensor must go on working at minus 10 degrees.

See [[2026-10-07 Brackwater]].
`,

  'Customers/Gull Point Sailing School.md': `---
since: 2025
sensors: 8
person: Owen Marsh
---

# Gull Point Sailing School

Eight training boats, all in the water from March to October.

They ring and do not write. Tom knows them best.
`,

  'Customers/North Quay Marina.md': `---
since: 2024
sensors: 60
person: Ruth Ellery
---

# North Quay Marina

A marina with 140 places. They rent the sensors to the owners of the boats.

- The offer that is open: [[Offer for North Quay]]
- What we said to each other: [[2026-11-18 North Quay]]
- They want one bill a year, in April.
`,

  'Customers/Old Slip Boatyard.md': `---
since: 2023
sensors: 25
person: Dag Nyberg
---

# Old Slip Boatyard

Our first customer. They put a sensor into each boat that stays the winter.

They found the fault in [[Release 13]] before we did.
`,

  'Customers/Petrel Charter.md': `---
since: 2025
sensors: 14
person: Lou Carrow
---

# Petrel Charter

Fourteen boats for rent. They look at the [[Phone app]] each evening and want one list of all boats.
`,

  'Decisions/One version for all sensors.md': `# One version for all sensors

15 September 2026, after [[Release 13]]. Old and new sensors get the same version on the same day.
`,

  'Decisions/Three years for a battery.md': `# Three years for a battery

2 March 2025. We say three years and not five. Five was true in the warm room and not on a boat.
`,

  'Decisions/We sell no subscription.md': `# We sell no subscription

20 May 2025. A person buys the sensor once. [[Old Slip Boatyard]] said they would not buy it otherwise.
`,

  'Home.md': `# Fernhill

We make a small sensor that tells a boat owner when water comes in. We are three people: Ana, Tom and Mia.

- What we make: [[Bilge sensor]], [[Base station]], [[Phone app]]
- Who buys: [[North Quay Marina]], [[Gull Point Sailing School]], [[Old Slip Boatyard]], [[Brackwater Ferries]], [[Petrel Charter]]
- Who delivers: [[Ardent Cells]], [[Lowfield Sensors]], [[Kiteline Cases]], [[Marlow Cartons]]
- How we work: [[How we release]], [[How we buy]], [[How we answer a customer]]
- What it costs: [[What a sensor costs us]], [[Price list 2027]]
`,

  'Inbox/Boat show.md': `12 to 14 March. A stand costs 900 for three days. Mia wants to go. Say yes or no before 15 January.
`,

  'Inbox/Gull Point rang.md': `Monday. They want 12 sensors for the new training boats, by March. I said Tom sends the price before 8 January.
`,

  'Inbox/Letter from the battery people.md': `From 1 January a battery pack costs 13.20 and not 11.40. What we order this year still has the old price.
`,

  'Inbox/Sensor 0417 came back.md': `From North Quay. Salt in the plug. The seal was missing. Do we look at that before we send one out?
`,

  'Inbox/Yellow.md': `Nobody sees the grey case in dark water. Kiteline can make it yellow. No extra cost from 500 pieces.
`,

  'Meetings/2026-10-07 Brackwater.md': `# Brackwater, 7 October 2026

Imke Sand, Tom. About [[Brackwater Ferries]].

- The sensor stood at minus 10 for a night and still worked.
- They ask for a plug that no salt gets into.
`,

  'Meetings/2026-11-18 North Quay.md': `# North Quay, 18 November 2026

Ruth Ellery, Ana, Tom. About [[North Quay Marina]].

- They take 60 sensors if all are there before the season.
- We promised: a new sensor within two days if one fails, free until the end of June.
- We promised: Tom comes for a day and shows the staff how to put them in.
`,

  'Meetings/2026-12-14 The three of us.md': `# The three of us, 14 December 2026

- Release 15 goes out in January, with one list of all boats.
- Mia takes the letters from customers.
- Tom looks for a second firm beside [[Ardent Cells]].
`,

  'Offers/Offer for North Quay.md': `---
rests_on:
  - "[[What a sensor costs us]]"
  - "[[Price list 2027]]"
---

# Offer for North Quay

For [[North Quay Marina]], 60 sensors.

- 69 for each, so 4,140 together.
- A battery pack costs us 11.40, and we put in new ones after three years at that price.
- They have all 60 before 15 February.
`,

  'Prices/Price list 2027.md': `---
rests_on:
  - "[[What a sensor costs us]]"
---

# Price list 2027

| | One | From 50 |
| --- | --- | --- |
| [[Bilge sensor]] | 79 | 69 |
| [[Base station]] | 149 | 139 |

We never sell a sensor for less than 60.
`,

  'Prices/What a sensor costs us.md': `---
rests_on:
  - "[[Ardent Cells]]"
  - "[[Lowfield Sensors]]"
  - "[[Kiteline Cases]]"
  - "[[Marlow Cartons]]"
---

# What a sensor costs us

| Part | From | Price |
| --- | --- | --- |
| Battery pack | [[Ardent Cells]] | 11.40 |
| Water sensor | [[Lowfield Sensors]] | 18.50 |
| Case | [[Kiteline Cases]] | 6.10 |
| Carton | [[Marlow Cartons]] | 0.90 |

Together 36.90 for each sensor.
`,

  'Processes/How we answer a customer.md': `# How we answer a customer

- On the same day, also if the answer is "we do not know yet".
- What we promise goes into a note below Meetings, with the date.
- A fault gets a new sensor first and questions later.
`,

  'Processes/How we buy.md': `# How we buy

1. Look what is left, and what the offers that are open need.
2. Order for two months. Not more, because the parts change.
3. Over 500 in one order, Ana says yes first.
`,

  'Processes/How we release.md': `# How we release

- Maker: builder
- Tester: tester

1. The maker puts everything together.
2. The tester tries it, and goes through [[What we check]].
3. The maker writes what is new, and puts it into [[What is new]].
4. Ana reads all of it and signs it.
`,

  'Processes/What we check.md': `# What we check

- A sensor in water gives the alarm in 10 seconds.
- The alarm reaches a phone that is locked.
- After a night without power the [[Base station]] finds all its sensors again.
- An old sensor works with the new version.
`,

  'Products/Base station.md': `# Base station

One for each jetty. It hears sensors up to 200 metres away.
`,

  'Products/Bilge sensor.md': `# Bilge sensor

Lies at the lowest place of the boat. When it gets wet it tells the [[Base station]], and that one tells the phone.

- Battery from [[Ardent Cells]], three years
- Case from [[Kiteline Cases]], grey
`,

  'Products/Phone app.md': `# Phone app

Shows each boat as dry or wet. [[Petrel Charter]] wants one list of all boats.
`,

  'Releases/Release 13.md': `# Release 13

3 September 2026. The alarm comes twice as fast.

Old sensors fell silent for a day. Since then [[What we check]] has a line about old sensors.
`,

  'Releases/Release 14.md': `# Release 14

12 November 2026. The app says how full the battery is.

No fault came back.
`,

  'Releases/What is new.md': `# What is new

- **14:** The app says how full the battery is.
- **13:** The alarm comes twice as fast.
`,

  'Suppliers/Ardent Cells.md': `---
delivers: battery pack
price: 11.40
days: 14
---

# Ardent Cells

The battery pack of the [[Bilge sensor]]. It lasts three years.

We order each month. The one other firm that makes this size needs 60 days.
`,

  'Suppliers/Kiteline Cases.md': `---
delivers: case
price: 6.10
days: 30
---

# Kiteline Cases

The grey case, with the seal. At least 200 pieces in one order.
`,

  'Suppliers/Lowfield Sensors.md': `---
delivers: water sensor
price: 18.50
days: 21
---

# Lowfield Sensors

The part that feels the water. Lowfield tests each one and sends the list with the box.
`,

  'Suppliers/Marlow Cartons.md': `---
delivers: carton
price: 0.90
days: 5
---

# Marlow Cartons

The carton that we send it in. Made of old paper, and it fits the letter box.
`,
};
