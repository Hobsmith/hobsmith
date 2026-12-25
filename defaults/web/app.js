"use strict";
// The page of `hobsmith web`. Agents write much of what it shows, so text is only ever set as text.
const $ = (id) => document.getElementById(id);
const KEY = "hobsmith-token:" + location.host;
if (location.hash.length > 1) {
  localStorage.setItem(KEY, location.hash.slice(1));
  history.replaceState(null, "", location.pathname);
}
let last = "";      // the state drawn last, to redraw only on a change
let timer = null;
const drafts = {};  // what is being typed, kept over a redraw

function el(tag, cls, text, ...kids) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text != null) e.textContent = text;
  e.append(...kids);
  return e;
}

function button(text, cls, act) {
  const b = el("button", cls, text);
  b.type = "button";
  b.addEventListener("click", act);
  return b;
}

async function call(path, body) {
  const r = await fetch(path, {
    method: body ? "POST" : "GET",
    headers: { "X-Hobsmith-Token": localStorage.getItem(KEY) || "", ...(body ? { "Content-Type": "application/json" } : {}) },
    body: body ? JSON.stringify(body) : undefined,
  });
  if (r.status === 401) { showLogin(); throw new Error("The token is missing or wrong."); }
  const v = await r.json();
  if (!r.ok) throw new Error(v.text || v.error || "It did not work.");
  return v;
}

function notice(text, bad) {
  $("notice").textContent = text;
  $("notice").className = bad ? "bad" : "";
  $("notice").hidden = !text;
}

function showLogin() {
  clearTimeout(timer);
  $("login").hidden = false;
  $("main").hidden = true;
  $("pause").hidden = true;
  $("bigger").hidden = true;
  $("driver").textContent = "Not signed in";
  $("hob").dataset.mood = "asleep";
}

function confirmed(text, yes) {
  $("a-text").textContent = text;
  $("a-yes").textContent = yes;
  $("ask").returnValue = "no";
  $("ask").showModal();
  return new Promise((done) => $("ask").addEventListener("close", () => done($("ask").returnValue === "yes"), { once: true }));
}

async function decide(body, card, key) {
  card.querySelectorAll("button, textarea").forEach((b) => (b.disabled = true));
  notice("Working…");
  try {
    notice((await call("/api/decide", body)).text);
    delete drafts[key];
    last = "";
  } catch (e) {
    notice(e.message, true);
    card.querySelectorAll("button, textarea").forEach((b) => (b.disabled = false));
  }
  refresh();
}

function longText(text) {
  const p = el("div", "text short", text);
  const more = button("Show all", "plain", () => {
    more.textContent = p.classList.toggle("short") ? "Show all" : "Show less";
  });
  requestAnimationFrame(() => { more.hidden = p.scrollHeight <= p.clientHeight + 2; });
  return [p, more];
}

function typed(key, label, start) {
  const t = el("textarea");
  t.setAttribute("aria-label", label);
  t.placeholder = label;
  t.value = drafts[key] ?? start ?? "";
  t.addEventListener("input", () => (drafts[key] = t.value));
  return t;
}

async function details(id) {
  try {
    const v = await call("/api/item/" + encodeURIComponent(id));
    $("d-title").textContent = id + "  " + (v.name || "");
    $("d-text").textContent = v.text;
    $("d-diff").replaceChildren(...(v.diff || "").split("\n").map((l) => el("span", /^\+(?!\+\+)/.test(l) ? "add" : /^-(?!--)/.test(l) ? "cut" : "", l || " ")));
    $("d-diff").hidden = !v.diff;
    $("detail").showModal();
  } catch (e) { notice(e.message, true); }
}

// The workflow of an item as a flow chart: the way from start to end, the ways back on the left, what was done
// aside on the right. Drawn for the width there is, so that its text stays readable on a phone.
const SVG = "http://www.w3.org/2000/svg";
const ANSWERS = { fail: "failed", revise: "changes needed", weak: "faults missed", unfinished: "out of time", incomplete: "answer incomplete", failed: "broke off", breach: "outside its scope", limit: "too many tries", owner: "a person decides", refused: "refused", conflict: "conflict" };

function shape(tag, attributes, text) {
  const e = document.createElementNS(SVG, tag);
  for (const [k, v] of Object.entries(attributes)) e.setAttribute(k, v);
  if (text != null) e.textContent = text;
  return e;
}

function fit(text, room) { const n = Math.floor(room / 6.4); return text.length > n ? text.slice(0, Math.max(1, n - 1)) + "…" : text; }

// The label under a step has the left half of the gap; a long one may go on where no arrow stands.
const e_fit = (text, w) => fit(text, w / 2 - 14);

