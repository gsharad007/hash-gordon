"use strict";

const SHA256 = /^[0-9a-f]{64}$/;

function comparedHere(answer, expect) {
    const same = expect === answer.sha256;
    const reason = same ? "it has the SHA-256 you pasted" : "its SHA-256 is not the one you pasted";
    return { ...answer, word: same ? "MATCHES" : "FAILED", reason, alarm: !same };
}

// WHY: the app also writes what it finds into the report and the log
async function compared(answer, expect) {
    if (!(await probeHelper())) {
        return comparedHere(answer, expect);
    }
    return askHelper({ filename: answer.file, url: "", expect });
}

const newer = (answer) => (old) => (old.file === answer.file ? answer : old);

async function relist(answer) {
    unkept.splice(0, unkept.length, ...unkept.map(newer(answer)));
    const { recent = [] } = await browser.storage.local.get("recent");
    await browser.storage.local.set({ recent: recent.map(newer(answer)) });
}

async function keepPasted(found) {
    // WHY: a mistyped one has to be open to another try
    const kept = { ...found, pasted: true };
    listed = listed.then(() => relist(kept)).catch(() => {});
    await listed;
}

window.compareWith = async (answer, typed) => {
    const expect = typed.replace(/\s/g, "").toLowerCase();
    if (!SHA256.test(expect)) {
        return "That is not a SHA-256, which has 64 letters and digits.";
    }
    const found = await compared(answer, expect);
    await (found.word === "ERROR" ? null : keepPasted(found));
    return `${found.word}: ${found.reason}`;
};
