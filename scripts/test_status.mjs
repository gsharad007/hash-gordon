import assert from "node:assert";
import { test } from "node:test";

import { ITEM, settled, world } from "./extension_world.mjs";

const NOW = Date.now();
const answered = (word, file, at = NOW) => ({ word, file, at });

async function iconFor(recent) {
    const browser = await world({ stored: { recent } });
    return browser.icons.at(-1);
}

test("given nothing checked, then the button shows the app's own icon", async () => {
    assert.equal(await iconFor([]), "icon.svg");
});

test("given a failure before a pass, then the button still shows the failure", async () => {
    const recent = [answered("VERIFIED", "b"), answered("FAILED", "a")];
    assert.equal(await iconFor(recent), "status-failed.svg");
});

test("given a file checked again, then only its newest answer counts", async () => {
    const recent = [answered("MATCHES", "a"), answered("FAILED", "a")];
    assert.equal(await iconFor(recent), "status-matched.svg");
});

test("given only answers older than a day, then the button is at rest", async () => {
    assert.equal(await iconFor([answered("FAILED", "a", NOW - 90000000)]), "icon.svg");
});

test("given a download under check, then the button shows it until the answer", async () => {
    const browser = await world();
    browser.complete({ ...ITEM });
    await settled();
    assert.ok(browser.icons.includes("status-verifying.svg"), `${browser.icons}`);
    assert.equal(browser.icons.at(-1), "status-unverified.svg");
});