function flowchart(f, width) {
  const main = f.nodes.filter((n) => n.main);
  const row = new Map(main.map((n, i) => [n.name, i]));
  // Aside: only what was entered, or is entered now.
  const aside = f.nodes.filter((n) => !n.main && (n.state === "now" || n.visits > 0));
  const wide = width >= 620 && aside.length > 0;
  const back = f.edges.filter((e) => row.has(e.from) && row.has(e.to) && row.get(e.to) < row.get(e.from));
  // The ways back to one step share a line; a step that was simply gone on with has a word and no line.
  const targets = [...new Set(back.map((e) => e.to))];
  const H = 52, GAP = 40, X = 14 + 16 * Math.max(1, targets.length), W = Math.min(420, width - X - 4 - (wide ? 190 : 0)), top = 6;
  const y = (i) => top + i * (H + GAP);
  const s = shape("svg", { width, class: "chart", role: "img" });
  const id = "arrow" + Math.random().toString(36).slice(2, 8);
  const marker = (name, cls) => { const m = shape("marker", { id: id + name, viewBox: "0 0 8 8", refX: 7, refY: 4, markerWidth: 7, markerHeight: 7, orient: "auto-start-reverse", markerUnits: "userSpaceOnUse" }); m.append(shape("path", { d: "M0 0L8 4L0 8z", class: cls })); return m; };
  const defs = shape("defs", {});
  defs.append(marker("a", "tip"), marker("b", "tip walked"));
  s.append(defs);
  const line = (d, walked) => s.append(shape("path", { d, class: "line" + (walked ? " walked" : ""), "marker-end": "url(#" + id + (walked ? "b" : "a") + ")" }));
  main.slice(1).forEach((n, i) => {
    const e = f.edges.find((e) => e.from === main[i].name && e.to === n.name);
    line("M" + (X + W / 2) + " " + (y(i) + H) + "V" + (y(i + 1) - 2), e && e.count);
  });
  // What was not walked first, so that the walked line lies on top.
  [...back].sort((a, b) => (a.count > 0) - (b.count > 0)).forEach((e) => {
    const x = X - 16 - 16 * targets.indexOf(e.to);
    line("M" + X + " " + (y(row.get(e.from)) + H / 2) + "H" + x + "V" + (y(row.get(e.to)) + H / 2) + "H" + (X - 2), e.count);
  });
  main.forEach((n, i) => {
    const said = f.edges.filter((e) => e.from === n.name && (e.to === n.name ? e.count : back.includes(e))).map((e) => {
      const word = e.count ? ANSWERS[e.verdict] || e.verdict : ANSWERS[e.on.find((v) => v === "revise" || v === "fail" || v === "weak") || e.on[0]] || e.on[0];
      return { count: e.count, text: "↩ " + (e.say || (e.count ? word : "if " + word)) + (e.count > 1 ? " ×" + e.count : "") };
    });
    said.sort((a, b) => b.count - a.count).slice(0, 2).forEach((l, k) => s.append(shape("text", { x: X + 12, y: y(i) + H + 14 + 13 * k, class: "label" + (l.count ? " walked" : "") }, i === main.length - 1 ? fit(l.text, W - 16) : e_fit(l.text, W))));
  });
  const box = (n, x, yy, w) => {
    const g = shape("g", { class: "step " + n.state });
    const t = shape("title", {}, n.title + ": " + n.detail);
    g.append(t, shape("rect", { x, y: yy, width: w, height: H, rx: 9 }));
    const before = n.visits ? (n.visits > 1 || !n.good ? n.visits + "× " : "✓ ") + (n.minutes ? n.minutes + " min" : "") : "";
    const mark = n.mark != null ? n.mark : n.state === "now" ? "now" : n.state === "next" ? "next" : before;
    g.append(shape("text", { x: x + 12, y: yy + 22, class: "name" }, fit(n.title, w - 90)), shape("text", { x: x + 12, y: yy + 40, class: "more" }, fit(n.detail, w - 20)), shape("text", { x: x + w - 12, y: yy + 22, class: "mark", "text-anchor": "end" }, mark));
    s.append(g);
  };
  main.forEach((n, i) => box(n, X, y(i), W));
  let rows = main.length;
  const used = new Set();
  aside.forEach((n) => {
    if (wide) {
      const e = f.edges.find((e) => e.to === n.name && e.count && row.has(e.from));
      let r = e ? row.get(e.from) : 0;
      while (used.has(r)) r++;
      used.add(r);
      rows = Math.max(rows, r + 1);
      if (e) line("M" + (X + W) + " " + (y(row.get(e.from)) + H / 2) + "H" + (X + W + 14) + "V" + (y(r) + H / 2) + "H" + (X + W + 26), true);
      box(n, X + W + 28, y(r), Math.min(230, width - X - W - 32));
    } else {
      box(n, X, y(rows), W);
      rows++;
    }
  });
  // The labels under the last step need room too.
  s.setAttribute("height", y(rows) - GAP + 6 + (rows === main.length && back.some((e) => e.from === main[main.length - 1].name) ? 28 : 0));
  const at = f.nodes.find((n) => n.state === "now"), then = f.nodes.find((n) => n.state === "next" && n.main);
  s.setAttribute("aria-label", (at ? "Now: " + at.title + (row.has(at.name) ? ", step " + (row.get(at.name) + 1) + " of " + main.length : "") : "It has ended") + (then ? ". Next: " + then.title : "") + ". The steps: " + main.map((n) => n.title).join(", ") + ".");
  return s;
}

