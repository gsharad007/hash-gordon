import { readFileSync } from "node:fs";
import vm from "node:vm";

import { local } from "./extension_fakes.mjs";
import { settled } from "./extension_world.mjs";

class Element {
    constructor(tag) {
        Object.assign(this, { tag, textContent: "", className: "", children: [], heard: {} });
    }

    append(...added) {
        this.children.push(...added);
    }

    addEventListener(event, listener) {
        this.heard[event] = listener;
    }
}

function documentOf(named) {
    const getElementById = (id) => (named[id] ??= new Element(id));
    const createElement = (tag) => new Element(tag);
    return Object.assign(new Element("document"), { getElementById, createElement });
}

function comparing(seen) {
    return async (answer, typed) => {
        seen.pasted.push(typed);
        return "MATCHES: same";
    };
}

function backgroundOf(seen, refusal) {
    const acceptChange = async (file) => {
        if (refusal) {
            throw refusal;
        }
        seen.accepted.push(file);
    };
    const [keepFolder, unkeptNow] = [(entry) => seen.kept.push(entry.name), () => seen.unkept];
    return { modeNow: () => "a mode", acceptChange, keepFolder, unkeptNow, compareWith: comparing(seen) };
}

function runtimeOf(seen, { refusal = "", incognito = false }) {
    const background = incognito ? null : backgroundOf(seen, refusal);
    const connect = () => seen.ports.push("open");
    return { getBackgroundPage: async () => background, connect };
}

function extensionOf({ allowed = true }) {
    return { isAllowedIncognitoAccess: async () => allowed };
}

function browserOf(seen, options) {
    const setBadgeText = async ({ text }) => seen.badge.push(text);
    const create = async (tab) => seen.tabs.push({ ...tab });
    const storage = { local: local(seen.stored) };
    const runtime = runtimeOf(seen, options);
    const extension = extensionOf(options);
    return { storage, runtime, extension, browserAction: { setBadgeText }, tabs: { create } };
}

function seenOf(stored) {
    const seen = { stored: { ...stored }, named: {}, badge: [], tabs: [], ports: [] };
    return Object.assign(seen, { accepted: [], kept: [], pasted: [], closed: false });
}

function loaded(context, names) {
    for (const name of names) {
        const source = readFileSync(new URL(`../extension/${name}`, import.meta.url), "utf8");
        vm.runInContext(source, context, { filename: name });
    }
}

export async function page(script, options = {}) {
    const seen = seenOf(options.stored);
    seen.unkept = options.unkept ?? [];
    const document = documentOf(seen.named);
    const window = { close: () => (seen.closed = true) };
    const context = vm.createContext({ document, window, browser: browserOf(seen, options) });
    loaded(context, ["modes.js", script]);
    await settled();
    return Object.assign(seen, { document });
}
