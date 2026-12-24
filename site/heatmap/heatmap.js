"use strict";

const years = indexActivity(days);
const year = document.getElementById("year");
const calendar = document.getElementById("calendar");
const tip = document.getElementById("tip");
const summary = document.getElementById("active");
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
let pinned;

for (const value of [...years.keys()].reverse()) {
  year.add(new Option(value, value));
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

function count(n, singular, plural) {
  return n.toLocaleString("en-US") + " " + (n === 1 ? singular : plural);
}

function draw() {
  view = years.get(year.value);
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
  const match = active.findLast(iso => pinned?.dates.has(iso));
  selectDay(match ?? active.at(-1) ?? year.value + "-01-01");
}

function highlight(pr) {
  for (const cell of calendar.querySelectorAll(".related")) cell.classList.remove("related");
  calendar.classList.toggle("highlighting", !!pr);
  if (!pr) {
    summary.textContent = count(view.active.length, "active day", "active days");
    return;
  }
  let visible = 0;
  for (const iso of pr.dates) {
    const cell = document.getElementById(iso);
    if (!cell) continue;
    cell.classList.add("related");
    visible++;
  }
  const total = count(pr.dates.size, "day", "days");
  summary.textContent = pr.label + " · " +
    (visible === pr.dates.size ? total : visible + " of " + total + " in " + year.value);
}

function pin(pr) {
  pinned = pr;
  for (const button of entries.querySelectorAll("[data-pr]")) {
    button.setAttribute("aria-pressed", button.dataset.pr === pr?.label);
  }
  highlight(pr);
}

function actionLabel(action) {
  const label = document.createElement("span");
  label.dataset.action = action;
  label.textContent = action;
  return label;
}

function contribution({ kind, action, url, label, pr }, index, items) {
  const row = document.createElement("li");
  const type = document.createElement("span");
  type.textContent = kind;
  const target = document.createElement(url ? "a" : "span");
  target.textContent = label + (url ? " ↗" : "");
  if (url) target.href = url;
  row.append(type, actionLabel(action), target);
  if (!pr) return row;

  row.addEventListener("pointerenter", event => {
    if (event.pointerType !== "touch" && !pinned) highlight(pr);
  });
  row.addEventListener("pointerleave", () => highlight(pinned));
  row.addEventListener("focusin", () => highlight(pinned ?? pr));
  row.addEventListener("focusout", () => highlight(pinned));
  if (pr.dates.size > 1 && items.findIndex(item => item.pr === pr) === index) {
    const button = document.createElement("button");
    button.dataset.pr = pr.label;
    button.textContent = count(pr.dates.size, "day", "days");
    button.setAttribute("aria-label", "Highlight " + pr.label + " · " + button.textContent);
    button.onclick = () => pin(pinned === pr ? undefined : pr);
    row.append(button);
  }
  return row;
}

function selectDay(iso) {
  tip.hidden = true;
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
  pin(pinned?.dates.has(iso) ? pinned : undefined);
  document.getElementById("empty").hidden = items.length > 0;
  prev.disabled = !active.length || iso <= active[0];
  next.disabled = !active.length || iso >= active.at(-1);
}

prev.onclick = () => selectDay(view.active.findLast(date => date < selected.id));
next.onclick = () => selectDay(view.active.find(date => date > selected.id));
year.onchange = draw;
document.addEventListener("keydown", event => {
  if (event.key !== "Escape") return;
  tip.hidden = true;
  pin();
});

calendar.onpointerover = event => {
  if (event.pointerType === "touch" || event.target.tagName !== "BUTTON") return;
  const box = event.target.getBoundingClientRect();
  const items = view.calendar.get(event.target.id);
  const heading = document.createElement("strong");
  heading.textContent = event.target.getAttribute("aria-label");
  tip.replaceChildren(heading);
  for (const item of items.slice(0, 4)) {
    const label = document.createElement("span");
    label.textContent = item.url ? item.label : item.kind;
    tip.append(actionLabel(item.action), label);
  }
  if (items.length > 4) {
    const more = document.createElement("small");
    more.textContent = "+" + (items.length - 4) + " more";
    tip.append(more);
  }
  tip.hidden = false;
  const left = box.left + (box.width - tip.offsetWidth) / 2;
  tip.style.left = Math.max(8, Math.min(left, innerWidth - tip.offsetWidth - 8)) + "px";
  const top = box.top > tip.offsetHeight + 10 ? box.top - tip.offsetHeight - 8 : box.bottom + 8;
  tip.style.top = Math.max(8, Math.min(top, innerHeight - tip.offsetHeight - 8)) + "px";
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
