# Policies and mandates

A **policy** says what you want, in your own words, such as "We never promise a day of delivery". Agents get it with their work. No program checks it. A **mandate** says what may happen without asking you, and a program holds its limits. Both stand in the side list, below **Company**.

![The page of the mandate Small moves of a price, with its limits](pictures/mandates.png)

## Write a policy

1. Press the plus beside **Policies**, and write what you want.
2. If it is only for some, or from some day on, say so in its [properties](kinds.md#give-a-page-a-property).
3. Say yes to it. Before that it does not count.

## What a mandate is

Agents suggest changes, and a person says yes or no. For some changes that is the same yes each day, such as a small move of a price. A **mandate** gives that yes ahead of time: for one place, with checks, and until a day that you choose.

A change that a mandate takes over is **accepted**. It is never called approved, because no person looked at it.

## Say what you want

1. Open **Mandates** and press **New mandate**.
2. Write one sentence in your own words, for example "Take over prices from our suppliers, if they move by less than a fifth."
3. An agent gets your sentence as a task and makes a mandate of it. If no agent can do it now, the page says so, and your sentence waits as a task.

Nothing happens yet. The mandate stands under "Waits for you" when it is ready.

## Look before you say yes

The page of the mandate shows your sentence, and below it:

- **What it allows,** in words that are made from the mandate itself, and below it **Its checks,** each with its limit. If the page cannot explain a check, it shows what is written there and says so.
- **What it would have done in the last 30 days:** how many changes it would have taken over, and each one of these that a person had refused or corrected.
- **Policies here.** No program compares them with the mandate. That is for you to do.

To change a limit yourself, press it: where, who, until when, how many a day, how far a value may move, and **Also what people wrote**. Without it, a new value waits for you if a person wrote or approved the one before, even if the change is within the limits. Nothing is sent before you press **Save**. All that you changed then becomes one new version, which waits for its own yes, and the approved one goes on until then.

You can also change its title at the top. It is saved together with the limits, and until the yes the app goes on with the approved title.

If someone changes the mandate while you type, the page shows their value and yours. Look at theirs, then press **Go on with my changes**.

The words below the limits explain the mandate. They decide nothing, whatever they promise.

If something else is wrong, press **Change something** and say what. You can say yes when the new version is there. Only a person who may approve can say yes.

## See what it did

In [Today](today.md), what a mandate left to you comes first, marked "Look closely". Below **Went without you** stands one line for each mandate, and a few accepted changes to look at if you like.

The page of a mandate has all of it:

- **How it went.** Few corrections mean little if nobody looked, so the page also says how many were picked for you to check, and how many of these somebody checked.
- **Left to you now,** each with the reason.
- **What it accepted.** Press one to see its whole way: the source with its words, who wrote it, each check with its numbers, the mandate, and who gave that.

## Let agents throw pages away

When an agent wants an approved page in the trash, the page stays until a person says yes. If you do not want to be asked in a folder, give a mandate for that place with **Also what people wrote** set to **Yes**. Such a page then goes at once and stands below **Went without you**, and you can take it back there. The same mandate also takes over new versions of approved pages in that place. A page that you kept with a no is asked about again.

## One inside another

A mandate can stand inside another one, and can only be stricter. The list shows it below the one around it. Its page shows the limits around it, and a change counts only if each of them says yes too. Mandates that came with a plugin stand together under its name, and each needs its own yes.

## Stop it

- **Pause** stops one mandate. **Pause all,** in the menu with three dots on the page Mandates, stops each of them. From then on every change waits for a person. If you let one go on, the others stay paused.
- **It pauses by itself** when people corrected too many of its last changes. The page says which ones.
- **It ends by itself** after its last day.
- **It stops with the right of who gave it.** On a server, a mandate accepts nothing once the person who said yes to it may no longer approve: they got a lower role, or their last key that may approve ended. It needs a new yes, also if they get the right back. What it accepted before stays accepted.
- **The trash** stops the mandate that you move there, and nothing else. If you move a page there that has mandates below it, these go on.

### Start it again

| Why it stopped | How it goes on |
| --- | --- |
| It is paused | **Let it go on**, or `factkeep mandate resume NAME` |
| Its last day is over | Set a later day on its page, and say yes to the new version |
| Who gave it may no longer approve, or could not for a time | Anyone who may approve says yes to it on its page, or with `factkeep approve mandates/NAME` |
| It has no room left today | By itself, on the next day in UTC |
| You refused it | **Look at its versions** on its page, and say yes there, or `factkeep approve mandates/NAME` |
| It moved, or came back from the trash | Say yes to it where it stands now. It waits under **Today** |

## Take back what it accepted

1. Press **Take back what it accepted**, and choose since which day.
2. Read what would happen: how many go back to the value from before, what stays because someone changed or refused it since, and which pages use the values.
3. Press the button to do it.

Nothing is deleted. Each value gets a new version with your name. If something changed between the two steps, nothing is taken back, and the page shows the new numbers and asks again. What the mandate accepted after you looked stays, and the page names it.

## Good to know

- **Some things always need a person,** whatever a mandate says: mandates, plugins, playbooks, agents, the handbook, and who gets rights. The page lists them under "What always needs a person".
- **What a person wrote or approved** waits for a person, unless the mandate says that it includes these too.
- **Many small changes can add up to a big one** if nobody has ever approved the value. The page warns you before the yes. [The command](commands.md#mandate) says how each check counts.
- **An agent can learn the limits.** The map of a place gives agents only the names of mandates, but an agent that looks for the limits finds them. [Limits](limits.md) says what follows from that.
