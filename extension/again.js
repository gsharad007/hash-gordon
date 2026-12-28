"use strict";

// WHY: the first answer is kept until the second is good, so a one-time link still downloads
const again = {
    wanted: true,
    addresses: new Map(),
    methods: new Map(),
    waiting: new Map(),
    started: new Map(),
    refused: new Set(),
};

const WAIT = 15000;

const PAGES = ["main_frame", "sub_frame"];
const WEB = ["http://*/*", "https://*/*"];
const SAVED =
    /^application\/(octet-stream|zip|gzip|java-archive|vnd\.debian\.binary-package|x-(7z-compressed|apple-diskimage|gzip|iso9660-image|msdos-program|msdownload|msi|tar|xz|zip-compressed))/i;

function canTakeOver() {
    return again.wanted && engine.ready && !helper.present && !folder.entry;
}

function header(details, name) {
    const found = details.responseHeaders.find((one) => one.name.toLowerCase() === name);
    return found ? found.value : "";
}

function isSaved(details) {
    const disposition = header(details, "content-disposition").trim().toLowerCase();
    return disposition.startsWith("attachment") || SAVED.test(header(details, "content-type"));
}

function hashStream(details) {
    const filter = browser.webRequest.filterResponseData(details.requestId);
    const check = new wasm_bindgen.Check();
    let bytes = 0;
    const hashing = new Promise((done, failed) => {
        filter.ondata = (event) => {
            const piece = new Uint8Array(event.data);
            bytes += piece.length;
            check.update(piece);
            filter.write(event.data);
        };
        filter.onstop = () => {
            filter.close();
            done({ check, bytes });
        };
        filter.onerror = () => failed(new Error(filter.error));
    });
    hashing.catch(() => {});
    return hashing;
}

function isRedirect(details) {
    return details.statusCode >= 300 && details.statusCode < 400;
}

function ownRequest(details) {
    const answered = again.addresses.get(details.url);
    if (details.tabId === -1 && answered) {
        again.addresses.delete(details.url);
        again.waiting.set(details.requestId, answered);
        again.started.set(details.url, { hashing: hashStream(details) });
    }
}

function ownAnswer(details, good) {
    const answered = again.waiting.get(details.requestId);
    again.waiting.delete(details.requestId);
    if (answered) {
        answered(good);
    }
    return answered && !good ? { cancel: true } : {};
}

function secondAnswer(url) {
    return new Promise((answered) => {
        again.addresses.set(url, answered);
        setTimeout(answered, WAIT, false);
    });
}

async function restart(details) {
    const good = secondAnswer(details.url);
    const options = { url: details.url, incognito: details.incognito === true };
    if (details.cookieStoreId) {
        options.cookieStoreId = details.cookieStoreId;
    }
    const id = await browser.downloads.download(options);
    again.started.set(id, details.url);
    return { id, good: await good };
}

async function giveUp(url, id) {
    again.addresses.delete(url);
    again.started.delete(url);
    again.started.delete(id);
    again.refused.add(url);
    if (id !== undefined) {
        await browser.downloads.cancel(id).catch(() => {});
        await browser.downloads.erase({ id }).catch(() => {});
    }
}

// WHY: the original is stopped only once the second request is answered, so nothing is lost
async function insteadOf(details) {
    const second = await restart(details).catch(() => ({ good: false }));
    if (second.good) {
        return { cancel: true };
    }
    await giveUp(details.url, second.id);
    return {};
}

function takeOver(details) {
    const method = again.methods.get(details.requestId);
    again.methods.delete(details.requestId);
    if (method !== "GET" || details.statusCode !== 200 || !isSaved(details) || !canTakeOver()) {
        return {};
    }
    return insteadOf(details);
}

async function checkRestarted(item, url) {
    const { hashing } = again.started.get(url) || {};
    again.started.delete(url);
    again.started.delete(item.id);
    if (!hashing) {
        return trouble(item.filename, "its bytes were not seen");
    }
    const { check, bytes } = await hashing;
    if (bytes !== item.fileSize) {
        return trouble(item.filename, "what was hashed is not as long as what was saved");
    }
    check.finish(baseName(item.filename));
    return judged(check, item);
}

browser.webRequest.onBeforeRequest.addListener(
    (details) => {
        if (PAGES.includes(details.type)) {
            again.methods.set(details.requestId, details.method);
        }
        ownRequest(details);
    },
    { urls: WEB },
    ["blocking"],
);

browser.webRequest.onHeadersReceived.addListener(takeOver, { urls: WEB, types: PAGES }, [
    "blocking",
    "responseHeaders",
]);

browser.webRequest.onHeadersReceived.addListener(
    (details) => (isRedirect(details) ? {} : ownAnswer(details, details.statusCode === 200)),
    { urls: WEB },
    ["blocking"],
);

browser.webRequest.onErrorOccurred.addListener(
    (details) => {
        again.methods.delete(details.requestId);
        ownAnswer(details, false);
    },
    { urls: WEB },
);