// The open work from top to bottom, with a line from each item to those that wait for it.
function workchart(r, width) {
  const row = new Map(r.items.map((n, i) => [n.id, i]));
  const waited = r.items.filter((n) => r.items.some((m) => m.after.includes(n.id)));
  // A line for each item that something waits for; two may share a lane when one ends before the other begins.
  const lanes = [], lane = new Map();
  for (const n of waited) {
    const last = Math.max(...r.items.filter((m) => m.after.includes(n.id)).map((m) => row.get(m.id)));
    let l = lanes.findIndex((end) => end < row.get(n.id));
    if (l < 0) l = lanes.push(0) - 1;
    lanes[l] = last;
    lane.set(n.id, l);
  }
  const X = 12 + 14 * lanes.length, W = Math.min(720, width - X - 4), two = W < 460, H = two ? 64 : 46, GAP = 10, y = (i) => 4 + i * (H + GAP);
  const s = shape("svg", { width, height: y(r.items.length + 1) - GAP + 4, class: "chart", role: "img" });
  const id = "arrow" + Math.random().toString(36).slice(2, 8);
  const m = shape("marker", { id, viewBox: "0 0 8 8", refX: 7, refY: 4, markerWidth: 7, markerHeight: 7, orient: "auto", markerUnits: "userSpaceOnUse" });
  m.append(shape("path", { d: "M0 0L8 4L0 8z", class: "tip walked" }));
  const defs = shape("defs", {});
  defs.append(m);
  s.append(defs);
  for (const n of waited) {
    const x = X - 12 - 14 * lane.get(n.id), from = y(row.get(n.id)) + H / 2 + 6;
    for (const to of r.items.filter((m) => m.after.includes(n.id))) s.append(shape("path", { d: "M" + X + " " + from + "H" + x + "V" + (y(row.get(to.id)) + H / 2 - 6) + "H" + (X - 2), class: "line walked", "marker-end": "url(#" + id + ")" }));
  }
  // In a narrow box a title may take a second line, which has the whole width.
  const title = (name, room, whole) => {
    const first = fit(name, room);
    if (!two || first === name) return [first];
    const cut = name.slice(0, first.length - 1), at = cut.lastIndexOf(" ") > 8 ? cut.lastIndexOf(" ") : cut.length;
    return [name.slice(0, at), fit(name.slice(at).trim(), whole * 0.86)];
  };
  const box = (i, cls, name, more, mark, act) => {
    const g = shape("g", { class: "step " + cls });
    g.append(shape("title", {}, name), shape("rect", { x: X, y: y(i), width: W, height: H, rx: 8 }), ...title(name, (W - 24 - (mark ? mark.length * 7 + 12 : 0)) * 0.86, W - 24).map((l, k) => shape("text", { x: X + 12, y: y(i) + 19 + 17 * k, class: "name" }, l)), shape("text", { x: X + 12, y: y(i) + H - 10, class: "more" }, fit(more, W - 24)), shape("text", { x: X + W - 12, y: y(i) + 19, class: "mark", "text-anchor": "end" }, mark));
    if (act) { g.setAttribute("tabindex", "0"); g.setAttribute("role", "button"); g.classList.add("opens"); g.addEventListener("click", act); g.addEventListener("keydown", (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); act(); } }); }
    s.append(g);
  };
  const WORD = { now: "now", next: "next", ready: "ready", waits: "waits" };
  r.items.forEach((n, i) => box(i, { ready: "ready", waits: "later" }[n.state] || n.state, n.name, n.id + " · " + n.kind + (n.priority ? " · " + n.priority : "") + (n.after.length ? " · after " + n.after.join(", ") : ""), WORD[n.state], () => (n.state === "now" ? watch(n.id, n.name) : details(n.id))));
  box(r.items.length, "later", "The planner looks for the next steps", r.goals.map((g) => g.name).join("; ") || "no open goal", "then");
  s.setAttribute("aria-label", r.done.length + " items are done and " + r.items.length + " are open. " + r.items.map((n) => n.name + ": " + n.state + (n.after.length ? ", after " + n.after.join(", ") : "")).join(". "));
  return s;
}

// The technical view: every step of the workflow with what it may answer, as a circuit. The main way runs down;
// a diamond is a decision, with a way back on the left and the exceptions on the right.
let tech = null;  // {id, timer, drawn}

