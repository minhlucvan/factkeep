import { useState, type ReactNode } from "react";
import { createRoot } from "react-dom/client";

import { Box } from "../design/box.tsx";
import { Button, SignButton } from "../design/button.tsx";
import { Dialog } from "../design/dialog.tsx";
import { Label } from "../design/label.tsx";
import { Menu } from "../design/menu.tsx";
import { Note } from "../design/note.tsx";
import { People, Person } from "../design/person.tsx";
import { Properties } from "../design/properties.tsx";
import { Row } from "../design/row.tsx";
import { Search } from "../design/search.tsx";
import { Setting } from "../design/setting.tsx";
import { Steps } from "../design/steps.tsx";
import { Table } from "../design/table.tsx";
import { colors, read, wear } from "../design/theme.ts";
import { Tile, TONES, type Look } from "../design/tile.tsx";
import { Toast, type Said } from "../design/toast.tsx";
import "./sample.css";

const LOOKS = {
  shop: { sign: "cup", tone: "yellow" },
  offer: { sign: "leaf", tone: "green" },
  money: { sign: "sheet", tone: "grey" },
  milk: { sign: "cup", tone: "blue" },
  honey: { sign: "drop", tone: "yellow" },
  bread: { sign: "loaf", tone: "orange" },
  coffee: { sign: "bean", tone: "pink" },
} satisfies Record<string, Look>;

const FIRST = ["Ana", "Bao", "Chloé", "Đức", "Emre", "Freya", "Goran", "Hana", "Ines", "Jonas"];
const LAST = ["Abel", "Brandt", "Castro", "Dorn", "Evans", "Fuchs", "Grau", "Holm", "Ivers", "Jensen"];
const TEAMS = ["Office", "Workshop"];
/** 200 invented names. */
const NAMES = TEAMS.flatMap((team) => FIRST.flatMap((first) => LAST.map((last) => ({ id: `${first} ${last}, ${team}`, name: `${first} ${last}`, sign: "person" as const, says: team }))));

/** One part, with the picture of the approved design that it belongs to. */
function Part({ id, picture, children }: { id: string; picture: string; children: ReactNode }) {
  return (
    <section id={id} data-picture={picture}>
      {children}
    </section>
  );
}

