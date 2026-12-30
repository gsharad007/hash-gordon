"use strict";

// WHY: Firefox hides private windows from an extension until the person allows it, and no code can
const UNSEEN =
    "Private windows are not seen by this extension. To have their downloads checked, open " +
    'about:addons, choose Hash Gordon and set "Run in Private Windows" to Allow.';

async function privately(mode) {
    const allowed = await browser.extension.isAllowedIncognitoAccess();
    return allowed ? mode : `${mode} ${UNSEEN}`;
}

async function modeText() {
    const background = await browser.runtime.getBackgroundPage();
    if (background === null) {
        return "Open this from a window that is not private.";
    }
    return privately(await background.modeNow());
}

async function showMode() {
    document.getElementById("mode").textContent = await modeText();
}
