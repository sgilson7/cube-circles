# Brief

Stage 1. The person's own words come first; the rest can be written by the agent from them and read by the person. `C1 Frame the problem and set the rules`, `B1 Establish context`.

## The description, word for word

Paste the description of the tool here unchanged: what you want, in your own words, as long or short as you like. A paraphrase is already an interpretation. Leave out names of people and employers if the repository will be public. Later requests in plain prose are numbered in `TRIAGE.md`.

The idea is a friend's group-chat idea. The chat, word for word from `../refs/BRIEF.md` (transcribed from a screenshot cropped so it shows no names; the bracketed ending of the last line is a reading of words hidden in the screenshot). The diagram that goes with it is `../refs/cube-circles-diagram.jpg`.

> So the basic unit of organization is the circle
>
> A circle consists of a group of people with a product they want to sell
>
> The circle is incident to the corner of a cube, making a cube with a circle attached at every corner
>
> Whoever is the point at which the circle touches the cube is the directly responsible individual for that week, and every week the circles rotate to make someone else the dri for the week
>
> Circles that are neighbors along the edges of the cube are required to buy a certain amount of their neighbor circles product, and each cube has one main product, with each circle doing little variations on it
>
> From there, if you like your neighbors product, you can choose to buy more and sell it on your end
>
> Then, imagine a circle where each point in the circle is it's own cube, and this circle is incident to a larger cube with the same set up. However, the different cubes will have different products, so cube-circles each get their time to peddle their cubes product to adjacent cube-circles on the cube-cube, with the same requirement of buying some product from each of your neighbors
>
> Keep repeating this till you absolutely cannot tell what the fuck is going on
>
> The required purchasing is to obfuscate records for anyone trying to peer into the operation
>
> Now how we make all the money is we start the system, and have our circle be stacked with hella smart people that make a dank product
>
> So that it's in everyone's interest in the cube-cube to buy your product, and sell it so that their product can [get visibility alongside it]

What the person wants done with it, word for word from the opening prompt:

> I want to run a simulated economy of cube circles that lasts: it keeps
> running for months without settling or blowing up. Then I want it in a
> browser for people to interact with.

## The tool

A simulated economy of cube circles: circles of people at the corners of cubes, cubes in rings, rings at the corners of bigger cubes. A deterministic Rust core runs it one week per tick; a static page runs the core in a web worker and draws it. Visitors on a laptop or phone browser watch it, zoom from the whole structure down to one circle, open any circle's ledger, and (by mode) set up the founders' circle or play the outside observer. The brief's two claims, that the founders' circle gets rich and that the mandatory purchases hide the flows, are measured, not assumed. Hiding the flows is a game mechanic about what an outside observer can infer, not a model of any real-world way of hiding money.

## Done means

- The same seed gives the same history: a replay test compares the full state hash after a simulated decade.
- Every economy rule has a test in the core, and each test has been seen failing with its rule broken (`tests/breaks.json`).
- Over a simulated decade (520 weeks), money and goods stay within bounds the core states, and the economy does not freeze. Each of these tests is proven able to fail.
- The founders' claim is reported as the founders' wealth share against a control run with average founders and the same seed.
- The hiding claim is reported as the outside observer's reconstruction error with mandatory purchases on, against a control with them off.
- The stylised-fact checks named in `../lit-review/REVIEW.md` §2.1 run as tests or as a reported measurement, each labelled which.
- The page draws only; the simulation runs in a web worker; `./scripts/check.sh` passes, including the browser check in three engines.

## Decisions that stay with the person

- Which idea or combination is built first (journal CC-Q1).
- Circle size and cubes per ring (CC-Q2), where outside money comes from (CC-Q3), and hosting (CC-Q4).
- Any change to how the idea is credited. It is credited to "a friend's group-chat idea"; the friends are never named.
- Any server, account, shared database or browser storage.

## Accessibility

Circles, cubes and rings are told apart by shape and position; the DRI and the founders' circle by a marker shape as well as colour; flows by line pattern (solid for required purchases, dashed for optional resale, dotted for visibility), as in the diagram's legend. Every number on the canvas is also in a text table. Mouse, keyboard and touch.

## Style

`default`

## References

`none`. No earlier Builder project is borrowed from. The reading material is outside the project: `../refs/` (the brief and diagram), `../ideas/IDEAS.md` and `../lit-review/` (REVIEW.md, papers.csv, singh.md), named in the journal's opening entry.

## Words

Circle, cube, ring, cube of rings, DRI, required purchase, optional resale, main product, variant, founders' circle, outside observer. Their definitions go into `GLOSSARY.md` before any string uses them.

## Autonomy

The plan is approved in advance, but the person asked for this first round to stop after the opening entry and `PLAN.md` until the journal's questions are answered. After that, where this brief is silent, the agent decides, records the decision in `SECOND-ORDER.md`, and continues. The agent may not loosen a Builder requirement or a boundary test, may not edit `../builder/`, and may not add a server, an account, analytics or any off-origin request. The agent may create a public GitHub repository named `cube-circles` and publish it to GitHub Pages with `./scripts/publish.sh` once `./scripts/check.sh` passes. No other push, publish or deploy.

- Deploys: `when the checks pass`
- Subagents: `none`

## Journal

`default`

Where the design journal lives. `default` is a folder beside this project, `../<this folder>-journal/`, kept as its own repository and never pushed; a relative path puts it elsewhere. Write `none`, with the reason, to build without a journal. With any other value the agent starts the journal and writes its opening entry before the plan, and `scripts/journal_check.py` fails while it is missing.

## Allowed core dependencies

`serde`, `serde_json` (reference default). Add others only here, with the reason.
