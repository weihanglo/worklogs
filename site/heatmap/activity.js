"use strict";

// Review, file and comment links share a PR number but point to different places.
function indexActivity(days) {
  const years = new Map();
  const pulls = new Map();
  for (const iso of Object.keys(days).sort()) {
    const year = iso.slice(0, 4);
    if (!years.has(year)) years.set(year, { calendar: new Map(), active: [], total: 0 });
    const view = years.get(year);
    const items = days[iso].map(([kind, action, url]) => {
      if (!url) return { kind, action, label: "No public link" };
      const link = new URL(url);
      const match = link.hostname === "github.com" &&
        link.pathname.match(/^\/([^/]+\/[^/]+)\/(pull|issues|discussions)\/(\d+)(?:\/|$)/);
      const label = match ? match[1] + "#" + match[3] : link.hostname;
      let pr;
      if (match && match[2] === "pull") {
        const key = label.toLowerCase();
        if (!pulls.has(key)) pulls.set(key, { label, dates: new Set() });
        pr = pulls.get(key);
        pr.dates.add(iso);
      }
      return { kind, action, url, label, pr };
    });
    view.calendar.set(iso, items);
    if (items.length) view.active.push(iso);
    view.total += items.length;
  }
  return years;
}
