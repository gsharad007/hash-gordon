"use strict";

function line(tag, text) {
    const element = document.createElement(tag);
    element.textContent = text;
    return element;
}

function acceptButton({ file }) {
    const button = line("button", "Accept this change");
    button.addEventListener("click", async () => {
        button.disabled = true;
        button.textContent = await accepted(file);
    });
    return button;
}

async function accepted(file) {
    try {
        const background = await browser.runtime.getBackgroundPage();
        await background.acceptChange(file);
        return "Accepted: download it again";
    } catch (error) {
        return `Could not accept: ${error.message ?? error}`;
    }
}

function said(answer) {
    const sum = answer.sha256 ? [`SHA-256 ${answer.sha256}`] : [];
    const lines = [...answer.sources.map((source) => source.trim()), ...sum];
    return lines.map((text) => line("small", text));
}

function offered(answer) {
    return answer.changed && answer.word === "FAILED" ? [acceptButton(answer)] : [];
}

async function compare(answer, typed) {
    try {
        const background = await browser.runtime.getBackgroundPage();
        return await background.compareWith(answer, typed);
    } catch (error) {
        return `Could not check: ${error.message ?? error}`;
    }
}

function checkButton(answer, input) {
    const button = line("button", "Check");
    button.addEventListener("click", async () => {
        button.textContent = "Checking...";
        button.textContent = await compare(answer, input.value);
    });
    return button;
}

// WHY: a file that nothing vouched for can still be held to what its download page says
function pasting(answer) {
    const open = answer.word === "UNVERIFIED" || answer.pasted;
    if (!answer.sha256 || !open) {
        return [];
    }
    const input = line("input", "");
    input.placeholder = "Paste the SHA-256 from the download page";
    return [input, checkButton(answer, input)];
}

function entry(answer) {
    const item = document.createElement("li");
    item.className = answer.alarm ? "alarm" : "";
    item.append(line("strong", answer.word), ` ${answer.file}`, line("small", answer.reason));
    item.append(...said(answer), ...offered(answer), ...pasting(answer));
    return item;
}

// WHY: there is no background page to ask from a private window
async function answers() {
    const { recent = [] } = await browser.storage.local.get("recent");
    const background = await browser.runtime.getBackgroundPage();
    return [...(background?.unkeptNow() ?? []), ...recent];
}

async function fill() {
    const recent = await answers();
    document.getElementById("empty").hidden = recent.length > 0;
    document.getElementById("recent").append(...recent.map(entry));
    await browser.browserAction.setBadgeText({ text: "" });
}

document.getElementById("setup").addEventListener("click", async () => {
    await browser.tabs.create({ url: "setup.html", pinned: true });
    window.close();
});
showMode();
fill();
