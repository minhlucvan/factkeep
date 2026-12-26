//! The many pages that are alike: varieties, suppliers, reports, meetings and what the shop wrote.

use std::fmt::Write as _;

use crate::{File, picture};

/// Name, kind, and what someone here says about it.
const VARIETIES: &[(&str, &str, &str)] = &[
    ("Black Krim", "tomato", "Dark, a bit salty. Splits after heavy rain, so pick it early."),
    ("Yellow Pear", "tomato", "Children eat it off the plant. Hardly any reaches the kitchen."),
    ("Green Zebra", "tomato", "Ripe when it is a little yellow and soft. People throw it away before that."),
    ("Brandywine", "tomato", "Late and heavy. Needs two strings."),
    ("Costoluto Genovese", "tomato", "Ugly and good. Makes the best sauce of all we have."),
    ("Matina", "tomato", "The first one in the open bed, most years in the middle of July."),
    ("Tigerella", "tomato", "Striped. Better looking than tasting, says Tobias."),
    ("Ox Heart Lerica", "tomato", "Few seeds in it, so a kilo of fruit gives hardly a gram."),
    ("Crimson Cushion", "tomato", "Fruit of 600 g. The plant falls over without a stake."),
    ("Persimmon", "tomato", "Orange, mild, for people who do not like sour ones."),
    ("Marmande", "tomato", "Good in a cold summer."),
    ("Rose de Berne", "tomato", "Thin skin. Do not send it anywhere, eat it at once."),
    ("Kentish Blue", "pea", "Purple pods, grey peas. Tobias eats them raw while he packs."),
    ("Telephone", "pea", "Two metres high. Wants a fence, not a string."),
    ("Little Marvel", "pea", "Needs no support. First of March, if the soil lets us."),
    ("Golden Sweet", "pea", "Yellow pods, easy to find when you pick."),
    ("Carouby de Maussane", "pea", "Flat pods for the pan. Tough after four days."),
    ("Blue Lake", "bean", "The one everybody asks for."),
    ("Cherokee Trail", "bean", "Black seed. Keeps for years in a jar."),
    ("Lazy Housewife", "bean", "Few strings, much to pick at once."),
    ("Painted Lady", "bean", "Red and white flowers. Half of the buyers never eat it."),
    ("Borlotti Lingua", "bean", "For drying. Lay it on the net above the stove."),
    ("Dragon Tongue", "bean", "Purple stripes that go away in hot water."),
    ("Yin Yang", "bean", "Black and white. Sells because of the photo."),
    ("Fava Aquadulce", "bean", "Sow it in November, or do not bother."),
    ("Red Kuri", "squash", "Crossed in 2023, because the field of the neighbour was only 200 m away."),
    ("Musquée de Provence", "squash", "Big, flat, brown when it is ripe. Keeps until March."),
    ("Golden Marrow", "squash", "Mild and watery."),
    ("Crookneck Early", "squash", "Pick it every second day."),
    ("Delicata", "squash", "You can eat the skin."),
    ("Turk's Turban", "squash", "For the window, not for the pot."),
    ("Black Beauty", "squash", "A plain zucchini, and nothing wrong with it."),
    ("Marvel of Four Seasons", "lettuce", "Red edges. Stands the cold better than the heat."),
    ("Lollo Bionda", "lettuce", "Cut it, and it comes again."),
    ("Freckles", "lettuce", "Red dots. People ask whether it is ill."),
    ("Winter Butterhead", "lettuce", "Sow in September under glass."),
    ("Deer Tongue", "lettuce", "Pointed leaves, does not turn bitter for a long time."),
    ("Little Gem", "lettuce", "One head for one person."),
    ("Bronze Arrowhead", "lettuce", "Slow to go to seed. Ines wants more of it."),
    ("Crapaudine", "beet", "Skin like bark, and the best taste of all beets."),
    ("Chioggia", "beet", "Rings inside. They go away when it is cooked."),
    ("Golden Detroit", "beet", "Germinates badly every year. Put in twice as much."),
    ("Bull's Blood", "beet", "For the leaves."),
    ("Purple Haze", "carrot", "Purple outside, orange inside."),
    ("Oxheart", "carrot", "Short and thick, for heavy soil."),
    ("White Belgian", "carrot", "Was food for horses. Good in soup."),
    ("Paris Market", "carrot", "Round. For boxes on a balcony."),
    ("Autumn King", "carrot", "Stays in the ground until Christmas."),
    ("Long Red Florence", "onion", "Sweet. Does not keep."),
    ("Stuttgart Giant", "onion", "Keeps, and that is all it wants to do."),
    ("Ishikura", "onion", "Thin and mild. Sow it every three weeks."),
    ("Musselburgh", "leek", "Stands through the frost."),
    ("Blue de Solaise", "leek", "Turns violet in January."),
    ("Early Purple Sprouting", "cabbage", "Sow in May, eat in March. Tell that to the buyers."),
    ("January King", "cabbage", "Named after the month in which it is good."),
    ("Nero di Toscana", "cabbage", "The black one that the restaurants want."),
    ("Red Russian", "cabbage", "A kale. Soft enough for salad when it is young."),
    ("Romanesco", "cabbage", "One in three makes no head. We say so on the bag."),
    ("French Breakfast", "radish", "Three weeks. For people without patience."),
    ("Round Black Spanish", "radish", "For winter. Grate it."),
    ("Watermelon", "radish", "Green outside, pink inside. Not before July."),
    ("Lemon", "cucumber", "Round and yellow. Never bitter."),
    ("Crystal Apple", "cucumber", "Pale. Climbs up everything."),
    ("Parisian Pickling", "cucumber", "Pick it small, every morning."),
    ("Hungarian Hot Wax", "pepper", "Hot on some days and not on others."),
    ("Chocolate Mini Bell", "pepper", "Brown, sweet, gone in one bite."),
    ("Lady Bell", "pepper", "Needs the tunnel here."),
    ("Rosa Bianca", "aubergine", "Wants more warmth than we have. Ripe in two of four years."),
    ("Bloomsdale", "spinach", "The leaves are wavy and hold sand. Wash twice."),
    ("Giant of Italy", "parsley", "Three weeks until you see anything. Do not dig it up to look."),
    ("Genovese", "basil", "Never outside before June."),
    ("Bouquet", "dill", "Sows itself, whether you like it or not."),
    ("Resina", "flower", "Calendula. Sticky fingers for the rest of the day."),
    ("Evening Sun", "flower", "Sunflower in dark red. Birds wait for it."),
    ("Blue Boy", "flower", "Cornflower. Does best where the soil is poor."),
    ("Old Spice", "flower", "Sweet pea. You smell it at the gate."),
    ("Précoce d'Argenteuil", "asparagus", "Three years until the first meal."),
];

