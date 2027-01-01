"use strict";

const engine = { ready: false };

const ONLINE_WAIT = 20000;
const LARGEST_ANSWER = 16000000;
const NAMES_KEPT = 10000;

async function loadEngine() {
    await wasm_bindgen({ module_or_path: browser.runtime.getURL("hash_gordon_web_bg.wasm") });
    engine.ready = true;
}

async function hashed(blob, path) {
    const check = new wasm_bindgen.Check();
    for await (const piece of blob.stream()) {
        check.update(piece);
    }
    check.finish(baseName(path));
    return check;
}

async function* within(pieces, most) {
    let size = 0;
    for await (const piece of pieces) {
        size += piece.length;
        if (size > most) {
            throw new Error("the answer is too long");
        }
        yield piece;
    }
}

async function bounded(response) {
    const pieces = [];
    for await (const piece of within(response.body ?? [], LARGEST_ANSWER)) {
        pieces.push(piece);
    }
    return new Blob(pieces).text();
}

async function take(check, number, response) {
    if (response.status === 404) {
        check.absent(number);
    } else if (response.ok) {
        check.answered(number, await bounded(response));
    } else {
        check.unanswered(number, `the server answered ${response.status}`);
    }
}

async function reply(check, number, address) {
    try {
        const signal = AbortSignal.timeout(ONLINE_WAIT);
        // WHY: what a private window downloads must leave nothing of itself in the cache
        const asked = Object.freeze({ credentials: "omit", cache: "no-store", signal });
        await take(check, number, await fetch(address, asked));
    } catch (error) {
        check.unanswered(number, error.message);
    }
}

async function askOnline(check, url) {
    const known = url.startsWith("https://") ? url : "";
    const addresses = JSON.parse(check.ask(known));
    await Promise.all(addresses.map((address, number) => reply(check, number, address)));
}

let turn = Promise.resolve();

// WHY: one change at a time, because each one reads and writes the history
function inTurn(change) {
    const changed = turn.then(() => change());
    turn = changed.catch(() => {});
    return changed;
}

async function readHistory() {
    const { history = "" } = await browser.storage.local.get("history");
    return history;
}

function namesIn(history) {
    const lines = history.split("\n").slice(0, -1);
    return new Set(lines.map((line) => line.slice(line.indexOf("\t") + 1)));
}

// WHY: the history is sorted by name, so the order the names were seen in is kept beside it
async function byAge(history, newest) {
    const { names = [] } = await browser.storage.local.get("names");
    const held = namesIn(history);
    const known = new Set(names.filter((name) => held.has(name)));
    const older = [...held].filter((name) => !known.has(name));
    return [...older, ...known].filter((name) => name !== newest).concat(newest);
}

async function remember(history, newest) {
    const names = await byAge(history, newest);
    const oldest = names.splice(0, Math.max(0, names.length - NAMES_KEPT));
    const kept = oldest.reduce((left, name) => wasm_bindgen.forgotten(left, name), history);
    await browser.storage.local.set({ history: kept, names });
}

async function settle(check, { incognito, filename }) {
    const said = JSON.parse(check.judge(await readHistory()));
    if (!incognito) {
        await remember(said.history, baseName(filename));
    }
    return { ...said.answer, changed: said.changed };
}

async function forget(name) {
    const history = wasm_bindgen.forgotten(await readHistory(), name);
    await browser.storage.local.set({ history });
}

function acceptChange(file) {
    return inTurn(() => forget(baseName(file)));
}

async function judged(check, item) {
    const { online = true } = await browser.storage.local.get("online");
    if (online) {
        await askOnline(check, item.url);
    }
    const answer = await inTurn(() => settle(check, item));
    return { ...answer, file: item.filename };
}

// WHY: a Map or a Set keeps the order things went in, so the first is the oldest
function capped(held, most) {
    if (held.size > most) {
        held.delete(held.keys().next().value);
    }
}

function baseName(path) {
    return path.split(/[\\/]/).pop();
}

function unchecked(file, reason) {
    return { file, word: "UNCHECKED", reason, sha256: "", sources: [] };
}

function trouble(file, reason) {
    return { ...unchecked(file, reason), word: "ERROR", alarm: true };
}
