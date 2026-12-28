"use strict";

const engine = { ready: false };

const ONLINE_WAIT = 20000;
const LARGEST_ANSWER = 16000000;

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
        await take(check, number, await fetch(address, { credentials: "omit", signal }));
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
    const changed = turn.then(change);
    turn = changed.catch(() => {});
    return changed;
}

async function readHistory() {
    const { history = "" } = await browser.storage.local.get("history");
    return history;
}

async function settle(check, { incognito }) {
    const said = JSON.parse(check.judge(await readHistory()));
    if (!incognito) {
        await browser.storage.local.set({ history: said.history });
    }
    return { ...said.answer, changed: said.changed };
}

async function forget(name) {
    const history = wasm_bindgen.forgotten(await readHistory(), name);
    await browser.storage.local.set({ history });
}

function acceptChange(name) {
    return inTurn(() => forget(name));
}

async function judged(check, item) {
    const { online = false } = await browser.storage.local.get("online");
    if (online) {
        await askOnline(check, item.url);
    }
    const answer = await inTurn(() => settle(check, item));
    return { ...answer, file: item.filename };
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