/// Name, place, and what we know about them.
const SUPPLIERS: &[(&str, &str, &str)] = &[
    ("Oststrand Saaten", "coast", "Beans and peas. Jonte answers on the same day."),
    ("Hillfoot Heritage", "hills", "Small lots, clean, always late."),
    ("Verger & Fils", "south", "Squash and flowers. Write to them in French, then it is quicker."),
    ("Bramble Lane Growers", "ten minutes away", "Bring the empty bags back."),
    ("Cooperativa Terrarossa", "south", "Tomatoes. They tell the year of harvest without being asked."),
    ("Fenwick Bulbs", "marsh", "Onions and leeks only."),
    ("Norrgård Frö", "north", "Cabbage that survives anything."),
    ("Saltwater Farm", "coast", "Beets. Their scale shows 3 percent too much."),
    ("The Seed Library", "town", "They give, and do not sell. We give back twice as much."),
    ("Kestrel Organics", "hills", "Certified. Ask for the paper each year."),
    ("Mill End Seeds", "valley", "Carrots. One bad lot in 2022, good since then."),
    ("Papillon Flowers", "south", "Flowers in small bags. The labels are hard to read."),
    ("Greta Holm", "next village", "One person and a big garden. Pay her in the same week."),
    ("Upland Pulses", "hills", "Beans for drying. At least 5 kg."),
    ("Two Rivers Trial Station", "valley", "They test for us if our box is full."),
    ("Semillas del Alba", "south", "Peppers. The mail takes three weeks."),
    ("Orchard Row", "town", "Bags and labels too."),
    ("Stonecrop Nursery", "marsh", "Lettuce. Their winter kinds are better than ours."),
    ("Wendell & Daughter", "valley", "Cucumbers. The daughter runs it now."),
    ("Quiet Corner Seeds", "town", "Closed in 2025. Kept for the old lots."),
    ("Lund Paper", "town", "Only paper for the test boxes."),
    ("Fieldfare Trust", "north", "Old barley and other things that nobody sells."),
];

