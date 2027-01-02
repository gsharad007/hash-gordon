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
        button.disabled = true;
        button.textContent = "Checking...";
        button.textContent = await compare(answer, input.value);
        button.disabled = false;
    });
    return button;
}

// WHY: a file that nothing independent vouched for can still be held to what its download page says
function pasting(answer) {
    const open = ["UNVERIFIED", "MATCHES"].includes(answer.word) || answer.pasted;
    if (!answer.sha256 || !open) {
        return [];
    }
    const input = line("input", "");
    input.placeholder = "Paste the SHA-256 from the download page";
    return [input, checkButton(answer, input)];
}

function entry(answer, background) {
    const item = document.createElement("li");
    item.className = answer.alarm ? "alarm" : "";
    item.append(line("strong", answer.word), ` ${answer.file}`, line("small", answer.reason));
    const asks = background ? [...offered(answer), ...pasting(answer)] : [];
    item.append(...said(answer), ...asks);
    return item;
}

async function answers(background) {
    const { recent = [] } = await browser.storage.local.get("recent");
    return [...(background?.unkeptNow() ?? []), ...recent];
}

// WHY: there is no background page to ask from a private window, so nothing there offers to
async function fill() {
    const background = await browser.runtime.getBackgroundPage();
    const recent = await answers(background);
    document.getElementById("empty").hidden = recent.length > 0;
    document.getElementById("recent").append(...recent.map((one) => entry(one, background)));
    await browser.browserAction.setBadgeText({ text: "" });
}

document.getElementById("setup").addEventListener("click", async () => {
    await browser.tabs.create({ url: "setup.html", pinned: true });
    window.close();
});
showMode();
fill();
