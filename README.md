# The Mythical Man-Month: study companion

Original notes for Frederick P. Brooks Jr.’s *The Mythical Man-Month: Essays on Software Engineering*, Anniversary Edition (Addison-Wesley, 1995, ISBN 9780201835953). Essays 1–15 come from the 1975 edition. Essays 16–19 add a previously published paper, its follow-up, a list of propositions, and a retrospective. This guide follows the anniversary edition’s numbered essay order, with original labels for its internal topics and an independent study drill for each essay. The original epilogue appears in the chapter 18 review.

## Read or search

Run `python3 -m http.server 8000` from the repository root and open [the local reader](http://localhost:8000). The reader loads pinned Markdown, sanitizer, and syntax-highlighting libraries from public CDNs. The Markdown files are readable directly on GitHub. No public Pages deployment is assumed.

## Run the scheduling lab

```sh
python3 examples/python/schedule.py
cargo test --manifest-path examples/rust/Cargo.toml -- --nocapture
cargo run --manifest-path examples/rust/Cargo.toml
```

The original toy model separates onboarding, two work packets, and integration review. Compare a closed form to an independent day-by-day oracle across 5,488 schedule cases in each language. With two independent packets, savings before training equal the length of the shorter packet. With a hard dependency, no implementation overlaps and training adds delay. All parameters are invented; the case frequencies measure the chosen grid, not what hiring does on real projects. See [the staffing essay companion](chapters/02.md) for discussion.

## Sources

- [Anniversary edition, publisher catalog](https://www.informit.com/store/mythical-man-month-essays-on-software-engineering-anniversary-9780201835953)
- [Detailed contents and both prefaces, publisher sample](https://www.informit.com/content/images/9780201835953/samplepages/0201835959.pdf)
- [Original edition, publisher catalog](https://www.informit.com/store/mythical-man-month-essays-on-software-engineering-9780201006506)

This independent companion does not reproduce the book’s prose or illustrations. See the license for the original notes and code in this repository.

## Essay index

- [01 · The Tar Pit](chapters/01.md)
- [02 · The Mythical Man-Month](chapters/02.md)
- [03 · The Surgical Team](chapters/03.md)
- [04 · Aristocracy, Democracy, and System Design](chapters/04.md)
- [05 · The Second-System Effect](chapters/05.md)
- [06 · Passing the Word](chapters/06.md)
- [07 · Why Did the Tower of Babel Fail?](chapters/07.md)
- [08 · Calling the Shot](chapters/08.md)
- [09 · Ten Pounds in a Five-Pound Sack](chapters/09.md)
- [10 · The Documentary Hypothesis](chapters/10.md)
- [11 · Plan to Throw One Away](chapters/11.md)
- [12 · Sharp Tools](chapters/12.md)
- [13 · The Whole and the Parts](chapters/13.md)
- [14 · Hatching a Catastrophe](chapters/14.md)
- [15 · The Other Face](chapters/15.md)
- [16 · No Silver Bullet: Essence and Accident in Software Engineering](chapters/16.md)
- [17 · “No Silver Bullet” Refired](chapters/17.md)
- [18 · Propositions of The Mythical Man-Month: True or False?](chapters/18.md)
- [19 · The Mythical Man-Month after 20 Years](chapters/19.md)
