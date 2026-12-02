// The page draws what the core returns and decides nothing.
//
// The core runs in a web worker (worker.js). The core describes the whole
// screen: the controls, the tabs, the map as a list of shapes in whole-number
// coordinates, and the panels with their tables. This file builds the DOM
// and the SVG from that description without knowing what any of it means.
// Every button, row and shape with an action sends its name and value back
// through the worker to the core's one door, `act`.
const here = new URL(import.meta.url);
const worker = new Worker(new URL("worker.js" + here.search, here), { type: "module" });
const NS = "http://www.w3.org/2000/svg";

const el = (id) => document.getElementById(id);
const make = (tag, text) => {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  return node;
};

let hints = [];
let fieldsDrawn = false;

function send(name, value) {
  worker.postMessage({ name, value });
}

function random() {
  return String(crypto.getRandomValues(new Uint32Array(1))[0]);
}

// Anything with an action is a button for the mouse and for the keyboard.
function actionable(node, a, label) {
  node.classList.add("act");
  node.setAttribute("tabindex", "0");
  node.setAttribute("role", "button");
  if (label) node.setAttribute("aria-label", label);
  node.addEventListener("click", () => send(a.name, a.value));
  node.addEventListener("keydown", (e) => {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      send(a.name, a.value);
    }
  });
}

function button(a) {
  const b = make("button", a.label);
  b.type = "button";
  if (a.current) {
    b.classList.add("current");
    b.setAttribute("aria-pressed", "true");
  }
  b.addEventListener("click", () => send(a.name, a.random ? random() : a.value));
  return b;
}

// A label whose text is a glossary term shows the definition on hover.
function mark(node) {
  const hint = hints.find((h) => h.term === node.textContent);
  if (hint) {
    node.dataset.term = hint.term;
    node.title = hint.definition;
  }
}

const ATTRS = {
  line: [["x", "x1"], ["y", "y1"], ["x2", "x2"], ["y2", "y2"]],
  circle: [["x", "cx"], ["y", "cy"], ["r", "r"]],
  rect: [["x", "x"], ["y", "y"], ["w", "width"], ["h", "height"]],
  text: [["x", "x"], ["y", "y"]],
  polyline: [],
};

function figure(f) {
  const box = make("figure");
  const svg = document.createElementNS(NS, "svg");
  svg.setAttribute("viewBox", f.view);
  svg.setAttribute("role", "img");
  svg.setAttribute("aria-label", f.label);
  f.shapes.forEach((s) => {
    const node = document.createElementNS(NS, s.k);
    ATTRS[s.k].forEach(([from, to]) => {
      if (s[from] !== undefined) node.setAttribute(to, s[from]);
    });
    if (s.pts) node.setAttribute("points", s.pts);
    if (s.cls) node.setAttribute("class", s.cls);
    if (s.text) node.textContent = s.text;
    if (s.tip) {
      const title = document.createElementNS(NS, "title");
      title.textContent = s.tip;
      node.append(title);
    }
    if (s.act) actionable(node, s.act, s.tip || s.text);
    svg.append(node);
  });
  box.append(svg);
  box.append(make("figcaption", f.label));
  return box;
}

function table(t) {
  const wrap = make("div");
  wrap.className = "table";
  const tab = make("table");
  const head = make("tr");
  t.cols.forEach((c) => head.append(make("th", c)));
  const thead = make("thead");
  thead.append(head);
  const body = make("tbody");
  t.rows.forEach((r) => {
    const tr = make("tr");
    if (r.cls) tr.className = r.cls;
    r.cells.forEach((c) => tr.append(make("td", c)));
    if (r.act) actionable(tr, r.act, r.cells.join(" "));
    body.append(tr);
  });
  tab.append(thead, body);
  wrap.append(tab);
  if (t.note) wrap.append(make("p", t.note));
  if (t.pager) {
    const nav = make("div");
    nav.className = "pager";
    t.pager.forEach((a) => nav.append(button(a)));
    wrap.append(nav);
  }
  return wrap;
}

function panel(p) {
  const box = make("section");
  box.id = p.id;
  if (p.wide) box.classList.add("wide");
  if (p.heading) box.append(make("h2", p.heading));
  (p.text || []).forEach((t) => box.append(make("p", t)));
  if (p.actions) {
    const row = make("div");
    row.className = "actions";
    p.actions.forEach((a) => row.append(button(a)));
    box.append(row);
  }
  if (p.kv) {
    const dl = make("dl");
    p.kv.forEach(([k, v]) => dl.append(make("dt", k), make("dd", v)));
    box.append(dl);
  }
  if (p.table) box.append(table(p.table));
  if (p.figure) box.append(figure(p.figure));
  return box;
}

function fields(list) {
  const box = el("fields");
  if (!fieldsDrawn) {
    box.replaceChildren(
      ...list.map((f) => {
        const form = make("form");
        form.dataset.name = f.name;
        const id = "field-" + f.name;
        const lab = make("label", f.label);
        lab.htmlFor = id;
        const input = make("input");
        input.id = id;
        input.name = f.name;
        input.autocomplete = "off";
        const go = make("button", f.button);
        go.type = "submit";
        form.append(lab, input, go);
        form.addEventListener("submit", (e) => {
          e.preventDefault();
          send(f.name, input.value);
          input.blur();
        });
        return form;
      }),
    );
    fieldsDrawn = true;
  }
  list.forEach((f) => {
    const input = el("field-" + f.name);
    if (input && document.activeElement !== input && input.value !== f.value) input.value = f.value;
  });
}

function draw(result) {
  if (result.error) {
    el("message").textContent = result.error;
    return;
  }
  const ui = result.ok;
  hints = ui.hints;
  document.title = ui.title;
  el("title").textContent = ui.title;
  el("week").textContent = ui.week_label;
  el("status").textContent = ui.status;
  el("message").textContent = ui.message;
  if (location.search !== ui.query) history.replaceState(null, "", ui.query);
  el("controls").replaceChildren(...ui.controls.map(button));
  fields(ui.fields);
  el("tabs").replaceChildren(...ui.tabs.map(button));
  el("crumbs").replaceChildren(...ui.crumbs.map(button));
  el("map").replaceChildren(...(ui.figure ? [figure(ui.figure)] : []));
  el("panels").replaceChildren(...ui.panels.map(panel));
  document.querySelectorAll("#panels h2, #panels dt, #panels th, #controls button").forEach(mark);
  document.body.dataset.tab = ui.tab;
  document.body.dataset.week = ui.week;
  document.body.dataset.playing = ui.playing;
  document.body.dataset.ready = "true";
  send("drawn", "");
}

async function main() {
  const strings = await (await fetch("data/strings.json?v=bb512ff35126")).text();
  const ui = await (await fetch("data/ui.json?v=bb512ff35126")).text();
  const glossary = await (await fetch("data/glossary.md?v=bb512ff35126")).text();
  worker.onmessage = (e) => draw(JSON.parse(e.data));
  worker.postMessage({ name: "open", strings, ui, glossary, search: location.search });
}

main();