function techchart(f) {
  const main = f.nodes.filter((n) => n.main), row = new Map(main.map((n, i) => [n.name, i])), by = new Map(f.nodes.map((n) => [n.name, n]));
  // Aside in columns: what a step of the main way leads to, then what that leads to.
  const rank = new Map(main.map((n) => [n.name, 0]));
  for (let r = 1, more = true; more; r++) {
    more = false;
    for (const e of f.edges) if (rank.get(e.from) === r - 1 && !rank.has(e.to)) { rank.set(e.to, r); more = true; }
  }
  const NW = 262, NH = 70, DH = 40, STEP = NH + DH + 58, LEFT = 128, X0 = LEFT, SW = 176, SH = 48, C1 = X0 + NW + 196, COL = SW + 150;
  const y0 = (i) => 10 + i * STEP, yd = (i) => y0(i) + NH + 26 + DH / 2, cx = X0 + NW / 2;
  const aside = f.nodes.filter((n) => !n.main && rank.has(n.name));
  const pos = new Map(), columns = new Map();
  aside.forEach((n) => { const r = Math.min(rank.get(n.name), 2); if (!columns.has(r)) columns.set(r, []); columns.get(r).push(n); });
  // Each stands by the first step that leads to it, below those before it.
  for (const [r, list] of [...columns].sort((a, b) => a[0] - b[0])) {
    const from = (n) => { const s = f.edges.filter((e) => e.to === n.name && (r === 1 ? row.has(e.from) : pos.has(e.from))).map((e) => (r === 1 ? yd(row.get(e.from)) : pos.get(e.from)[1])); return s.length ? Math.min(...s) : 0; };
    let y = 0;
    list.map((n) => [from(n), n]).sort((a, b) => a[0] - b[0]).forEach(([want, n]) => { y = Math.max(y, want - SH / 2, 10); pos.set(n.name, [C1 + (r - 1) * COL, y]); y += SH + 26; });
  }
  const width = C1 + Math.max(0, columns.size - 1) * COL + SW + 140, height = Math.max(y0(main.length - 1) + NH + 16, ...[...pos.values()].map(([, y]) => y + SH + 20));
  const s = shape("svg", { width, height, viewBox: "0 0 " + width + " " + height, class: "circuit", role: "img" }), lines = shape("g", {}), marks = shape("g", {});
  const at = f.nodes.find((n) => n.state === "now");
  const wire = (d, cls) => lines.append(shape("path", { d, class: "wire " + (cls || "") }));
  const text = (x, y, t, cls, a) => marks.append(shape("text", { x, y, class: cls || "", "text-anchor": a || "start" }, t));
  const last = f.trace.length ? f.trace[f.trace.length - 1] : null;
  const live = (e) => (at && last && last.node === e.from && last.to === e.to ? " live" : "") + (e.count ? " walked" : "");
  const said = (e) => (e.on.length > 2 ? e.on.slice(0, 2).join("|") + "|…" : e.on.join("|")) + (e.count ? " ×" + e.count : "");
  // One lane for each target aside, so that wires to the same place run together.
  const lane = new Map([...pos.keys()].map((n, i) => [n, i]));
  main.forEach((n, i) => {
    const out = f.edges.filter((e) => e.from === n.name), on = main[i + 1] && out.find((e) => e.to === main[i + 1].name);
    const back = out.filter((e) => row.has(e.to) && row.get(e.to) <= i), side = out.filter((e) => pos.has(e.to)), decides = back.length + side.length > 0;
    if (on && !decides) wire("M" + cx + " " + (y0(i) + NH) + "V" + y0(i + 1), live(on));
    if (!decides) return;
    const y = yd(i), hw = 74;
    wire("M" + cx + " " + (y0(i) + NH) + "V" + (y - DH / 2), n.visits ? "walked" : "");
    if (on) { wire("M" + cx + " " + (y + DH / 2) + "V" + y0(i + 1), live(on)); text(cx + 8, y + DH / 2 + 15, said(on), "say" + (on.count ? " hot" : "")); }
    marks.append(shape("path", { d: "M" + (cx - hw) + " " + y + "L" + cx + " " + (y - DH / 2) + "L" + (cx + hw) + " " + y + "L" + cx + " " + (y + DH / 2) + "z", class: "diamond" + (n.verdict ? (n.good ? " ok" : " no") : "") }));
    text(cx, y + 4, n.verdict || "?", "answer", "middle");
    back.forEach((e, k) => {
      const x = LEFT - 18 - (i % 5) * 9 - k * 5, yy = y + (k - (back.length - 1) / 2) * 13, self = e.to === n.name, ty = y0(row.get(e.to)) + (self ? NH - 14 : 22 + (i % 5) * 6);
      wire("M" + (cx - hw + Math.abs(yy - y) * 3.6) + " " + yy + "H" + x + "V" + ty + "H" + (X0 - 1), live(e) + (e.count ? " retry" : ""));
      text(cx - hw - 6, yy - 4, said(e), "say" + (e.count ? " bad" : ""), "end");
    });
    side.forEach((e, k) => {
      const [tx, ty] = pos.get(e.to), yy = y + (k - (side.length - 1) / 2) * 15, px = cx + hw + 12, lx = C1 - 14 - (lane.get(e.to) % 7) * 9, label = said(e), ex = px + label.length * 6.1 + 6;
      wire("M" + (cx + hw - Math.min(hw, Math.abs(yy - y) * 3.6)) + " " + yy + "H" + (px - 3), live(e));
      text(px, yy + 4, label, "say" + (e.count ? " bad" : ""));
      wire("M" + ex + " " + yy + "H" + Math.max(ex, lx) + "V" + (ty + SH / 2) + "H" + (tx - 1), live(e));
    });
  });
  const TAG = { agent: "AGENT", all: "CHECKS", any: "CHECKS", command: "SCRIPT", action: "SYSTEM", person: "HUMAN" };
  const box = (n, x, y, w, h) => {
    const g = shape("g", { class: "unit " + n.state + " " + n.sort });
    g.append(shape("title", {}, n.title + ": " + n.detail), shape("rect", { x, y, width: w, height: h, rx: 3 }));
    const put = (dx, dy, t, cls, a) => g.append(shape("text", { x: x + dx, y: y + dy, class: cls, "text-anchor": a || "start" }, t));
    const cut = (t, room) => (t.length > room / 6.1 ? t.slice(0, Math.floor(room / 6.1) - 1) + "…" : t);
    put(10, 17, n.name.toUpperCase(), "unitname");
    put(w - 10, 17, n.state === "now" ? "● LIVE" : TAG[n.sort] || "", "tag", "end");
    if (n.sort === "agent") put(10, 34, cut((n.role || "") + " @ " + (n.model || "").split("/").pop(), w - 20), "dim");
    else if (n.checks && n.checks.length) {
      n.checks.forEach((c, i) => { const d = shape("rect", { x: x + 10 + i * 15, y: y + 26, width: 10, height: 10, rx: 1, class: "led " + ({ pass: "ok", fail: "no", skipped: "off" }[c.verdict] || "off") }); d.append(shape("title", {}, c.name + ": " + (c.verdict || "not run"))); g.append(d); });
      put(18 + n.checks.length * 15, 35, n.checks.filter((c) => c.verdict === "fail").map((c) => c.name).join(" ") || n.checks.length + " checks", "dim");
    } else put(10, 34, cut(n.detail, w - 20), "dim");
    if (h > 60) {
      if (n.limit) {
        const most = n.limit.visits, used = Math.min(n.try, most);
        for (let i = 0; i < most; i++) g.append(shape("rect", { x: x + 10 + i * 12, y: y + h - 19, width: 8, height: 8, class: "pip" + (i < used ? " used" : "") }));
        put(16 + most * 12, h - 11, "try " + n.try + " of " + most, "dim");
      } else if (n.visits) put(10, h - 11, "ran ×" + n.visits, "dim");
      if (n.minutes) put(w - 10, h - 11, n.minutes + " min", "dim", "end");
    } else if (n.visits) put(w - 10, h - 9, "×" + n.visits, "tag", "end");
    marks.append(g);
  };
  main.forEach((n, i) => box(n, X0, y0(i), NW, NH));
  aside.forEach((n) => {
    const [x, y] = pos.get(n.name);
    box(n, x, y, SW, SH);
    // Where it leads: a wire to the next column, a word for a way back.
    f.edges.filter((e) => e.from === n.name).forEach((e, k) => {
      const yy = y + 12 + k * 12, there = pos.get(e.to), far = there && there[0] > x;
      if (far) { const lx = there[0] - 12 - (lane.get(e.to) % 6) * 9; const lab = said(e), lx0 = x + SW + 10 + lab.length * 5.8; wire("M" + Math.min(lx0, lx) + " " + yy + "H" + lx + "V" + (there[1] + SH / 2) + "H" + (there[0] - 1), live(e)); text(x + SW + 6, yy + 3, lab, "say small" + (e.count ? " bad" : "")); }
      else text(x + SW + 6, yy + 3, said(e) + " ▸ " + e.to, "say small" + (e.count ? " hot" : ""));
    });
  });
  s.append(lines, marks);
  s.setAttribute("aria-label", main.map((n) => n.title + (n.state === "now" ? ", now" : "") + (n.verdict ? ", last answered " + n.verdict : "")).join("; "));
  return s;
}

