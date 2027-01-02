import assert from "node:assert";
import { test } from "node:test";

import { URL_OF, blobOf, ITEM, folderOf, settled, world } from "./extension_world.mjs";

const numbered = (from, to) => Array.from({ length: to - from }, (_, at) => `f${from + at}.zip`);
const historyOf = (names) => names.map((name) => `old\t${name}\n`).join("");

async function downloaded(stored) {
    const browser = await world({ stored });
    browser.drop(folderOf("Downloads", { "a.zip": blobOf("abcd") }));
    browser.complete(ITEM);
    await settled();
    return browser.stored;
}

test("given a full history, when a new name is judged, then the oldest is forgotten", async () => {
    const names = numbered(0, 10_000);
    const stored = await downloaded({ history: historyOf(names), names: names.toReversed() });
    assert.equal(stored.names.length, 10_000);
    assert.equal(stored.names.at(-1), "a.zip");
    assert.ok(!stored.history.includes("\tf9999.zip\n"), "the oldest is gone");
    assert.ok(stored.history.includes("\tf0.zip\n") && stored.history.includes("\ta.zip\n"));
});

test("given a history kept before names were ordered, then it is brought under the cap", async () => {
    const stored = await downloaded({ history: historyOf(numbered(0, 10_002)) });
    assert.equal(stored.history.split("\n").length - 1, 10_000);
    assert.equal(stored.names.length, 10_000);
    assert.ok(stored.history.includes("\ta.zip\n"));
});

test("given more open requests than are held, then the oldest are let go", async () => {
    const browser = await world();
    for (let at = 0; at < 1500; at += 1) {
        const details = { requestId: `${at}`, url: URL_OF, type: "main_frame", tabId: 1 };
        browser.run("browser").webRequest.onBeforeRequest.fire({ ...details, method: "GET" });
    }
    assert.deepEqual(browser.run("[again.methods.size, again.methods.has('1499')]"), [1000, true]);
});

test("given more refused addresses than are held, then the oldest are let go", async () => {
    const browser = await world();
    await browser.run(
        "Promise.all(Array.from({ length: 1500 }, (_, at) => giveUp(`https://e.org/${at}`)))",
    );
    const held = browser.run("[again.refused.size, again.refused.has('https://e.org/1499')]");
    assert.deepEqual(held, [1000, true]);
});

test("given an app that never answers, then the download is told as not checked", async () => {
    const browser = await world({ helper: "silent", due: true });
    browser.complete(ITEM);
    await settled();
    assert.match(browser.stored.recent[0].reason, /did not answer/);
});

test("given a folder too full to look through, then the file is unchecked", async () => {
    const browser = await world();
    const others = Array.from({ length: 100_000 }, (_, at) => [`${at}`, blobOf("")]);
    const files = Object.fromEntries([["a.zip", blobOf("abcd")], ...others]);
    browser.drop(folderOf("Downloads", files));
    browser.complete(ITEM);
    await settled();
    assert.match(browser.stored.recent[0].reason, /holds too much/);
});

const SUM = "a".repeat(64);
const SEEN = { file: "/f/os.iso", word: "UNVERIFIED", reason: "r", sha256: SUM, sources: [] };

async function pasted(typed, options = {}) {
    const browser = await world({ stored: { recent: [SEEN] }, ...options });
    const said = await browser.run("compareWith")(SEEN, typed);
    return { browser, said, listed: browser.stored.recent[0].word };
}

test("given the published SHA-256 pasted, then the file is marked as matching", async () => {
    const { said, listed } = await pasted(` ${SUM.toUpperCase()} `);
    assert.deepEqual([said.split(":")[0], listed], ["MATCHES", "MATCHES"]);
});

test("given another SHA-256 pasted, then the file fails", async () => {
    const { listed } = await pasted("b".repeat(64));
    assert.equal(listed, "FAILED");
});

test("given something that is no SHA-256, then nothing changes", async () => {
    const { said, listed } = await pasted("abc");
    assert.match(said, /not a SHA-256/);
    assert.equal(listed, "UNVERIFIED");
});

test("given the app, then it is asked to check against what was pasted", async () => {
    const { browser } = await pasted(SUM, { helper: true });
    assert.equal(browser.sent.at(-1).expect, SUM);
});

test("given an older download of the same name, then a pasted verdict leaves it alone", async () => {
    const older = { ...SEEN, sha256: "c".repeat(64), word: "VERIFIED" };
    const { browser } = await pasted("b".repeat(64), { stored: { recent: [SEEN, older] } });
    const words = browser.stored.recent.map(({ word }) => word);
    assert.deepEqual(words, ["FAILED", "VERIFIED"]);
});

test("given an app from before pasting, then the pasted SHA-256 is still compared", async () => {
    const wrong = await pasted("b".repeat(64), { helper: "old" });
    const right = await pasted(SUM, { helper: "old" });
    assert.deepEqual([wrong.listed, right.listed], ["FAILED", "MATCHES"]);
});

// WHY: what belongs to a closed popup cannot be read, and this stands in for it
function closable(held) {
    const popup = { closed: false };
    const get = (target, name) => {
        assert.ok(!popup.closed, "can't access dead object");
        return target[name];
    };
    return Object.assign(popup, { answer: new Proxy({ ...held }, { get }) });
}

test("given the popup closes during a check, then the result is still listed", async () => {
    const browser = await world({ stored: { recent: [SEEN] } });
    const popup = closable(SEEN);
    const said = browser.run("compareWith")(popup.answer, "b".repeat(64));
    popup.closed = true;
    await said;
    assert.equal(browser.stored.recent[0].word, "FAILED");
});

test("given a pasted SHA-256 that fails, then the file is not remembered as it was", async () => {
    const history = `${SUM}\tos.iso\n${SUM}\tother.iso\n`;
    const { browser } = await pasted("b".repeat(64), { stored: { recent: [SEEN], history } });
    assert.equal(browser.stored.history, `${SUM}\tother.iso\n`);
});

test("given other bytes remembered under the name, then a failed paste keeps them", async () => {
    const history = `${"c".repeat(64)}\tos.iso\n`;
    const { browser } = await pasted("b".repeat(64), { stored: { recent: [SEEN], history } });
    assert.equal(browser.stored.history, history);
});

test("given a file only the download's source matched, then the same SHA-256 corroborates it", async () => {
    const browser = await world();
    const said = await browser.run("compareWith")({ ...SEEN, word: "MATCHES" }, SUM);
    assert.equal(said.split(":")[0], "CORROBORATED");
});

test("given an unproven download, then its notice says a SHA-256 can be pasted and opens the place", async () => {
    const browser = await world();
    browser.complete({ ...ITEM });
    await settled();
    browser.run("browser").notifications.onClicked.fire("any");
    assert.deepEqual(browser.opened, [{ url: "popup.html" }]);
});
