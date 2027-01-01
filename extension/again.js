"use strict";

// WHY: the first answer is kept until the second is good, so a one-time link still downloads
const again = {
    wanted: true,
    addresses: new Map(),
    methods: new Map(),
    waiting: new Map(),
    started: new Map(),
    refused: new Set(),
    paused: new Set(),
};

const WAIT = 15000;
const OPEN_KEPT = 1000;

const WEB = ["http://*/*", "https://*/*"];
const SAVED =
    /^application\/(octet-stream|zip|gzip|java-archive|vnd\.debian\.binary-package|x-(7z-compressed|apple-diskimage|gzip|iso9660-image|msdos-program|msdownload|msi|tar|xz|zip-compressed))/i;

function isPage(type) {
    return type === "main_frame" || type === "sub_frame";
}

function canTakeOver() {
    return again.wanted && engine.ready && !helper.present && !folder.entry;
}

// WHY: restarts are told apart by address alone, so only one of an address can be under way
function isRestarting(url) {
    return again.addresses.has(url) || again.started.has(url);
}

function header(details, name) {
    const found = details.responseHeaders.find((one) => one.name.toLowerCase() === name);
    return found ? found.value : "";
}

function isSaved(details) {
    const disposition = header(details, "content-disposition").trim().toLowerCase();
    return disposition.startsWith("attachment") || SAVED.test(header(details, "content-type"));
}

function isRedirect(details) {
    return details.statusCode >= 300 && details.statusCode < 400;
}

function ownRequest(details) {
    const awaited = again.addresses.get(details.url);
    if (details.tabId === -1 && awaited) {
        again.addresses.delete(details.url);
        again.waiting.set(details.requestId, awaited);
        again.started.set(details.url, { hashing: hashStream(details) });
    }
}

// WHY: a 200 can be a page that says no, which must not take the place of the file
function isSameFile(first, second) {
    const named = ["content-type", "content-length"];
    const alike = named.every((name) => header(first, name) === header(second, name));
    return second.statusCode === 200 && isSaved(second) && alike;
}

function claimed(requestId) {
    const awaited = again.waiting.get(requestId);
    again.waiting.delete(requestId);
    return awaited;
}

function ownAnswer(details) {
    const awaited = claimed(details.requestId);
    if (!awaited) {
        return {};
    }
    const good = isSameFile(awaited.first, details);
    awaited.answered(good);
    return good ? {} : { cancel: true };
}

function secondAnswer(first) {
    return new Promise((answered) => {
        again.addresses.set(first.url, { first, answered });
        setTimeout(answered, WAIT, false);
    });
}

async function restart(details) {
    const good = secondAnswer(details);
    const options = { url: details.url, incognito: details.incognito === true };
    if (details.cookieStoreId) {
        options.cookieStoreId = details.cookieStoreId;
    }
    const id = await browser.downloads.download(options);
    again.started.set(id, details.url);
    return { id, good: await good };
}

function refuse(url) {
    again.refused.add(url);
    capped(again.refused, OPEN_KEPT);
}

async function giveUp(url, id) {
    again.addresses.delete(url);
    again.started.delete(url);
    again.started.delete(id);
    refuse(url);
    if (id !== undefined) {
        // WHY: it may have ended or been removed by now, which is what is wanted
        await browser.downloads.cancel(id).catch(() => {});
        await browser.downloads.erase({ id }).catch(() => {});
    }
}

// WHY: the original is stopped only once the second request is answered, so nothing is lost
async function insteadOf(details) {
    const second = await restart(details).catch(() => ({ id: undefined, good: false }));
    if (second.good) {
        return { cancel: true };
    }
    await giveUp(details.url, second.id);
    return {};
}

function isWanted(details, method) {
    return method === "GET" && details.statusCode === 200 && isSaved(details);
}

function takeOver(details) {
    const method = again.methods.get(details.requestId);
    again.methods.delete(details.requestId);
    const free = isWanted(details, method) && canTakeOver() && !isRestarting(details.url);
    return free ? insteadOf(details) : {};
}

async function judgedSum(item, { check, bytes }) {
    if (bytes !== item.fileSize) {
        return trouble(item.filename, "what was hashed is not as long as what was saved");
    }
    check.finish(baseName(item.filename));
    return judged(check, item);
}

async function checkRestarted(item, url) {
    const { hashing } = again.started.get(url) || {};
    again.started.delete(url);
    again.started.delete(item.id);
    const unseen = () => trouble(item.filename, "its bytes were not seen");
    return hashing ? judgedSum(item, await hashing) : unseen();
}

browser.webRequest.onBeforeRequest.addListener(
    (details) => {
        if (isPage(details.type)) {
            again.methods.set(details.requestId, details.method);
            capped(again.methods, OPEN_KEPT);
        }
        ownRequest(details);
    },
    { urls: WEB },
    ["blocking"],
);

browser.webRequest.onHeadersReceived.addListener(takeOver, { urls: WEB, types: ["main_frame", "sub_frame"] }, [
    "blocking",
    "responseHeaders",
]);

browser.webRequest.onHeadersReceived.addListener(
    (details) => (isRedirect(details) ? {} : ownAnswer(details)),
    { urls: WEB },
    ["blocking", "responseHeaders"],
);

browser.webRequest.onErrorOccurred.addListener(
    (details) => {
        again.methods.delete(details.requestId);
        claimed(details.requestId)?.answered(false);
    },
    { urls: WEB },
);
