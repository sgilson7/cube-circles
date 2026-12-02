// The simulation runs here, off the page's thread (R1.4: one worker).
//
// The worker holds the core's session and the play loop. It decides nothing
// about the economy: each message becomes one call to the core's `act`, and
// the timer runs at the milliseconds the core's view names. It waits for
// the page to say it has drawn before stepping again, so a slow page skips
// weeks rather than falling behind.
import init, { Sim } from "./pkg/tool_shim.js?v=bb512ff35126";

let sim = null;
let timer = null;
let ms = 0;
let waiting = false;

function stop() {
  if (timer !== null) clearInterval(timer);
  timer = null;
  ms = 0;
}

function tick() {
  if (!waiting) send(sim.act("tick", ""));
}

function send(text) {
  waiting = true;
  postMessage(text);
  const ui = JSON.parse(text).ok;
  if (ui && ui.playing) {
    if (ms !== ui.tick_ms) {
      stop();
      ms = ui.tick_ms;
      timer = setInterval(tick, ms);
    }
  } else {
    stop();
  }
}

onmessage = async (event) => {
  const m = event.data;
  if (m.name === "open") {
    await init();
    sim = new Sim(m.strings, m.ui, m.glossary);
    send(sim.act("url.read", m.search));
  } else if (m.name === "drawn") {
    waiting = false;
  } else if (sim !== null) {
    send(sim.act(m.name, m.value));
  }
};