const WEATHER: &[&str] = &[
    "Dry, with wind from the east",
    "Rain on four days",
    "Fog until noon, then nothing",
    "Frost in three nights",
    "Warm for the season",
    "One storm, and calm after it",
    "Cloudy and mild",
];

const WORRIES: &[&str] = &[
    "Slugs in the lower bed. Ines put boards down.",
    "The door of tunnel 1 does not close. Elio looks at it.",
    "Leaves with yellow edges in row 3. It may be the water.",
    "Mice in the store. One bag was open, and nothing is missing that we know of.",
    "Nothing this week.",
    "The timer of the water stopped, and nobody saw it for two days.",
    "Pigeons on the peas. The net has a hole.",
    "Too dry under the roof, although it rained.",
];

const DECIDED: &[&str] = &[
    "We buy a second small scale, so that nobody waits.",
    "The shop stays closed between 24 December and 6 January.",
    "Peas go into tunnel 1 this year, not outside.",
    "Ruta asks two more suppliers for lettuce.",
    "Elio takes new photos of everything that has none.",
    "Schools get what is left of last year, free.",
    "We test the whole shelf B again before we sell from it.",
    "Prices stay as they are until autumn. Ruta looks again then.",
    "Two rows less of tomatoes, one more of beans.",
    "Beans with weevils: the lot goes back to Oststrand Saaten. We freeze every lot from now on.",
    "No open day this summer. We are too few in August.",
    "Tobias shows Ines the packing, so that he can go on holiday.",
    "The newsletter goes out on the first, not on the last day of the month.",
    "The neighbour gets seed, and we get his ducks for a week.",
    "New labels, because the old ones come off in the cold room.",
    "Orders above 40 bags get a call before we send them.",
    "We keep the seed of Bronze Arrowhead for ourselves this year.",
    "Golden Marrow goes out of the catalogue. Ruta and Ines both said yes.",
    "The office gets a heater of its own.",
    "We say no to the fair in October.",
    "Garlic: not our thing. Closed for this year.",
    "Elio writes down how the export of the shop works.",
    "The Seed Library gets 40 bags back.",
    "Next year begins with a plan on one page, not on nine.",
];

const STORIES: &[(&str, &str)] = &[
    (
        "What we do in the dark months",
        "In January we count. Every bag, every jar, every lot. It takes nine days.",
    ),
    (
        "A pea for impatient people",
        "Tobias packs, and one hand goes into the jar. We counted again, and the jar was lighter.",
    ),
    (
        "Three hundred wrong bags",
        "Two years ago we sent out the wrong bean. Since then there is only one variety on the table at a time.",
    ),
    ("Cold feet", "Seed does not mind cold air. It minds cold soil. Put your hand into it before you sow."),
    (
        "The guest in the beans",
        "This month a lot came in with weevils. We sent it back, and now all beans spend five days in the freezer.",
    ),
    (
        "Why your squash is not our squash",
        "Bees do not read labels. Two kinds of squash side by side make a third one next year.",
    ),
    ("Ducks", "The ducks of our neighbour came for a week. The slugs are gone. So is some of the lettuce."),
    (
        "What a dry week does",
        "The timer stopped, and we did not see it. Half a row of carrots is gone. We tell you because it happens to you too.",
    ),
    ("Taking seed yourself", "Take it from the best plant, not from the last one."),
    ("Goodbye to a squash", "We take one out this autumn. It was mild, and that was the problem."),
    ("Before the frost", "Green tomatoes ripen in a drawer. They want company, not sun."),
];

