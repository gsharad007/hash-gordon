"use strict";

const DAY = 86400000;
// WHY: from the best to the worst, and the worst of the last day is what the button shows
const STATUSES = ["idle", "verified", "matched", "unverified", "failed"];
const SAID = {
    VERIFIED: "verified",
    MATCHES: "matched",
    CORROBORATED: "matched",
    UNVERIFIED: "unverified",
    UNCHECKED: "unverified",
    FAILED: "failed",
    MALWARE: "failed",
    ERROR: "failed",
};

const underCheck = new Set();

function rank({ word }) {
    return Math.max(0, STATUSES.indexOf(SAID[word]));
}

// WHY: the list has the newest first, so the first answer for a file is the one that holds
function worst(recent) {
    const newest = new Map();
    for (const answer of recent.filter((one) => Date.now() - one.at < DAY)) {
        newest.set(answer.file, newest.get(answer.file) ?? rank(answer));
    }
    return STATUSES[Math.max(0, ...newest.values())];
}

async function showStatus(unkept) {
    const { recent = [] } = await browser.storage.local.get("recent");
    const status = underCheck.size > 0 ? "verifying" : worst([...unkept, ...recent]);
    const path = status === "idle" ? "icon.svg" : `status-${status}.svg`;
    await browser.browserAction.setIcon({ path });
}
