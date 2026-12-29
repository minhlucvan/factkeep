//! Pages for tests. `crates/cli/tests/server/walk/trial.rs` opens them in a browser too.

/// Pieces as people write them by hand, each with its own habits.
pub const PIECES: &[&str] = &[
    "# A heading",
    "A heading\n=========",
    "Closed ##\n---",
    "## Closed ##",
    "Plain words, and *some* __that__ _stand_ **out**.",
    "Wrapped by hand\nover three lines  \nwith a hard one\\\nand another.",
    "Escaped \\*stars\\* and &amp; an entity, snake_case and 2 * 3 * 4.",
    "A [link](https://example.com \"with a title\"), <https://example.com>, <ann@example.com> and [one][ref].",
    "[ref]: https://example.com/ref 'Title'",
    "![A picture](pictures/a.png) and <b onclick=\"x()\">HTML</b> and [[North Heating|a page]].",
    "* stars\n* as bullets\n    * far in\n\n      with a paragraph\n* back",
    "- one\n- [ ] open\n- [x] done\n+ another list",
    "1. first\n1. also first\n   > quoted\n   > twice\n2) other sign",
    "7. seven\n\n8. loose eight\n\n   ```sh\n   echo hi\n   ```",
    "> Quoted\nlazily\n>\n> - with a list\n>   that goes on",
    "> [!note] A box with *words*\n> and more of them",
    "> [!my-own|left]- **Closed**  \n> with [a link](to)\n>\n> - [ ] and a list\n>\n>   > [!tip]+\n>   > in a box",
    "> \\[!note] no box, and > [!note] no other one",
    "- > [!warning]\n  > in a list\n- [!note] no box",
    "```rust,ignore\nfn main() {}\n\n```",
    "~~~~\n```\nfence in a fence\n```\n~~~~",
    "    indented code\n\n    goes on",
    "| Name | Price |\n|:--|--:|\n| Milk \\| cream | `1\\|20` |\n| Bread |",
    "a | b\n--|:-:\n1 | 2",
    "<div class=\"x\">\n\n**inside**\n\n</div>",
    "<!-- a comment\n\nwith an empty line -->",
    "***",
    "Tea ~~3.20~~ 3.40 at 100% \u{2014} \u{201e}so\u{201c} 茶 🍵",
    "Trailing spaces   ",
    "\ttab first",
];

/// Parts that show other pages, and tabs, as programs and people write them.
pub const PARTS: &[&str] = &[
    "[All varieties](/varieties \"part: table; kind: variety; view: Board\")",
    "[Tasks](#   'part:tasks ;whole')",
    "[Old](/a \"part: chart; view: Board\")",
    "## Selling <!-- tab -->",
    "Growing  <!--tab-->\n---",
];

const GAPS: &[&str] = &["\n\n", "\n", "\n\n\n", "\n  \n", "\n\n\t\n"];
const FRONTS: &[&str] = &[
    "",
    "",
    "---\ntitle: Tea\nprice:   3.20 # euros\ntags: [a,b]\n---\n",
    "---\n---\n\n",
    "\u{feff}",
    "\u{feff}---\na: 1\n---\n",
];

/// Numbers that look random and are the same on every computer.
pub struct Dice(pub u64);

impl Dice {
    pub fn below(&mut self, most: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 33).unwrap() % most
    }

    pub fn of<'a>(&mut self, these: &[&'a str]) -> &'a str {
        these[self.below(these.len())]
    }
}

/// A page of pieces that chance puts together.
pub fn page(dice: &mut Dice) -> String {
    let mut text = dice.of(FRONTS).to_owned();
    for _ in 0..dice.below(12) {
        text.push_str(dice.of(PIECES));
        text.push_str(dice.of(GAPS));
    }
    match dice.below(4) {
        0 => text.replace('\n', "\r\n"),
        1 => text.trim_end().to_owned(),
        _ => text,
    }
}