const CUSTOMERS: &[(&str, &str, &str)] = &[
    ("Alder Kitchen", "Mr Falk", "Black kale every second week. Pays late, and always pays."),
    ("Bakery Tilda", "Tilda", "Poppy and sunflower. Call before six in the morning."),
    (
        "Canteen of the Upper School",
        "Ms Oduya",
        "Lettuce seed for the roof garden. The bill goes to the town.",
    ),
    ("Farm Shop Reedmoor", "Joris", "40 bags a month on commission."),
    ("Garden Nine", "Ms Petrov", "Was ill in spring, so be patient with the open bill."),
    ("Hofmarkt Brook", "the market office", "Only with a printed bill."),
    ("Inn at the Lock", "Sam", "Wants what nobody else has."),
    ("Market Garden Sorrel", "Yusuf", "Our biggest buyer. 11 percent off, and nobody else knows that."),
    ("Osteria Lunga", "Paola", "Costoluto and nothing else."),
    ("Seed Swap North", "a group", "They pay in seed."),
    ("The Green Van", "Kit", "No fixed address. Meets us at the bridge."),
];

const NOTES: &[(&str, &str, &str)] = &[
    (
        "tunnel 2 water",
        "Tunnel 2, water",
        "The valve on the left is the one on the right. Somebody turned the labels round.",
    ),
    (
        "ideas for the catalogue",
        "Ideas for the catalogue",
        "Sort it by what you can do with a plant, not by its family.",
    ),
    (
        "the freezer",
        "The freezer",
        "Five days for beans. Write on the door since when. It is not for ice cream.",
    ),
    (
        "school visit in June",
        "School visit in June",
        "24 children, two teachers. Radishes, because one can see something after a week.",
    ),
    (
        "which scale is right",
        "Which scale is right",
        "The big one shows 4 g too much when it is cold. Use the small one below 500 g.",
    ),
    (
        "questions from readers",
        "Questions from readers",
        "Most asked: may I sow old seed? Yes, sow more of it, and test ten first.",
    ),
    ("compost", "Compost", "Turn the second heap in April. The first one is ready and nobody uses it."),
];

fn page(path: String, content: String) -> File {
    File { path, content: content.into_bytes() }
}

/// A number between 0 and `below` that looks like chance and is the same each time.
fn some(seed: usize, below: usize) -> usize {
    (seed * 7_919 + seed * seed * 31 + 17) % below
}

pub fn files() -> Vec<File> {
    let mut files: Vec<File> = VARIETIES.iter().enumerate().map(variety).collect();
    files.extend(SUPPLIERS.iter().enumerate().map(supplier));
    files.extend((1..=47).map(report));
    files.extend(DECIDED.iter().enumerate().map(meeting));
    files.extend(STORIES.iter().enumerate().map(letter));
    files.extend(CUSTOMERS.iter().enumerate().map(customer));
    files.extend(
        NOTES
            .iter()
            .map(|(file, title, text)| page(format!("notes/{file}.md"), format!("# {title}\n\n{text}\n"))),
    );
    files.extend((8..=11).map(draft));
    files.extend((1..=11).map(orders));
    files.extend((1..=6).map(cold_room));
    let photos = VARIETIES.iter().step_by(6).zip(0..);
    files.extend(photos.map(|((name, ..), number)| File {
        path: format!("photos/{name}.png"),
        content: picture::seed(number),
    }));
    files.push(diary());
    // Text from an old computer, where one byte was one letter.
    let list = b"Bohnen, gr\xfcn 5 kg\r\nErbsen, fr\xfch 3 kg\r\n".to_vec();
    files.push(File { path: "notes/list from Jonte.txt".into(), content: list });
    files.push(File {
        path: "photos/label proof.pdf".into(),
        content: b"%PDF-1.4\n\x00\x01\x02\xff\xfe\n%%EOF\n".to_vec(),
    });
    files
}

