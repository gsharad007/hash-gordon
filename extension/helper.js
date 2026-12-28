"use strict";

const helper = { present: false };

const HOST = "hash_gordon";

async function probeHelper() {
    try {
        await browser.runtime.sendNativeMessage(HOST, { type: "status" });
        helper.present = true;
    } catch {
        helper.present = false;
    }
    return helper.present;
}

async function askHelper(item) {
    const message = { type: "verify", file: item.filename, url: item.url };
    try {
        return await browser.runtime.sendNativeMessage(HOST, message);
    } catch (error) {
        return trouble(item.filename, `the helper could not be asked: ${error.message}`);
    }
}
