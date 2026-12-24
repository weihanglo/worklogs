import assert from "node:assert/strict";
import test from "node:test";
import { chromium } from "playwright-core";

test("explore days and PRs on the heatmap", async t => {
  const browser = await chromium.launch({ channel: "chrome" });
  t.after(() => browser.close());
  const page = await browser.newPage();
  await page.goto(new URL("../target/pages/index.html", import.meta.url).href);

  const card = page.getByRole("link", { name: "Contribution heatmap" });
  await card.locator("img").evaluate(image => image.decode());
  await card.click();

  await page.getByLabel("Year").selectOption("2024");
  await page.getByRole("button", { name: /Feb 29/ }).click();
  const date = page.getByRole("heading", { level: 2 });
  await page.keyboard.press("ArrowRight");
  assert.match(await date.innerText(), /March 7, 2024/);
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowDown");
  assert.match(await date.innerText(), /March 1, 2024/);
  await page.keyboard.press("ArrowUp");

  assert.match(await date.innerText(), /February 29, 2024/);
  assert.equal(await page.getByRole("listitem").count(), 13);

  await page.getByLabel("Year").selectOption("2026");
  await page.getByRole("button", { name: /Nov 25/ }).click();
  await page.getByRole("button", { name: /Dec 7 / }).hover();
  const tip = page.locator("#tip");
  assert.match(await tip.innerText(), /Dec 7 · 4 entries/);
  assert.match(await tip.innerText(), /Merged\s*rust-lang\/cargo#17512/);
  assert.match(await date.innerText(), /November 25, 2026/);
  const pr = page.getByRole("link", { name: "rust-lang/cargo#17512" });
  assert.equal(await pr.getAttribute("href"),
    "https://github.com/rust-lang/cargo/pull/17512#pullrequestreview-6063124342");
  await pr.hover();
  const related = page.locator("#calendar .related");
  assert.deepEqual(await related.evaluateAll(cells => cells.map(cell => cell.id)),
    ["2026-10-07", "2026-11-20", "2026-11-25", "2026-12-07"]);
  await date.hover();
  assert.equal(await related.count(), 0);

  const pin = page.getByRole("button", { name: /Highlight rust-lang\/cargo#17512/ });
  await pin.click();
  await date.hover();
  assert.equal(await related.count(), 4);
  await page.keyboard.press("Escape");
  assert.equal(await related.count(), 0);
});
