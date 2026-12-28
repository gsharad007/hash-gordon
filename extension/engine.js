"use strict";

const engine = { ready: false };

async function loadEngine() {
    await wasm_bindgen({ module_or_path: browser.runtime.getURL("hash_gordon_web_bg.wasm") });
    engine.ready = true;
}

async function hashed(blob, path) {
    const check = new wasm_bindgen.Check();
    const reader = blob.stream().getReader();
    for (let read = await reader.read(); !read.done; read = await reader.read()) {
        check.update(read.value);
    }
    check.finish(baseName(path));
    return check;
}

async function reply(check, number, address) {
    try {
        const response = await fetch(address, { credentials: "omit" });
        if (response.status === 404) {
            check.absent(number);
        } else if (response.ok) {
            check.answered(number, await response.text());
        } else {
            check.unanswered(number, `the server answered ${response.status}`);
        }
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

async function settle(check) {
    const { history = "" } = await browser.storage.local.get("history");
    const said = JSON.parse(check.judge(history));
    await browser.storage.local.set({ history: said.history });
    return said.answer;
}

// WHY: one verdict at a time, because each one reads and writes the history
async function judged(check, item) {
    const { online = false } = await browser.storage.local.get("online");
    if (online) {
        await askOnline(check, item.url);
    }
    const answer = turn.then(() => settle(check));
    turn = answer.catch(() => {});
    return { ...(await answer), file: item.filename };
}

function baseName(path) {
    return path.split(/[\\/]/).pop();
}

function trouble(file, reason) {
    return { file, word: "ERROR", reason, sha256: "", sources: [], alarm: true };
}
