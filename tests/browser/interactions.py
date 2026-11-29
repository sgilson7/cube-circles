"""The project's own browser interactions, run by check.py in every engine.

check.py has already loaded the page, waited for it to report ready, and let
it idle (the simulation plays at its starting speed meanwhile). Drive the
tool here the way a person would, and assert what the page shows with
`check(condition, "what this shows")`.

Expected values are worked out by hand from the brief and the rules, never
copied from the tool's own output. Waits are on data-* attributes the page
sets, never on a fixed time, except the one pause check, which waits to see
that nothing changes.
"""

import json
import pathlib

STRINGS = json.loads((pathlib.Path(__file__).resolve().parents[2] / "data" / "strings.json").read_text())


def week(page):
    return int(page.get_attribute("body", "data-week"))


def tab(page, key):
    page.click(f"#tabs button:text-is('{STRINGS['tab.' + key]}')")
    page.wait_for_selector(f"body[data-tab='{key}']", state="attached")


def run(page, check, engine):
    check(page.inner_text("#title") == STRINGS["title"], "the title from data/strings.json is drawn")
    check(page.inner_text("#message") == "", "no error message is shown")
    check(week(page) > 0, f"the worker ran weeks while the page idled (week {week(page)})")

    # pause: the button reads Play and the week stops moving
    page.click(f"#controls button:text-is('{STRINGS['control.pause']}')")
    page.wait_for_selector("body[data-playing='false']", state="attached")
    held = week(page)
    page.wait_for_timeout(1500)
    check(week(page) == held, "nothing moves while paused")
    check(page.inner_text("#status") == STRINGS["status.paused"], "the status says paused")

    # step one week
    page.click(f"#controls button:text-is('{STRINGS['control.step']}')")
    page.wait_for_selector(f"body[data-week='{held + 1}']", state="attached")
    check(True, "a step runs exactly one week")

    # jump to the end of year two: week 104 is year 2, week 52
    page.fill("#field-jump", "104")
    page.press("#field-jump", "Enter")
    page.wait_for_selector("body[data-week='104']", state="attached", timeout=30000)
    check(page.inner_text("#week") == "Week 104 · year 2, week 52", "the week label is worked out by hand")

    # down the levels: the cube of rings, a ring, a cube, a circle, a person
    page.click("#map svg circle.ring-glyph >> nth=0")
    page.wait_for_selector("#crumbs button >> nth=1")
    check(page.inner_text("#crumbs button >> nth=1") == "Ring 1", "the first ring glyph is Ring 1")
    page.click("#map svg circle.cube-glyph >> nth=0")
    page.wait_for_selector("#crumbs button >> nth=2")
    check(page.inner_text("#crumbs button >> nth=2") == "Cube 1-1", "the first cube of Ring 1 is Cube 1-1")
    page.click("#map svg circle.node >> nth=0")
    page.wait_for_selector("#crumbs button >> nth=3")
    check(page.inner_text("#crumbs button >> nth=3") == "Circle 1-1-1", "corner 1 of Cube 1-1 is Circle 1-1-1")
    members = page.locator("#members tbody tr").count()
    check(members == 8, f"a circle lists its 8 members ({members})")
    commitments = page.locator("#commitments tbody tr").count()
    # Circle 1-1-1 has 3 cube edges, each both ways: at least 6 commitments
    check(commitments >= 6, f"a circle shows its week's required purchases ({commitments})")
    # holdings show as shares by default; Coins shows the amounts
    wealth = f"#place dt:text-is('{STRINGS['kv.wealth']}') + dd"
    check(page.inner_text(wealth).endswith("%"), f"a circle's wealth shows as a share of all money ({page.inner_text(wealth)})")
    page.click(f"#controls button:text-is('{STRINGS['control.coins']}')")
    page.wait_for_selector(f"#controls button.current:text-is('{STRINGS['control.coins']}')")
    check(page.inner_text(wealth).replace(",", "").isdigit(), f"choosing Coins shows the circle's wealth in coins ({page.inner_text(wealth)})")
    page.click(f"#controls button:text-is('{STRINGS['control.shares']}')")
    page.wait_for_selector(f"#controls button.current:text-is('{STRINGS['control.shares']}')")
    page.click("#members tbody tr >> nth=0")
    page.wait_for_selector("#crumbs button >> nth=4")
    check(page.inner_text("#crumbs button >> nth=4") == "Person 1-1-1-1", "the first member is Person 1-1-1-1")

    # open the circle's ledger to the observer
    page.click("#crumbs button >> nth=3")
    page.wait_for_selector(f"#place button:text-is('{STRINGS['action.ledger.open']}')")
    page.click(f"#place button:text-is('{STRINGS['action.ledger.open']}')")
    page.wait_for_selector(f"#place button:text-is('{STRINGS['action.ledger.close']}')")
    tab(page, "observer")
    check("Circle 1-1-1" in page.inner_text("#observer-guide"), "the observer lists the opened ledger")
    check(page.locator("#observer-scores tbody tr").count() == 2, "the observer is scored with and without required purchases")

    # traceability: five measures, each for both runs
    tab(page, "trace")
    rows = page.locator("#trace-table tbody tr").count()
    check(rows == 5, f"the traceability table has its five measures ({rows})")
    check(page.locator("#trace-table thead th").count() == 3, "each measure is shown with and without required purchases")

    # transactions, filtered to required purchases
    tab(page, "tx")
    page.click(f"#tx-guide button:text-is('{STRINGS['kind.required']}')")
    page.wait_for_selector(f"#tx-guide button.current:text-is('{STRINGS['kind.required']}')")
    kinds = page.locator("#tx tbody tr td:nth-child(2)").all_inner_texts()
    check(len(kinds) > 0 and all(k == STRINGS["kind.required"] for k in kinds), "the filter shows only required purchases")

    # rankings of circles: a page of rows, ranked from 1
    tab(page, "rank")
    page.click(f"#rank-guide button:text-is('{STRINGS['rank.level.circles']}')")
    page.wait_for_selector(f"#rank-guide button.current:text-is('{STRINGS['rank.level.circles']}')")
    ranks = page.locator("#ranking tbody tr td:nth-child(1)").all_inner_texts()
    check(ranks[:3] == ["1", "2", "3"], f"rankings start at 1 ({ranks[:3]})")

    # founders: by week 104 the end of year 1 is in the table
    tab(page, "founders")
    first = page.inner_text("#founders-table tbody tr >> nth=0")
    check(first.startswith("End of year 1"), f"the founders' share at the end of year 1 is shown ({first})")

    # results: the ledger identity holds in all three runs
    tab(page, "results")
    check("Yes" in page.inner_text("#health"), "every coin is accounted for in all three runs")

    # a new seed from the field starts a new world and puts it in the address
    page.fill("#field-seed", "pizza")
    page.press("#field-seed", "Enter")
    page.wait_for_url("**seed=pizza**")
    check("seed=pizza" in page.url, "the seed is in the address, to share")
    page.click(f"#controls button:text-is('{STRINGS['control.pause']}')")
    page.wait_for_selector("body[data-playing='false']", state="attached")
