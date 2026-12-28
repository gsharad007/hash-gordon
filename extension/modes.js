"use strict";

async function modeText() {
    const background = await browser.runtime.getBackgroundPage();
    if (background === null) {
        return "Open this from a window that is not private.";
    }
    return background.modeNow();
}

async function showMode() {
    document.getElementById("mode").textContent = await modeText();
}
