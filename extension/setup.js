"use strict";

async function showMode() {
    document.getElementById("mode").textContent = await modeText();
}

async function dropped(event) {
    event.preventDefault();
    const item = event.dataTransfer.items[0];
    const entry = item && item.webkitGetAsEntry();
    if (entry && entry.isDirectory) {
        const background = await browser.runtime.getBackgroundPage();
        browser.runtime.connect();
        background.keepFolder(entry);
    }
    await showMode();
}

async function box(name, unset) {
    const input = document.getElementById(name);
    const stored = await browser.storage.local.get(name);
    input.checked = stored[name] === undefined ? unset : stored[name];
    input.addEventListener("change", async () => {
        await browser.storage.local.set({ [name]: input.checked });
        await showMode();
    });
}

document.addEventListener("dragover", (event) => event.preventDefault());
document.addEventListener("drop", dropped);
document.getElementById("forget").addEventListener("click", () => {
    browser.storage.local.remove(["history", "recent"]);
});
box("again", true);
box("online", false);
showMode();
