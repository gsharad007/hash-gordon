"use strict";

const SHA256 = /^[0-9a-f]{64}$/;

function comparedHere(answer, expect) {
    const same = expect === answer.sha256;
    const reason = same ? "it has the SHA-256 you pasted" : "its SHA-256 is not the one you pasted";
    const agreed = answer.word === "MATCHES" ? "CORROBORATED" : "MATCHES";
    return { ...answer, word: same ? agreed : "FAILED", reason, alarm: !same };
}

// WHY: an app from before pasting answers without having looked at what was pasted
function unheeded({ word, sha256, alarm }, expect) {
    return Boolean(sha256) && (word === "UNVERIFIED" || (expect !== sha256 && !alarm));
}

// WHY: the app also writes what it finds into the report and the log
async function compared(answer, expect) {
    if (!(await probeHelper())) {
        return comparedHere(answer, expect);
    }
    const found = await askHelper({ filename: answer.file, url: "", expect });
    return unheeded(found, expect) ? comparedHere(found, expect) : found;
}

// WHY: bytes shown to be wrong must not be what the right ones are held against
async function unremember({ file, sha256 }) {
    const name = baseName(file);
    if ((await readHistory()).includes(`${sha256}\t${name}\n`)) {
        await forget(name);
    }
}

// WHY: another download may have been saved under the same name
const newer = (asked, found) => (old) =>
    old.file === asked.file && old.sha256 === asked.sha256 ? { ...found, at: old.at } : old;

async function relist(asked, found) {
    unkept.splice(0, unkept.length, ...unkept.map(newer(asked, found)));
    const { recent = [] } = await browser.storage.local.get("recent");
    await browser.storage.local.set({ recent: recent.map(newer(asked, found)) });
    await showStatus(unkept);
}

async function keepPasted(asked, found) {
    // WHY: a mistyped one has to be open to another try
    const kept = { ...found, pasted: true };
    listed = listed.then(() => relist(asked, kept)).catch(() => {});
    await listed;
}

// WHY: the popup may close during the check, and what belongs to it then cannot be read
const copied = (answer) => JSON.parse(JSON.stringify(answer));

async function taken(asked, found) {
    await (found.word === "ERROR" ? null : keepPasted(asked, found));
    await (found.word === "FAILED" ? inTurn(() => unremember(asked)) : null);
}

window.compareWith = async (answer, typed) => {
    const asked = copied(answer);
    const expect = typed.replace(/\s/g, "").toLowerCase();
    if (!SHA256.test(expect)) {
        return "That is not a SHA-256, which has 64 letters and digits.";
    }
    const found = await compared(asked, expect);
    await taken(asked, found);
    return `${found.word}: ${found.reason}`;
};