function techsession(f) {
  const s = f.sessions[f.sessions.length - 1];
  if (!s) return [];
  const node = f.nodes.find((n) => n.role === s.role), most = (node && node.hand_over_at) || 0, open = !s.exit, n = (v) => (v || 0).toLocaleString();
  const cell = (k, v) => el("div", "cell", null, el("span", "", k), el("b", "", v));
  const out = [cell(open ? "agent" : "last agent", s.role + " #" + s.attempt), cell("model", (s.model || "").split("/").pop()), cell("context", n(s.context) + (most ? " / " + n(most) : "")), cell("written", n(s.out) + " tokens"), cell("tools", n(s.tools)), cell("handovers", n(s.handovers)), cell("state", open ? "running" : s.exit)];
  const bar = el("div", "meter"), fill = document.createElement("meter");
  fill.min = 0; fill.max = most || 262144; fill.value = s.context; fill.high = fill.max * 0.85; fill.setAttribute("aria-label", "Context in use");
  bar.append(fill);
  return [el("div", "cells", null, ...out), bar, el("p", "last", "> " + (s.last || "…"))];
}

function took(ms) { return ms == null ? "" : ms < 60000 ? Math.max(1, Math.round(ms / 1000)) + " s" : Math.round(ms / 60000) + " min"; }

async function techpoll() {
  const mine = tech;
  if (!mine) return;
  clearTimeout(mine.timer);
  if (!document.hidden) try {
    const f = await call("/api/tech/" + encodeURIComponent(mine.id)), text = JSON.stringify(f);
    if (tech !== mine) return;
    const at = f.nodes.find((n) => n.state === "now");
    $("t-state").textContent = mine.id + " · kind " + f.kind + " · " + (at ? "at " + at.name : "ended") + " · " + f.trace.length + " decisions · " + f.sessions.length + " sessions";
    if (text !== mine.drawn) {
      mine.drawn = text;
      $("t-session").replaceChildren(...techsession(f));
      $("t-graph").replaceChildren(techchart(f));
      let run = 0;
      $("t-rows").replaceChildren(...[...f.trace].reverse().map((d) => {
        const good = ["done", "pass", "accept", "passed", "approved"].includes(d.verdict), tr = el("tr", d.run !== run && run ? "newrun" : "");
        run = d.run;
        tr.append(el("td", "", (d.time || "").slice(5, 16)), el("td", "", d.node || "run " + d.run), el("td", "", d.try ? "#" + d.try : ""), el("td", good ? "ok" : "no", d.verdict || ""), el("td", "", d.to ? "→ " + d.to : ""), el("td", "", took(d.ms)), el("td", "why", d.reason || ""));
        return tr;
      }));
    }
  } catch (e) { if (tech === mine) $("t-state").textContent = e.message; }
  if (tech === mine) mine.timer = setTimeout(techpoll, 2500);
}

function technical(id, name) {
  tech = { id, timer: null, drawn: "" };
  $("t-title").textContent = name || id;
  $("t-state").textContent = "Loading…";
  for (const b of ["t-session", "t-graph", "t-rows"]) $(b).replaceChildren();
  $("tech").showModal();
  techpoll();
}

// The loop around the items. Wide: a ring. Narrow: from top to bottom, with the ways back on the left.
function loopchart(o, width) {
  const again = o.open ? "when none of the " + o.open + " is open" : "nothing is open";
  const has = (n) => o.nodes.some((x) => x.name === n), end = has("test") ? "test" : "merge";
  const nodes = o.nodes.map((n) => ({ ...n, mark: n.state === "now" ? "now" : "" }));
  if (width < 640) {
    const edges = nodes.slice(1).map((n, i) => ({ from: nodes[i].name, to: n.name, on: ["done"], count: 1 }));
    edges.push({ from: end, to: "plan", on: ["x"], count: 0, say: again });
    if (o.gaps) edges.push({ from: end, to: "work", on: ["x"], count: 0, say: "if tests are missing or fail" });
    return flowchart({ nodes, edges }, width);
  }
  const W = Math.min(226, (width - 76) / 3), H = 56, GX = 34, top = 8, low = top + H + 74, s = shape("svg", { width, height: low + H + 10, class: "chart", role: "img" });
  const id = "arrow" + Math.random().toString(36).slice(2, 8), m = shape("marker", { id, viewBox: "0 0 8 8", refX: 7, refY: 4, markerWidth: 8, markerHeight: 8, orient: "auto", markerUnits: "userSpaceOnUse" }), defs = shape("defs", {});
  m.append(shape("path", { d: "M0 0L8 4L0 8z", class: "tip walked" }));
  defs.append(m);
  s.append(defs);
  // Along the top to the work, down to the merge, and back along the bottom.
  const up = nodes.filter((n) => ["plan", "review", "work"].includes(n.name)), down = nodes.filter((n) => ["merge", "test"].includes(n.name));
  const at = new Map(), right = 4 + (up.length - 1) * (W + GX);
  up.forEach((n, i) => at.set(n.name, [4 + i * (W + GX), top]));
  down.forEach((n, i) => at.set(n.name, [right - i * (W + GX), low]));
  const line = (d) => s.append(shape("path", { d, class: "line walked", "marker-end": "url(#" + id + ")" }));
  const say = (x, y, t, a) => s.append(shape("text", { x, y, class: "label said", "text-anchor": a || "start" }, t));
  up.slice(1).forEach((n) => { const [x, y] = at.get(n.name); line("M" + (x - GX) + " " + (y + H / 2) + "H" + (x - 2)); });
  const [wx, wy] = at.get("work"), [ex, ey] = at.get(end), [px, py] = at.get("plan");
  line("M" + (wx + W * 0.7) + " " + (wy + H) + "V" + (low - 2));
  if (end === "test") { const [mx] = at.get("merge"); line("M" + mx + " " + (low + H / 2) + "H" + (mx - GX + 2)); }
  // When all is done, back to the plan; what is missing goes to the work at once.
  line("M" + ex + " " + (ey + H / 2) + "H" + (px + W * 0.4) + "V" + (py + H + 2));
  say(px + W * 0.4 + 8, ey - 26, again);
  if (o.gaps) { const x = ex + W * 0.75, y = low - 30; line("M" + x + " " + ey + "V" + y + "H" + (wx + W * 0.25) + "V" + (wy + H + 2)); say(Math.min(x, wx + W * 0.25) + 6, y - 5, "missing or failing tests"); }
  for (const n of nodes) {
    const [x, y] = at.get(n.name), g = shape("g", { class: "step " + (n.state === "now" ? "now" : "ready") });
    g.append(shape("title", {}, n.title + ": " + n.detail), shape("rect", { x, y, width: W, height: H, rx: 9 }), shape("text", { x: x + 12, y: y + 23, class: "name" }, n.title), shape("text", { x: x + 12, y: y + 42, class: "more" }, fit(n.detail, W - 16)), shape("text", { x: x + W - 10, y: y + 23, class: "mark", "text-anchor": "end" }, n.mark));
    s.append(g);
  }
  s.setAttribute("aria-label", "A loop: " + nodes.map((n) => n.title + " (" + n.detail + (n.mark ? ", now" : "") + ")").join(", then ") + ", and back to the plan " + again + ".");
  return s;
}

