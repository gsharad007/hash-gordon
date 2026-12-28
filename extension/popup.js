"use strict";

function line(tag, text) {
    const element = document.createElement(tag);
    element.textContent = text;
    return element;
}

function entry(answer) {
    const item = document.createElement("li");
    item.className = answer.alarm ? "alarm" : "";
    item.append(line("strong", answer.word), ` ${answer.file}`, line("small", answer.reason));
    item.append(...answer.sources.map((source) => line("small", source.trim())));
    if (answer.sha256) {
        item.append(line("small", `SHA-256 ${answer.sha256}`));
    }
    return item;
}

async function fill() {
    const { recent = [] } = await browser.storage.local.get("recent");
    document.getElementById("empty").hidden = recent.length > 0;
    document.getElementById("recent").append(...recent.map(entry));
    await browser.browserAction.setBadgeText({ text: "" });
}

async function showMode() {
    document.getElementById("mode").textContent = await modeText();
}

document.getElementById("setup").addEventListener("click", async () => {
    await browser.tabs.create({ url: "setup.html", pinned: true });
    window.close();
});
showMode();
fill();
