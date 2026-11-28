# Triage

Stage 7. One row per request after the person has used the build: a bug, a change, or a new idea, in the person's own words. Rows are numbered T1, T2 and so on, and each commit that answers one names it ("Fix the timer reset (T4)"). `C4 Verify against hand-computed cases`.

Compare at least one result with a case worked out by hand. **Severity** is *blocks use*, *wrong*, or *wanted*. **Cost** is the agent's estimate. **Disposition** is *done*, *open*, *declined* (with the reason), or *try* (built on a branch and published as a TRY commit that says how to undo it).

| # | Request, in the person's words | Expected | What happened | Severity | Cost | Disposition |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | "please start building until idea 1, founders bet, and the outside observer are ready and deployed to a github pages via sgilson7 github. I want to send my friends the link and let them watch how the cube circle progresses, so there should be a UI portion to let you inspect how the cube circle is doing, or see directly the results of the simulation. the human who opens the page and watches the simulation based on a seed should be able to like pause it and inspect everything down to the person on the initial circle. transactions hsould be inspectable, ratings of which circle / cube / cube-circle etc is doing better than others, etc" | PLAN.md rows 1 to 17 built; the page watches one seed, pauses and steps, zooms from the cube of rings to a person, lists transactions, and ranks rings, cubes, circles and people; published to GitHub Pages under the person's account | Built and published at https://sgilson7.github.io/cube-circles/ (eeafe53); browser check passed against the live address in three engines | wanted | the whole first build | done |
