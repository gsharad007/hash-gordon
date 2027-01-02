"use strict";

const KEPT = 30;
const PROBE_EVERY = 30000;

let listed = Promise.resolve();

async function prepend(answer) {
    const { recent = [] } = await browser.storage.local.get("recent");
    await browser.storage.local.set({ recent: [answer, ...recent].slice(0, KEPT) });
}

// WHY: the list is read and written whole, so two answers at once would lose one
function keep(answer) {
    const kept = listed.then(() => prepend(answer));
    listed = kept.catch(() => {});
    return kept;
}

// WHY: what a private window downloads is listed until the browser closes, and is never stored
const unkept = [];

window.unkeptNow = () => unkept;

async function listedFor(answer, incognito) {
    const dated = { ...answer, at: Date.now() };
    if (incognito) {
        unkept.unshift(dated);
        unkept.splice(KEPT);
    } else {
        await keep(dated);
    }
}

async function raiseBadge() {
    await browser.browserAction.setBadgeBackgroundColor({ color: "#c00" });
    await browser.browserAction.setBadgeText({ text: "!" });
}

const PASTE = "Click to paste the SHA-256 from the download page and check it.";

// WHY: a browser opens its button's popup only on a click of the button, so the notice offers a tab
function notice({ word, file, reason, sha256 }) {
    const title = `${word}: ${baseName(file)}`;
    const unproven = sha256 && ["UNVERIFIED", "MATCHES"].includes(word);
    return { title, message: unproven ? `${reason}. ${PASTE}` : reason };
}

async function show(answer, { incognito }) {
    await listedFor(answer, incognito);
    await showStatus(unkept);
    if (answer.alarm) {
        await raiseBadge();
    }
    await browser.notifications.create({ type: "basic", iconUrl: "icon.svg", ...notice(answer) });
}

function whyNot(item) {
    if (again.paused.delete(item.id)) {
        return "not checked: it was paused, so not all of it was seen: download it again";
    }
    return again.refused.delete(item.url)
        ? "not checked: the server would not send it a second time"
        : "not checked in this mode: install the app or drop your download folder";
}

function notChecked(item) {
    return unchecked(item.filename, whyNot(item));
}

async function answerElsewhere(item) {
    if (await probeHelper()) {
        return askHelper(item);
    }
    return folder.entry ? checkFromFolder(item) : notChecked(item);
}

function answerFor(item) {
    const url = again.started.get(item.id);
    return url ? checkRestarted(item, url) : answerElsewhere(item);
}

const SLOW = 2000;

function underWay({ filename }) {
    const title = `Checking: ${baseName(filename)}`;
    const message = "A large file takes a while.";
    return browser.notifications.create({ type: "basic", iconUrl: "icon.svg", title, message });
}

// WHY: silence until a large file has been read looks like nothing is happening
async function waited(item, asked) {
    const timer = setTimeout(underWay, SLOW, item);
    try {
        return await asked;
    } finally {
        clearTimeout(timer);
    }
}

async function marked(id, asked) {
    underCheck.add(id);
    await showStatus(unkept);
    try {
        return await asked;
    } finally {
        underCheck.delete(id);
    }
}

async function check(id) {
    const [item] = await browser.downloads.search({ id });
    if (item) {
        // WHY: the library throws its message itself, which is not an Error that carries one
        const failed = (error) => trouble(item.filename, error.message ?? error);
        const answer = await marked(id, waited(item, answerFor(item).catch(failed)));
        await show(answer, item);
    }
}

function forgetRestart(id) {
    const url = again.started.get(id);
    again.started.delete(url);
    return again.started.delete(id);
}

// WHY: Firefox calls a paused download interrupted, and it is checked no more once resumed
function setAside(id) {
    again.paused.add(id);
    capped(again.paused, OPEN_KEPT);
}

async function interrupted(id) {
    const [item] = await browser.downloads.search({ id });
    if (item?.paused) {
        setAside(id);
    } else if (item && item.error !== "USER_CANCELED") {
        const reason = "the second download stopped part way: download it again";
        await show(trouble(item.filename, reason), item);
    }
}

async function lost(id) {
    if (forgetRestart(id)) {
        await interrupted(id);
    }
}

browser.downloads.onChanged.addListener((delta) => {
    if (delta.state && delta.state.current === "complete") {
        check(delta.id);
    } else if (delta.state && delta.state.current === "interrupted") {
        lost(delta.id);
    }
});

browser.storage.onChanged.addListener((changes) => {
    if (changes.again) {
        again.wanted = changes.again.newValue;
    }
});

browser.notifications.onClicked.addListener(() => browser.tabs.create({ url: "popup.html" }));

async function start() {
    const { again: wanted = true } = await browser.storage.local.get("again");
    again.wanted = wanted;
    await probeHelper();
    await showStatus(unkept);
    await loadEngine();
    setInterval(probeHelper, PROBE_EVERY);
    // WHY: an answer stops counting after a day, with nothing else to say so
    setInterval(() => showStatus(unkept), PROBE_EVERY);
}

start();

function fallbackMode() {
    if (folder.entry) {
        return `Downloads are checked from your folder "${folder.entry.name}".`;
    }
    return again.wanted
        ? "Downloads are checked by downloading each one a second time."
        : "Downloads are not being checked.";
}

window.modeNow = async () =>
    (await probeHelper()) ? "Downloads are checked by the installed app." : fallbackMode();
window.keepFolder = (entry) => {
    folder.entry = entry;
};
