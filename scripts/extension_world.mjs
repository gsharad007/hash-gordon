import { readFileSync } from "node:fs";
import { setImmediate } from "node:timers/promises";
import vm from "node:vm";

import { browserOf, engineOf } from "./extension_fakes.mjs";

const SCRIPTS = ["engine.js", "helper.js", "folder.js", "stream.js", "again.js", "status.js", "background.js", "pasted.js"];
const BUILT_IN = { AbortSignal, Blob, Response, TextDecoder, Uint8Array };

export const URL_OF = "https://example.org/a.zip";
export const ITEM = { id: 1, filename: "/home/user/Downloads/a.zip", url: URL_OF, fileSize: 4 };

export async function settled() {
    for (let turn = 0; turn < 20; turn += 1) {
        await setImmediate();
    }
}

export function headers(type, length, disposition = "attachment") {
    const named = { "content-type": type, "content-length": length };
    named["content-disposition"] = disposition;
    return Object.entries(named).map(([name, value]) => ({ name, value }));
}

export function blobOf(text) {
    return new Blob([text]);
}

const fileEntry = (name, blob) => ({ name, isFile: true, file: (found) => found(blob) });

function entriesOf(files) {
    return Object.entries(files).map(([name, blob]) =>
        blob ? fileEntry(name, blob) : { name: name.slice(0, -1), isFile: false },
    );
}

export function folderOf(name, files) {
    const getFile = (path, options, found) => found(fileEntry(path, files[path]));
    const createReader = () => {
        const left = entriesOf(files);
        return { readEntries: (done) => done(left.splice(0)) };
    };
    return { name, getFile, createReader };
}

// WHY: a due clock runs out every wait at once, and otherwise no wait ever ends
function timersOf(due) {
    const setTimeout = (done, _, ...given) => (due ? setImmediate(...given).then(() => done(...given)) : 0);
    return { setTimeout, setInterval: () => 0, clearTimeout: () => {} };
}

// WHY: in a browser the window is the global itself, so naming one there renames the other
function windowed(globals) {
    const context = vm.createContext(globals);
    vm.runInContext("var window = globalThis;", context);
    return context;
}

function contextOf(seen, { helper = false, failing = false, reply = "", due = false }) {
    const fetch = async (address, options) => {
        Object.assign(seen.asked, { signal: options.signal, cache: options.cache });
        return new Response(reply);
    };
    const [browser, wasm_bindgen] = [browserOf(seen, helper), engineOf(seen, failing)];
    return windowed({ ...BUILT_IN, ...timersOf(due), browser, wasm_bindgen, fetch });
}

function started(context) {
    for (const name of SCRIPTS) {
        const source = readFileSync(new URL(`../extension/${name}`, import.meta.url), "utf8");
        vm.runInContext(source, context, { filename: name });
    }
}

function navigating(browser) {
    return (requestId, url, responseHeaders) => {
        const details = { requestId, url, responseHeaders, type: "main_frame", tabId: 1 };
        browser.webRequest.onBeforeRequest.fire({ ...details, method: "GET" });
        const said = browser.webRequest.onHeadersReceived.fire({ ...details, statusCode: 200 });
        return Promise.resolve(said[0]);
    };
}

// WHY: the request the extension makes itself belongs to no tab
function requesting(browser) {
    return (requestId, url, responseHeaders) => {
        const details = { requestId, url, responseHeaders, type: "other", tabId: -1 };
        browser.webRequest.onBeforeRequest.fire({ ...details, method: "GET" });
        return browser.webRequest.onHeadersReceived.fire({ ...details, statusCode: 200 }).at(-1);
    };
}

function changing(seen, browser, state) {
    return (item) => {
        seen.items.set(item.id, item);
        browser.downloads.onChanged.fire({ id: item.id, state: { current: state } });
    };
}

function connecting(browser) {
    return () => {
        const gone = [];
        const port = { onDisconnect: { addListener: (listener) => gone.push(listener) } };
        browser.runtime.onConnect.fire(port);
        return { close: () => gone.forEach((listener) => listener(port)) };
    };
}

function answering(seen, browser) {
    const complete = changing(seen, browser, "complete");
    const interrupt = changing(seen, browser, "interrupted");
    return { complete, interrupt, connect: connecting(browser) };
}

function driven(seen, context) {
    const { browser } = context;
    const asking = { navigate: navigating(browser), ownRequest: requesting(browser) };
    const run = (code) => vm.runInContext(code, context);
    const drop = (entry) => context.window.keepFolder(entry);
    return Object.assign(seen, asking, answering(seen, browser), { run, drop });
}

export async function world(options = {}) {
    const seen = { stored: { ...options.stored }, notified: [], opened: [], icons: [], filters: [], items: new Map(), sent: [] };
    seen.asked = { unanswered: [], signal: null };
    const context = contextOf(seen, options);
    started(context);
    await settled();
    return driven(seen, context);
}
