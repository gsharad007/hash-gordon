"use strict";

// The check adds this to the extension's background, so it runs where the extension's own code does
const report = (name, body) =>
    fetch("http://127.0.0.1:PORT/report", { method: "POST", body: JSON.stringify({ name, body }) });
const pause = (ms) => new Promise((done) => setTimeout(done, ms));

async function until(found) {
    for (let turn = 0; turn < 300; turn += 1) {
        const value = await found();
        if (value) {
            return value;
        }
        await pause(100);
    }
    throw new Error("it did not happen in time");
}

async function downloaded(name) {
    const listed = async () => (await browser.storage.local.get("recent")).recent;
    const answer = await until(async () =>
        ((await listed()) ?? []).find((one) => one.file.endsWith(name)),
    );
    return answer.word;
}

async function normalWindow() {
    await browser.tabs.create({ url: "http://127.0.0.1:PORT/normal.bin" });
    return downloaded("normal.bin");
}

// WHY: nothing from a private window is listed, and a headless browser drops its notification
function watching(name, real, done) {
    return (answer, item) => {
        if (answer.file.endsWith(name)) {
            done([answer.word, item.incognito]);
        }
        return real(answer, item);
    };
}

function shown(name) {
    return new Promise((done) => {
        window.show = watching(name, window.show, done);
    });
}

// WHY: the sign-in page leaves a cookie only the private window has, which both requests must send
async function privateWindow() {
    const answered = shown("private.bin");
    await browser.windows.create({ incognito: true, url: "http://127.0.0.1:PORT/sign-in" });
    const [word, incognito] = await answered;
    const { recent = [] } = await browser.storage.local.get("recent");
    const listed = recent.some((one) => one.file.endsWith("private.bin"));
    return { word, incognito, listed };
}

async function accepting() {
    const line = (digit, name) => `${digit.repeat(64)}\t${name}\n`;
    await browser.storage.local.set({ history: line("0", "a.zip") + line("1", "b.zip") });
    const background = await browser.runtime.getBackgroundPage();
    await background.acceptChange("/anywhere/a.zip");
    const { history } = await browser.storage.local.get("history");
    return history.split("\n").filter(Boolean).map((one) => one.split("\t")[1]);
}

async function run() {
    await until(() => engine.ready);
    for (const [name, scenario] of Object.entries({ normalWindow, privateWindow, accepting })) {
        await report(name, await scenario().catch((error) => `failed: ${error.message}`));
    }
}

run();
