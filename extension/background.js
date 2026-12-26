"use strict";

const HOST = "hash_gordon";
const KEPT = 30;

function unreachable(file, error) {
    const reason = `the helper could not be asked: ${error.message}`;
    return { file, word: "ERROR", reason, sha256: "", sources: [], alarm: true };
}

async function ask(file, url) {
    try {
        return await browser.runtime.sendNativeMessage(HOST, { type: "verify", file, url });
    } catch (error) {
        return unreachable(file, error);
    }
}

async function keep(answer) {
    const { recent = [] } = await browser.storage.local.get("recent");
    await browser.storage.local.set({ recent: [answer, ...recent].slice(0, KEPT) });
}

async function show(answer) {
    if (answer.alarm) {
        await browser.browserAction.setBadgeBackgroundColor({ color: "#c00" });
        await browser.browserAction.setBadgeText({ text: "!" });
    }
    const name = answer.file.split(/[\\/]/).pop();
    await browser.notifications.create({
        type: "basic",
        iconUrl: "icon.svg",
        title: `${answer.word}: ${name}`,
        message: answer.reason,
    });
}

let queue = Promise.resolve();

async function check(id) {
    const [item] = await browser.downloads.search({ id });
    if (!item) {
        return;
    }
    const answer = await ask(item.filename, item.url);
    queue = queue.then(() => keep(answer));
    await queue;
    await show(answer);
}

browser.downloads.onChanged.addListener((delta) => {
    if (delta.state && delta.state.current === "complete") {
        check(delta.id);
    }
});