fn variety((index, (name, kind, words)): (usize, &(&str, &str, &str))) -> File {
    let (supplier, ..) = SUPPLIERS[some(index, SUPPLIERS.len())];
    let gone = *name == "Golden Marrow";
    let grams = match *name {
        "Black Krim" => 340,
        _ if gone => 0,
        _ => 20 + some(index, 190) * 10,
    };
    let status = if gone {
        "gone"
    } else if index % 11 == 4 {
        "trial"
    } else {
        "for sale"
    };
    let mut text = format!("---\nname: {name}\nkind: {kind}\nstatus: {status}\nstock_g: {grams}\n");
    // Nobody filled in every field on every page.
    if gone {
        text += "germination: 58\n";
    } else if index % 5 != 3 {
        let _ = writeln!(text, "germination: {}", 71 + some(index + 3, 27));
    }
    if index % 7 != 2 {
        let _ = writeln!(text, "tested: 2026-{:02}-{:02}", 1 + some(index, 8), 1 + some(index + 1, 27));
    }
    if index % 9 == 1 {
        text += "tags: [balcony, easy]\n";
    }
    let _ = write!(text, "supplier: \"[[suppliers/{supplier}]]\"\n---\n\n# {name}\n\n{words}\n");
    if gone {
        text += "\nWe took it out in September 2026: it failed two tests in a row, with 61 and 58 percent.\n";
    }
    let (sow, pick) = (2 + some(index, 4), 6 + some(index + 5, 5));
    let _ = write!(
        text,
        "\n## In the garden\n\nSow in month {sow}, pick from month {pick}. A row of 12 m needs {} g.\n",
        1 + some(index + 2, 60)
    );
    if index % 4 == 0 {
        let _ = write!(
            text,
            "\n- Lot {}-{:02}: from [{supplier}](../suppliers/{})\n",
            2024 + index % 3,
            1 + some(index, 60),
            supplier.replace(' ', "%20") + ".md"
        );
    }
    if *name == "Telephone" {
        text = text.replace('\n', "\r\n");
    }
    page(format!("varieties/{name}.md"), text)
}

fn supplier((index, (name, place, words)): (usize, &(&str, &str, &str))) -> File {
    let host = name.to_lowercase().replace([' ', '&'], "").replace('å', "a").replace('ö', "o");
    let mark = if *name == "Papillon Flowers" { "\u{feff}" } else { "" };
    page(
        format!("suppliers/{name}.md"),
        format!(
            "{mark}---\nname: {name}\nplace: {place}\nsince: {}\nrating: {}\n---\n\n# {name}\n\n{words}\n\nMail: orders@{host}.example\n",
            2009 + some(index, 16),
            3 + some(index + 2, 3)
        ),
    )
}

fn report(week: usize) -> File {
    let of = |index: usize| VARIETIES[some(week + index, VARIETIES.len())].0;
    let picked =
        if week.is_multiple_of(3) { "not weighed".to_owned() } else { format!("{} g", 40 + some(week, 900)) };
    let worry = if week == 19 {
        "Weevils in the beans that came on Thursday from Oststrand Saaten. The whole lot is in the freezer, and goes back."
    } else {
        WORRIES[some(week, WORRIES.len())]
    };
    let decide = match week {
        19 => "Do we send the beans back, or only ask for a lower price?",
        week if week % 4 == 1 => "Nothing.",
        _ => "Which row gets the next sowing?",
    };
    page(
        format!("trials/2026/week-{week:02}.md"),
        format!(
            "---\nweek: {week}\nby: reporter\nread_by: {}\n---\n\n# Week {week}\n\n**Weather.** {}. The soil had {} °C on Friday.\n\n**Sown.** {} and {}.\n\n**Picked.** {}: {picked}.\n\n**What worries us.** {worry}\n\n**To decide on Tuesday.** {decide}\n",
            if week > 45 { "nobody yet" } else { "Ines" },
            WEATHER[some(week, WEATHER.len())],
            3 + some(week, 5) + 12 - (week.abs_diff(28) * 12 / 28),
            of(1),
            of(40),
            of(77),
        ),
    )
}