async function road() {
  try {
    const r = await call("/api/road");
    const o = r.loop;
    $("r-outer").hidden = !o;
    if (o) {
      $("r-goal").textContent = o.goal;
      $("r-from").textContent = o.from.length ? "The open items came from: " + o.from.map((f) => f.from + " (" + f.open + ")").join(", ") + "." : "";
      $("r-feeds").replaceChildren(...o.feeds.map((f) => el("li", "", null, el("div", "", null, el("h3", "", f.title), el("div", "note", f.what)), el("span", "note", f.when))));
    }
    $("r-past").hidden = !r.done.length;
    $("r-count").textContent = r.done.length + (r.done.length === 1 ? " item" : " items") + " done";
    $("r-done").replaceChildren(...r.done.map((n) => el("li", "", null, el("div", "", null, el("h3", "", n.name), el("div", "note", n.id)), button("How it went", "", () => watch(n.id, n.name)))));
    $("road").showModal();
    putFlow($("r-work"), r, workchart);
    if (o) putFlow($("r-loop"), o, loopchart);
  } catch (e) { notice(e.message, true); }
}

function putFlow(box, f, chart = flowchart) {
  const paint = () => { const w = Math.floor(box.clientWidth); if (w > 0 && w !== box.drawn) { box.drawn = w; box.replaceChildren(chart(f, w)); } };
  box.drawn = 0;
  requestAnimationFrame(paint);
  if (box.watching) box.watching.disconnect();
  box.watching = new ResizeObserver(paint);
  box.watching.observe(box);
}

// What the agents say and do on one item. It only reads; a poll brings what is new.
let live = null;  // {id, last, part, timer}
const VERBS = { shell: "runs", bash: "runs", execute: "runs", read: "reads", view: "reads", write: "writes", create: "writes", edit: "changes", grep: "searches", glob: "searches" };
const EXITS = { finished: "finished", limit_reached: "ran out of time", blocked: "is blocked", failed: "failed" };

function atEnd() { const b = $("l-log"); return b.scrollHeight - b.scrollTop - b.clientHeight < 60; }

function entry(e) {
  const time = el("time", "", (e.time || "").slice(11, 16));
  if (e.type === "agent" && e.what === "text") return el("div", "said", null, time, el("p", "", e.text || e.summary));
  if (e.type === "agent" && e.what === "tool") {
    const bad = e.status === "error";
    return el("div", "did" + (bad ? " bad" : ""), null, time, el("p", "", null, el("b", "", (VERBS[(e.tool || "").toLowerCase()] || e.tool || "uses a tool") + (bad ? " (failed)" : "")), " ", el("code", "", (e.target || "").replace(/^cd \S+ && /, ""))));
  }
  if (e.type === "agent" && e.what === "turn") {
    const t = e.tokens || {};
    return el("div", "tokens", null, time, el("p", "", [[t.output, "out"], [t.input, "in"], [t.cache_read, "cached"]].filter(([n]) => n != null).map(([n, w]) => n.toLocaleString() + " " + w).join(", ")));
  }
  const note = (text, cls) => el("div", "event " + (cls || ""), null, time, el("p", "", text));
  if (e.type === "handover") return el("div", "said", null, time, el("p", "", "Handed over to a fresh session at " + (e.tokens || 0).toLocaleString() + " tokens:\n" + (e.text || "")));
  if (e.type === "check") return note("Check " + e.check + ": " + e.verdict, e.verdict === "fail" ? "bad" : e.verdict === "pass" ? "good" : "");
  if (e.type === "review") return note("The review says: " + ({ pass: "pass", revise: "changes are needed", owner: "a person has to decide" }[e.verdict] || e.verdict), e.verdict === "pass" ? "good" : "bad");
  if (e.type === "attempt_end") return note("This session " + (EXITS[e.exit] || "ended: " + e.exit), e.exit === "finished" ? "" : "bad");
  if (e.type === "item_start") return note("A run starts");
  if (e.type === "item_end") return note("The run ends: " + (WORDS[e.outcome] || e.outcome) + (e.reason ? ". " + e.reason : ""));
  return null;
}

function add(events) {
  const box = $("l-log");
  for (const e of events) {
    if (e.type === "attempt_start") {
      // A new session: the ones before it fold away.
      box.querySelectorAll("details").forEach((d) => (d.open = false));
      live.part = el("details", "", null, el("summary", "", (e.role || "agent") + ", session " + e.attempt + (e.time ? " · " + e.time.slice(0, 16) : "")));
      live.part.open = true;
      box.append(live.part);
      continue;
    }
    const line = entry(e);
    if (!line) continue;
    const inside = live.part && (e.type === "agent" || e.type === "attempt_end" || e.type === "handover");
    (inside ? live.part : box).append(line);
    if (e.type === "attempt_end") live.part = null;
  }
}

