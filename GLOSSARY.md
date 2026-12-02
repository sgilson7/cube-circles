# Glossary

The source of truth for what each word in this tool means. Strings, tests, the plan and the README use a term in the sense given here. The page shows a definition when a reader hovers the term.

Write each entry as a `### Term` heading, then one or two plain sentences, then an optional `Not:` line listing words that must not be used for it. A number a rule decides is a `{placeholder}` the core fills, so the glossary cannot disagree with the rules. Keep entries in alphabetical order. `crates/core/tests/copy.rs` checks the format, the placeholders and the `Not:` words; `TONE.md` governs the prose.

<!--
An example entry. It sits inside this comment, so it does not count.

### Spout

Where slush comes out. Each line has up to {line.spouts} spouts.

Not: tap, dispenser, nozzle
-->

### Carry-over

Under rigid commitments, the units of a violated commitment are added to what the buyer owes that seller the next time the two are linked, up to one purchase's worth.

### Circle

A group of {people} people who make one product together and sell it. Each circle sits at a corner of a cube.

Not: team, cell, downline

### Commitment

A required purchase as a promise for one week, between one buyer and one seller. It ends discharged, short when the seller had too little stock, or violated when the buyer could not pay. Under rigid commitments it can also end delegated.

### Contact circle

The circle of a cube that makes the cube's purchases with neighbouring cubes this week. The turn moves to the next corner each week.

### Contact cube

The cube of a ring whose contact circle makes the ring's purchases with other rings this week. The turn moves to the next cube each week.

### Cube

Eight circles at the corners of a cube. Circles that share an edge buy from each other every week.

### Cube of rings

The whole world: a ring at each of the eight corners of a cube, {circles} circles and {persons} people.

### Delegation

Under rigid commitments, a buyer that cannot pay a required purchase passes it to the richest of its cube partners holding at least {delegate_margin} times the price. That circle pays the seller and takes the goods. The two need not be linked, so the money can move off the week's links.

### DRI

The member of a circle who runs it this week: sets next week's price, decides optional resale and moves the product towards the customers' taste. Every member takes a turn.

Not: leader, boss, manager

### Founders' circle

The circle whose members are more skilled than average, by {strength} at the start. The founders' bet is the claim that they get rich.

Not: upline, sponsor

### Gini

A measure of how unequally wealth is spread: zero when every circle holds the same, near one when one circle holds almost everything.

### Main product

The product a cube's circles all make variants of. Variants stay close to it.

### Optional resale

Units a DRI buys from a linked circle, beyond the required purchase, to sell to outside customers at a profit.

### Outside customers

The buyers from outside the cube of rings, and the only source of money. Each cube's customers spend {budget} coins a week across its circles' offers.

### Outside observer

A player who sees each circle's weekly totals and the links, but not who paid whom, and guesses the flows. Up to {max_opened} ledgers can be opened to it.

Not: auditor, regulator

### Reference price

The price of a required purchase: the middle of the seller's cube's posted prices last week.

### Required purchase

The units each circle must buy each week from every circle it is linked to, at the seller's cube's reference price: {required_units} on average, more or fewer by up to {required_spread} each week, and only the two circles know how many.

Not: fee, tax, dues

### Rigid commitments

The page's second set of rules, from the research: violated commitments carry over, a buyer that cannot pay can use delegation, and each cube's customers spend {lean_budget} coins a week.

### Ring

A ring of {cubes} cubes; neighbouring cubes buy from each other through their contact circles.

### Seed

The number or word a world grows from. The same seed gives the same history every time.

### Sell-through

The share of a circle's stock that outside customers bought last week. Above {sell_target} the price rises and below it the price falls, further the further it is, by at most {price_step} a week.

### Share of all money

A holding as a part of all the money in its run: every circle's cash and every person's savings together. The total is set by the rules' numbers, so a share means the same from world to world.

### Tier

A fifth of the places of one level ranked by wealth: one is the richest fifth, five the poorest.

### Variant

A circle's version of its cube's main product. Customers like a variant more the closer it is to their taste.

### Visibility

How easily outside customers find a circle: up to {visibility_step} more for each other circle's product it resells, more for a product customers like more, counting the best {visibility_sources}.

### Wealth

A circle's cash plus its members' savings.