function Sample() {
  const [did, setDid] = useState("Nothing yet");
  const [isShown, setShown] = useState(true);
  const [isOpen, setOpen] = useState(false);
  const [who, setWho] = useState<string>();
  const [title, setTitle] = useState("");
  const [said, setSaid] = useState<Said>();
  const go = (name: string) => (event: { preventDefault: () => void }) => {
    event.preventDefault();
    setDid(name);
  };
  return (
    <Setting>
      <h1 className="unseen">The parts of the look</h1>
      <Part id="side" picture="spring">
        <Row look={LOOKS.shop} name="Shop" href="#shop" onOpen={go("Shop")} inside={{ isShown, onTurn: () => setShown(!isShown) }} />
        {isShown && <Row look={LOOKS.offer} name="Spring offer" href="#offer" onOpen={go("Spring offer")} depth={1} isHere />}
        <Row look={LOOKS.money} name="Money" href="#money" onOpen={go("Money")} isClosed />
        <Row look={LOOKS.shop} name="A favourite with a name that is far too long" href="#long" onOpen={go("A favourite")} isFlat />
      </Part>
      <Part id="tile" picture="milk">
        <Tile look={LOOKS.milk} isLarge /> <Tile look={{ ...LOOKS.milk, own: "🍵" }} isLarge />
        <div>
          {TONES.map((tone) => (
            <Tile key={tone} look={{ sign: "doc", tone }} />
          ))}
        </div>
      </Part>
      <Part id="people" picture="home">
        <People label="Who is here" all={{ name: "Members", href: "#members", onOpen: go("Members") }}>
          <Person name="Ana" does="looks after" href="#ana" onOpen={go("Ana")} />
          <Person name="Ben" does="says yes" href="#ben" onOpen={go("Ben")} />
          <Person name="writer" does="writes" isAgent href="#writer" onOpen={go("writer")} />
        </People>
      </Part>
      <Part id="yellow" picture="spring">
        <Note action={<Button onClick={() => setDid("Still right")}>Still right</Button>}>
          Changed since Ana approved it: <b>Milk</b>, Price 1.20 to 1.50
        </Note>
      </Part>
      <Part id="properties" picture="milk">
        <Properties
          all={[
            { id: "stock", name: "Stock", sign: "choice", value: <Label tone="orange">Low</Label> },
            { id: "price", name: "Price", sign: "number", value: <>1.50 <span className="soft">was 1.20, changed 2 h ago by stock-watcher</span></> },
            { id: "left", name: "Left", sign: "number", value: <>20 <span className="soft">was 26, changed yesterday by stock-watcher</span></> },
            { id: "supplier", name: "Supplier", sign: "link", value: "Hill Farm" },
          ]}
        />
      </Part>
      <Part id="table" picture="products">
        <Table
          name="Products"
          first="Name"
          columns={[
            { id: "stock", name: "Stock", sign: "choice" },
            { id: "price", name: "Price", sign: "number", isNumber: true },
            { id: "left", name: "Left", sign: "number", isNumber: true },
            { id: "supplier", name: "Supplier", sign: "link" },
          ]}
          rows={[
            { id: "milk", look: LOOKS.milk, name: "Milk", href: "#milk", cells: { stock: <Label tone="orange">Low</Label>, price: "1.50", left: "20", supplier: "Hill Farm" } },
            { id: "honey", look: LOOKS.honey, name: "Honey", href: "#honey", cells: { stock: <Label tone="green">In stock</Label>, price: "6.40", left: "34", supplier: "Forest Bees" } },
            { id: "bread", look: LOOKS.bread, name: "Rye bread", href: "#bread", cells: { stock: <Label tone="green">In stock</Label>, price: "3.10", left: "18" } },
            { id: "coffee", look: LOOKS.coffee, name: "Coffee", href: "#coffee", cells: { stock: <Label tone="blue">Ordered</Label>, price: "8.90", left: "2", supplier: "Harbour Roast" } },
          ]}
          onOpen={(id, event) => go(id)(event)}
        />
      </Part>
      <Part id="steps" picture="start-3-choose">
        <Steps
          name="Set up Corner shop"
          all={[
            { id: "admin", name: "Start admin", state: "done", says: "admin is in. It runs in Claude Code, in your project folder." },
            {
              id: "choose",
              name: "Choose what comes in",
              state: "now",
              says: "admin looked through the folder and suggests this. Nothing has moved yet.",
              children: (
                <Button kind="main" onClick={() => setDid("Yes, bring 14 pages in")}>
                  Yes, bring 14 pages in
                </Button>
              ),
            },
            { id: "pages", name: "The pages come in", state: "later", says: "The folder stays where it is. From then on, a change on one side comes to the other, and nothing is overwritten." },
          ]}
        />
      </Part>
      <Part id="buttons" picture="new-menu">
        <Menu
          trigger={<Button id="new">New page</Button>}
          groups={[
            { items: [{ id: "space", name: "Space", sign: "people", says: "A place with members, pages and a journal" }] },
            {
              name: "New in Shop",
              items: [
                { id: "page", name: "Empty page", sign: "doc" },
                { id: "work", name: "Start work", sign: "list", says: "It follows a page of the handbook" },
                { id: "folder", name: "Collection", sign: "sheet", says: "Pages with properties, as table, board, calendar…", isChosen: true },
                { id: "drive", name: "Drive", sign: "folder", says: "A place for files", isOff: true },
              ],
            },
          ]}
          onChoose={setDid}
        />
        <Button
          id="trash"
          onClick={() => {
            setDid("In the trash");
            setSaid({
              says: "In the trash.",
              undo: () => {
                setDid("Back again");
                document.getElementById("trash")?.focus();
              },
            });
          }}
        >
          Put into the trash
        </Button>
        <Dialog trigger={<Button id="end">End the key</Button>} name="End the key of writer?" says="Its computer is out at once. This cannot be undone." isOpen={isOpen} onOpen={setOpen}>
          <Button
            kind="main"
            onClick={() => {
              setDid("It has ended");
              setOpen(false);
            }}
          >
            End it
          </Button>
        </Dialog>
        <SignButton sign="star" name="Add to favourites" onClick={() => setDid("Add to favourites")} />
        <Button kind="quiet" disabled>
          Not now
        </Button>
      </Part>
      <Part id="boxes" picture="long-table">
        <Search
          trigger={<Button id="who">{NAMES.find(({ id }) => id === who)?.name ?? "Choose a person"}</Button>}
          name="Who should know this"
          hint="Search for a person"
          all={NAMES}
          chosen={who}
          onChoose={setWho}
          counted={(many) => (many === 1 ? "1 person" : `${many} people`)}
        />
        <Box name="Name of the page" placeholder="Untitled" value={title} onChange={(event) => setTitle(event.target.value)} isWrong={title.length > 9} says={title.length > 9 ? "At most nine letters." : "People read it in the list."} />
      </Part>
      <p id="did">{did}</p>
      <Toast said={said} onEnd={() => setSaid(undefined)} />
    </Setting>
  );
}

// `?theme={…}` tries a theme. What cannot be read is said, and the look stays ours.
const asked = new URLSearchParams(location.search).get("theme");
if (asked) {
  const said = read(JSON.parse(asked));
  if ("theme" in said) wear(document.documentElement.style, colors(said.theme).values);
  else document.title = said.problem;
}
const main = document.getElementById("main");
if (main) createRoot(main).render(<Sample />);