async function follow() {
  const mine = live;
  if (!mine) return;
  clearTimeout(mine.timer);
  if (!document.hidden) {
    try {
      const v = await call("/api/log/" + encodeURIComponent(mine.id) + "/" + mine.last);
      if (live !== mine) return;
      const stay = atEnd(), start = mine.last === 0;
      if (v.cut) $("l-log").append(el("p", "empty", "The first " + v.cut + " entries are not shown."));
      add(v.events);
      mine.last = v.last;
      $("l-state").textContent = !$("l-log").children.length ? "Nothing is recorded for this item yet." : mine.running() ? "Running; new entries appear by themselves" : "Not running now";
      if (start || stay) $("l-log").scrollTop = $("l-log").scrollHeight;
    } catch (e) {
      if (live !== mine) return;
      if ($("login").hidden === false) { $("live").close(); return; }
      $("l-state").textContent = "No connection to Hobsmith; trying again";
    }
  }
  mine.timer = setTimeout(follow, 2000);
}

function watch(id, name) {
  live = { id, last: 0, part: null, timer: null, running: () => last && JSON.parse(last).running.some((r) => r.item === id) };
  $("l-title").textContent = name || id;
  $("l-state").textContent = "Loading…";
  $("l-log").replaceChildren();
  $("l-way").hidden = true;
  $("live").showModal();
  follow();
  const mine = live;
  call("/api/flow/" + encodeURIComponent(id)).then((f) => { if (live === mine) { $("l-way").hidden = false; putFlow($("l-flow"), f); } }).catch(() => {});
}

// Something a plugin would do outside: all of it is shown before anyone allows it.
function deed(d) {
  const key = "deed" + d.id, c = el("div", "card needs"), t = typed(key, "Why not? (only to refuse it)");
  c.append(el("h3", "", "May this be done?"), el("div", "id", d.action.replace(/^plugin:/, "") + " · for " + d.task));
  if (d.note) c.append(el("p", "", d.note));
  const l = el("dl", "deed");
  for (const [k, v] of d.fields) l.append(el("dt", "", k), el("dd", "", v));
  c.append(l, t, el("div", "actions", null, button("Allow", "main", () => decide({ do: "allow", deed: d.id }, c, key)), button("Refuse", "", () => decide({ do: "refuse", deed: d.id, text: t.value }, c, key))));
  return c;
}

function question(q) {
  const key = q.item + "#" + q.id;
  const c = el("div", "card needs");
  const t = typed(key, "Your answer", q.recommended);
  c.append(el("h3", "", "Question on " + q.item), el("p", "id", q.name || ""), ...longText(q.text), t);
  c.append(el("div", "actions", null, button("Answer", "main", () => decide({ do: "answer", item: q.item, question: q.id, text: t.value }, c, key)), button("Show the item", "", () => details(q.item))));
  return c;
}

function held(h) {
  const key = h.item + "/back";
  const c = el("div", "card needs");
  const t = typed(key, "What should change? (only to send it back)");
  c.append(el("h3", "", "Result to decide: " + (h.name || h.item)), el("p", "id", h.item + (h.stat ? " · " + h.stat : "")), ...longText(h.message), t);
  c.append(el("div", "actions", null,
    button("Accept and merge", "main", async () => { if (await confirmed("Merge the result of " + h.item + " and mark it done?", "Accept and merge")) decide({ do: "accept", item: h.item }, c, key); }),
    button("Send back", "", () => (t.value.trim() ? decide({ do: "send-back", item: h.item, text: t.value }, c, key) : (notice("Write what should change first.", true), t.focus()))),
    button("Show the changes", "", () => details(h.item)),
    button("How it was made", "", () => watch(h.item, h.name))));
  return c;
}

function running(r) {
  const c = el("div", "card");
  c.append(el("h3", "", r.name || r.item), el("p", "id", r.item + " · " + (r.node || "starting") + " · " + r.minutes + " min"));
  if (r.last) c.append(el("p", "note two", [r.last.tool, r.last.target || r.last.summary].filter(Boolean).join(" ")));
  if (r.flow) { const box = el("div", "flow"); c.append(box); putFlow(box, r.flow); }
  const key = r.item + "/note", box = el("div");
  const t = typed(key, "What is to be done besides, or otherwise?");
  box.append(t, el("div", "actions", null, button("Add the note", "main", () => (t.value.trim() ? decide({ do: "note", item: r.item, text: t.value }, c, key) : t.focus()))));
  box.hidden = !drafts[key];
  c.append(box, el("div", "actions", null, button("Technical view", "", () => technical(r.item, r.name)), button("Watch the agent", "", () => watch(r.item, r.name)), button("Add a note", "", () => { box.hidden = !box.hidden; if (!box.hidden) t.focus(); })));
  return c;
}

function next(n) {
  const li = el("li");
  li.append(el("div", "", null, el("h3", "", n.name || n.item), el("div", "note", n.item + " · " + n.kind)));
  if (n.priority) {
    const s = el("select");
    s.setAttribute("aria-label", "Priority of " + n.item);
    for (const p of ["urgent", "high", "medium", "low"]) s.append(el("option", "", p));
    s.value = n.priority;
    s.addEventListener("change", async () => {
      if (s.value === "urgent" && !(await confirmed(n.item + " would go first, and a running item makes way after its current step.", "Make it urgent"))) { s.value = n.priority; return; }
      decide({ do: "priority", item: n.item, priority: s.value }, li, "");
    });
    li.append(s);
  }
  return li;
}

const WORDS = { passed: "done", exhausted: "ran out of attempts", waiting_owner: "asked you", blocked: "blocked", replanned: "split", rewritten: "rewritten", dropped: "dropped", paused: "paused", error: "failed", approved: "planned", planned: "planned" };

function finished(r) {
  const o = r.outcome.outcome;
  const good = ["passed", "approved", "planned"].includes(o);
  return el("li", "", null, el("div", "", null, el("h3", "", r.name || r.item), el("div", "note", null, r.item + " · ", el("span", good ? "good" : "bad", WORDS[o] || o))), button("How it went", "", () => watch(r.item, r.name)));
}

