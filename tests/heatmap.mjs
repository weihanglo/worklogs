import assert from "node:assert/strict";
import test from "node:test";
import { chromium } from "playwright-core";

test("filter the heatmap and open a day", async t => {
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
  assert.match(await date.innerText(), /March 1, 2024/);
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowDown");
  assert.match(await date.innerText(), /March 29, 2024/);
  await page.keyboard.press("ArrowUp");

  const rows = page.getByRole("listitem");
  const all = await rows.count();

  await page.getByLabel("Category").selectOption("PR reviews");
  const reviews = await rows.allTextContents();
  assert.ok(reviews.length > 0 && reviews.length < all);
  assert.ok(reviews.every(row => row.includes("PR reviews")));
  assert.match(await date.innerText(), /February 29, 2024/);
  assert.match(await rows.getByRole("link").first().getAttribute("href"), /^https:\/\/github\.com\//);
});