fn meeting((index, decided): (usize, &&str)) -> File {
    // Every second Tuesday of 2026, from 6 January on.
    let (mut month, mut day) = (1, 6 + index * 14);
    for days in [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30] {
        if day <= days {
            break;
        }
        (month, day) = (month + 1, day - days);
    }
    let there = match some(index, 3) {
        // Both had to be there for this one.
        _ if decided.contains("Ines") => "Ines, Tobias, Ruta, Elio",
        0 => "Ines, Tobias, Ruta",
        1 => "Ines, Ruta, Elio",
        _ => "Ines, Tobias, Ruta, Elio",
    };
    let mut text = format!(
        "# Meeting, 2026-{month:02}-{day:02}\n\nThere: {there}\n\n## Decided\n\n- {decided}\n\n## Open\n\n- [ ] {}\n- [{}] Read the report of the week",
        NOTES[some(index, NOTES.len())].1,
        if index % 3 == 0 { " " } else { "x" }
    );
    if index % 5 != 0 {
        text.push('\n');
    }
    page(format!("meetings/2026-{month:02}-{day:02}.md"), text)
}

fn letter((index, (title, words)): (usize, &(&str, &str))) -> File {
    let month = index + 1;
    let (name, kind, about) = VARIETIES[(index * 13 + 12) % VARIETIES.len()];
    page(
        format!("newsletter/2026-{month:02}.md"),
        format!(
            "---\nmonth: {month}\nsent: 2026-{month:02}-01\nvariety: \"[[varieties/{name}]]\"\n---\n\n# {title}\n\n{words}\n\n## The variety: {name}\n\nA {kind}. {about}\n\n## To do this month\n\n{}\n",
            WORRIES[index % WORRIES.len()].split(". ").next().unwrap_or_default().to_owned()
                + "? Look at yours today."
        ),
    )
}

fn draft(month: usize) -> File {
    let (title, words) = STORIES[month - 1];
    page(
        format!("agents/penna/drafts/2026-{month:02}.md"),
        format!(
            "# Draft for month {month}: {title}\n\nStory: {words}\n\nElio: please check the variety, it has little stock.\n"
        ),
    )
}

fn customer((index, (name, person, words)): (usize, &(&str, &str, &str))) -> File {
    page(
        format!("customers/{name}.md"),
        format!(
            "# {name}\n\nTalk to: {person}, 0555 01{:02}\n\n{words}\n\nOpen bill: {} EUR\n",
            10 + index * 7,
            some(index, 900)
        ),
    )
}

fn orders(month: usize) -> File {
    let mut table = String::from("order,date,variety,bags\n");
    for row in 0..30 + some(month, 25) {
        let (name, ..) = VARIETIES[some(month * 100 + row, VARIETIES.len())];
        let _ = writeln!(
            table,
            "{month:02}{row:03},2026-{month:02}-{:02},{name},{}",
            1 + row / 2,
            1 + some(row + month, 12)
        );
    }
    page(format!("orders/2026-{month:02}.csv"), table)
}

fn cold_room(month: usize) -> File {
    let mut table = String::from("time,degrees,humidity\n");
    for hour in 0..28 * 24 {
        let (day, hour) = (1 + hour / 24, hour % 24);
        let _ = writeln!(
            table,
            "2026-{month:02}-{day:02}T{hour:02}:00,{}.{},{}",
            3 + some(day, 2),
            some(hour + day, 10),
            33 + some(hour, 5)
        );
    }
    page(format!("raw/cold-room-2026-{month:02}.csv"), table)
}

/// One long page, as every folder has one.
fn diary() -> File {
    let mut text =
        String::from("# Garden diary, 1998 to 2009\n\nTyped by Elio from the books that were in the shed.\n");
    for year in 1998..=2009 {
        let _ = write!(text, "\n## {year}\n\n");
        for day in 0..330 {
            let seed = year * 400 + day;
            let (name, ..) = VARIETIES[some(seed, VARIETIES.len())];
            let _ = writeln!(
                text,
                "- Day {}: {}, {} °C. {name} looked at.",
                day + 1,
                WEATHER[some(seed, WEATHER.len())].to_lowercase(),
                some(seed, 28)
            );
        }
    }
    page("notes/garden diary.md".into(), text)
}