function health(h) {
  const line = (title, text, cls, word) => el("li", "", null, el("div", "", null, el("h3", "", title), el("div", "note", text)), ...(word ? [el("span", cls, word)] : []));
  const out = h.plans.map((p) => {
    const none = p.cases - p.pass - p.fail;
    return line(p.name, p.id + " · " + p.pass + " of " + p.cases + " test cases pass" + (p.fail ? ", " + p.fail + " fail" : "") + (none ? ", " + none + " without a result" : ""), p.verdict === "pass" ? "good" : "bad", p.verdict);
  });
  if (h.drafts) out.push(line("Requirements to approve", h.drafts + " of " + h.requirements + " are drafts", "", ""));
  const n = Object.values(h.warnings).reduce((a, b) => a + b, 0);
  if (n) out.push(line("Warnings of Syscribe", Object.entries(h.warnings).sort((a, b) => b[1] - a[1]).slice(0, 4).map(([c, k]) => c + " " + k).join(", "), h.more > 0 ? "bad" : "", n + (h.more > 0 ? " (" + h.more + " more)" : "")));
  return out;
}

function fill(id, list, empty) {
  $(id).replaceChildren(...(list.length ? list : [el($(id).tagName === "UL" ? "li" : "p", "empty", empty)]));
}

// The hob: it asks when something needs you, winks for a while when an item has passed, is up while there is work, and else sleeps.
const WINK = 60000;
let passed = null, winks = 0;
function mood(s) {
  const now = s.recent.filter((r) => r.outcome.outcome === "passed").map((r) => r.item);
  if (passed && now.some((r) => !passed.includes(r))) { winks = Date.now() + WINK; setTimeout(() => last && hob(JSON.parse(last)), WINK + 100); }
  passed = now;
  hob(s);
}
// A question on a finished item can be answered, but no work waits for it.
const pressing = (s) => s.questions.filter((q) => !q.finished);
function hob(s) {
  const asks = s.held.length + pressing(s).length + (s.deeds || []).length;
  const works = s.driver && s.mode !== "pause" && s.running.length + s.tasks.length;
  $("hob").dataset.mood = asks ? "asks" : Date.now() < winks ? "passed" : works ? "awake" : "asleep";
}

function draw(s) {
  mood(s);
  $("product").textContent = s.product;
  document.title = (pressing(s).length + s.held.length ? "(" + (pressing(s).length + s.held.length) + ") " : "") + s.product + " · Hobsmith";
  const busy = s.running.length ? "Working on " + s.running.length + (s.running.length === 1 ? " item" : " items") : "Nothing is running";
  $("driver").textContent = !s.driver ? "No drive is running; what you decide is applied at once" : s.mode === "pause" ? "Paused" : s.mode === "stop" ? "Stopping after the current step" : busy;
  $("bigger").hidden = $("bigger").disabled = false;
  $("pause").hidden = !s.driver || s.mode === "stop";
  $("pause").textContent = s.mode === "pause" ? "Resume" : "Pause";
  $("pause").onclick = () => decide({ do: s.mode === "pause" ? "resume" : "pause" }, $("pause").parentElement, "");
  $("pause").disabled = false;
  fill("needs", [...(s.deeds || []).map(deed), ...s.held.map(held), ...pressing(s).map(question)], "Nothing needs you.");
  const old = s.questions.filter((q) => q.finished);
  $("s-old").hidden = !old.length;
  $("old-count").textContent = old.length + (old.length === 1 ? " question" : " questions") + " on finished items; no work waits for " + (old.length === 1 ? "it" : "them");
  $("old").replaceChildren(...old.map(question));
  fill("now", [...s.running.map(running), ...s.tasks.map((t) => el("div", "card", null, el("h3", "", "Task " + t.task), el("p", "id", "at " + t.node)))], s.driver ? "Nothing is running." : "No drive is running.");
  const state = s.health ? health(s.health) : [];
  $("s-health").hidden = !state.length;
  fill("health", state, "");
  fill("next", s.next.map(next), "Nothing is ready to start.");
  fill("recent", s.recent.map(finished), "Nothing yet.");
}

async function refresh() {
  clearTimeout(timer);
  try {
    const s = await call("/api/state");
    const text = JSON.stringify(s);
    // Not while someone writes: the text box would lose its place.
    const writing = ["TEXTAREA", "SELECT"].includes(document.activeElement?.tagName) && last;
    if (text !== last && !writing) { last = text; draw(s); }
    $("login").hidden = true;
    $("main").hidden = false;
  } catch (e) {
    if ($("login").hidden === false) return;
    $("driver").textContent = "No connection to Hobsmith; trying again";
    $("hob").dataset.mood = "asleep";
    last = "";
  }
  timer = setTimeout(refresh, document.hidden ? 30000 : 4000);
}

$("login").addEventListener("submit", (e) => {
  e.preventDefault();
  localStorage.setItem(KEY, $("token").value.trim().replace(/^.*#/, ""));
  $("token").value = "";
  $("login").hidden = true;
  notice("");
  refresh();
});
$("d-close").addEventListener("click", () => $("detail").close());
$("bigger").addEventListener("click", road);
$("l-tech").addEventListener("click", () => { if (live) technical(live.id, $("l-title").textContent); });
$("t-close").addEventListener("click", () => $("tech").close());
$("tech").addEventListener("close", () => { clearTimeout(tech?.timer); tech = null; });
$("r-close").addEventListener("click", () => $("road").close());
$("l-close").addEventListener("click", () => $("live").close());
$("live").addEventListener("close", () => { clearTimeout(live?.timer); live = null; });
$("l-tokens").addEventListener("change", () => $("l-log").classList.toggle("with-tokens", $("l-tokens").checked));
$("l-log").addEventListener("scroll", () => ($("l-end").hidden = atEnd()));
$("l-end").addEventListener("click", () => { $("l-log").scrollTop = $("l-log").scrollHeight; });
document.addEventListener("visibilitychange", () => { if (!document.hidden) { refresh(); follow(); techpoll(); } });
refresh();
