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
    assert.equal(browser.run("unkeptNow()[0].file"), ITEM.filename, "listed until it closes");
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
    await browser.run("window.acceptChange('/home/user/Downloads/a.zip')");
    assert.equal(browser.stored.history, "");
});

test("given a download no mode covers, then the message says so", async () => {
    const browser = await world();
    browser.complete(ITEM);
    await settled();
    assert.match(browser.stored.recent[0].reason, /not checked in this mode/);
});

test("given a check that throws plain text, then the reason is still told", async () => {
    const browser = await world({ stored: { history: "damaged\n" } });
    browser.drop(folderOf("Downloads", { "a.zip": blobOf("abcd") }));
    browser.complete(ITEM);
    await settled();
    assert.match(browser.notified[0].message, /history is damaged/);
});

test("given a second download that was paused, then it is said once it ends", async () => {
    const browser = await world();
    browser.run("again.started.set(7, 'u')");
    browser.interrupt({ ...ITEM, id: 7, error: "USER_CANCELED", paused: true });
    await settled();
    browser.complete({ ...ITEM, id: 7 });
    await settled();
    assert.match(browser.stored.recent[0].reason, /was paused/);
});

test("given a download the page made itself, then its address is not sent to the helper", async () => {
    const browser = await world({ helper: true });
    browser.complete({ ...ITEM, url: `data:text/csv,${"a,".repeat(100_000)}` });
    browser.complete({ ...ITEM, id: 2 });
    await settled();
    const addresses = browser.sent.filter(({ type }) => type === "verify").map(({ url }) => url);
    assert.deepEqual(addresses, [undefined, ITEM.url]);
});

test("given a check that takes long, then it is said to be under way", async () => {
    const browser = await world({ helper: "silent", due: true });
    browser.complete(ITEM);
    await settled();
    assert.equal(browser.notified[0].title, "Checking: a.zip");
    assert.equal(browser.notified.at(-1).title, "ERROR: a.zip");
});

test("given no choice made, then online services are asked", async () => {
    const browser = await world();
    browser.drop(folderOf("Downloads", { "a.zip": blobOf("abcd") }));
    browser.complete(ITEM);
    await settled();
    assert.notEqual(browser.asked.signal, null);
});

test("given a private download, then online answers are not kept in the cache", async () => {
    const browser = await world();
    browser.drop(folderOf("Downloads", { "a.zip": blobOf("abcd") }));
    browser.complete({ ...ITEM, incognito: true });
    await settled();
    assert.equal(browser.asked.cache, "no-store");
});
