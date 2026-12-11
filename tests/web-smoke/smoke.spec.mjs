// Web smoke test: load the web build, start a game that plays a sound on its
// first frame, and check that the wasm doesn't abort and the sound actually
// reaches the speakers. Run it with `just web-smoke`; see DEVELOPING.md.
import { expect, test } from "@playwright/test";
import { fileURLToPath } from "node:url";

const PROBE = fileURLToPath(new URL("./probe.js", import.meta.url));
// Injects a failure to show the test catches it: "abort" or "silent".
const FAULT = process.env.NEKO_SMOKE_FAULT || "";
// How long the game gets to make a sound after the click.
const SIGNAL_TIMEOUT_MS = 10_000;
// After the first signal, how long to keep watching for a late abort.
const SETTLE_MS = 1_000;
// A 16-bit tone at -8 dB peaks near 0.37; anything above this is not silence.
const MIN_PEAK = 0.01;

const ABORT_TEXT = /abort|unreachable/i;

test("audio starts on the first frame without aborting the wasm", async ({ page }) => {
  const console_lines = [];
  const page_errors = [];
  page.on("console", (msg) => console_lines.push(`[${msg.type()}] ${msg.text()}`));
  page.on("pageerror", (err) => page_errors.push(String(err)));

  await page.addInitScript(`window.__smokeFault = ${JSON.stringify(FAULT)};`);
  await page.addInitScript({ path: PROBE });
  await page.goto("/");

  // The shell's click-to-play overlay: the click is the user gesture that
  // lets audio start, and it calls the game's main().
  const start = page.locator("#start");
  await expect(start).toBeEnabled({ timeout: 30_000 });
  await start.click();

  const sample = () => page.evaluate(() => window.__smoke.sample());
  let last = await sample();
  const deadline = Date.now() + SIGNAL_TIMEOUT_MS;
  while (Date.now() < deadline) {
    last = await sample();
    if (last.peak > MIN_PEAK || last.aborts.length || page_errors.length) break;
    await page.waitForTimeout(100);
  }
  if (last.peak > MIN_PEAK) {
    await page.waitForTimeout(SETTLE_MS);
    last = { ...(await sample()), peak: last.peak };
  }

  const report = [
    `fault: ${FAULT || "none"}`,
    `AudioContext states: ${JSON.stringify(last.states)}`,
    `peak: ${last.peak}`,
    "console:",
    ...console_lines,
    "page errors:",
    ...page_errors,
  ].join("\n");
  console.log(`[${test.info().project.name}] ${report}`);

  expect(last.aborts, `the wasm aborted (Module.onAbort)\n${report}`).toEqual([]);
  expect(
    console_lines.filter((l) => ABORT_TEXT.test(l)),
    `abort text in the console\n${report}`,
  ).toEqual([]);
  expect(page_errors, `uncaught errors in the page\n${report}`).toEqual([]);
  expect(last.states.length, `no AudioContext reached the speakers\n${report}`).toBeGreaterThan(0);
  expect(last.states, `an AudioContext is not running\n${report}`).toEqual(
    last.states.map(() => "running"),
  );
  expect(last.peak, `no audio signal within ${SIGNAL_TIMEOUT_MS} ms\n${report}`).toBeGreaterThan(
    MIN_PEAK,
  );
});
