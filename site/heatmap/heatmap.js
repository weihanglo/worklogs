"use strict";

// data.js includes empty days. Each entry is [category, action, URL].
const dates = Object.keys(days);
const year = document.getElementById("year");
const category = document.getElementById("category");
const calendar = document.getElementById("calendar");
const weekdays = document.getElementById("weekdays");
const legend = document.getElementById("legend");
const details = document.getElementById("details");
const entries = document.getElementById("entries");
const prev = document.getElementById("prev");
const next = document.getElementById("next");
const shortDate = new Intl.DateTimeFormat("en-US", { month: "short", day: "numeric", timeZone: "UTC" });
const fullDate = new Intl.DateTimeFormat("en-US", { dateStyle: "full", timeZone: "UTC" });
let selected;
let view;

for (const value of new Set(dates.map(date => date.slice(0, 4)))) {
  year.add(new Option(value, value));
}

const categories = new Set(Object.values(days).flat().map(([kind]) => kind));
for (const value of [...categories].sort()) {
  category.add(new Option(value, value));
}

for (const [i, [min, color]] of scale.entries()) {
  const nextMin = scale[i + 1]?.[0];
  const label = document.createElement("span");
  label.style.setProperty("--color", color);
  if (!nextMin) label.title = min + "+ entries";
  else if (nextMin === min + 1) label.title = count(min, "entry", "entries");
  else label.title = min + "–" + (nextMin - 1) + " entries";
  label.setAttribute("role", "img");
  label.setAttribute("aria-label", label.title);
  legend.append(label);
}
legend.append("More");

function filterYear(year, category) {
  const calendar = new Map();
  const active = [];
  let total = 0;
  for (const iso of dates) {
    if (!iso.startsWith(year)) continue;
    const items = category ? days[iso].filter(([kind]) => kind === category) : days[iso];
    calendar.set(iso, items);
    if (items.length) active.push(iso);
    total += items.length;
  }
  return { calendar, active, total };
}

function count(n, singular, plural) {
  return n.toLocaleString("en-US") + " " + (n === 1 ? singular : plural);
}

function draw() {
  view = filterYear(year.value, category.value);
  const { active, total } = view;
  calendar.replaceChildren(weekdays);

  // Reserve the first column and row for weekday and month labels.
  let slot = new Date(year.value + "-01-01").getUTCDay();
  calendar.style.setProperty("--weeks", Math.ceil((slot + view.calendar.size) / 7));
  for (const [iso, items] of view.calendar) {
    const date = new Date(iso);
    const column = Math.floor(slot / 7) + 2;
    if (date.getUTCDate() === 1) {
      const label = document.createElement("span");
      label.textContent = date.toLocaleString("en-US", { month: "short", timeZone: "UTC" });
      label.style.gridColumn = column;
      label.style.gridRow = 1;
      calendar.append(label);
    }
    const n = items.length;
    const cell = document.createElement("button");
    cell.id = iso;
    cell.tabIndex = -1;
    cell.setAttribute("aria-pressed", "false");
    cell.setAttribute("aria-label", shortDate.format(date) + " · " + count(n, "entry", "entries"));
    cell.style.setProperty("--color", scale.findLast(([min]) => n >= min)[1]);
    cell.style.gridColumn = column;
    cell.style.gridRow = slot % 7 + 2;
    calendar.append(cell);
    slot++;
  }

  document.getElementById("total").textContent = count(total, "entry", "entries") + " in " + year.value;
  document.getElementById("active").textContent = count(active.length, "active day", "active days");
  selectDay(active.includes(selected?.id) ? selected.id : active.at(-1) || year.value + "-01-01");
}

function contribution([kind, action, url]) {
  const row = document.createElement("li");
  const type = document.createElement("span");
  type.textContent = kind;
  const target = document.createElement(url ? "a" : "span");
  if (url) {
    const link = new URL(url);
    const repo = link.pathname.match(/^\/([^/]+\/[^/]+)\/(?:issues|pull|discussions)\/(\d+)/);
    target.textContent = (link.hostname === "github.com" && repo
      ? repo[1] + "#" + repo[2] : link.hostname) + " ↗";
    target.href = url;
  } else {
    target.textContent = "No public link";
  }
  row.append(type, action, target);
  return row;
}

function selectDay(iso) {
  if (selected) {
    selected.setAttribute("aria-pressed", "false");
    selected.tabIndex = -1;
  }
  selected = document.getElementById(iso);
  selected.setAttribute("aria-pressed", "true");
  selected.tabIndex = 0;
  const left = selected.offsetLeft - calendar.scrollLeft;
  if (left < weekdays.offsetWidth || left + selected.offsetWidth > calendar.clientWidth) {
    calendar.scrollLeft = selected.offsetLeft - calendar.clientWidth / 2;
  }

  const { active } = view;
  const items = view.calendar.get(iso);
  const heading = document.getElementById("date");
  heading.textContent = fullDate.format(new Date(iso));
  const size = document.createElement("span");
  size.textContent = " " + count(items.length, "entry", "entries");
  heading.append(size);
  entries.replaceChildren(...items.map(contribution));
  document.getElementById("empty").hidden = items.length > 0;
  prev.disabled = !active.length || iso <= active[0];
  next.disabled = !active.length || iso >= active.at(-1);
}

prev.onclick = () => selectDay(view.active.findLast(date => date < selected.id));
next.onclick = () => selectDay(view.active.find(date => date > selected.id));
year.onchange = category.onchange = draw;
const tip = document.getElementById("tip");
calendar.onpointerover = event => {
  if (event.pointerType === "touch" || event.target.tagName !== "BUTTON") return;
  const box = event.target.getBoundingClientRect();
  tip.textContent = event.target.getAttribute("aria-label");
  tip.hidden = false;
  const left = box.left + (box.width - tip.offsetWidth) / 2;
  tip.style.left = Math.max(8, Math.min(left, innerWidth - tip.offsetWidth - 8)) + "px";
  tip.style.top = (box.top > tip.offsetHeight + 10
    ? box.top - tip.offsetHeight - 8 : box.bottom + 8) + "px";
};
calendar.onpointerout = calendar.onscroll = window.onscroll = () => { tip.hidden = true; };

calendar.onclick = event => {
  if (event.target.tagName !== "BUTTON") return;
  selectDay(event.target.id);
  (entries.firstElementChild || document.getElementById("empty")).scrollIntoView({ block: "nearest" });
};
calendar.onkeydown = event => {
  const delta = { ArrowLeft: -7, ArrowRight: 7, ArrowUp: -1, ArrowDown: 1 }[event.key];
  if (!delta) return;
  event.preventDefault();
  const date = new Date(selected.id);
  date.setUTCDate(date.getUTCDate() + delta);
  if (date.getUTCFullYear() === Number(year.value)) {
    selectDay(date.toISOString().slice(0, 10));
    selected.focus();
  }
};

document.querySelector(".chart").hidden = details.hidden = false;
draw();
