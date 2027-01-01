"use strict";

const helper = { present: false };

const HOST = "hash_gordon";

const PROBE_WAIT = 10000;
// WHY: longer than the ten minutes the app itself allows an antivirus scan
const VERIFY_WAIT = 900000;

// WHY: a program that hangs would otherwise leave the download with no answer at all
function inTime(asked, most) {
    let timer;
    const late = new Promise((_, failed) => {
        timer = setTimeout(failed, most, new Error("it did not answer in time"));
    });
    return Promise.race([asked, late]).finally(() => clearTimeout(timer));
}

async function probeHelper() {
    try {
        await inTime(browser.runtime.sendNativeMessage(HOST, { type: "status" }), PROBE_WAIT);
        helper.present = true;
    } catch {
        // WHY: no app installed is the usual reason, and the other ways of checking follow
        helper.present = false;
    }
    return helper.present;
}

// WHY: the app asks only https servers, and a data: address can be longer than it will read
function asking({ filename, url, expect }) {
    const message = { type: "verify", file: filename, ...(expect && { expect }) };
    return url.startsWith("https://") ? { ...message, url } : message;
}

async function askHelper(item) {
    const message = asking(item);
    try {
        return await inTime(browser.runtime.sendNativeMessage(HOST, message), VERIFY_WAIT);
    } catch (error) {
        return trouble(item.filename, `the helper could not be asked: ${error.message}`);
    }
}
