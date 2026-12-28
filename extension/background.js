"use strict";

const KEPT = 30;
const PROBE_EVERY = 30000;

async function keep(answer) {
    const { recent = [] } = await browser.storage.local.get("recent");
    await browser.storage.local.set({ recent: [answer, ...recent].slice(0, KEPT) });
}

async function show(answer) {
    await keep(answer);
    if (answer.alarm) {
        await browser.browserAction.setBadgeBackgroundColor({ color: "#c00" });
        await browser.browserAction.setBadgeText({ text: "!" });
    }
    await browser.notifications.create({
        type: "basic",
        iconUrl: "icon.svg",
        title: `${answer.word}: ${baseName(answer.file)}`,
        message: answer.reason,
    });
}

function notChecked(item) {
    const reason = again.refused.delete(item.url)
        ? "not checked: the server would not send it a second time"
        : "not checked: open Hash Gordon to install the app or drop your download folder";
    return { file: item.filename, word: "UNCHECKED", reason, sha256: "", sources: [] };
}

async function answerFor(item) {
    const url = again.started.get(item.id);
    if (url) {
        return checkRestarted(item, url);
    }
    if (await probeHelper()) {
        return askHelper(item);
    }
    if (folder.entry) {
        return checkFromFolder(item);
    }
    return notChecked(item);
}

async function check(id) {
    const [item] = await browser.downloads.search({ id });
    if (item) {
        const answer = await answerFor(item).catch((error) => trouble(item.filename, error.message));
        await show(answer);
    }
}

async function lost(id) {
    if (again.started.delete(id)) {
        const [item] = await browser.downloads.search({ id });
        const file = item ? item.filename : "the download";
        await show(trouble(file, "the second download stopped part way: download it again"));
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

async function start() {
    const { again: wanted = true } = await browser.storage.local.get("again");
    again.wanted = wanted;
    await probeHelper();
    await loadEngine();
    setInterval(probeHelper, PROBE_EVERY);
}

start();

window.modeNow = async () => {
    if (await probeHelper()) {
        return "Downloads are checked by the installed app.";
    }
    if (folder.entry) {
        return `Downloads are checked from your folder "${folder.entry.name}".`;
    }
    return again.wanted
        ? "Downloads are checked by downloading each one a second time."
        : "Downloads are not being checked.";
};
window.keepFolder = (entry) => {
    folder.entry = entry;
};
