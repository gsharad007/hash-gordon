import assert from "node:assert";
import { test } from "node:test";

import { page } from "./extension_page.mjs";
import { settled } from "./extension_world.mjs";

const CHANGED = {
    file: "/home/user/Downloads/a.zip",
    word: "FAILED",
    reason: "why",
    sha256: "ab",
    sources: [" source x: differs\n"],
    alarm: true,
    changed: true,
};

const texts = (element) =>
    element.children.map((child) => (typeof child === "string" ? child : child.textContent));

function listed(popup) {
    return popup.named.recent.children;
}

async function popupOf(answer, options = {}) {
    return page("popup.js", { stored: { recent: [answer] }, ...options });
}

test("given recent answers, when the popup opens, then they are listed", async () => {
    const popup = await popupOf(CHANGED);
    const shown = ["FAILED", ` ${CHANGED.file}`, "why", "source x: differs", "SHA-256 ab"];
    assert.deepEqual(texts(listed(popup)[0]).slice(0, 5), shown);
    assert.equal(listed(popup)[0].className, "alarm");
    assert.deepEqual([popup.named.empty.hidden, popup.badge], [true, [""]]);
});

test("given a changed file, when it is accepted, then the button says so", async () => {
    const popup = await popupOf(CHANGED);
    const button = listed(popup)[0].children.at(-1);
    await button.heard.click();
    assert.deepEqual(popup.accepted, [CHANGED.file]);
    assert.deepEqual([button.disabled, button.textContent], [true, "Accepted: download it again"]);
});

async function refused(refusal) {
    const popup = await popupOf(CHANGED, { refusal });
    const button = listed(popup)[0].children.at(-1);
    await button.heard.click();
    return button.textContent;
}

test("given accepting that fails, then the button says why", async () => {
    assert.equal(await refused(new Error("full")), "Could not accept: full");
    assert.equal(await refused("damaged"), "Could not accept: damaged");
});

test("given a failure that is not a change, then nothing is offered", async () => {
    const popup = await popupOf({ ...CHANGED, changed: false });
    assert.equal(listed(popup)[0].children.at(-1).tag, "small");
});

test("given the popup's settings button, then the setup page opens pinned", async () => {
    const popup = await page("popup.js");
    await popup.named.setup.heard.click();
    assert.deepEqual([popup.tabs, popup.closed], [[{ url: "setup.html", pinned: true }], true]);
});

test("given a private window, then the page says to use another", async () => {
    const popup = await page("popup.js", { incognito: true });
    assert.equal(popup.named.mode.textContent, "Open this from a window that is not private.");
});

test("given private windows are not allowed, then the page says how to have them checked", async () => {
    const popup = await page("popup.js", { allowed: false });
    assert.match(popup.named.mode.textContent, /^a mode Private windows .*"Run in Private Windows"/);
    assert.equal((await page("popup.js")).named.mode.textContent, "a mode");
});

async function dropping(entry) {
    const setup = await page("setup.js");
    const item = { webkitGetAsEntry: () => entry };
    const event = { preventDefault: () => {}, dataTransfer: { items: [item] } };
    await setup.document.heard.drop(event);
    return [setup.kept, setup.ports.length];
}

test("given a folder is dropped, then it is kept and held open", async () => {
    assert.deepEqual(await dropping({ isDirectory: true, name: "Downloads" }), [["Downloads"], 1]);
});

test("given a file is dropped, then nothing is kept", async () => {
    assert.deepEqual(await dropping({ isDirectory: false, name: "a.zip" }), [[], 0]);
});

test("given nothing set, then downloading again and asking online are both on", async () => {
    const setup = await page("setup.js");
    assert.deepEqual([setup.named.again.checked, setup.named.online.checked], [true, true]);
    setup.named.online.checked = false;
    await setup.named.online.heard.change();
    assert.equal(setup.stored.online, false);
});

test("given the forget button, then what was remembered is gone", async () => {
    const stored = { history: "x", names: ["a"], recent: [], online: true };
    const setup = await page("setup.js", { stored });
    setup.named.forget.heard.click();
    await settled();
    assert.deepEqual(setup.stored, { online: true });
});

test("given a private download, then the popup lists it first", async () => {
    const popup = await popupOf(CHANGED, { unkept: [{ ...CHANGED, file: "/f/private.iso" }] });
    assert.equal(listed(popup).length, 2);
    assert.ok(texts(listed(popup)[0]).join(" ").includes("/f/private.iso"));
});

test("given an unverified file, when a SHA-256 is pasted, then the answer is shown", async () => {
    const seen = { ...CHANGED, word: "UNVERIFIED", changed: false, alarm: false, sha256: "ab" };
    const popup = await popupOf(seen);
    const [input, button] = listed(popup)[0].children.slice(-2);
    input.value = "typed";
    await button.heard.click();
    assert.deepEqual([popup.pasted, button.textContent], [["typed"], "MATCHES: same"]);
});

test("given a private window, then nothing there needs the background page", async () => {
    const seen = { ...CHANGED, sha256: "ab", word: "UNVERIFIED", changed: false, alarm: false };
    for (const stored of [seen, CHANGED]) {
        const popup = await popupOf(stored, { incognito: true });
        const tags = listed(popup)[0].children.map((child) => child.tag);
        assert.deepEqual([tags.includes("button"), tags.includes("input")], [false, false]);
    }
});

test("given a check under way, then it cannot be started again", async () => {
    const seen = { ...CHANGED, word: "UNVERIFIED", changed: false, alarm: false, sha256: "ab" };
    const popup = await popupOf(seen);
    const button = listed(popup)[0].children.at(-1);
    const clicked = button.heard.click();
    assert.equal(button.disabled, true);
    await clicked;
    assert.equal(button.disabled, false);
});

test("given a file only the download's source matched, then a SHA-256 can still be pasted", async () => {
    const seen = { ...CHANGED, word: "MATCHES", changed: false, alarm: false, sha256: "ab" };
    const popup = await popupOf(seen);
    assert.ok(listed(popup)[0].children.some((child) => child.tag === "input"));
});
