import assert from "node:assert";
import { test } from "node:test";

import { URL_OF, blobOf, headers, ITEM, folderOf, settled, world } from "./extension_world.mjs";

const ZIP = headers("application/zip", "4");

function soon(promise) {
    return Promise.race([promise, settled().then(() => "still waiting")]);
}

async function takenOver(browser, second) {
    const first = browser.navigate("1", URL_OF, ZIP);
    await settled();
    const answered = browser.ownRequest("2", URL_OF, second);
    return { answered, first: await soon(first) };
}

test("given the same file again, when the second request answers, then the first stops", async () => {
    const browser = await world();
    const { answered, first } = await takenOver(browser, ZIP);
    assert.deepEqual([answered, first], [{}, { cancel: true }]);
});

test("given a web page instead of the file, then the first download goes on", async () => {
    const browser = await world();
    const { answered, first } = await takenOver(browser, headers("text/html", "4", "inline"));
    assert.deepEqual([answered, first], [{ cancel: true }, {}]);
});

test("given another length the second time, then the first download goes on", async () => {
    const browser = await world();
    const { first } = await takenOver(browser, headers("application/zip", "9"));
    assert.deepEqual(first, {});
});

test("given an address already being taken over, then a second one is left alone", async () => {
    const browser = await world();
    browser.navigate("1", URL_OF, ZIP);
    await settled();
    assert.deepEqual(await soon(browser.navigate("3", URL_OF, ZIP)), {});
});

test("given hashing that fails on a piece, then the piece is still written", async () => {
    const browser = await world({ failing: true });
    browser.navigate("1", URL_OF, ZIP);
    await settled();
    browser.ownRequest("2", URL_OF, ZIP);
    assert.throws(() => browser.filters[0].ondata({ data: new ArrayBuffer(4) }));
    assert.equal(browser.filters[0].written.length, 1);
});

test("given two downloads that finish together, then both are listed", async () => {
    const browser = await world();
    browser.complete({ ...ITEM, id: 1 });
    browser.complete({ ...ITEM, id: 2 });
    await settled();
    assert.equal(browser.stored.recent.length, 2);
});

test("given a restarted download the user cancels, then nothing is raised", async () => {
    const browser = await world();
    browser.run("again.started.set(7, 'u')");
    browser.interrupt({ ...ITEM, id: 7, error: "USER_CANCELED" });
    await settled();
    assert.equal(browser.notified.length, 0);
});

test("given a restarted download that breaks, then the user is told", async () => {
    const browser = await world();
    browser.run("again.started.set(7, 'u')");
    browser.interrupt({ ...ITEM, id: 7, error: "NETWORK_FAILED" });
    await settled();
    assert.equal(browser.notified[0].title, "ERROR: a.zip");
});

test("given a private download, then nothing about it is kept", async () => {
    const browser = await world({ helper: true });
    browser.complete({ ...ITEM, incognito: true });
    await settled();
    assert.equal(browser.notified.length, 1);
    assert.equal(browser.stored.recent, undefined);
});

test("given a download outside the dropped folder, then it is unchecked, not an alarm", async () => {
    const browser = await world();
    browser.drop(folderOf("Downloads", { "a.zip": blobOf("abcd") }));
    browser.complete({ ...ITEM, filename: "/home/user/Desktop/a.zip" });
    await settled();
    assert.equal(browser.stored.recent[0].word, "UNCHECKED");
    assert.ok(!browser.stored.recent[0].alarm);
});

test("given another file of that name in the folder, then it is not judged", async () => {
    const browser = await world();
    browser.drop(folderOf("Downloads", { "a.zip": blobOf("an older file") }));
    browser.complete(ITEM);
    await settled();
    assert.equal(browser.stored.recent[0].word, "UNCHECKED");
});

test("given a directory named like a checksum list, then the file is still judged", async () => {
    const browser = await world();
    const files = { "a.zip": blobOf("abcd"), "checksums/": null };
    browser.drop(folderOf("Downloads", files));
    browser.complete(ITEM);
    await settled();
    assert.equal(browser.stored.recent[0].word, "UNVERIFIED");
});

test("given the folder dropped again in a newer tab, then closing the older keeps it", async () => {
    const browser = await world();
    const older = browser.connect();
    browser.connect();
    browser.drop(folderOf("Downloads", {}));
    older.close();
    assert.equal(browser.run("folder.entry.name"), "Downloads");
});

test("given an online answer that is too long, then it is not read in", async () => {
    const browser = await world({ stored: { online: true }, reply: "x".repeat(17_000_000) });
    browser.drop(folderOf("Downloads", { "a.zip": blobOf("abcd") }));
    browser.complete(ITEM);
    await settled();
    assert.deepEqual(browser.asked.unanswered, ["the answer is too long"]);
    assert.ok(browser.asked.signal instanceof AbortSignal);
});

test("given a changed file that is accepted, then its name is forgotten", async () => {
    const browser = await world({ stored: { history: "old\ta.zip\n" } });
    await browser.run("window.acceptChange('a.zip')");
    assert.equal(browser.stored.history, "");
});

test("given a download no mode covers, then the message says so", async () => {
    const browser = await world();
    browser.complete(ITEM);
    await settled();
    assert.match(browser.stored.recent[0].reason, /not checked in this mode/);
});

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
